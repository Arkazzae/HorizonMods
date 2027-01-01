//! Where the land of a world lies high. The sea looks for mountains, and a plan that only knows the seed can't ask the
//! game for them, so this draws the two noises of the game that decide about the height of the land: how far a place is
//! from the coast, and how much it has been worn down.

/// The halves of the MD5 of the names that the game seeds its noises with.
const OFFSET: [u64; 2] = [0x0805_18cf_6af2_5384, 0x3f3d_fb40_a54f_ebd5];
const INLAND: [u64; 2] = [0x8388_6c9d_0ae3_a662, 0xafa6_38a6_1b42_e8ad];
const WORN: [u64; 2] = [0xd024_91e6_058f_6fd8, 0x4792_512c_94c1_7a80];
/// The same for the octaves from -9 to -1.
const OCTAVES: [[u64; 2]; 9] = [
    [0x082f_e255_f8be_6631, 0x4e96_119e_22de_dc81],
    [0x0ef6_8ec6_8504_005e, 0x48b6_bf93_a278_9640],
    [0xf112_6812_8982_754f, 0x257a_1d67_0430_b0aa],
    [0xe51c_98ce_7d1d_e664, 0x5f94_78a7_3304_0c45],
    [0x6d7b_49e7_e429_850a, 0x2e30_63c6_22a2_4777],
    [0xbd90_d537_7ba1_b762, 0xc073_17d4_19a7_548d],
    [0x53d3_9c67_52da_c858, 0xbcd1_c5a8_0ab6_5b3e],
    [0xb4a2_4d7a_84e7_677b, 0x023f_f966_8e89_b5c4],
    [0xdffa_22b5_34c5_f608, 0xb9b6_7517_d366_5ca9],
];
/// The second of the two noises that the game adds up is a little finer.
const FINER: f64 = 1.018_126_888_217_522_7;

/// The random numbers of the game.
struct Random([u64; 2]);
impl Random {
    fn of_world(seed: i64) -> Self {
        let low = seed as u64 ^ 0x6a09_e667_f3bc_c909;
        let stir = |v: u64| {
            let v = (v ^ v >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let v = (v ^ v >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
            v ^ v >> 31
        };
        Self([low, low.wrapping_add(0x9e37_79b9_7f4a_7c15)].map(stir))
    }
    fn next(&mut self) -> u64 {
        let [a, mut b] = self.0;
        let out = a.wrapping_add(b).rotate_left(17).wrapping_add(a);
        b ^= a;
        self.0 = [a.rotate_left(49) ^ b ^ b << 21, b.rotate_left(28)];
        out
    }
    /// A source of its own for a name.
    fn named(key: [u64; 2], name: [u64; 2]) -> Self {
        Self([key[0] ^ name[0], key[1] ^ name[1]])
    }
    fn key(&mut self) -> [u64; 2] {
        [self.next(), self.next()]
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, bound: u32) -> u32 {
        let mut wide = u64::from(self.next() as u32) * u64::from(bound);
        if (wide as u32) < bound {
            let least = bound.wrapping_neg() % bound;
            while (wide as u32) < least {
                wide = u64::from(self.next() as u32) * u64::from(bound);
            }
        }
        (wide >> 32) as u32
    }
}

/// One layer of gradient noise.
struct Layer {
    shift: [f64; 3],
    order: [u8; 256],
}
impl Layer {
    fn new(mut random: Random) -> Self {
        let shift = std::array::from_fn(|_| random.unit() * 256.);
        let mut order: [u8; 256] = std::array::from_fn(|i| i as u8);
        for i in 0..256 {
            order.swap(i, i + random.below(256 - i as u32) as usize);
        }
        Self { shift, order }
    }
    fn at(&self, at: [f64; 3]) -> f64 {
        let at: [f64; 3] = std::array::from_fn(|i| at[i] + self.shift[i]);
        let low = at.map(f64::floor);
        let part: [f64; 3] = std::array::from_fn(|i| at[i] - low[i]);
        let [u, v, w] = part.map(|t| t * t * t * (t * (t * 6. - 15.) + 10.));
        let cell = low.map(|n| n as i64);
        let order = |n: i64| i64::from(self.order[(n & 255) as usize]);
        let corner = |x: i64, y: i64, z: i64| {
            let [a, b, c] = [part[0] - x as f64, part[1] - y as f64, part[2] - z as f64];
            match order(order(order(cell[0] + x) + cell[1] + y) + cell[2] + z) & 15 {
                0 | 12 => a + b,
                1 | 14 => b - a,
                2 => a - b,
                3 => -a - b,
                4 => a + c,
                5 => c - a,
                6 => a - c,
                7 => -a - c,
                8 => b + c,
                9 | 13 => c - b,
                10 => b - c,
                _ => -b - c,
            }
        };
        let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
        let row = |y, z| mix(corner(0, y, z), corner(1, y, z), u);
        mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w)
    }
}

/// Two sets of octaves over each other.
struct Noise {
    layers: [Vec<(Layer, f64, f64)>; 2],
}
impl Noise {
    fn new(key: [u64; 2], name: [u64; 2], lowest: i32, weights: &[f64]) -> Self {
        let mut random = Random::named(key, name);
        let [first, last] = [weights.iter().position(|w| *w > 0.), weights.iter().rposition(|w| *w > 0.)].map(Option::unwrap_or_default);
        let scale = 1. / 6. / (0.1 * (1. + 1. / ((last - first) as f64 + 1.)));
        let all = weights.len() as i32;
        let strongest = f64::from(1 << (all - 1)) / (f64::from(1 << all) - 1.) * scale;
        let layers = std::array::from_fn(|_| {
            let key = random.key();
            let used = weights.iter().enumerate().filter(|(_, weight)| **weight > 0.);
            used.map(|(i, weight)| {
                let octave = lowest + i as i32;
                let layer = Layer::new(Random::named(key, OCTAVES[(octave + 9) as usize]));
                (layer, 2f64.powi(octave), weight * strongest / f64::from(1 << i))
            })
            .collect()
        });
        Self { layers }
    }
    fn at(&self, at: [f64; 3]) -> f64 {
        let set = |set: usize, finer: f64| -> f64 { self.layers[set].iter().map(|(layer, scale, weight)| layer.at(at.map(|v| v * finer * scale)) * weight).sum() };
        set(0, 1.) + set(1, FINER)
    }
}

pub struct Climate {
    offset: Noise,
    inland: Noise,
    worn: Noise,
}
fn ramp(v: f64, from: f64, to: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Climate {
    pub fn new(seed: i64) -> Self {
        let key = Random::of_world(seed).key();
        Self {
            offset: Noise::new(key, OFFSET, -3, &[1., 1., 1., 0.]),
            inland: Noise::new(key, INLAND, -9, &[1., 1., 2., 2., 2., 1., 1., 1., 1.]),
            worn: Noise::new(key, WORN, -9, &[1., 1., 0., 1., 1.]),
        }
    }
    /// How far inland a place is, and how worn down.
    fn land(&self, x: i32, z: i32) -> [f64; 2] {
        // The game knows its climate in squares of four blocks.
        let [x, z] = [x, z].map(|n| f64::from(n & !3));
        let shift = |at: [f64; 3]| self.offset.at(at.map(|v| v * 0.25)) * 4.;
        let at = [x * 0.25 + shift([x, 0., z]), 0., z * 0.25 + shift([z, x, 0.])];
        [self.inland.at(at), self.worn.at(at)]
    }
    /// Whether the deepest caves there are the Deep Dark.
    pub fn is_deep_dark(&self, x: i32, z: i32) -> bool {
        self.land(x, z)[1] < -0.36
    }
    /// How much land there is at a place, from 0 in an ocean to 1 away from the coast, and how high it can get, from 0 in
    /// plains and swamps to 1 in the mountains.
    pub fn height(&self, x: i32, z: i32) -> [f32; 2] {
        let [inland, worn] = self.land(x, z);
        let land = ramp(inland, -0.19, -0.08);
        [land as f32, (land * ramp(inland, -0.11, 0.2) * ramp(worn, 0.05, -0.5)) as f32]
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_has_coasts_and_mountains() {
        let climate = Climate::new(5);
        let (mut sea, mut high, mut all) = (0, 0, 0);
        for x in -40..40 {
            for z in -40..40 {
                let [land, height] = climate.height(x * 200, z * 200);
                all += 1;
                sea += i32::from(land < 0.5);
                high += i32::from(height > 0.5);
            }
        }
        eprintln!("{} % ocean, {} % high", sea * 100 / all, high * 100 / all);
        assert!((15..60).contains(&(sea * 100 / all)) && (5..45).contains(&(high * 100 / all)));
    }
}
