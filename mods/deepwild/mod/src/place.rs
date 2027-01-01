//! Where a big cave of this mod stands: its origin, how it is turned, and the search for a biome that has room for it.
use crate::Pos;
use mod_api::*;
use std::{
    cmp::Reverse,
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

/// What a cave needs from the world around it.
pub struct Site {
    /// The middle of the cave.
    pub middle: Pos,
    /// Points that should all lie in the right biome, and how many have to.
    pub probes: fn(u64) -> Vec<Pos>,
    pub enough: usize,
    /// The lowest rock that has to stay between the cave and the open sky.
    pub top: i32,
    /// Whether it lies at any height. Otherwise it goes as deep as it can.
    pub any_height: bool,
}

/// Where one cave stands and what it looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub seed: i64,
    pub origin: Pos,
    /// Bits: swap x and z, mirror x, mirror z.
    pub turn: u8,
}

impl Place {
    /// Puts the point `middle` of a cave at `pos`.
    pub fn around(pos: Pos, middle: Pos, seed: i64, turn: u8) -> Self {
        let place = Self { seed, origin: [0; 3], turn };
        let middle = place.world(middle);
        Self { origin: std::array::from_fn(|i| pos[i] - middle[i]), ..place }
    }
    /// A direction or a distance, turned with the cave.
    pub fn flat(self, [x, z]: [i32; 2]) -> [i32; 2] {
        let [x, z] = [(x, 2), (z, 4)].map(|(v, bit)| if self.turn & bit == 0 { v } else { -v });
        if self.turn & 1 == 0 { [x, z] } else { [z, x] }
    }
    pub fn world(self, [x, y, z]: Pos) -> Pos {
        let [x, z] = self.flat([x, z]);
        [self.origin[0] + x, self.origin[1] + y, self.origin[2] + z]
    }
    pub fn local(self, pos: Pos) -> Pos {
        let [x, y, z] = std::array::from_fn(|i| pos[i] - self.origin[i]);
        let (x, z) = if self.turn & 1 == 0 { (x, z) } else { (z, x) };
        let [x, z] = [(x, 2), (z, 4)].map(|(v, bit)| if self.turn & bit == 0 { v } else { -v });
        [x, y, z]
    }
    /// Reads the place from a saved piece.
    pub fn read(tag: &Compound) -> Option<Self> {
        let get = |key: &str| tag.get(&key.into());
        let (Some(Tag::Long(seed)), Some(Tag::Byte(turn)), Some(Tag::IntArray(origin))) =
            (get("Seed"), get("Turn"), get("Origin"))
        else {
            return None;
        };
        Some(Self { seed: *seed, origin: origin.as_slice().try_into().ok()?, turn: *turn as u8 })
    }
    pub fn save(self, tag: &mut Compound) {
        tag.insert("Seed".into(), Tag::Long(self.seed));
        tag.insert("Origin".into(), Tag::IntArray(self.origin.to_vec()));
        tag.insert("Turn".into(), Tag::Byte(self.turn as i8));
    }

    /// Tries a few places around the start and all ways to turn the cave.
    pub fn search(
        context: &mut dyn GenerationContext,
        site: &Site,
        fits: fn(&mut dyn GenerationContext, Self) -> bool,
    ) -> Option<Self> {
        let chunk = context.chunk();
        let seed = context.random().next_long();
        let probes = (site.probes)(seed as u64);
        let mut known = HashMap::<Pos, bool>::new();
        let mut right = |context: &mut dyn GenerationContext, pos: Pos| {
            let cell = pos.map(|n| n >> 3);
            *known.entry(cell).or_insert_with(|| {
                let [x, y, z] = cell.map(|n| n * 8 + 4);
                context.column_has_valid_biome(x, z, y, y)
            })
        };
        let mut found = Vec::new();
        for y in (context.min_y() + 11..=40).step_by(8) {
            for (dx, dz) in [0, -24, 24].into_iter().flat_map(|x| [0, -24, 24].map(|z| (x, z))) {
                let middle = [chunk.x * 16 + 8 + dx, y + site.middle[1], chunk.z * 16 + 8 + dz];
                if !right(context, middle) {
                    continue;
                }
                for turn in 0..8 {
                    let place = Self::around(middle, site.middle, seed, turn ^ (seed & 7) as u8);
                    let score = probes.iter().filter(|p| right(context, place.world(**p))).count();
                    if score >= site.enough {
                        let luck = if site.any_height { mix([y, dx, dz]) ^ seed as u32 } else { 0 };
                        found.push((score, luck.wrapping_mul(0x9E37_79B9), place));
                    }
                }
            }
        }
        found.sort_by_key(|(score, luck, _)| (Reverse(*score), *luck));
        found.into_iter().map(|(.., place)| place).take(12).find(|place| {
            let [x, y, z] = place.world(site.middle);
            context.column_has_valid_biome(x, z, y, y)
                && probes.iter().all(|probe| {
                    let [x, _, z] = place.world(*probe);
                    context.base_height(x, z, HeightmapType::OceanFloorWg) > place.origin[1] + site.top
                })
                && fits(context, *place)
        })
    }
}

fn mix(pos: Pos) -> u32 {
    pos.iter().fold(0x9e37_79b9_u32, |hash, n| {
        (hash ^ *n as u32).wrapping_mul(0x0100_0193).rotate_left(13)
    })
}

/// Whether rock is deepslate here. Between y = 0 and 8 it mixes with stone, as in the world around.
pub fn deep(pos: Pos) -> bool {
    pos[1] < (mix(pos).wrapping_mul(0x85eb_ca6b) >> 29) as i32 + 1
}

/// A start can be saved before every chunk has been visited. Unmarked pieces
/// must keep the original drawing, including during repairs to spilled veins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Version {
    Original,
    Current,
    /// A Fern Garden with zones of plants, tree ferns and trees in places of their own.
    Zoned,
}

impl Version {
    pub fn read(tag: &Compound) -> Self {
        match tag.get(&"DeepwildLayout".into()) {
            Some(Tag::Byte(1)) => Self::Current,
            Some(Tag::Byte(2)) => Self::Zoned,
            _ => Self::Original,
        }
    }

    pub fn save(self, tag: &mut Compound) {
        let mark = match self {
            Self::Original => return,
            Self::Current => 1,
            Self::Zoned => 2,
        };
        tag.insert("DeepwildLayout".into(), Tag::Byte(mark));
    }
}

/// A separate SplitMix64 stream for the plan, independent of decoration
/// order, chunk order and the game's random source after choosing a site.
pub struct Dice(pub u64);

impl Dice {
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut v = self.0;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        f64::from(((v ^ (v >> 31)) >> 32) as u32) / 4294967296.
    }

    /// Inclusive at both ends.
    pub fn roll(&mut self, low: i32, high: i32) -> i32 {
        low + (self.unit() * f64::from(high - low + 1)) as i32
    }
}

/// The drawings of the last few caves. One covers up to seventy chunks, which are placed one by one on several threads.
pub struct Drawn<T>(Mutex<Vec<((i64, Version), Arc<OnceLock<T>>)>>);

impl<T> Drawn<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
    pub fn get(&self, seed: i64) -> Arc<OnceLock<T>> {
        self.for_version(seed, Version::Current)
    }
    pub fn for_version(&self, seed: i64, version: Version) -> Arc<OnceLock<T>> {
        let key = (seed, version);
        let mut kept = self.0.lock().unwrap();
        if let Some(at) = kept.iter().position(|(s, _)| *s == key) {
            return kept[at].1.clone();
        }
        if kept.len() == 4 {
            kept.remove(0);
        }
        kept.push((key, Arc::default()));
        kept[kept.len() - 1].1.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_pieces_keep_their_own_drawing_after_a_resave() {
        let cache = Drawn::new();
        let mut tag = Compound::new();
        let original = Version::read(&tag);
        original.save(&mut tag);
        assert_eq!(Version::read(&tag), Version::Original);
        let saved = cache.for_version(42, original);
        saved.set(1).unwrap();
        Version::Current.save(&mut tag);
        assert_eq!(Version::read(&tag), Version::Current);
        cache.get(42).set(2).unwrap();
        assert_eq!(cache.for_version(42, original).get(), Some(&1));
        for version in [Version::Current, Version::Zoned] {
            version.save(&mut tag);
            assert_eq!(Version::read(&tag), version);
        }
    }

    #[test]
    fn stone_mixes_into_deepslate() {
        let share = |y| (0..400).filter(|n| deep([n % 20, y, n / 20])).count();
        assert_eq!((share(-1), share(0), share(8)), (400, 400, 0));
        assert!((1..8).all(|y| share(y).abs_diff(400 - 50 * y as usize) < 40));
    }

    #[test]
    fn places_turn_there_and_back() {
        for turn in 0..8 {
            let place = Place::around([100, -20, -300], [3, 5, 20], 5, turn);
            assert_eq!(place.world([3, 5, 20]), [100, -20, -300]);
            for pos in [[1, 2, 3], [-40, 0, 7], [0, 5, -9]] {
                assert_eq!(place.local(place.world(pos)), pos);
            }
        }
    }
}
