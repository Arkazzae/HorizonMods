//! What the game may build deep down where a sea wants to be: trial chambers and ancient cities. The game draws their
//! places from the seed alone, and nothing can stop them, so the sea gets shallow over them and its caves stay above.
use super::climate::Climate;

/// A structure of the game and the height that the water above has to keep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guest {
    pub at: [i32; 2],
    pub wide: f32,
    pub top: f32,
}
impl Guest {
    pub fn away(&self, x: i32, z: i32) -> f32 {
        ((x - self.at[0]) as f32).hypot((z - self.at[1]) as f32)
    }
}
/// A structure set of the game: its salt and how its squares are laid out, in chunks.
struct Set {
    salt: i64,
    spacing: i32,
    separation: i32,
    wide: f32,
    top: f32,
}
/// The farthest of 41 chambers reached 85 blocks and 37 blocks of height. A city reaches about 110 and ends below -12.
const CHAMBERS: Set = Set { salt: 94_251_327, spacing: 34, separation: 12, wide: 94., top: 44. };
const CITY: Set = Set { salt: 20_083_232, spacing: 24, separation: 8, wide: 116., top: -7. };

/// The random numbers of Java, as the game spreads its structures with them.
struct Java(i64);
impl Java {
    fn new(seed: i64) -> Self {
        Self((seed ^ 0x5_DEEC_E66D) & ((1 << 48) - 1))
    }
    fn next(&mut self) -> i32 {
        self.0 = self.0.wrapping_mul(0x5_DEEC_E66D).wrapping_add(0xB) & ((1 << 48) - 1);
        (self.0 >> 17) as i32
    }
    fn below(&mut self, bound: i32) -> i32 {
        if bound & (bound - 1) == 0 {
            return ((i64::from(bound) * i64::from(self.next())) >> 31) as i32;
        }
        loop {
            let bits = self.next();
            let value = bits % bound;
            if bits.wrapping_sub(value).wrapping_add(bound - 1) >= 0 {
                return value;
            }
        }
    }
}
impl Set {
    /// The corner of the chunk where the structure of a square starts.
    fn start(&self, seed: i64, square: [i32; 2]) -> [i32; 2] {
        let [x, z] = square.map(i64::from);
        let mut random = Java::new(x.wrapping_mul(341_873_128_712).wrapping_add(z.wrapping_mul(132_897_987_541)).wrapping_add(seed).wrapping_add(self.salt));
        square.map(|n| (n * self.spacing + random.below(self.spacing - self.separation)) * 16)
    }
    fn around(&self, seed: i64, middle: [i32; 2], reach: i32) -> Vec<Guest> {
        let side = self.spacing * 16;
        let [x, z] = middle.map(|v| (v - reach).div_euclid(side)..=(v + reach).div_euclid(side));
        let all = x.flat_map(|x| z.clone().map(move |z| [x, z]));
        all.map(|square| Guest { at: self.start(seed, square), wide: self.wide, top: self.top }).collect()
    }
}

/// Everything that may be built within `reach` blocks of a place.
pub fn around(seed: i64, climate: &Climate, middle: [i32; 2], reach: i32) -> Vec<Guest> {
    let mut guests = CHAMBERS.around(seed, middle, reach);
    guests.extend(CITY.around(seed, middle, reach).into_iter().filter(|guest| climate.is_deep_dark(guest.at[0], guest.at[1])));
    guests
}

#[test]
fn the_sea_knows_where_the_game_builds() {
    // Seed 5 in the game: `/locate structure minecraft:trial_chambers` at 0 0.
    let near = CHAMBERS.around(5, [0, 0], 600);
    assert!(near.len() >= 4);
    assert!(near.iter().all(|guest| guest.at.iter().all(|v| v % 16 == 0)));
}
