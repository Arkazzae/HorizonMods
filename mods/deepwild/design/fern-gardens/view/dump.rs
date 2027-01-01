//! Draws gardens without the game and writes their blocks for the preview: `dump <folder> <seed>…`.
#![allow(dead_code)]
#[path = "../../../mod/src/garden/layout.rs"]
mod layout;
#[path = "../../../mod/src/garden/trees.rs"]
mod trees;

/// The two parts of `place.rs` that a drawing needs.
mod place {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Version {
        Original,
        Current,
        Zoned,
    }
    pub struct Dice(pub u64);
    impl Dice {
        pub fn unit(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut v = self.0;
            v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            v = (v ^ (v >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            f64::from(((v ^ (v >> 31)) >> 32) as u32) / 4294967296.
        }
        pub fn roll(&mut self, low: i32, high: i32) -> i32 {
            low + (self.unit() * f64::from(high - low + 1)) as i32
        }
    }
}
use layout::{Layout, X, Y, Z};
use place::Version;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for seed in &args[1..] {
        for (name, version) in [("before", Version::Current), ("after", Version::Zoned)] {
            let garden = Layout::build(seed.parse().unwrap(), version);
            let mut names: Vec<String> = Vec::new();
            let mut cells = Vec::new();
            for y in Y {
                for z in Z {
                    for x in X {
                        cells.push(garden.tile([x, y, z]).map_or(255, |tile| {
                            let name = format!("{tile:?}");
                            names.iter().position(|n| *n == name).unwrap_or_else(|| {
                                names.push(name);
                                names.len() - 1
                            }) as u8
                        }));
                    }
                }
            }
            let head = format!("{{\"from\":[{},{},{}],\"size\":[{},{},{}],\"names\":{names:?},\"plan\":{}}}\n", X.start, Y.start, Z.start, X.len(), Y.len(), Z.len(), layout::told(seed.parse().unwrap(), version));
            std::fs::write(format!("{}/{seed}-{name}.bin", args[0]), [head.as_bytes(), &cells].concat()).unwrap();
        }
    }
}
