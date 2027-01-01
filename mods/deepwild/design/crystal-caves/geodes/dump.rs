//! Draws caves without the game and writes their blocks for the preview: `dump <folder> <seed>…`. For every seed it writes
//! the hall of today and the cave of geodes.
#![allow(dead_code)]
#[path = "../../../mod/src/crystal/geodes.rs"]
mod geodes;
#[path = "../../../mod/src/crystal/layout.rs"]
mod layout;
#[path = "../../../mod/src/crystal/plan.rs"]
mod plan;
#[path = "../../../mod/src/crystal/room.rs"]
mod room;

/// The two parts of `place.rs` that a drawing needs.
mod place {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Version {
        Original,
        Current,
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

fn write(file: String, size: [i32; 3], more: String, tile: impl Fn([i32; 3]) -> Option<String>) {
    let mut names: Vec<String> = Vec::new();
    let mut cells = Vec::new();
    for y in 0..size[1] {
        for z in 0..size[2] {
            for x in 0..size[0] {
                cells.push(tile([x, y, z]).map_or(255, |name| {
                    names.iter().position(|n| *n == name).unwrap_or_else(|| {
                        names.push(name);
                        names.len() - 1
                    }) as u8
                }));
            }
        }
    }
    assert!(names.len() < 255);
    let head = format!("{{\"size\":{size:?},\"names\":{names:?},{more}}}\n");
    std::fs::write(file, [head.as_bytes(), &cells].concat()).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for seed in &args[1..] {
        let number: u64 = seed.parse().unwrap();
        let hall = layout::Layout::new(number);
        // Above 62 there is only the shaft.
        write(format!("{}/{seed}-before.bin", args[0]), [140, 62, 160], {
            let plan = plan::Plan::new(number);
            let way = |z: i32| (8..132).min_by(|a, b| plan.path(f64::from(*a), f64::from(z)).total_cmp(&plan.path(f64::from(*b), f64::from(z)))).unwrap_or(70);
            let [x, z] = plan.center();
            format!("\"door\":[{},10,147],\"bend\":[{},10,120],\"lake\":[{x},{z}],\"finds\":{:?}", way(147), way(120), plan.finds)
        }, |at| hall.tile(at).map(|t| format!("{t:?}")));
        let cave = geodes::Geodes::new(number);
        let seen = cave.walk(cave.tour[0]);
        let rooms = cave.rooms();
        let sliced = rooms.iter().filter(|r| (r[2] - cave.sights.iter().find(|s| s.0 == "middle").unwrap().1[2]).abs() < 6.).count();
        eprintln!("cut {sliced} seed {seed}: {:?}, {} of {} small geodes on foot, stuck at {:?}", cave.hue, rooms.iter().filter(|r| geodes::Geodes::reached(&seen, **r)).count(), rooms.len(), cave.tour.iter().position(|p| !geodes::Geodes::reached(&seen, *p)));
        write(format!("{}/{seed}-after.bin", args[0]), geodes::SIZE, format!("\"hue\":\"{:?}\",\"sights\":{{{}}},\"tour\":{:?}", cave.hue, cave.sights.iter().map(|(n, p)| format!("\"{n}\":{p:?}")).collect::<Vec<_>>().join(","), cave.tour), |at| {
            cave.tile(at).map(|tile| format!("{tile:?}"))
        });
    }
}
