//! Spawn rates from Essentials for the animals a mod places by itself. The game
//! sees those as summoned, so its own spawn hooks cannot tell them from an egg.
//! Essentials owns the value, keeps it per level and never saves it.
use mod_api::{AttachmentType, Holder, ServerHost};
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

/// Percent. The rate of a mob nobody changed.
pub const NORMAL: u16 = 100;
pub const MAX: u16 = 400;

/// Percent by entity ID, without the mobs at the normal rate.
pub static RATES: AttachmentType<BTreeMap<String, u16>> = AttachmentType {
    namespace: "essentials",
    name: "mob_rates",
    default: BTreeMap::new,
    codec: None,
    copy_on_death: false,
    sync: false,
};

/// From 0 to 99, the same for the same seed.
pub fn roll(seed: impl Hash) -> u16 {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    (hasher.finish() % 100) as u16
}

/// The rates of one mod's mobs in the level in place.
#[derive(Default)]
pub struct Rates(BTreeMap<String, u16>);

impl Rates {
    pub fn read(h: &mut dyn ServerHost, namespace: &str) -> Self {
        if !h.is_loaded("essentials") {
            return Self::default();
        }
        let own = |id: &str| {
            id.split_once(':')
                .is_some_and(|(mod_id, _)| mod_id == namespace)
        };
        let rates = RATES.with_decoded(h, Holder::Level, |all| {
            all.into_iter()
                .flatten()
                .filter(|(id, _)| own(id))
                .map(|(id, rate)| (id.clone(), *rate))
                .collect()
        });
        Self(rates.unwrap_or_default())
    }
    /// How many of the mod's usual spawn attempts the mob gets this time. Zero skips it.
    pub fn tries(&self, id: &str, seed: impl Hash) -> u16 {
        let rate = self.0.get(id).copied().unwrap_or(NORMAL);
        rate / NORMAL + u16::from(roll((id, seed)) < rate % NORMAL)
    }
    /// The most attempts any of the mod's mobs can get, for a mod that finds the place first.
    pub fn rounds(&self) -> u16 {
        let top = self.0.values().max().copied().unwrap_or(NORMAL);
        top.div_ceil(NORMAL).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempts_follow_the_rate() {
        let rates = Rates(BTreeMap::from([
            ("a:off".into(), 0),
            ("a:rare".into(), 30),
            ("a:often".into(), 250),
        ]));
        let total = |id: &str| {
            (0..10_000)
                .map(|seed| u32::from(rates.tries(id, seed)))
                .sum::<u32>()
        };
        assert_eq!(total("a:off"), 0);
        assert_eq!(total("a:other"), 10_000);
        assert!((2_800..3_200).contains(&total("a:rare")));
        assert!((24_500..25_500).contains(&total("a:often")));
        assert_eq!(rates.rounds(), 3);
        assert!((0..500).all(|seed| rates.tries("a:often", seed) <= rates.rounds()));
        assert_eq!(Rates::default().rounds(), 1);
    }
}
