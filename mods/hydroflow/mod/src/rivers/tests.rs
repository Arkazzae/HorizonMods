use super::plan::Plan;
use super::*;
use std::collections::HashMap;

/// Hills, valleys and a sea made of smooth noise.
struct Hills(i64);

impl Hills {
    fn noise(&self, x: f32, z: f32, size: f32, salt: u64) -> f32 {
        let (x, z) = (x / size, z / size);
        let ease = |t: f32| t * t * (3. - 2. * t);
        let corner = |dx: i32, dz: i32| share(dice(self.0, x.floor() as i32 + dx, z.floor() as i32 + dz, salt));
        let (u, v) = (ease(x.rem_euclid(1.)), ease(z.rem_euclid(1.)));
        let row = |dz| corner(0, dz) * (1. - u) + corner(1, dz) * u;
        row(0) * (1. - v) + row(1) * v
    }
}

impl Land for Hills {
    fn ground(&self, x: i32, z: i32) -> f32 {
        let (x, z) = (x as f32, z as f32);
        let wide = self.noise(x, z, 620., 11);
        let hills = self.noise(x, z, 190., 12) * 0.62 + self.noise(x, z, 70., 13) * 0.26 + self.noise(x, z, 23., 14) * 0.12;
        36. + 62. * wide + 74. * hills * (wide * 1.5 - 0.2).clamp(0.1, 1.)
    }
    fn water(&self, x: i32, z: i32) -> Option<i32> {
        (self.ground(x, z) < 62.).then_some(62)
    }
    fn rain(&self, _: i32, _: i32) -> f32 {
        1.
    }
}

struct World {
    land: Hills,
    plans: HashMap<[i32; 2], Plan>,
}

impl World {
    fn new(seed: i64) -> Self {
        Self { land: Hills(seed), plans: HashMap::new() }
    }
    fn column(&mut self, x: i32, z: i32) -> (f32, Option<Column>) {
        let raw = self.land.ground(x, z);
        let plate = plate_of(self.land.0, x, z);
        let plan = self.plans.entry(plate).or_insert_with(|| Plan::new(self.land.0, plate, &self.land));
        (raw, plan.column(x, z, raw))
    }
}

const SEEDS: [i64; 3] = [1, 26, -40];

#[test]
fn a_plan_has_streams_and_is_always_the_same() {
    for seed in SEEDS {
        let land = Hills(seed);
        let plans: Vec<Plan> = (0..9).map(|i| Plan::new(seed, [i % 3, i / 3], &land)).collect();
        assert!(plans.iter().map(|p| p.pieces.len()).sum::<usize>() > 300, "seed {seed}");
        let again = Plan::new(seed, [1, 1], &land);
        assert_eq!(again.pieces, plans[4].pieces);
        assert_eq!(again.falls, plans[4].falls);
    }
}

#[test]
fn water_never_runs_uphill() {
    for seed in SEEDS {
        for i in 0..9 {
            let plan = Plan::new(seed, [i % 3, i / 3], &Hills(seed));
            for pair in plan.pieces.windows(2).filter(|p| p[0].to == p[1].from) {
                assert!(pair[1].level <= pair[0].level);
            }
            for piece in &plan.pieces {
                assert!(piece.level >= 62);
            }
        }
    }
}

#[test]
fn water_stays_in_its_bed() {
    for seed in SEEDS {
        let mut world = World::new(seed);
        let mut wet = 0;
        for z in (0..1536).step_by(3) {
            for x in 0..1536 {
                let Some(level) = world.column(x, z).1.and_then(|c| c.water) else { continue };
                wet += 1;
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (raw, side) = world.column(x + dx, z + dz);
                    let (ground, water) = side.map_or((raw.floor() as i32, None), |c| (c.ground, c.water));
                    // The sea ends a stream, and so does the land it was carved into.
                    let sea = world.land.ground(x + dx, z + dz) < 62.;
                    assert!(water.is_some() || ground >= level || sea, "seed {seed}: {level} leaks at {x} {z} to {ground}");
                }
            }
        }
        assert!(wet > 500, "seed {seed} has only {wet} columns of water");
    }
}

#[test]
fn nothing_changes_at_the_edge_of_a_plate() {
    for seed in SEEDS {
        let mut world = World::new(seed);
        for z in (0..1536).step_by(5) {
            for x in 0..1536 {
                if plate_of(seed, x, z) != plate_of(seed, x + 1, z) {
                    assert_eq!(world.column(x, z).1, None);
                    assert_eq!(world.column(x + 1, z).1, None);
                }
            }
        }
    }
}

/// Draws a map for the eye: `HYDROFLOW_MAP=map.ppm`.
#[test]
fn draw_a_map() {
    let Some(file) = std::env::var_os("HYDROFLOW_MAP") else { return };
    const SIZE: i32 = 1536;
    let mut world = World::new(1);
    let start = std::time::Instant::now();
    for plate in (0..9).map(|i| [i % 3, i / 3]) {
        world.plans.insert(plate, Plan::new(1, plate, &world.land));
    }
    println!("{} ms per plate", start.elapsed().as_millis() / 9);
    let mut picture = format!("P6 {SIZE} {SIZE} 255\n").into_bytes();
    for z in 0..SIZE {
        for x in 0..SIZE {
            let height = |w: &mut World, x, z| {
                let (raw, c) = w.column(x, z);
                c.map_or(raw.floor(), |c| c.ground as f32)
            };
            let (raw, column) = world.column(x, z);
            let here = height(&mut world, x, z);
            let light = (1. + 0.16 * (here - height(&mut world, x - 1, z - 1))).clamp(0.45, 1.5);
            let tone = match column.and_then(|c| c.water) {
                Some(_) => [60., 140., 230.],
                None if raw < 62. => [34., 70., 140.],
                None => {
                    let high = ((here - 62.) / 90.).clamp(0., 1.);
                    [70. + 130. * high, 120. + 50. * high, 60. + 90. * high].map(|c| c * light)
                }
            };
            picture.extend(tone.map(|c| c.clamp(0., 255.) as u8));
        }
    }
    std::fs::write(file, picture).unwrap();
}

#[test]
fn water_runs_down_every_step() {
    let mut steps = 0;
    for seed in SEEDS {
        let mut world = World::new(seed);
        let mut shape = |x: i32, z: i32| {
            let plate = plate_of(seed, x, z);
            let plan = world.plans.entry(plate).or_insert_with(|| Plan::new(seed, plate, &world.land));
            plan.shape(x, z)
        };
        for z in (300..1300).step_by(7) {
            for x in 300..1300 {
                let Some(level) = shape(x, z).and_then(|here| here.water) else { continue };
                let cells = super::water::column(&mut shape, x, z);
                let high = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|(dx, dz)| shape(x + dx, z + dz)?.water).max();
                // Above its own still water a column reaches exactly as high as the water that runs into it.
                let top = cells.last().unwrap().y;
                assert!(cells.windows(2).all(|pair| pair[1].y == pair[0].y + 1));
                if let Some(high) = high.filter(|&high| high > level) {
                    assert_eq!(top, high);
                    steps += 1;
                } else {
                    assert!(top <= level + 1);
                }
            }
        }
    }
    assert!(steps > 40, "only {steps} steps");
}

/// The same land with three times the rain, so with wide rivers.
struct Wet(Hills);

impl Land for Wet {
    fn ground(&self, x: i32, z: i32) -> f32 {
        self.0.ground(x, z)
    }
    fn water(&self, x: i32, z: i32) -> Option<i32> {
        self.0.water(x, z)
    }
    fn rain(&self, _: i32, _: i32) -> f32 {
        3.
    }
}

#[test]
fn higher_water_ends_at_the_edge_of_its_step() {
    let (mut steps, mut shelves) = (0, 0);
    for seed in 1..6 {
        let plan = Plan::new(seed, [0, 0], &Wet(Hills(seed)));
        let mut seen: Vec<plan::Brink> = Vec::new();
        for piece in &plan.pieces {
            let Some(brink) = piece.brink.filter(|brink| !seen.contains(brink)) else { continue };
            seen.push(brink);
            steps += 1;
            let far = (brink.half * 2. + 4.) as i32;
            let middle = brink.at.map(|v| v.round() as i32);
            let beyond = (-far..=far)
                .flat_map(|z| (-far..=far).map(move |x| [middle[0] + x, middle[1] + z]))
                .filter(|&[x, z]| brink.past(x as f32, z as f32) > 2. + 0.3 * brink.half)
                .filter(|&[x, z]| plan.shape(x, z).and_then(|here| here.water) == Some(piece.level))
                .count();
            // Another arm of the river may run there on the same level.
            shelves += usize::from(beyond > 6);
        }
    }
    assert!(steps > 100, "only {steps} steps");
    assert!(shelves * 32 < steps, "{shelves} of {steps} steps have a shelf around them");
}

#[test]
fn banks_hold_the_water_that_runs_down_a_step() {
    let (mut runs, mut open) = (0, 0);
    for seed in 1..3 {
        let land = Wet(Hills(seed));
        let plan = Plan::new(seed, [0, 0], &land);
        let mut shape = |x: i32, z: i32| plan.shape(x, z);
        let mut seen = std::collections::HashSet::new();
        for piece in plan.pieces.iter().filter(|piece| piece.brink.is_some()).step_by(3) {
            let far = piece.half[1] as i32 + 2;
            let middle = piece.to.map(|v| v.round() as i32);
            for [x, z] in (-far..=far).flat_map(|z| (-far..=far).map(move |x| [middle[0] + x, middle[1] + z])) {
                if !seen.insert([x, z]) {
                    continue;
                }
                let Some(level) = plan.shape(x, z).and_then(|here| here.water) else { continue };
                let top = super::water::column(&mut shape, x, z).last().unwrap().y;
                if top == level {
                    continue;
                }
                runs += 1;
                open += [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]]
                    .into_iter()
                    .filter(|&[x, z]| {
                        let raw = land.ground(x, z);
                        let ground = plan.column(x, z, raw).map_or(raw.floor() as i32, |side| side.ground);
                        plan.shape(x, z).is_none_or(|side| side.water.is_none()) && raw >= 62. && ground < top
                    })
                    .count();
            }
        }
    }
    assert!(runs > 3000, "only {runs} columns of running water");
    assert!(open * 1000 < runs, "{open} open sides beside {runs} columns of running water");
}

#[test]
fn a_cave_cannot_drain_a_stream() {
    let mut kept = 0;
    for seed in [1, 2, 4] {
        let plan = Plan::new(seed, [0, 0], &Wet(Hills(seed)));
        let mut shape = |x: i32, z: i32| plan.shape(x, z);
        for piece in plan.pieces.iter().step_by(40) {
            let middle = piece.to.map(|v| v.round() as i32);
            let far = piece.half[1] as i32 + 2;
            for [x, z] in (-far..=far).flat_map(|z| (-far..=far).map(move |x| [middle[0] + x, middle[1] + z])) {
                let Some(here) = shape(x, z).filter(|here| here.water.is_some() && here.dam > f32::MIN) else { continue };
                let (bed, level) = (here.cut as i32, here.water.unwrap());
                assert!(walls(&mut shape, x, z).contains(&bed), "seed {seed}: no bed at {x} {z}");
                for [a, b] in [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]] {
                    // Where the next stream needs no bank the land itself is high enough.
                    if shape(a, b).is_none_or(|side| side.dam == f32::MIN) {
                        continue;
                    }
                    let (wet, walls) = (column(&mut shape, a, b), walls(&mut shape, a, b));
                    for y in bed + 1..=level {
                        assert!(wet.iter().any(|cell| cell.y == y) || walls.contains(&y), "seed {seed}: {x} {y} {z} is open to {a} {b}");
                        kept += 1;
                    }
                }
            }
        }
    }
    assert!(kept > 1000, "only {kept}");
}

#[test]
fn running_water_ends_with_its_source() {
    let seed = SEEDS[0];
    let mut world = World::new(seed);
    let mut shape = |x: i32, z: i32| {
        let plate = plate_of(seed, x, z);
        let plan = world.plans.entry(plate).or_insert_with(|| Plan::new(seed, plate, &world.land));
        plan.shape(x, z)
    };
    let mut blocks: HashMap<[i32; 3], (u8, bool)> = HashMap::new();
    for z in 300..900 {
        for x in 300..900 {
            for cell in super::water::column(&mut shape, x, z) {
                let amount = match cell.water {
                    Water::Running(level) => 8 - level,
                    Water::Still | Water::Falling => 8,
                };
                blocks.insert([x, cell.y, z], (amount, cell.water == Water::Still));
            }
        }
    }
    let inside = |[x, _, z]: [i32; 3]| (310..890).contains(&x) && (310..890).contains(&z);
    let running: Vec<[i32; 3]> = blocks.iter().filter(|(at, (_, spring))| !spring && inside(**at)).map(|(&at, _)| at).collect();
    assert!(running.len() > 300, "{}", running.len());
    for &at in &running {
        assert!(fed(|at| blocks.get(&at).copied(), at), "{at:?} dries up by itself");
    }
    // A dam takes every spring away. Nothing may keep itself alive.
    blocks.retain(|_, (_, spring)| !*spring);
    loop {
        let dry: Vec<[i32; 3]> = blocks.keys().copied().filter(|&at| !fed(|at| blocks.get(&at).copied(), at)).collect();
        if dry.is_empty() {
            break;
        }
        blocks.retain(|at, _| !dry.contains(at));
    }
    assert!(blocks.is_empty(), "{} blocks of water stay", blocks.len());
}

#[test]
fn a_boat_can_follow_every_stream_to_its_end() {
    for seed in SEEDS {
        let land = Hills(seed);
        for i in 0..9 {
            let plan = Plan::new(seed, [i % 3, i / 3], &land);
            for piece in &plan.pieces {
                let at = |t: f32| std::array::from_fn::<i32, 2, _>(|a| (piece.from[a] + (piece.to[a] - piece.from[a]) * t).round() as i32);
                for [x, z] in [at(0.), at(0.5), at(1.)] {
                    assert!(plan.shape(x, z).is_some_and(|here| here.water.is_some()), "seed {seed}: dry at {x} {z}");
                }
            }
        }
    }
}

#[test]
fn a_guest_hears_what_the_server_says() {
    let mut words = Box::new([0; 256]);
    for i in [0, 7, 8, 100, 255] {
        words[i] = i as u32 * 7919 + 1;
    }
    for tile in [None, Some(words)] {
        assert_eq!(guests::unpack(&guests::pack(&tile)), Some(tile));
    }
    let broken = vec![255; 40];
    assert_eq!(guests::unpack(&broken), None);
    assert_eq!(guests::unpack(&broken[..9]), None);
}

#[test]
fn what_falls_into_a_river_drifts_as_fast_as_the_water() {
    for flow in [[2.5_f32, 0.], [-0.6, 0.8], [0.1, 0.]] {
        let strength = f64::from(flow[0].hypot(flow[1]));
        for again in [true, false] {
            let (mut speed, mut moved) = ([0.3, -0.2], [0.; 2]);
            for _ in 0..200 {
                // A tick of the game: the water pushes, it moves and slows down, and the water pushes an item again.
                let push = flow.map(|v| f64::from(v) / strength * 0.014);
                speed = carry(speed, flow, again);
                moved = [speed[0] + push[0], speed[1] + push[1]];
                speed = moved.map(|v| v * 0.99 * 0.98);
                if again {
                    speed = [speed[0] + push[0], speed[1] + push[1]];
                }
            }
            let [now, water] = [moved[0].hypot(moved[1]), strength * DRIFT];
            assert!((0.88..1.01).contains(&(now / water)), "{now} in water that runs {water}");
        }
    }
}
