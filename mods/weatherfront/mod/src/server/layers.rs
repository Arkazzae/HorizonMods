// One chunk from a 5 × 5 neighbourhood each tick. Every column gets a turn in 20 seconds.
const WIDTH: i32 = 5;
const PER_TICK: usize = 16;
pub fn chunk([x, z]: [i32; 2], tick: i64) -> [i32; 2] {
    let slot = tick.rem_euclid(i64::from(WIDTH * WIDTH)) as i32;
    let [x, z] = [x, z].map(|v| v - WIDTH / 2);
    [
        x + (slot % WIDTH - x).rem_euclid(WIDTH),
        z + (slot / WIDTH - z).rem_euclid(WIDTH),
    ]
}

pub fn columns([cx, cz]: [i32; 2], tick: i64) -> [u8; PER_TICK] {
    let pass = tick.div_euclid(i64::from(WIDTH * WIDTH)).rem_euclid(16) as usize;
    let offset = (cx.wrapping_mul(47) ^ cz.wrapping_mul(73)) as usize;
    std::array::from_fn(|i| ((pass * PER_TICK + i) * 93).wrapping_add(offset) as u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub y: i16,
    pub count: u8,
}

pub type Snow = [Option<Layer>; 256];

pub fn encode(snow: &Snow) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (index, layer) in snow.iter().enumerate() {
        if let Some(layer) = layer {
            let [a, b] = layer.y.to_le_bytes();
            bytes.extend_from_slice(&[index as u8, a, b, layer.count]);
        }
    }
    bytes
}

pub fn decode(bytes: &[u8]) -> Option<Snow> {
    if bytes.len() > 1024 || bytes.len() % 4 != 0 {
        return None;
    }
    let mut snow = [None; 256];
    for entry in bytes.chunks_exact(4) {
        let key = usize::from(entry[0]);
        if snow[key].is_some() || !(1..=3).contains(&entry[3]) {
            return None;
        }
        snow[key] = Some(Layer {
            y: i16::from_le_bytes([entry[1], entry[2]]),
            count: entry[3],
        });
    }
    Some(snow)
}

pub fn next(count: u8, limit: u8, snowing: bool, light: i32) -> u8 {
    if !snowing || light >= 12 || count > limit {
        count.saturating_sub(1)
    } else if light <= 9 {
        (count + 1).min(limit)
    } else {
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbouring_players_share_a_schedule_even_at_negative_coordinates() {
        let mut seen = std::collections::BTreeSet::new();
        for tick in 0..400 {
            let a = chunk([-2, 1], tick);
            let b = chunk([-1, 1], tick);
            if a[0] >= -3 {
                assert_eq!(a, b);
            }
            for index in columns(a, tick) {
                assert!(seen.insert((a, index)));
            }
        }
        assert_eq!(seen.len(), 25 * 256);
    }
    #[test]
    fn a_thaw_only_takes_one_layer_and_never_ignores_the_cap() {
        assert_eq!(next(0, 0, true, 0), 0);
        assert_eq!(next(1, 1, true, 9), 1);
        assert_eq!(next(1, 3, true, 9), 2);
        assert_eq!(next(1, 3, true, 10), 1);
        assert_eq!(next(3, 3, true, 12), 2);
        assert_eq!(next(3, 3, false, 0), 2);
    }
    #[test]
    fn saved_columns_include_depth_and_elevation() {
        let mut cells = [None; 256];
        cells[0] = Some(Layer { y: -32, count: 3 });
        cells[255] = Some(Layer { y: 302, count: 1 });
        assert_eq!(decode(&encode(&cells)), Some(cells));
        for bytes in [&[0, 1, 1, 4][..], &[0, 1, 0, 1, 0, 2, 0, 1], &[0, 1, 1]] {
            assert!(decode(bytes).is_none());
        }
    }
}
