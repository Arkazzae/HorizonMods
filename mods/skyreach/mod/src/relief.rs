// Heights for shadows beyond the shadow map, in two world-aligned grids of 512 x 512 cells. The fine one holds a sample per
// 2x2 blocks around the camera, the wide one the highest block of each 8x8 out to two kilometres. Cells keep their
// coordinates through camera motion. Missing columns stay empty, even below sea level.
const SIDE: usize = 512;
const HEADER: usize = 4;
pub const GRID: usize = HEADER + SIDE * SIDE;
// Behind the heights of both grids stands how high the shade reaches in each of their cells.
pub const SHADE: usize = 2 * GRID;
pub const SHADES: usize = SIDE * SIDE;
pub const WORDS: usize = SHADE + 2 * SHADES;
// Half the side of the fine grid in blocks, and the coarsest tiles it takes.
pub const HALF: i32 = SIDE as i32;
pub const MAX_LEVEL: u8 = 2;
// The same of the wide grid, which takes them all.
pub const WIDE_HALF: i32 = 4 * SIDE as i32;
// A shade height counts sixteenths of a block from here.
const LOWEST: f32 = -1024.0;

pub struct Relief {
    pub words: Vec<i32>,
    // How many blocks wide the sample in each cell was.
    sizes: Vec<u8>,
    // A cell is 1 << shift blocks wide.
    shift: u32,
}

// Where the light comes from. The sun and the moon keep to the east-west axis.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Light {
    pub east: bool,
    // Blocks a ray climbs on each block of its way.
    pub slope: f32,
}

impl Light {
    // `angle` is the sky angle of the sun in degrees: 0 at noon, 90 at sunset. The moon stands opposite.
    pub fn of_sun(angle: f32) -> Self {
        let (sin, cos) = angle.to_radians().sin_cos();
        Self {
            east: (sin < 0.0) == (cos >= 0.0),
            slope: cos.abs() / sin.abs().max(0.001),
        }
    }
    // The slope for the shader, negative for light from the west.
    pub fn bits(self) -> i32 {
        let slope = self.slope.max(0.0001);
        (if self.east { slope } else { -slope }).to_bits() as i32
    }
    // Degrees between two heights of the light in the sky.
    pub fn moved(self, from: Self) -> f32 {
        if self.east != from.east {
            return 180.0;
        }
        (self.slope.atan() - from.slope.atan()).abs().to_degrees()
    }
}

// How high the shade stands in each cell of a grid, and how far away the block is that casts it.
pub struct Shade {
    pub words: Vec<u32>,
    pub light: Light,
}

impl Relief {
    pub fn fine(center: (i32, i32)) -> Self {
        Self::new(center, 1)
    }
    pub fn wide(center: (i32, i32)) -> Self {
        Self::new(center, 3)
    }
    fn new((cx, cz): (i32, i32), shift: u32) -> Self {
        let half = (SIDE as i32 / 2) << shift;
        let mut words = vec![0; GRID];
        words[..HEADER].copy_from_slice(&[cx * 16 - half, cz * 16 - half, SIDE as i32, 0]);
        Self {
            words,
            sizes: vec![1 << shift; SIDE * SIDE],
            shift,
        }
    }

    // Visit coarse tiles first. A finer sample replaces the parent,
    // including where a ridge in the parent covered a valley below.
    pub fn add(&mut self, x: i32, z: i32, level: u8, spans: impl Iterator<Item = Option<i16>>) {
        let mut heights = [0i32; 256];
        for (height, span) in heights.iter_mut().zip(spans) {
            *height = span.map_or(0, |h| i32::from(h) + 32769);
        }
        self.reduce(x, z, u32::from(level), 16, &heights);
    }

    // Take the heights of the fine grid, the highest of each 4x4.
    pub fn cover(&mut self, fine: &Relief) {
        self.reduce(
            fine.words[0],
            fine.words[1],
            fine.shift,
            SIDE,
            &fine.words[HEADER..],
        );
    }

    // Whether this grid holds a whole tile.
    pub fn holds(&self, x: i32, z: i32, size: i32) -> bool {
        let side = (SIDE as i32) << self.shift;
        x >= self.words[0]
            && z >= self.words[1]
            && x + size <= self.words[0] + side
            && z + size <= self.words[1] + side
    }

    // Write a square of samples 1 << level blocks wide, the highest of those that share a cell.
    fn reduce(&mut self, x: i32, z: i32, level: u32, across: usize, heights: &[i32]) {
        let ox = (x - self.words[0]) >> self.shift;
        let oz = (z - self.words[1]) >> self.shift;
        let join = self.shift.saturating_sub(level);
        let wide = 1i32 << level.saturating_sub(self.shift);
        let size = 1u8 << level.max(self.shift).min(7);
        for row in 0..across >> join {
            for col in 0..across >> join {
                let mut top = 0;
                for dz in 0..1usize << join {
                    let start = ((row << join) + dz) * across + (col << join);
                    for &h in &heights[start..start + (1 << join)] {
                        top = top.max(h);
                    }
                }
                if top == 0 {
                    continue;
                }
                let (cx, cz) = (ox + col as i32 * wide, oz + row as i32 * wide);
                for z in cz.max(0)..(cz + wide).min(SIDE as i32) {
                    for x in cx.max(0)..(cx + wide).min(SIDE as i32) {
                        let cell = z as usize * SIDE + x as usize;
                        self.words[HEADER + cell] = top;
                        self.sizes[cell] = size;
                    }
                }
            }
        }
    }

    fn cell_at(&self, x: i32, z: i32) -> Option<usize> {
        let (x, z) = (
            (x - self.words[0]) >> self.shift,
            (z - self.words[1]) >> self.shift,
        );
        let inside = |v: i32| (0..SIDE as i32).contains(&v);
        (inside(x) && inside(z)).then(|| z as usize * SIDE + x as usize)
    }

    // Walk every row away from the light and keep the ray that reaches highest. Each cell holds its height there less
    // the climb across its own sample, or the steps of distant terrain would shade each other. `beyond` is the grid
    // around this one: its shade falls in from outside, and its heights stand in for missing samples.
    pub fn shade(&self, light: Light, beyond: Option<(&Relief, &Shade)>) -> Shade {
        let mut words = vec![0u32; SHADES];
        let cell = (1 << self.shift) as f32;
        let climb = light.slope * cell;
        let (first, step) = if light.east {
            (SIDE as i32 - 1, -1)
        } else {
            (0, 1)
        };
        for row in 0..SIDE {
            let z = self.words[1] + ((row as i32) << self.shift);
            let outside = self.words[0] + ((first - step) << self.shift);
            let (mut high, mut run) = beyond
                .filter(|(_, shade)| shade.light.east == light.east)
                .and_then(|(relief, shade)| {
                    let at = relief.cell_at(outside, z)?;
                    let size = f32::from(relief.sizes[at]);
                    let (high, run) = unpack(shade.words[at])?;
                    let run = run - size;
                    Some((
                        high + size * shade.light.slope + run * (shade.light.slope - light.slope),
                        run,
                    ))
                })
                .unwrap_or((f32::MIN, 0.0));
            let mut col = first;
            for _ in 0..SIDE {
                let at = row * SIDE + col as usize;
                let size = f32::from(self.sizes[at]);
                words[at] = pack(high - light.slope * size, run + size);
                let mut top = self.words[HEADER + at];
                if top == 0
                    && let Some((relief, _)) = beyond
                    && let Some(at) = relief.cell_at(self.words[0] + (col << self.shift), z)
                {
                    top = relief.words[HEADER + at];
                }
                if top != 0 && (top - 32769) as f32 > high {
                    (high, run) = ((top - 32769) as f32, 0.0);
                }
                high -= climb;
                run += cell;
                col += step;
            }
        }
        Shade { words, light }
    }
}

fn pack(high: f32, run: f32) -> u32 {
    let high = ((high - LOWEST) * 16.0).clamp(0.0, 65535.0) as u32;
    if high == 0 {
        0
    } else {
        high | (run as u32).min(65535) << 16
    }
}

fn unpack(word: u32) -> Option<(f32, f32)> {
    (word != 0).then(|| ((word & 65535) as f32 / 16.0 + LOWEST, (word >> 16) as f32))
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
        let mut r = Relief::fine((-1, -2));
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
        let mut r = Relief::fine((1, 1));
        r.add(512, 512, 2, [Some(65); 256].into_iter());
        assert_eq!(at(&r, 527, 527), 65);
        assert_eq!(at(&r, -496, -496), -32769);
    }
    fn wide(r: &Relief, x: i32, z: i32) -> (i32, u8) {
        let at = r.cell_at(x, z).unwrap();
        (r.words[HEADER + at] - 32769, r.sizes[at])
    }
    #[test]
    fn wide_grid_takes_every_level() {
        let mut r = Relief::wide((3, -5));
        r.add(-1024, 0, 5, [Some(180); 256].into_iter());
        r.add(-1024, 0, 3, [Some(90); 256].into_iter());
        let mut fine = Relief::fine((0, 0));
        let mut tower = [Some(64); 256];
        tower[5 * 16 + 9] = Some(140);
        fine.add(0, 0, 0, tower.into_iter());
        r.cover(&fine);
        assert_eq!(wide(&r, -1000, 20), (90, 8));
        assert_eq!(wide(&r, -700, 300), (180, 32));
        assert_eq!(wide(&r, 15, 0), (140, 8));
        assert_eq!(wide(&r, 0, 15), (64, 8));
        assert_eq!(
            wide(&r, 40, 40).0,
            -32769,
            "an empty cell hid what lay below"
        );
        assert!(fine.holds(-512, 496, 16) && !fine.holds(496, 0, 32));
    }

    #[test]
    fn light_keeps_to_its_half_of_the_day() {
        let close = |light: Light, east, slope: f32| {
            assert_eq!(light.east, east);
            assert!((light.slope - slope).abs() < 0.001, "{light:?}");
        };
        close(Light::of_sun(-45.0), true, 1.0);
        close(Light::of_sun(315.0), true, 1.0);
        close(Light::of_sun(45.0), false, 1.0);
        // After sunset the moon rises in the east.
        close(Light::of_sun(135.0), true, 1.0);
        close(Light::of_sun(225.0), false, 1.0);
        assert!(Light::of_sun(80.0).moved(Light::of_sun(82.0)) < 2.01);
        assert!(Light::of_sun(89.0).moved(Light::of_sun(91.0)) > 90.0);
    }

    // Shade above the ground at a place, as the shader finds it.
    fn shade(r: &Relief, s: &Shade, x: i32, z: i32) -> f32 {
        unpack(s.words[r.cell_at(x, z).unwrap()]).map_or(f32::MIN, |(high, _)| high)
    }
    #[test]
    fn shade_follows_the_light() {
        // A plain with a tower of 60 blocks at the origin.
        let mut r = Relief::fine((0, 0));
        for z in -8..8 {
            for x in -8..8 {
                r.add(x * 64, z * 64, 2, [Some(64); 256].into_iter());
            }
        }
        let mut tower = [Some(64); 256];
        tower[0] = Some(124);
        r.add(0, 0, 0, tower.into_iter());
        let morning = Light {
            east: true,
            slope: 0.25,
        };
        let s = r.shade(morning, None);
        assert!(
            shade(&r, &s, -2, 0) > 120.0,
            "the shade stands apart from the wall"
        );
        assert!((shade(&r, &s, -101, 0) - (124.0 - 0.25 * 106.0)).abs() < 0.1);
        assert!(shade(&r, &s, -260, 0) < 64.0 && shade(&r, &s, -100, 4) < 64.0);
        assert!(shade(&r, &s, 4, 0) < 64.0 && shade(&r, &s, 0, 0) < 64.0);
        let evening = r.shade(
            Light {
                east: false,
                slope: 0.25,
            },
            None,
        );
        assert!((shade(&r, &evening, 101, 0) - (124.0 - 0.25 * 104.0)).abs() < 0.1);
        assert!(shade(&r, &evening, -2, 0) < 64.0);
    }

    #[test]
    fn slopes_do_not_shade_themselves() {
        // Hills that fall away from the light at four fifths of its slope, in samples of 32 blocks.
        let mut r = Relief::wide((0, 0));
        for z in -4..4 {
            for x in -4..4 {
                let spans =
                    (0..256).map(|i| Some(((x * 16 + i % 16) as f32 * 32.0 * 0.2) as i16 + 500));
                r.add(x * 512, z * 512, 5, spans);
            }
        }
        let s = r.shade(
            Light {
                east: true,
                slope: 0.25,
            },
            None,
        );
        for x in -2000..2000 {
            let (ground, _) = wide(&r, x, 40);
            // What is left between the middle of a cell and its edge.
            assert!(
                shade(&r, &s, x, 40) <= ground as f32 + 1.1,
                "self-shade at {x}"
            );
        }
    }

    #[test]
    fn distant_mountains_reach_the_fine_grid() {
        let mut r = Relief::wide((0, 0));
        r.add(1024, 0, 3, [Some(300); 256].into_iter());
        let mut near = Relief::fine((0, 0));
        near.add(0, 0, 2, [Some(64); 256].into_iter());
        let light = Light {
            east: true,
            slope: 0.1,
        };
        // The sun moves on between the two.
        let far = r.shade(
            Light {
                east: true,
                slope: 0.12,
            },
            None,
        );
        let s = near.shade(light, Some((&r, &far)));
        assert!((shade(&near, &s, 20, 20) - (300.0 - 0.1 * 1004.0)).abs() < 2.0);
        assert!(shade(&near, &s, 20, 200) < 64.0);
        // A tile too coarse for the fine grid still casts its shade there.
        r.add(256, 256, 4, [Some(200); 256].into_iter());
        let far = r.shade(light, None);
        let s = near.shade(light, Some((&r, &far)));
        assert!((shade(&near, &s, 200, 300) - (200.0 - 0.1 * 56.0)).abs() < 2.0);
    }
}
