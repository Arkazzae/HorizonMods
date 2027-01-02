// The native pack's colour grid covers near sections. Keep actual emitters
// alongside the detailed far tiles, including sources outside the camera view.
// Each eight-block bin lists only lights whose sphere can touch its cells.
const BINS: [i32; 3] = [48, 32, 48];
const COUNT: usize = 48 * 32 * 48;
// The header of a bin counts to fifteen.
const LIMIT: usize = 15;
pub const WORDS: usize = 4 + COUNT * (1 + LIMIT * 2);

// Skip whole sections outside the packed field before cloning their
// source lists. Bins are eight blocks wide and sections are sixteen.
pub fn covers(center: [i32; 3], section: [i32; 3]) -> bool {
    (0..3).all(|i| {
        let half = BINS[i] / 4;
        (-half..half).contains(&(section[i] - center[i]))
    })
}

pub struct Lamps {
    origin: [i32; 3],
    bins: Vec<[u64; LIMIT]>,
}

impl Lamps {
    pub fn new(center: [i32; 3]) -> Self {
        Self {
            origin: std::array::from_fn(|i| center[i] * 16 - BINS[i] * 4),
            bins: vec![[0; LIMIT]; COUNT],
        }
    }

    pub fn add(&mut self, pos: [i32; 3], tint: [f32; 3], power: u8) {
        let reach = i32::from(power.min(15));
        let p: [i32; 3] = std::array::from_fn(|i| pos[i] - self.origin[i]);
        if reach == 0 || (0..3).any(|i| !(0..BINS[i] * 8).contains(&p[i])) {
            return;
        }
        let [r, g, b] = tint.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u64);
        let location = (p[0] | p[1] << 9 | p[2] << 18 | reach << 27) as u64;
        let item = location | (r | g << 8 | b << 16) << 32;
        let span = |i: usize| (p[i] - reach).max(0) / 8..=((p[i] + reach) / 8).min(BINS[i] - 1);
        for z in span(2) {
            for y in span(1) {
                for x in span(0) {
                    // Twice the offset to the bin centre. Rank by the most
                    // light a lamp can give this bin, so that dropping the
                    // last one shows least at the edge. The distance to the
                    // centre breaks ties. Both are independent of flight.
                    let d = [x, y, z].map(|v| v * 16 + 7);
                    let delta: [i32; 3] = std::array::from_fn(|i| (d[i] - p[i] * 2).abs());
                    let nearest = delta.map(|v| (v - 7).max(0));
                    let length = |a: [i32; 3]| {
                        (a.into_iter().map(|v| v * v).sum::<i32>() as f32).sqrt() / 2.0
                    };
                    let (near, middle) = (length(nearest), length(delta));
                    let level = reach as f32 - near;
                    if level <= 0.0 {
                        continue;
                    }
                    let priority = ((level + 0.25 * (near - middle) + 1.6) * 15.0) as u8;
                    let bin = &mut self.bins[(x + 48 * (y + 32 * z)) as usize];
                    let key = item | u64::from(priority) << 56;
                    if key <= bin[LIMIT - 1] {
                        continue;
                    }
                    let slot = bin.partition_point(|&other| other > key);
                    if bin[slot] == key {
                        continue;
                    }
                    bin[slot..].rotate_right(1);
                    bin[slot] = key;
                }
            }
        }
    }

    pub fn pack(self) -> Vec<u32> {
        // Empty bins cost one zero word. The first four words locate the
        // snapshot in world space even if the camera moved during the build.
        let mut words = vec![0; 4 + COUNT];
        words[..3].copy_from_slice(&self.origin.map(|v| v as u32));
        words[3] = 1;
        for (i, bin) in self.bins.iter().enumerate() {
            if bin[0] == 0 {
                continue;
            }
            let start = words.len() as u32;
            for &key in bin {
                if key == 0 {
                    break;
                }
                words.push(key as u32);
                words.push((key >> 32) as u32 & 0x00ff_ffff);
            }
            words[4 + i] = start << 4 | (words.len() as u32 - start) / 2;
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LICHEN: [f32; 3] = [0.72, 1.0, 0.66];

    // Read the same header and packed coordinate lanes as light.wgsl.
    fn read(data: &[u32], at: [i32; 3]) -> Vec<([i32; 3], u32, u32)> {
        let local = |i: usize| (at[i] - data[i] as i32).div_euclid(8) as usize;
        let list = data[4 + local(0) + 48 * (local(1) + 32 * local(2))];
        let first = (list >> 4) as usize;
        (0..(list & 15) as usize)
            .map(|i| {
                let item = data[first + 2 * i];
                let pos =
                    std::array::from_fn(|j| ((item >> (9 * j)) & 511) as i32 + data[j] as i32);
                (pos, item >> 27, data[first + 2 * i + 1])
            })
            .collect()
    }

    #[test]
    fn section_bounds_match_packed_bins() {
        let center = [32, -3, -99];
        assert!(covers(center, [20, -11, -111]));
        assert!(covers(center, [43, 4, -88]));
        assert!(!covers(center, [44, -3, -99]));
        assert!(!covers(center, [32, -12, -99]));
        assert!(!covers(center, [32, -3, -87]));
    }

    #[test]
    fn cave_emitter_survives_negative_coordinates_and_camera_crossings() {
        for center in [[34, -3, -59], [33, -3, -58], [30, -2, -56]] {
            let mut field = Lamps::new(center);
            field.add([535, -39, -897], LICHEN, 7);
            let data = field.pack();
            assert!(data.len() <= WORDS);
            assert_eq!(
                read(&data, [536, -40, -896]),
                vec![([535, -39, -897], 7, 0xa8ffb8)]
            );
            assert!(read(&data, [557, -39, -897]).is_empty());
        }
    }

    #[test]
    fn duplicate_sections_and_lava_overflow_have_stable_membership() {
        let build = |reverse: bool| {
            let mut field = Lamps::new([0; 3]);
            for i in 0..24 {
                let x = if reverse { 23 - i } else { i };
                for _ in 0..2 {
                    field.add([x, 3, 3], [1.0, 0.45, 0.13], 15);
                }
            }
            field.pack()
        };
        let data = build(false);
        assert_eq!(data, build(true));
        let mut positions = read(&data, [3, 3, 3])
            .into_iter()
            .map(|v| v.0[0])
            .collect::<Vec<_>>();
        positions.sort();
        assert_eq!(positions, (0..15).collect::<Vec<_>>());
    }

    #[test]
    fn a_crowd_of_weak_lights_leaves_room_for_a_lantern() {
        // Lichen on the far side of a wall, a lantern in the next bin.
        let mut field = Lamps::new([0; 3]);
        for i in 0..20 {
            field.add([i % 5, i / 5, 3], LICHEN, 7);
        }
        field.add([13, 3, 3], [1.0, 0.7, 0.4], 15);
        let data = field.pack();
        for x in [7, 8] {
            let list = read(&data, [x, 3, 3]);
            assert!(list.iter().any(|v| v.1 == 15), "no lantern at {x}");
        }
    }

    #[test]
    fn removing_or_disabling_a_light_clears_its_list() {
        let mut previous = Lamps::new([0; 3]);
        previous.add([0; 3], LICHEN, 7);
        let mut gpu = previous.pack();
        assert_eq!(read(&gpu, [0; 3]).len(), 1);
        let mut field = Lamps::new([0; 3]);
        field.add([0; 3], LICHEN, 0);
        field.add([192, 0, 0], LICHEN, 15);
        // The upload only overwrites the prefix, so the bin header must
        // make old entries unreachable even if their bytes still exist.
        let next = field.pack();
        gpu[..next.len()].copy_from_slice(&next);
        assert!(read(&gpu, [0; 3]).is_empty());
    }
}
