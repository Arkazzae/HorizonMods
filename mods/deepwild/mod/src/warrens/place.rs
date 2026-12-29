//! Where a nest stands, how it is turned and what it looks like.
use crate::Pos;
use mod_api::*;
use std::{
    collections::BTreeMap,
    ops::RangeInclusive,
    sync::{Arc, Mutex, OnceLock},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub seed: i64,
    pub origin: Pos,
    /// Bits: swap x and z, mirror x, mirror z.
    pub turn: u8,
}

impl Place {
    /// Puts the point `local` of a structure at `pos`.
    pub fn around(local: Pos, pos: Pos, seed: i64, turn: u8) -> Self {
        let place = Self {
            seed,
            origin: [0; 3],
            turn,
        };
        let middle = place.world(local);
        Self {
            origin: std::array::from_fn(|i| pos[i] - middle[i]),
            ..place
        }
    }
    fn sides(self) -> [i32; 2] {
        [2, 4].map(|bit| if self.turn & bit == 0 { 1 } else { -1 })
    }
    pub fn world(self, [x, y, z]: Pos) -> Pos {
        let [mirror_x, mirror_z] = self.sides();
        let (x, z) = (x * mirror_x, z * mirror_z);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }
    /// The same for a point in a block, whose corner has whole numbers.
    pub fn point(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let [mirror_x, mirror_z] = self.sides().map(f64::from);
        let (x, z) = ((x - 0.5) * mirror_x, (z - 0.5) * mirror_z);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        let [a, b, c] = self.origin.map(f64::from);
        [a + x + 0.5, b + y, c + z + 0.5]
    }
    pub fn local(self, pos: Pos) -> Pos {
        let [x, y, z] = std::array::from_fn(|i| pos[i] - self.origin[i]);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        let [mirror_x, mirror_z] = self.sides();
        [x * mirror_x, y, z * mirror_z]
    }

    /// One box for each chunk, so that the boxes follow the outline: columns with their lowest and highest block.
    pub fn boxes(
        self,
        columns: impl IntoIterator<Item = ([i32; 2], [i32; 2])>,
    ) -> Vec<BoundingBox> {
        let mut boxes = BTreeMap::<[i32; 2], BoundingBox>::new();
        for ([x, z], [low, high]) in columns {
            let corner = self.world([x, low, z]);
            let column = BoundingBox::new(corner, self.world([x, high, z]));
            boxes
                .entry([corner[0] >> 4, corner[2] >> 4])
                .and_modify(|b| b.encapsulate(&column))
                .or_insert(column);
        }
        boxes.into_values().collect()
    }

    pub fn save(self, tag: &mut Compound) {
        tag.insert("Seed".into(), Tag::Long(self.seed));
        tag.insert("Origin".into(), Tag::IntArray(self.origin.to_vec()));
        tag.insert("Turn".into(), Tag::Byte(self.turn as i8));
    }
    /// Reads the place from a saved piece.
    pub fn read(tag: &Compound) -> Option<Self> {
        let get = |key: &str| tag.get(&key.into());
        let (Some(Tag::Long(seed)), Some(Tag::Byte(turn)), Some(Tag::IntArray(origin))) =
            (get("Seed"), get("Turn"), get("Origin"))
        else {
            return None;
        };
        Some(Self {
            seed: *seed,
            origin: origin.as_slice().try_into().ok()?,
            turn: *turn as u8,
        })
    }
    /// Reads the place and the box of a saved piece.
    pub fn load(tag: &Compound) -> Result<(Self, BoundingBox), StructureError> {
        let sides = match tag.get(&"BB".into()) {
            Some(Tag::IntArray(sides)) => sides.as_slice(),
            _ => &[],
        };
        match (Self::read(tag), sides) {
            (Some(place), &[a, b, c, d, e, f]) => {
                Ok((place, BoundingBox::new([a, b, c], [d, e, f])))
            }
            _ => Err(StructureError("a piece has no place".into())),
        }
    }
}

/// The blocks that lie in both boxes.
pub fn shared(a: BoundingBox, b: BoundingBox) -> [RangeInclusive<i32>; 3] {
    std::array::from_fn(|i| a.min[i].max(b.min[i])..=a.max[i].min(b.max[i]))
}

/// The last few layouts. A structure is placed chunk by chunk, on several threads.
pub struct Drawn<L>(Mutex<Vec<(i64, Arc<OnceLock<Arc<L>>>)>>);

impl<L> Drawn<L> {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
    pub fn get(&self, seed: i64, draw: impl FnOnce(u64) -> L) -> Arc<L> {
        let slot = {
            let mut kept = self.0.lock().unwrap();
            if let Some(at) = kept.iter().position(|(s, _)| *s == seed) {
                kept[at].1.clone()
            } else {
                if kept.len() == 4 {
                    kept.remove(0);
                }
                let slot = Arc::<OnceLock<_>>::default();
                kept.push((seed, slot.clone()));
                slot
            }
        };
        slot.get_or_init(|| Arc::new(draw(seed as u64))).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_turn_there_and_back() {
        for turn in 0..8 {
            let place = Place::around([3, 5, 20], [100, -20, -300], 5, turn);
            assert_eq!(place.world([3, 5, 20]), [100, -20, -300]);
            for pos in [[0, 0, 0], [-28, 4, 17], [2, 40, -64]] {
                assert_eq!(place.local(place.world(pos)), pos);
            }
            let middle = |pos: Pos| [f64::from(pos[0]) + 0.5, f64::from(pos[1]), f64::from(pos[2]) + 0.5];
            assert_eq!(place.point(middle([7, 1, -4])), middle(place.world([7, 1, -4])));
            let mut tag = Compound::new();
            place.save(&mut tag);
            assert_eq!(Place::read(&tag), Some(place));
        }
    }
}
