//! A moving 4096-block window. Columns are stored by world cell modulo SIDE,
//! so moving one cell only replaces the strip that entered the window.
mod flow;
mod pressure;
mod water;

use crate::warm::front::Front;

const SIDE: usize = 64;
const LEVELS: usize = 10;
const AREA: usize = SIDE * SIDE;
const CELLS: usize = AREA * LEVELS;
const CUBE: f32 = 64.;
const DT: f32 = 4.;
const WARMTH: f32 = 267.;
type Field = Vec<f32>;
fn at(level: usize, z: usize, x: usize) -> usize {
    (level * SIDE + z) * SIDE + x
}
fn column(x: i32, z: i32) -> usize {
    z.rem_euclid(SIDE as i32) as usize * SIDE + x.rem_euclid(SIDE as i32) as usize
}

pub struct Air {
    center: Option<[i32; 2]>,
    warm: Field,
    vapor: Field,
    cloud: Field,
    drops: Field,
    wind: [Field; 3],
    courant: [Field; 3],
    next: [Field; 3],
    pressure: pressure::Pressure,
    flux: Field,
    fallen: Field,
    map: Vec<u32>,
    stage: usize,
    first: usize,
    /// A front of a warm land, and the tick it is drawn for. Its clouds do not come from the grid.
    front: Option<(Front, f64)>,
}

impl Default for Air {
    fn default() -> Self {
        let field = || vec![0.; CELLS];
        let winds = || [field(), field(), field()];
        Self {
            center: None,
            warm: field(),
            vapor: field(),
            cloud: field(),
            drops: field(),
            wind: winds(),
            courant: winds(),
            next: winds(),
            pressure: pressure::Pressure::new(),
            flux: field(),
            fallen: vec![0.; AREA],
            map: vec![0; AREA],
            stage: 0,
            first: 0,
            front: None,
        }
    }
}

impl Air {
    fn move_to(&mut self, center: [i32; 2], rain: f32) {
        if self.center == Some(center) {
            return;
        }
        let half = SIDE as i32 / 2;
        // Skyreach's filtered 4x4 taps can reach two rows either side of the
        // player. Start at the first whole row so x wrapping is covered too.
        // Ordinary travel must not restart the scan and starve distant cells.
        if self.center.is_none_or(|[x, z]| {
            !(x - half..x + half).contains(&center[0]) || !(z - half..z + half).contains(&center[1])
        }) {
            self.first = column(0, center[1] - 2);
        }
        for z in center[1] - half..center[1] + half {
            for x in center[0] - half..center[0] + half {
                if self.center.is_some_and(|[a, b]| {
                    (a - half..a + half).contains(&x) && (b - half..b + half).contains(&z)
                }) {
                    continue;
                }
                let c = column(x, z);
                let patch = ((x as f64 * 0.43 + z as f64 * 0.18).sin()
                    * (z as f64 * 0.37 - x as f64 * 0.08).cos()) as f32;
                for l in 0..LEVELS {
                    let i = l * AREA + c;
                    let wet = (0.45 + patch * 0.48 + rain * 0.36).clamp(0., 1.);
                    self.warm[i] = 0.22 * l as f32 + patch * 0.14;
                    let sat = water::most(water::celsius(self.warm[i], l), l);
                    self.vapor[i] = sat * (0.78 + 0.24 * wet);
                    self.cloud[i] = if (2..=4).contains(&l) {
                        (wet - 0.39).max(0.) * 0.38
                    } else {
                        0.
                    };
                    self.drops[i] = if l <= 3 { rain * wet * 0.05 } else { 0. };
                    self.wind[0][i] = 0.0625;
                    self.wind[1][i] = 0.;
                    self.wind[2][i] = 0.03125;
                }
                self.fallen[c] = 0.;
            }
        }
        self.center = Some(center);
        self.project(rain);
    }

    /// The middle of a cell in the world.
    fn place(center: [i32; 2], c: usize) -> [f64; 2] {
        let half = SIDE as i32 / 2;
        let near = |cell: usize, middle: i32| {
            let low = middle - half;
            low + (cell as i32 - low).rem_euclid(SIDE as i32)
        };
        [near(c % SIDE, center[0]), near(c / SIDE, center[1])].map(|v| (f64::from(v) + 0.5) * f64::from(CUBE))
    }

    pub fn carry_front(&mut self, front: Option<Front>, now: f64) {
        self.front = front.map(|f| (f, now));
    }

    fn project(&mut self, rain: f32) {
        for c in 0..AREA {
            let mut mass = 0.;
            let mut height = 0.;
            let mut second = 0.;
            let mut lift = 0.;
            for l in 0..LEVELS {
                let i = c + l * AREA;
                let v = self.cloud[i];
                mass += v;
                height += v * l as f32;
                second += v * (l * l) as f32;
                lift += v * self.wind[1][i];
            }
            // Two columns with the same centre can have very different
            // profiles. Measure the vertical spread in grid levels and
            // the rising air within the cloud. Dry air has no defined
            // centre, so ease toward the wind in the lower cloud layer.
            let centre = height / mass.max(0.001);
            let spread = (second / mass.max(0.001) - centre * centre).max(0.).sqrt();
            let filled = (mass / 0.1).min(1.);
            let rising = self.wind[1][c + 3 * AREA] * (1. - filled) + lift / mass.max(0.1);
            let growth = 0.45 + filled * (0.32 * spread - 0.40) + (rising * 15.).clamp(-0.3, 0.3);
            let mut coverage = (mass * 1.35 + rain * 0.17).min(1.);
            let mut shower = rain * (0.22 + 0.78 * coverage + self.fallen[c] * 12.).min(1.);
            let (mut growth, mut centre) = (growth, centre);
            if let (Some((front, now)), Some(center)) = (self.front, self.center)
                && let Some([over, tower, falls]) = front.clouds(Self::place(center, c), now)
            {
                // In the eye the sky opens, so the front decides alone where it is.
                let share = over.max(f32::from(over < 0.01));
                coverage += (over - coverage) * share;
                growth += (0.35 + 0.65 * tower - growth) * share;
                centre += (3.5 - centre) * share;
                shower = shower.max(falls) * (1. - f32::from(over < 0.01));
            }
            let byte = |x: f32| (x.clamp(0., 1.) * 255.).round() as u32;
            // The five high bits still approximate the old height byte.
            // Neither coverage nor the shower used by ground snow loses a bit.
            let level = byte(centre / (LEVELS - 1) as f32) & 0xf8;
            let profile = level | (growth.clamp(0., 1.) * 7.).round() as u32;
            self.map[c] = byte(coverage) | (profile << 8) | (byte(shower) << 16);
        }
    }

    // One solver step per second, split across the client's twenty ticks.
    pub fn tick(&mut self, [x, z]: [i32; 2], rain: f32) {
        if self.stage == 0 || self.center.is_none() {
            self.move_to([x.div_euclid(64), z.div_euclid(64)], rain);
        }
        let [x, up, z] = &mut self.wind;
        match self.stage {
            0..=3 => {
                let field = match self.stage {
                    0 => &mut self.warm,
                    1 => &mut self.vapor,
                    2 => &mut self.cloud,
                    _ => &mut self.drops,
                };
                flow::carry(field, [x, up, z], &mut self.flux);
            }
            4..=6 => {
                let axis = self.stage - 4;
                flow::between(&mut self.courant, [x, up, z], axis);
                self.next[axis].copy_from_slice([&*x, &*up, &*z][axis]);
                let [a, b, c] = &self.courant;
                flow::carry(&mut self.next[axis], [a, b, c], &mut self.flux);
            }
            7 => {
                std::mem::swap(&mut self.wind, &mut self.next);
                water::condense(
                    &mut self.warm,
                    &mut self.vapor,
                    &mut self.cloud,
                    &mut self.drops,
                );
            }
            8 => water::fall(&mut self.drops, &mut self.fallen),
            9 => {
                for l in 0..LEVELS {
                    let base = l as f32 * 0.22;
                    let incoming = water::most(water::celsius(base, l), l) * (0.87 + rain * 0.18);
                    for i in l * AREA..(l + 1) * AREA {
                        self.vapor[i] += (incoming - self.vapor[i]) * 0.035;
                        self.warm[i] += (base - self.warm[i]) * 0.03;
                        if l > 0 {
                            let buoyancy = (self.warm[i] - base) / WARMTH
                                - 0.001 * (self.cloud[i] + self.drops[i]);
                            up[i] = 0.96 * up[i] + buoyancy * 9.81 * DT * DT / CUBE;
                        }
                    }
                    let layer = &mut up[l * AREA..(l + 1) * AREA];
                    let mean = layer.iter().sum::<f32>() / AREA as f32;
                    for v in layer {
                        *v -= mean;
                    }
                }
            }
            10 => self.pressure.gather([x, up, z]),
            11..=15 => self.pressure.solve(self.stage - 11),
            16 => self.pressure.push([x, up, z]),
            17 => {
                for v in self.wind.iter_mut().flatten() {
                    *v = v.clamp(-0.15, 0.15);
                }
            }
            18 => self.project(rain),
            _ => {}
        }
        self.stage = (self.stage + 1) % 20;
    }

    // Ground accumulation uses the same shower field as the cloud shader.
    pub fn shower(&self, x: i32, z: i32) -> f32 {
        let c = column(x.div_euclid(CUBE as i32), z.div_euclid(CUBE as i32));
        (self.map[c] >> 16) as f32 / 255.
    }

    // 24 bits per cell fit exactly in an f32. Rows 6 and 7 carry the local weather.
    pub fn send(&mut self, rows: &mut [[f32; 4]; 8]) {
        // A half step marks the split height byte. Older Skyreach packs
        // truncate the one-based cursor and keep reading the same cells.
        rows[0][0] = (self.first + 1) as f32 + 0.5;
        for i in 1..24 {
            rows[i / 4][i % 4] = self.map[self.first] as f32;
            self.first = (self.first + 1) % AREA;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_separates_layers_and_towers_at_equal_height_and_rain() {
        let mut air = Air::default();
        air.cloud[4 * AREA] = 0.5;
        air.cloud[AREA + 1] = 0.25;
        air.cloud[7 * AREA + 1] = 0.25;
        air.cloud[4 * AREA + 2] = 0.5;
        air.wind[1][4 * AREA + 2] = 0.02;
        air.project(0.75);
        let [sheet, tower, rising] = [air.map[0], air.map[1], air.map[2]];
        assert_eq!(sheet & !0x700, tower & !0x700);
        assert_eq!(sheet & !0x700, rising & !0x700);
        assert!((sheet & 0x700) < (rising & 0x700));
        assert!((rising & 0x700) < (tower & 0x700));
        assert_eq!(sheet & 255, 205);
        assert_eq!(sheet >> 16, 162);
        assert_eq!(air.shower(0, 0), air.shower(64, 0));
    }

    #[test]
    fn a_front_builds_its_clouds_where_it_is_in_the_world() {
        use crate::warm::front::Kind;
        let mut air = Air::default();
        air.move_to([-40, 70], 0.);
        for c in [0, 777, AREA - 1] {
            let [x, z] = Air::place([-40, 70], c);
            assert_eq!(column((x / 64.).floor() as i32, (z / 64.).floor() as i32), c);
            assert!((x / 64. + 40.).abs() <= 32.5 && (z / 64. - 70.).abs() <= 32.5);
        }
        let middle = [-40. * 64., 70. * 64.];
        air.carry_front(Some(Front::new(Kind::Downpour, middle, 0., 0, 60.)), 0.);
        air.project(0.);
        let rain = |x: f64| air.shower((middle[0] + x) as i32, middle[1] as i32);
        assert!(rain(-200.) > 0.9 && rain(300.) == 0. && rain(-900.) == 0.);
    }

    #[test]
    fn profile_marker_preserves_the_last_cursor_and_full_cells() {
        let mut air = Air::default();
        air.first = AREA - 1;
        air.map[AREA - 1] = 0xffffff;
        let mut rows = [[0.; 4]; 8];
        air.send(&mut rows);
        assert_eq!(rows[0][0].fract(), 0.5);
        assert_eq!(rows[0][0] as usize, AREA);
        assert_eq!(rows[0][1] + 1., 16777216.);
        assert_eq!(air.first, 22);
    }

    #[test]
    fn showers_use_the_correct_side_of_the_origin() {
        let mut air = Air::default();
        air.map[column(-1, 0)] = 0xff0000;
        assert_eq!(air.shower(-64, 0), 1.);
        assert_eq!(air.shower(-1, 63), 1.);
        assert_eq!(air.shower(0, 0), 0.);
        assert_eq!(air.shower(-65, 0), 0.);
    }

    #[test]
    fn shift_retains_the_overlap_in_negative_coordinates() {
        let mut air = Air::default();
        air.move_to([-1, 0], 1.);
        let old = air.map.clone();
        air.move_to([0, 0], 1.);
        assert_ne!(air.map, old);
        for z in -32..32 {
            for x in -32..31 {
                let i = column(x, z);
                assert_eq!(air.map[i], old[i]);
            }
        }
    }
    #[test]
    fn first_upload_covers_the_local_spline_across_both_wraps() {
        let mut air = Air::default();
        for [x, z] in [[-1, 0], [64, -65], [32, -33]] {
            air.move_to([x, z], 1.);
            let mut rows = [[-1.; 4]; 8];
            let mut seen = [false; AREA];
            for _ in 0..14 {
                air.send(&mut rows);
                let first = rows[0][0] as usize - 1;
                for i in 1..24 {
                    let slot = (first + i - 1) % AREA;
                    assert_eq!(rows[i / 4][i % 4] as u32, air.map[slot]);
                    seen[slot] = true;
                }
            }
            assert_eq!(rows[6..], [[-1.; 4]; 2]);
            for dz in -2..=2 {
                for dx in -2..=2 {
                    assert!(seen[column(x + dx, z + dz)]);
                }
            }
            let next = air.first;
            air.move_to([x + 1, z - 1], 0.);
            assert_eq!(air.first, next);
        }
    }

    #[test]
    fn solver_feeds_every_cell_and_stays_finite() {
        let mut air = Air::default();
        for _ in 0..400 {
            air.tick([-6500, 8032], 1.);
        }
        assert!(
            air.wind
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() <= 0.15)
        );
        assert!(
            air.vapor
                .iter()
                .chain(&air.cloud)
                .chain(&air.drops)
                .all(|v| v.is_finite() && *v >= 0.)
        );
        assert!(air.map.iter().any(|&v| v >> 16 > 0));
        let mut received = vec![0; AREA];
        let mut rows = [[0.; 4]; 8];
        for _ in 0..AREA.div_ceil(23) {
            air.send(&mut rows);
            for i in 1..24 {
                received[(rows[0][0] as usize + i - 2) % AREA] = rows[i / 4][i % 4] as u32;
            }
        }
        assert_eq!(received, air.map);
    }
}
