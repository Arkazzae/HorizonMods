//! What Weatherfront tells other mods about the weather that it brings to single players. Only Weatherfront writes these
//! keys. Without it they are empty.
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, OwnerAttachmentType, Tag};

/// Rain and thunder that a player gets instead of those of the level. It stays on the host and is never saved.
pub static GIVEN: AttachmentType<[f32; 2]> = AttachmentType {
    namespace: "weatherfront",
    name: "given_weather",
    default: || [0.; 2],
    codec: None,
    copy_on_death: false,
    sync: false,
};

/// The cyclone near a player, as `Cyclone::pack` writes it. Every mod has to name the same type for a key, so it is a plain
/// list of numbers. Each side works out from the clock where the cyclone is. One that was saved long ago is far away by then.
pub static CYCLONE: OwnerAttachmentType<Vec<i64>> = OwnerAttachmentType::new(
    "weatherfront",
    "cyclone",
    Vec::new,
    AttachmentCodec {
        encode: |numbers| Ok(Compound::from([("track".into(), Tag::LongArray(numbers.clone()))])),
        decode: |data| match data.get(&"track".into()) {
            Some(Tag::LongArray(numbers)) => Ok(numbers.clone()),
            _ => Err(AttachmentError::Decode),
        },
    },
);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cyclone {
    /// Where its middle is at the tick `start`.
    pub from: [f64; 2],
    /// Blocks that it moves in a tick.
    pub step: [f64; 2],
    pub start: i64,
    /// Blocks from the middle to where its wind ends.
    pub radius: f64,
}

#[allow(dead_code)] // Weatherfront packs it, the others unpack it.
impl Cyclone {
    /// Parts of a block in a packed number.
    const FINE: f64 = 65536.;

    pub fn pack(&self) -> Vec<i64> {
        let [x, z, dx, dz, radius] = [self.from[0], self.from[1], self.step[0], self.step[1], self.radius].map(|v| (v * Self::FINE).round() as i64);
        vec![x, z, dx, dz, radius, self.start]
    }

    pub fn unpack(numbers: &[i64]) -> Option<Self> {
        let &[x, z, dx, dz, radius, start] = numbers else { return None };
        let [x, z, dx, dz, radius] = [x, z, dx, dz, radius].map(|v| v as f64 / Self::FINE);
        (radius > 0.).then_some(Self { from: [x, z], step: [dx, dz], start, radius })
    }

    /// How far a place is from its middle, measured in its radius.
    pub fn away(&self, [x, z]: [f64; 2], now: f64) -> f64 {
        let gone = now - self.start as f64;
        (x - self.from[0] - self.step[0] * gone).hypot(z - self.from[1] - self.step[1] * gone) / self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cyclone_arrives_as_it_was_sent() {
        let sent = Cyclone { from: [-29_999_000.25, 812.5], step: [0.125, -0.0625], start: 72_000, radius: 760. };
        let data = (CYCLONE.key().codec.as_ref().unwrap().encode)(&sent.pack()).unwrap();
        let numbers = (CYCLONE.key().codec.as_ref().unwrap().decode)(&data).unwrap();
        let here = Cyclone::unpack(&numbers).unwrap();
        assert_eq!(here, sent);
        assert_eq!(here.away([-29_999_000.25, 812.5 + 760.], 72_000.), 1.);
        assert_eq!(here.away([-29_999_000.25 + 125., 812.5 - 62.5], 73_000.), 0.);
        assert_eq!(Cyclone::unpack(&[]), None);
        assert_eq!(Cyclone::unpack(&[0; 6]), None);
    }
}
