//! The drowned road. Coordinates are relative to the tip of the stone at ground level.
pub static MARKS: &[(&str, [i32; 3])] = &[("arrival", [0, 0, 72]), ("way_home", [0, 0, -70])];

macro_rules! materials {
    ($($kind:ident => $state:literal),*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(u8)]
        enum Material { $($kind),* }
        pub static STATES: &[&str] = &[$(concat!("minecraft:",$state)),*];
    }
}
materials!(
    Air => "air",
    Lake => "water[level=0]",
    Ash => "tuff",
    Stone => "polished_tuff",
    Brick => "tuff_bricks",
    Pale => "polished_andesite",
    Basalt => "polished_basalt",
    Slate => "deepslate_tiles",
    Soot => "blackstone",
    Coal => "black_concrete",
    Iron => "polished_blackstone",
    Obsidian => "obsidian",
    Crack => "cracked_deepslate_tiles",
    Wood => "stripped_dark_oak_log",
    Red => "red_wool",
    Rust => "red_nether_bricks",
    Ember => "magma_block",
    Glow => "shroomlight",
    White => "sea_lantern",
    Glass => "red_stained_glass",
    Dim => "light[level=9]",
    Door => "dark_oak_door[facing=south,half=lower,hinge=left,open=false,powered=false]",
    Top => "dark_oak_door[facing=south,half=upper,hinge=left,open=false,powered=false]"
);
use Material::*;
const R: i32 = 96;
const W: i32 = 2 * R + 1;
const LOW: i32 = -2;
const HIGH: i32 = 78;
struct Street(Vec<Material>);
impl Street {
    fn index(x: i32, y: i32, z: i32) -> usize {
        assert!(x.abs() <= R && z.abs() <= R && (LOW..=HIGH).contains(&y));
        ((y - LOW) * W * W + (z + R) * W + x + R) as usize
    }
    fn put(&mut self, x: i32, y: i32, z: i32, m: Material) {
        self.0[Self::index(x, y, z)] = m;
    }
    fn fill(&mut self, [x, y, z]: [i32; 3], [u, v, w]: [i32; 3], m: Material) {
        for j in y..=v {
            for k in z..=w {
                for i in x..=u {
                    self.put(i, j, k, m);
                }
            }
        }
    }
    fn basin(&mut self) {
        for z in -R..=R {
            let center = road(z);
            for x in -R..=R {
                let d = (x - center).abs();
                let n = noise(x, z);
                let plaza = x * x + z * z;
                let width = if z.abs() >= 65 { 4 } else { 3 };
                let rim = x.abs().max(z.abs());
                // Both banks loop back onto the road for evading a pursuit.
                let side = (d - 17).abs() <= 2 && z.abs() <= 51;
                let pier = (z.abs() - 49).abs() <= 2 && d <= 25 || z.abs() <= 2 && d <= 27;
                self.put(x, -2, z, if n % 5 == 0 { Soot } else { Coal });
                let surface = if rim == R {
                    Iron
                } else if z.abs() < 80 && d <= width {
                    match d {
                        0 if z.rem_euclid(9) < 4 => Rust,
                        d if d == width => {
                            if n % 7 == 0 {
                                Crack
                            } else {
                                Slate
                            }
                        }
                        _ => [Ash, Stone, Stone, Brick, Pale, Stone, Stone, Ash][n % 8],
                    }
                } else if plaza < 13 * 13 || side || pier {
                    if n % 6 == 0 { Crack } else { Slate }
                } else {
                    Lake
                };
                self.put(x, -1, z, surface);
            }
            if z.abs() < 75 && z.rem_euclid(10) == 0 {
                self.put(center, 3, z, Dim);
            }
        }
        // A broken red ring underneath the point. Keep the centre cool and walkable.
        for x in -12..=12 {
            for z in -12..=12 {
                let r = x * x + z * z;
                if (89..=110).contains(&r) && noise(x, z) % 6 != 0 {
                    self.put(x, -2, z, Glow);
                    self.put(x, -1, z, Glass);
                } else if (23..=33).contains(&r) || (60..=72).contains(&r) {
                    self.put(x, -1, z, Iron);
                }
            }
        }
    }
    // A front step, a doormat, a door. The walls never arrive.
    fn address(&mut self, x: i32, y: i32, z: i32, inverted: bool) {
        let dir = if inverted { -1 } else { 1 };
        self.fill([x - 2, y, z - 1], [x + 2, y, z + 2], Slate);
        self.put(x, y, z + 1, Red);
        for side in [-1, 1] {
            for j in 1..=2 {
                self.put(x + side, y + dir * j, z, Wood);
            }
        }
        self.fill([x - 1, y + dir * 3, z], [x + 1, y + dir * 3, z], Brick);
        if !inverted {
            self.put(x, y + 1, z, Door);
            self.put(x, y + 2, z, Top);
            self.put(x, y + 1, z - 1, Dim);
        } else {
            self.put(x, y - 1, z, Rust);
            self.put(x, y - 2, z, Rust);
        }
    }
    fn lintel(&mut self, x: i32, y: i32, z: i32, r: i32, h: i32, t: i32) {
        for side in [-1, 1] {
            let a = x + side * (r + 1);
            let b = a + side * (t - 1);
            self.fill([a.min(b), y, z - t + 1], [a.max(b), y + h, z], Basalt);
            self.fill([a, y, z + 1], [a, y + h, z + 1], Stone);
            self.fill(
                [a.min(b) - 1, y, z - t],
                [a.max(b) + 1, y + 1, z + 1],
                Slate,
            );
            self.fill(
                [a.min(b), y + h - 2, z - t],
                [a.max(b), y + h - 2, z + 1],
                Iron,
            );
            if y == 0 {
                self.put(a, y, z + 2, Dim);
                self.put(a, y - 1, z + 2, Rust);
            }
        }
        self.fill(
            [x - r - t - 1, y + h, z - t],
            [x + r + t + 1, y + h + t - 1, z + 1],
            Slate,
        );
        self.fill([x - r - t, y + h, z + 1], [x + r + t, y + h, z + 1], Stone);
        self.fill([x - 1, y + h, z + 1], [x + 1, y + h + t - 1, z + 1], Rust);
        self.fill([x - r, y - 1, z - t], [x + r, y - 1, z + 1], Iron);
        self.fill([x - 1, y - 1, z], [x + 1, y - 1, z + 2], Red);
    }
    fn obelisk(&mut self) {
        // Octagonal cross sections. The two halves almost meet at the point.
        for y in 7..=67 {
            let r: i32 = match y {
                7 => 0,
                8..=26 => (y - 6) * 8 / 20,
                27..=62 => 8,
                _ => 8 - (y - 62),
            };
            for x in -r..=r {
                for z in -r..=r {
                    if x.abs() + z.abs() > r + r * 2 / 3 {
                        continue;
                    }
                    let n = noise(x * 11 + z, y);
                    let m = if x == 0 && (13..=60).contains(&y) {
                        if z.abs() == r {
                            Glass
                        } else if z.abs() == r - 1 {
                            if n % 5 == 0 { Glow } else { Ember }
                        } else {
                            Air
                        }
                    } else if y == 27 || y == 59 || (x.abs() == 5 && y > 26 && z.abs() == 8) {
                        Iron
                    } else if x.abs() == 1 {
                        Obsidian
                    } else if n % 17 == 0 {
                        Soot
                    } else {
                        Coal
                    };
                    self.put(x, y, z, m);
                }
            }
        }
        // Drift of chips stripped from one corner.
        for i in 0..52 {
            let n = noise(i, 49);
            let a = i as f64 * 0.193;
            let r = 10. + (n % 8) as f64;
            let (x, z) = ((r * a.cos()) as i32, (r * a.sin()) as i32);
            let y = 10 + i;
            let w = (n % 5 == 0) as i32;
            self.fill([x, y, z], [x + w, y + 1 + (n % 4) as i32, z + w], Soot);
        }
    }

    fn architecture(&mut self) {
        for (z, r, h, t) in [(32, 4, 5, 1), (-48, 4, 6, 2)] {
            self.lintel(road(z), 0, z, r, h, t);
        }
        for (x, z) in [
            (-9, 65),
            (10, 60),
            (-12, 52),
            (17, 42),
            (-5, 38),
            (-24, 4),
            (24, -6),
            (9, -19),
            (-16, -42),
            (-11, -60),
        ] {
            self.address(x, -1, z, false);
        }
        for (x, y, z) in [(21, 19, 12), (21, 14, -15), (6, 11, -36), (22, 23, -57)] {
            self.address(x, y, z, true);
        }
        // Interrupted flights, with a second flight descending from the sky.
        for (x, z, d, len) in [(37, 10, -1, 16), (-81, -35, 1, 19), (-46, 66, 1, 17)] {
            for j in 0..len {
                let at = x + d * j;
                self.fill([at, j - 1, z - 2], [at, j, z + 2], Stone);
                self.fill(
                    [at, 2 * len - j + 5, z - 2],
                    [at, 2 * len - j + 6, z + 2],
                    Slate,
                );
            }
            self.address(x + d * len, len - 1, z, false);
        }
        // A short, low passage after the open plaza. Offset the cuts in each wall.
        for z in -39..=-23 {
            let x = road(z);
            for s in [-1, 1] {
                if (z + s * 2).rem_euclid(9) > 1 {
                    self.fill([x + s * 5, 0, z], [x + s * 5, 9, z], Basalt);
                    self.fill([x + s * 6, 0, z], [x + s * 6, 9, z], Slate);
                    self.put(x + s * 5, 1, z, Iron);
                }
            }
            self.fill([x - 6, 5, z], [x + 6, 9, z], Slate);
            if z.rem_euclid(6) == 0 {
                self.fill([x - 4, 5, z], [x + 4, 5, z], Rust);
                self.put(x, 4, z, Dim);
            }
        }
        // The front steps shrink to just a threshold in the water.
        for (x, z) in [(0, 56), (0, 18)] {
            self.fill([x - 1, -1, z], [x + 1, -1, z + 1], Red);
            for s in [-1, 1] {
                self.fill([x + s * 4, 0, z], [x + s * 4, 1, z], Basalt);
                self.put(x + s * 4, 2, z, Stone);
            }
        }
        for (x, y, z, r, h, t) in [
            (79, 10, 4, 8, 48, 5),
            (47, 0, -53, 8, 31, 4),
            (34, 0, 76, 6, 20, 4),
            (-49, 0, 85, 8, 24, 4),
        ] {
            self.lintel(x, y, z, r, h, t);
        }
        // A single, human-sized opening cut into a tall wall. The only cold light.
        self.fill([-4, 0, -74], [4, 18, -71], Coal);
        self.fill([-1, 0, -71], [1, 3, -71], White);
        for x in [-2, 2] {
            self.fill([x, 0, -70], [x, 4, -70], Basalt);
        }
        self.fill([-2, 4, -70], [2, 4, -70], Iron);
        self.fill([-1, -1, -70], [1, -1, -67], Red);
        self.obelisk();
    }
}

fn noise(x: i32, z: i32) -> usize {
    let mut n = (x as u32).wrapping_mul(0x9e3779b1) ^ (z as u32).wrapping_mul(0x85ebca77);
    n = (n ^ (n >> 15)).wrapping_mul(0x27d4eb2d);
    (n ^ (n >> 14)) as usize
}
pub(crate) fn road(z: i32) -> i32 {
    match z {
        16..=56 => (20 - (z - 36).abs()) / 3,
        -45..=-20 => -7,
        -19..=-6 => -(-z - 5) / 2,
        -66..=-46 => -(z + 66) / 3,
        _ => 0,
    }
}
/// Centre of the dry lane at a world Z coordinate, up to the last walkable thresholds.
pub(crate) fn road_point(z: f64) -> Option<[f64; 3]> {
    let [ox, oy, oz] = super::VALLEY;
    let local = z.floor() as i32 - oz;
    (-67..=78)
        .contains(&local)
        .then(|| [(ox + road(local)) as f64 + 0.5, oy as f64, z.floor() + 0.5])
}

fn street() -> Street {
    let mut street = Street(vec![Air; (W * W * (HIGH - LOW + 1)) as usize]);
    street.basin();
    street.architecture();
    street
}
pub(super) fn generate(mut place: impl FnMut([i32; 3], usize)) {
    for (i, m) in street().0.into_iter().enumerate() {
        if m != Air {
            let i = i as i32;
            place([i % W - R, i / W / W + LOW, i / W % W - R], m as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuous_pursuit_lane() {
        let map = street();
        for z in -70..=72 {
            let c = road(z);
            assert!((c - road(z + 1)).abs() <= 1);
            for x in c - 1..=c + 1 {
                assert!(!matches!(
                    map.0[Street::index(x, -1, z)],
                    Lake | Air | Ember
                ));
                for y in 0..4 {
                    assert!(
                        matches!(map.0[Street::index(x, y, z)], Air | Dim),
                        "blocked at {x} {y} {z}"
                    );
                }
            }
        }
    }
}
