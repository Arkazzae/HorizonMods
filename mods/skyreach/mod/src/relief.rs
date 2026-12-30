// One sample per 2x2 blocks. World-aligned cells keep their coordinates
// through camera motion. Missing columns stay empty, even below sea level.
const SIDE: usize = 512;
const HEADER: usize = 4;
pub const WORDS: usize = HEADER + SIDE * SIDE;
pub const HALF: i32 = SIDE as i32;
pub const MAX_LEVEL: u8 = 2;

pub struct Relief {
    pub words: Vec<i32>,
}

impl Relief {
    pub fn new((cx, cz): (i32, i32)) -> Self {
        let mut words = vec![0; WORDS];
        words[..HEADER].copy_from_slice(&[cx * 16 - HALF, cz * 16 - HALF, SIDE as i32, 1]);
        Self { words }
    }

    // Visit coarse tiles first. A finer sample replaces the parent,
    // including where a ridge in the parent covered a valley below.
    pub fn add(&mut self, x: i32, z: i32, level: u8, spans: impl Iterator<Item = Option<i16>>) {
        let (ox, oz) = ((x - self.words[0]) / 2, (z - self.words[1]) / 2);
        let mut fine = [0i32; 64];
        for (i, h) in spans.take(256).enumerate() {
            let Some(h) = h else { continue };
            let height = i32::from(h) + 32769;
            let (dx, dz) = ((i & 15) as i32, (i >> 4) as i32);
            if level == 0 {
                let j = ((dz / 2) * 8 + dx / 2) as usize;
                fine[j] = fine[j].max(height);
                continue;
            }
            let w = 1 << (level - 1);
            for row in 0..w {
                for col in 0..w {
                    self.set(ox + dx * w + col, oz + dz * w + row, height);
                }
            }
        }
        if level == 0 {
            for (i, h) in fine.into_iter().enumerate() {
                if h != 0 {
                    self.set(ox + (i & 7) as i32, oz + (i >> 3) as i32, h);
                }
            }
        }
    }

    fn set(&mut self, x: i32, z: i32, h: i32) {
        if (x as usize) < SIDE && (z as usize) < SIDE {
            self.words[HEADER + z as usize * SIDE + x as usize] = h;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(r: &Relief, x: i32, z: i32) -> i32 {
        let col = (x - r.words[0]).div_euclid(2);
        let row = (z - r.words[1]).div_euclid(2);
        r.words[HEADER + row as usize * SIDE + col as usize] - 32769
    }
    #[test]
    fn valley_replaces_ridge_and_crown_survives_reduction() {
        let mut r = Relief::new((-1, -2));
        r.add(-64, -64, 2, [Some(96); 256].into_iter());
        r.add(-32, -32, 1, [Some(72); 256].into_iter());
        r.add(-16, -16, 0, [Some(-3), Some(9), Some(-2)].into_iter());
        assert_eq!(at(&r, -33, -3), 96);
        assert_eq!(at(&r, -17, -3), 72);
        assert_eq!(at(&r, -16, -15), 9);
        assert_eq!(at(&r, -14, -16), -2);
        assert_eq!(at(&r, 0, 0), -32769);
    }
    #[test]
    fn clipped_coarse_tile_does_not_wrap() {
        let mut r = Relief::new((1, 1));
        r.add(512, 512, 2, [Some(65); 256].into_iter());
        assert_eq!(at(&r, 527, 527), 65);
        assert_eq!(at(&r, -496, -496), -32769);
    }
}
