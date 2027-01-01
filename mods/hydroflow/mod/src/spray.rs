//! Foam, drops and mist where water falls or a wave breaks on the shore, the crown around whoever jumps into it, and the
//! sounds of all that.
use crate::foam::entry::{Bodies, Meets, splash};
use crate::foam::falls::{Cell, Falls, Foot, Group, SIDES};
use crate::foam::{Dice, ease};
use crate::{rivers, sea};
use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

const IDS: [&str; 3] = ["hydroflow:foam", "hydroflow:drop", "hydroflow:mist"];
static KEYS: OnceLock<[ParticleKey; 3]> = OnceLock::new();
const FOAM: usize = 0;
const DROP: usize = 1;
const MIST: usize = 2;

/// Puffs of foam that all waterfalls together may make in a tick.
const MOST_FOAM: f64 = 150.;
/// Crowns and rings that may be there at once.
const MOST_SHAPES: usize = 48;
/// Waterfalls that are heard at once, each with two loops.
const HEARD: usize = 2;
/// Blocks around the player in which the surf sprays, and the columns in there that are looked at in a tick.
const SURF: f64 = 22.;
const LOOKS: usize = 200;
/// Blocks within which a wave is heard as it meets the shore.
const ROAR: i32 = 28;
/// Blocks around the player in which bodies splash.
const NEAR: f64 = 30.;
/// A mob that walks through deep water is a splash, one that stands in it is not. These never are.
const DRY: [&str; 7] = ["orb", "marker", "interaction", "display", "cloud", "lightning", "firework"];
/// Their box is much wider than they are.
const THIN: [&str; 2] = ["arrow", "trident"];
/// The game's own drops around whoever falls into water. A dark blue speck next to these looks like ink.
static SPLASH: OnceLock<ParticleKey> = OnceLock::new();

/// Who draws the foam of a waterfall: the shaders do it when they also round the water.
static ROUNDED: AtomicBool = AtomicBool::new(false);
static SPLASHES: AtomicBool = AtomicBool::new(true);

/// Whether the shader pack draws waterfalls with foam and mist of its own.
pub fn rounded(by_shaders: bool) {
    ROUNDED.store(by_shaders, Ordering::Relaxed);
}

/// A thing that is born in this tick.
struct Birth {
    kind: usize,
    at: [f64; 3],
    speed: [f64; 3],
    /// What its first tick finds in `ModParticle::state`.
    data: [f32; 4],
}

#[derive(Clone, Copy)]
struct Shape {
    at: [f64; 3],
    /// It rides the waves.
    sea: bool,
    drift: [f64; 2],
    /// Height of a crown, 0 for a ring that lies on the water.
    tall: f64,
    half: f64,
    age: f64,
    life: f64,
    turn: f64,
    tint: u32,
    light: LightCoords,
}

/// The water that closes over a body throws a narrow column up a moment later.
struct Jet {
    wait: i32,
    at: [f64; 3],
    sea: bool,
    force: f64,
    half: f64,
    tall: f64,
}

struct Loop {
    sound: SoundRef,
    at: [f64; 3],
    deep: bool,
    volume: f64,
}

struct Scene {
    dice: Dice,
    falls: Falls,
    bodies: Bodies,
    shapes: Vec<Shape>,
    jets: Vec<Jet>,
    loops: Vec<Loop>,
    /// Where waves were last heard on the shore, and in which tick.
    roars: Vec<([f64; 3], u64)>,
    models: Vec<Option<ModelRef>>,
    states: [Option<BlockState>; 16],
    ticks: u64,
}

static SCENE: Mutex<Scene> = Mutex::new(Scene {
    dice: Dice(0x9e37_79b9_7f4a_7c15),
    falls: Falls::new(),
    bodies: Bodies::new(),
    shapes: Vec::new(),
    jets: Vec::new(),
    loops: Vec::new(),
    roars: Vec::new(),
    models: Vec::new(),
    states: [None; 16],
    ticks: 0,
});

fn scene() -> MutexGuard<'static, Scene> {
    SCENE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(registrar: &mut dyn Registrar) {
    let _ = KEYS.set(IDS.map(|id| registrar.particle_key(id)));
    let _ = SPLASH.set(registrar.particle_key("minecraft:splash"));
}

pub fn providers(providers: &mut dyn ParticleProviders) {
    let [foam, drop, mist] = IDS.map(String::from);
    providers.register(foam, Arc::new(Foam));
    providers.register(drop, Arc::new(Drop));
    providers.register(mist, Arc::new(Mist));
}

/// Ours take the place of the game's own. Belongs to `client_particle_added`.
pub fn replace(event: &ClientParticleAddedEvent<'_>) -> Flow {
    let ours = SPLASHES.load(Ordering::Relaxed) && SPLASH.get() == Some(&event.options.ty);
    if ours { Flow::Cancel } else { Flow::Continue }
}

pub fn groups(groups: &mut Vec<ParticleGroup>) {
    let group = |id: &str, blend, kinds: &[usize]| ParticleGroup {
        id: format!("hydroflow:{id}"),
        blend,
        particles: kinds.iter().map(|&kind| IDS[kind].into()).collect(),
    };
    groups.push(group("white_water", ParticleBlend::Opaque, &[FOAM, DROP]));
    groups.push(group("mist", ParticleBlend::Translucent, &[MIST]));
}

/// Pictures of a crown, the four parts around it and the two halves of its height, then the pictures of a ring.
const PICTURES: usize = 4;
const PARTS: usize = 4;
const HALVES: usize = 2;
const RINGS: usize = PICTURES * PARTS * HALVES;

fn names() -> impl Iterator<Item = String> {
    let crowns = (0..RINGS).map(|i| {
        format!("hydroflow:fx/crown_{}_{}_{}", i / (PARTS * HALVES), i / HALVES % PARTS, i % HALVES)
    });
    crowns.chain((0..PICTURES).map(|i| format!("hydroflow:fx/ring_{i}")))
}

pub fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend(names());
}

pub fn load(host: &dyn ClientHost) {
    let assets = host.render_assets();
    scene().models = names().map(|name| assets.model(&Identifier::parse(&name).ok()?).ok()).collect();
}

/// Everything of the world that is left behind. The sounds end with it.
pub fn forget(host: &dyn ClientHost) {
    let mut scene = scene();
    scene.falls.clear();
    scene.bodies.clear();
    scene.shapes.clear();
    scene.jets.clear();
    scene.roars.clear();
    scene.states = [None; 16];
    for one in scene.loops.drain(..) {
        one.sound.stop(host);
    }
}

/// The world as one tick sees it.
struct Eyes<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
    water: Option<FluidKey>,
    /// Water from its spring, level 0, down to the lowest, and then the same falling.
    states: [Option<BlockState>; 16],
    /// The sea only has waves in the Overworld.
    sea: bool,
    now: i64,
}

impl Eyes<'_> {
    /// How much water there is, in eighths, and whether it falls.
    fn water(&self, at: [i32; 3]) -> Option<(u8, bool)> {
        // The game tells mods nothing about the fluid of running water, only about that of a spring.
        let state = self.level.block_state(self.host, at)?;
        if let Some(level) = self.states.iter().position(|one| *one == Some(state)) {
            return Some(if level < 8 { (8 - level as u8, false) } else { (8, true) });
        }
        let fluid = self.level.fluid_state(self.host, at)?;
        (fluid.amount > 0 && self.water == Some(fluid.fluid)).then_some((fluid.amount, fluid.falling))
    }

    fn cell(&self, at: [i32; 3]) -> Cell {
        match self.water(at) {
            Some((_, true)) => Cell::Falling,
            Some(_) => Cell::Water,
            None if self.host.block_collision(at).is_empty() => Cell::Air,
            None => Cell::Solid,
        }
    }

    /// How high the water stands over a place that is in it, and whether that is a wave of the sea.
    fn surface(&self, [x, y, z]: [f64; 3]) -> Option<(f64, bool)> {
        if self.sea
            && (50.0..80.).contains(&y)
            && let Some(wave) = sea::side(true).wave(x, z, self.now as f64)
        {
            return Some((sea::REST + wave, true));
        }
        let [x, y, z] = [x, y, z].map(|v| v.floor() as i32);
        let (top, (amount, falling)) = (y..y + 6).map_while(|y| Some((y, self.water([x, y, z])?))).last()?;
        // Falling water has no surface to splash on, only the pool below it.
        (!falling).then(|| (f64::from(top) + f64::from(amount) / 9., false))
    }

    fn tint(&self, at: [f64; 3]) -> u32 {
        let at = at.map(|v| v.floor() as i32);
        let water = self.states[0].and_then(|block| self.host.block_tint_color(block, 0, at)).unwrap_or(0x3f_76e4);
        // Water in the air is mostly white and only keeps a breath of its colour.
        [16, 8, 0].into_iter().fold(0, |all, k| all | ((water >> k & 255) + 255 * 6) / 7 << k)
    }

    fn light(&self, at: [f64; 3]) -> LightCoords {
        let at = [at[0], at[1] + 0.3, at[2]].map(|v| v.floor() as i32);
        let of = |layer| self.level.brightness(self.host, layer, at).unwrap_or(15).clamp(0, 15) as u8;
        LightCoords::new(of(LightLayer::Block), of(LightLayer::Sky)).unwrap_or(LightCoords::FULL_BRIGHT)
    }

    /// The way the water itself moves, in blocks a tick.
    fn drift(&self, at: [f64; 3]) -> [f64; 2] {
        let [x, y, z] = at.map(|v| v.floor() as i32);
        let flow = if self.sea { rivers::flow(x, y, z) } else { None };
        flow.map_or([0.; 2], |flow| flow.map(|v| f64::from(v) * crate::rivers::DRIFT))
    }
}

/// How many of a particle are worth showing this far away.
fn thin(far: f64) -> f64 {
    1. - 0.75 * ease(10., 30., far)
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

fn packed(tint: u32) -> f32 {
    (tint & 0xff_ffff) as f32
}

/// What the foot of a fall throws up in a tick.
fn boil(dice: &mut Dice, [x, y, z]: [i32; 3], foot: &Foot, tint: u32, share: f64, births: &mut Vec<Birth>) {
    // Two kinds of foam on top of each other look like neither.
    let plain = if ROUNDED.load(Ordering::Relaxed) { 0. } else { share };
    let middle = [f64::from(x) + 0.5, f64::from(z) + 0.5];
    let open: Vec<[i32; 2]> = SIDES.into_iter().zip(foot.open).filter_map(|(side, open)| open.then_some(side)).collect();
    if open.is_empty() {
        return;
    }
    let hard = f64::from(foot.drop).sqrt();
    let push = 0.6 + 0.1 * hard;
    let floor = f64::from(y) - if foot.pool { 1. / 9. } else { 0. };
    // A place at the edge of the falling water, `out` blocks outside of it, and a speed away from it.
    let edge = |dice: &mut Dice, out: [f64; 2], speed: [f64; 2]| {
        let [a, b] = open[(dice.roll() * open.len() as f64) as usize % open.len()].map(f64::from);
        let (out, along) = (0.5 + dice.between(out[0], out[1]), dice.between(-0.55, 0.55));
        let (away, aside) = (dice.between(speed[0], speed[1]) * push, dice.between(-0.025, 0.025));
        ([middle[0] + a * out - b * along, middle[1] + b * out + a * along], [a * away - b * aside, b * away + a * aside])
    };
    let sides = open.len() as f64;
    for _ in 0..dice.count(foam_of(foot) * plain) {
        let (at, speed) = edge(dice, [-0.2, 0.3], [0.015, 0.085]);
        let size = dice.between(0.045, 0.11) * (0.85 + 0.06 * hard.min(6.));
        births.push(Birth {
            kind: FOAM,
            at: [at[0], floor + dice.between(0.05, 0.4), at[1]],
            speed: [speed[0], dice.between(0.02, 0.11) * push, speed[1]],
            data: [floor as f32, size as f32, packed(0xff_ffff), 0.],
        });
    }
    for _ in 0..dice.count(sides * 0.08 * hard * share) {
        let (at, speed) = edge(dice, [-0.1, 0.2], [0.03, 0.12]);
        births.push(Birth {
            kind: DROP,
            at: [at[0], floor + 0.2, at[1]],
            speed: [speed[0], dice.between(0.12, 0.3) * push, speed[1]],
            data: [floor as f32, 0.25, packed(tint), 0.],
        });
    }
    // Drops that leave the water on its way down.
    for _ in 0..dice.count(sides * 0.02 * hard * share) {
        let (at, speed) = edge(dice, [0., 0.1], [0.01, 0.05]);
        births.push(Birth {
            kind: DROP,
            at: [at[0], floor + f64::from(foot.drop) * dice.between(0.1, 0.8), at[1]],
            speed: [speed[0], -0.1, speed[1]],
            data: [floor as f32, 0.25, packed(tint), 0.],
        });
    }
    let misty = ease(4., 16., f64::from(foot.drop));
    for _ in 0..dice.count(0.2 * misty * plain) {
        let (at, speed) = edge(dice, [0., 0.8], [0.01, 0.045]);
        births.push(Birth {
            kind: MIST,
            at: [at[0], floor + dice.between(0.3, 1.2), at[1]],
            speed: [speed[0], dice.between(0.008, 0.03), speed[1]],
            data: [(0.3 + 0.25 * misty + 0.2 * dice.roll()) as f32, (0.16 + 0.12 * misty) as f32, 0., 0.],
        });
    }
}

/// Puffs of foam that a foot makes in a tick.
fn foam_of(foot: &Foot) -> f64 {
    let sides = foot.open.iter().filter(|open| **open).count() as f64;
    sides * (0.8 + 0.44 * f64::from(foot.drop).sqrt()) * if foot.pool { 1. } else { 0.6 }
}

/// Drops that fly up and apart from a ring around `at`.
fn burst(dice: &mut Dice, at: [f64; 3], half: f64, count: usize, up: [f64; 2], out: f64, tint: u32, births: &mut Vec<Birth>) {
    for _ in 0..count {
        let (sin, cos) = (dice.roll() * std::f64::consts::TAU).sin_cos();
        let away = out * dice.between(0.5, 1.2);
        births.push(Birth {
            kind: DROP,
            at: [at[0] + cos * half, at[1] + 0.1, at[2] + sin * half],
            speed: [cos * away, dice.between(up[0], up[1]), sin * away],
            data: [at[1] as f32, 0.25, packed(tint), 0.],
        });
    }
}

impl Scene {
    fn shape(&mut self, shape: Shape) {
        if self.shapes.len() >= MOST_SHAPES {
            self.shapes.remove(0);
        }
        self.shapes.push(shape);
    }

    fn ring(&mut self, eyes: &Eyes, at: [f64; 3], sea: bool, half: f64, life: f64) {
        let turn = self.dice.roll() * std::f64::consts::TAU;
        let (drift, light) = (eyes.drift(at), eyes.light(at));
        self.shape(Shape { at, sea, drift, tall: 0., half, age: 0., life, turn, tint: eyes.tint(at), light });
    }

    fn crown(&mut self, eyes: &Eyes, at: [f64; 3], sea: bool, [tall, half, life]: [f64; 3]) {
        let turn = self.dice.roll() * std::f64::consts::TAU;
        let (drift, light) = (eyes.drift(at), eyes.light(at));
        self.shape(Shape { at, sea, drift, tall, half, age: 0., life, turn, tint: eyes.tint(at), light });
    }

    fn enter(&mut self, eyes: &Eyes, at: [f64; 3], sea: bool, speed: f64, width: f64, births: &mut Vec<Birth>) {
        let splash = splash(speed, width);
        self.ring(eyes, at, sea, (splash.half * (1.7 + 1.5 * splash.force)).max(0.35), 12. + 8. * splash.force);
        if splash.force < 0.02 {
            return;
        }
        let tint = eyes.tint(at);
        self.crown(eyes, at, sea, [splash.tall, splash.half, splash.life]);
        let count = self.dice.count(width.min(3.) * (4. + 24. * splash.force));
        let up = (2. * 0.045 * splash.tall * 1.8).sqrt();
        burst(&mut self.dice, at, splash.half, count, [up * 0.6, up * 1.15], 0.035 + 0.05 * splash.force, tint, births);
        if splash.force > 0.3 && self.jets.len() < 16 {
            self.jets.push(Jet { wait: 7, at, sea, force: splash.force, half: splash.half, tall: splash.tall });
        }
    }

    fn jet(&mut self, eyes: &Eyes, jet: &Jet, births: &mut Vec<Birth>) {
        let at = match jet.sea.then(|| eyes.surface(jet.at)).flatten() {
            Some((surface, _)) => [jet.at[0], surface, jet.at[2]],
            None => jet.at,
        };
        let tint = eyes.tint(at);
        let tall = jet.tall * 1.1;
        self.crown(eyes, at, jet.sea, [tall, jet.half * 0.5, 2. * (2. * tall / 0.045_f64).sqrt()]);
        let count = self.dice.count(jet.half * (8. + 26. * jet.force));
        let up = (2. * 0.045 * tall * 2.2).sqrt();
        burst(&mut self.dice, at, jet.half * 0.3, count, [up * 0.55, up * 1.1], 0.02, tint, births);
        for _ in 0..self.dice.count(jet.half * 20. * jet.force) {
            let (sin, cos) = (self.dice.roll() * std::f64::consts::TAU).sin_cos();
            let away = self.dice.between(0., jet.half);
            births.push(Birth {
                kind: FOAM,
                at: [at[0] + cos * away, at[1] + 0.1, at[2] + sin * away],
                speed: [cos * 0.03, self.dice.between(0.02, 0.08), sin * 0.03],
                data: [at[1] as f32, self.dice.between(0.04, 0.1) as f32, packed(0xff_ffff), 0.],
            });
        }
    }

    /// A body that swims, rows or runs through the water throws some of it ahead and leaves foam behind.
    fn wade(&mut self, eyes: &Eyes, at: [f64; 3], sea: bool, way: [f64; 2], width: f64, births: &mut Vec<Birth>) {
        let speed = way[0].hypot(way[1]).max(1e-6);
        let [a, b] = way.map(|v| v / speed);
        let half = width.min(3.) * 0.5;
        let fast = ease(0.06, 0.45, speed);
        let tint = eyes.tint(at);
        for _ in 0..self.dice.count(fast * half * 5.) {
            let along = self.dice.between(-1., 1.);
            let up = self.dice.between(0.06, 0.1 + 0.14 * fast);
            births.push(Birth {
                kind: DROP,
                at: [at[0] + a * half - b * half * along, at[1] + 0.08, at[2] + b * half + a * half * along],
                speed: [way[0] * 0.7 - b * along * 0.08, up, way[1] * 0.7 + a * along * 0.08],
                data: [at[1] as f32, 0.25, packed(tint), 0.],
            });
        }
        for _ in 0..self.dice.count(fast * half * 3.) {
            let along = self.dice.between(-1., 1.);
            births.push(Birth {
                kind: FOAM,
                at: [at[0] - a * half * 0.8 - b * half * along, at[1] + 0.02, at[2] - b * half * 0.8 + a * half * along],
                speed: [-b * along * 0.02, 0., a * along * 0.02],
                data: [at[1] as f32, self.dice.between(0.07, 0.15) as f32, packed(0xff_ffff), 1.],
            });
        }
        if self.dice.roll() < 0.06 + 0.1 * fast {
            self.ring(eyes, at, sea, half + 0.5, 18.);
        }
    }

    /// Spray from the crests that run up a shore close by.
    fn surf(&mut self, eyes: &Eyes, me: [f64; 3], births: &mut Vec<Birth>) {
        if !eyes.sea || (me[1] - sea::REST).abs() > SURF {
            return;
        }
        let plain = if ROUNDED.load(Ordering::Relaxed) { 0.35 } else { 1. };
        let side = sea::side(true);
        let mut tint = None;
        for _ in 0..LOOKS {
            let (sin, cos) = (self.dice.roll() * std::f64::consts::TAU).sin_cos();
            let away = SURF * self.dice.roll().sqrt();
            let (x, z) = ((me[0] + cos * away).floor() as i32, (me[2] + sin * away).floor() as i32);
            let Some(wave) = side.breaker(x, z, eyes.now as f64).filter(|wave| wave.after < 0.3 && wave.broken > 0.1) else {
                continue;
            };
            let [a, b] = side.ashore(x, z);
            let (high, broken) = (f64::from(wave.high), f64::from(wave.broken));
            let y = sea::REST + side.wave(x.into(), z.into(), eyes.now as f64).unwrap_or(0.) + 0.05;
            let tint = *tint.get_or_insert_with(|| eyes.tint([x.into(), y, z.into()]));
            // It jumps up where it meets the land, and only topples forward on its way there.
            let hits = 1. - ease(0.1, 0.45, wave.time.into());
            for _ in 0..self.dice.count(broken * high * (1. + 6. * hits) * thin(away)) {
                let up = (0.1 + 0.2 * hits) * (0.5 + 0.6 * high) * self.dice.between(0.4, 1.3);
                let (on, aside) = (self.dice.between(0.03, 0.12) * (1. - 0.5 * hits), self.dice.between(-0.03, 0.03));
                births.push(Birth {
                    kind: DROP,
                    at: [f64::from(x) + self.dice.roll(), y + 0.1, f64::from(z) + self.dice.roll()],
                    speed: [a * on - b * aside, up, b * on + a * aside],
                    data: [y as f32, 0.25, packed(tint), 0.],
                });
            }
            // Small and many: a few large puffs look like cotton wool.
            for _ in 0..self.dice.count(broken * (0.3 + high) * (1. + 4. * hits) * plain * thin(away)) {
                let on = self.dice.between(0.02, 0.1);
                births.push(Birth {
                    kind: FOAM,
                    at: [f64::from(x) + self.dice.roll(), y + 0.05, f64::from(z) + self.dice.roll()],
                    speed: [a * on, self.dice.between(0., 0.04 + 0.17 * hits * high), b * on],
                    data: [y as f32, self.dice.between(0.03, 0.075) as f32, packed(0xff_ffff), 2.],
                });
            }
            // A heavy sea leaves a veil in the air, which the wind takes over the land.
            for _ in 0..self.dice.count(0.5 * hits * broken * ease(0.6, 1.4, high) * thin(away)) {
                let on = self.dice.between(0.03, 0.08);
                births.push(Birth {
                    kind: MIST,
                    at: [f64::from(x) + self.dice.roll(), y + self.dice.between(0.3, 1.1), f64::from(z) + self.dice.roll()],
                    speed: [a * on, self.dice.between(0.01, 0.05), b * on],
                    data: [self.dice.between(0.35, 0.7) as f32, 0.2, 0., 0.],
                });
            }
        }
    }

    /// A wave is heard once, where it first meets the shore near the player.
    fn roar(&mut self, eyes: &Eyes, me: [f64; 3]) {
        self.roars.retain(|(_, then)| self.ticks - then < 90);
        if !eyes.sea {
            return;
        }
        let [x, z] = [me[0], me[2]].map(|v| v.floor() as i32);
        let mut best: Option<(f64, [f64; 3], f64)> = None;
        {
            let side = sea::side(true);
            for (dx, dz) in (-ROAR..=ROAR).step_by(2).flat_map(|dx| (-ROAR..=ROAR).step_by(2).map(move |dz| (dx, dz))) {
                let Some(wave) = side.breaker(x + dx, z + dz, eyes.now as f64) else { continue };
                if wave.time > 0.45 || wave.after > 0.3 || wave.broken < 0.25 {
                    continue;
                }
                let at = [f64::from(x + dx) + 0.5, sea::REST, f64::from(z + dz) + 0.5];
                let loud = f64::from(wave.high * wave.broken);
                let worth = (0.2 + loud) / (5. + far(at, me));
                if best.is_none_or(|(most, ..)| worth > most) {
                    best = Some((worth, at, loud));
                }
            }
        }
        let Some((_, at, loud)) = best else { return };
        if self.roars.len() >= 4 || self.roars.iter().any(|(there, _)| far(*there, at) < 14.) {
            return;
        }
        self.roars.push((at, self.ticks));
        let event = if loud > 0.62 { "hydroflow:surf.crash" } else { "hydroflow:surf.wash" };
        let volume = if loud > 0.62 { 0.5 + 0.9 * loud } else { 0.25 + 0.7 * loud };
        let pitch = self.dice.between(0.9, 1.1) as f32;
        let sound = SoundPlay::at(event, SoundSource::Ambient, at).with_volume(volume as f32).with_pitch(pitch);
        eyes.host.play_local_sound(&sound, 0);
    }

    /// Two loops for each of the nearest falls: a bright one that every fall has, and a deep one that grows with it.
    fn listen(&mut self, host: &dyn ClientHost, ear: [f64; 3], on: bool) {
        let mut groups: Vec<Group> = if on { self.falls.groups() } else { vec![] };
        let loud = |group: &Group| (0.3 + group.force()) / (4. + far(group.at, ear));
        groups.sort_by(|a, b| loud(b).total_cmp(&loud(a)));
        groups.truncate(HEARD);
        let mut wanted: Vec<([f64; 3], bool, f64)> = Vec::new();
        for group in &groups {
            let force = group.force();
            wanted.push((group.at, false, 0.35 + 0.5 * force));
            if force > 0.25 {
                wanted.push((group.at, true, 1.7 * ease(0.2, 1., force)));
            }
        }
        self.loops.retain_mut(|one| {
            let over = one.sound.state(host).is_none_or(|state| state == SoundState::Stopped);
            // The middle of a fall moves a little while the rest of it is being found.
            let same = wanted.iter().position(|(at, deep, _)| *deep == one.deep && far(*at, one.at) < 8.);
            let Some(same) = same.filter(|_| !over) else {
                one.sound.fade(host, 0., 30);
                return false;
            };
            let (at, _, volume) = wanted.swap_remove(same);
            if far(at, one.at) > 0.05 {
                one.at = at;
                one.sound.set_position(host, at);
            }
            if (volume - one.volume).abs() > 0.03 {
                one.volume = volume;
                one.sound.fade(host, volume as f32, 30);
            }
            true
        });
        for (at, deep, volume) in wanted {
            let event = if deep { "hydroflow:waterfall.deep" } else { "hydroflow:waterfall.bright" };
            let pitch = self.dice.between(0.94, 1.06) as f32;
            let sound = SoundPlay::at(event, SoundSource::Ambient, at).with_volume(0.01).with_pitch(pitch).looping(0);
            if let Some(sound) = host.play_local_sound(&sound, 0) {
                sound.fade(host, volume as f32, 30);
                self.loops.push(Loop { sound, at, deep, volume });
            }
        }
    }
}

/// One tick of the client. `splashes` and `sounds` are the player's settings.
pub fn tick(host: &mut dyn ClientHost, splashes: bool, sounds: bool) {
    let level = host.client_session().client_level();
    let me = host.local_player().map(PlayerRef::entity);
    let (Some(level), Some(at)) = (level, me.and_then(|me| me.position(host))) else {
        return forget(host);
    };
    let Some(now) = level.game_time(host).filter(|_| !host.is_paused()) else { return };
    let mut scene = scene();
    let scene = &mut *scene;
    let mut births = Vec::new();
    scene.ticks += 1;
    SPLASHES.store(splashes, Ordering::Relaxed);
    if scene.states[0].is_none() {
        scene.states = std::array::from_fn(|level| host.block_state_id(&format!("minecraft:water[level={level}]")));
    }
    if splashes || sounds {
        let eyes = Eyes {
            host,
            level,
            water: host.fluid_key("minecraft:water"),
            states: scene.states,
            sea: crate::overworld(host, level),
            now,
        };
        let falling = |at: [i32; 3]| eyes.water(at).is_some_and(|(_, falling)| falling);
        let see = |at: [i32; 3]| eyes.cell(at);
        scene.falls.sweep(&falling, &see, at.map(|v| v.floor() as i32));
        if scene.ticks % 5 == 0 {
            scene.falls.check(&see);
        }
        if splashes {
            scene.show(&eyes, at, &mut births);
            scene.surf(&eyes, at, &mut births);
        }
        if sounds && scene.ticks % 4 == 0 {
            scene.roar(&eyes, at);
        }
    } else {
        scene.falls.clear();
    }
    if scene.ticks % 10 == 0 {
        scene.listen(host, at, sounds);
    }
    let Some(keys) = KEYS.get() else { return };
    for birth in births {
        host.add_particle_data(&ParticleOptions::simple(keys[birth.kind]), birth.data, birth.at, birth.speed);
    }
}

impl Scene {
    fn show(&mut self, eyes: &Eyes, me: [f64; 3], births: &mut Vec<Birth>) {
        let middle = |at: [i32; 3]| at.map(|v| f64::from(v) + 0.5);
        let feet: Vec<([i32; 3], Foot, f64)> =
            self.falls.feet().map(|(at, foot)| (at, *foot, thin(far(middle(at), me)))).collect();
        let whole: f64 = feet.iter().map(|(_, foot, share)| foam_of(foot) * share).sum();
        let share = (MOST_FOAM / whole.max(1.)).min(1.);
        let mut tint = None;
        for (at, foot, near) in &feet {
            let tint = *tint.get_or_insert_with(|| eyes.tint(middle(*at)));
            boil(&mut self.dice, *at, foot, tint, near * share, births);
        }

        self.shapes.retain_mut(|shape| {
            shape.age += 1.;
            shape.at[0] += shape.drift[0];
            shape.at[2] += shape.drift[1];
            shape.age < shape.life
        });
        let mut due = Vec::new();
        self.jets.retain_mut(|jet| {
            jet.wait -= 1;
            if jet.wait <= 0 {
                due.push(Jet { ..*jet });
            }
            jet.wait > 0
        });
        for jet in due {
            self.jet(eyes, &jet, births);
        }

        let near = eyes.level.entities_in(eyes.host, me.map(|v| v - NEAR), me.map(|v| v + NEAR));
        for body in near.unwrap_or_default() {
            let (Some(at), Some([width, tall])) = (body.position(eyes.host), body.dimensions(eyes.host)) else {
                continue;
            };
            let surface = eyes.surface(at);
            let was = body.previous_position(eyes.host).unwrap_or(at);
            let Some(meets) = self.bodies.meet(body.id(), eyes.now, at, tall, surface.map(|(y, _)| y)) else { continue };
            let Some((y, sea)) = surface else { continue };
            let kind = body.kind(eyes.host).map(|kind| kind.id(eyes.host)).unwrap_or_default();
            let player = kind.ends_with("player").then(|| eyes.host.player(body.known_uuid(eyes.host)?)).flatten();
            if player.is_some_and(|who| who.is_spectator(eyes.host) == Some(true)) || DRY.iter().any(|dry| kind.contains(dry)) {
                continue;
            }
            let at = [at[0], y, at[2]];
            let width = if THIN.iter().any(|thin| kind.contains(thin)) { 0.15 } else { width };
            match meets {
                Meets::Enters(speed) => self.enter(eyes, at, sea, speed, width, births),
                Meets::Wades(_) => self.wade(eyes, at, sea, [at[0] - was[0], at[2] - was[2]], width, births),
            }
        }
        if self.ticks % 40 == 0 {
            self.bodies.tidy(eyes.now);
        }
    }
}

/// Crowns and rings. Belongs to `submit_custom_geometry`.
pub fn draw(event: &mut SubmitCustomGeometryEvent<'_>) {
    let scene = scene();
    if scene.shapes.is_empty() || scene.models.len() != RINGS + PICTURES {
        return;
    }
    let partial = f64::from(event.view.partial_tick);
    let now = event.view.game_time as f64 + partial;
    let mut batches: Vec<Vec<ModelInstance>> = vec![Vec::new(); scene.models.len()];
    for shape in &scene.shapes {
        let age = shape.age + partial;
        let t = (age / shape.life).min(0.999);
        let picture = (t * PICTURES as f64) as usize;
        let mut at = [shape.at[0] + shape.drift[0] * partial, shape.at[1], shape.at[2] + shape.drift[1] * partial];
        // How steep the wave is under it, east and south.
        let mut slope = [0.; 2];
        if shape.sea {
            let side = sea::side(true);
            let wave = |x: f64, z: f64| side.wave(x, z, now).unwrap_or(0.);
            at[1] = sea::REST + wave(at[0], at[2]);
            slope = [wave(at[0] + 0.5, at[2]) - wave(at[0] - 0.5, at[2]), wave(at[0], at[2] + 0.5) - wave(at[0], at[2] - 0.5)];
        }
        let on = |x: f64, z: f64, up: f64| [x, slope[0] * x + slope[1] * z + up, z];
        let mut put = |model: usize, axes: [[f64; 3]; 3], off: [f64; 3]| {
            let [x, y, z] = axes;
            let row = |k: usize| [x[k] as f32, y[k] as f32, z[k] as f32, off[k] as f32];
            let [a, b, c] = [row(0), row(1), row(2)];
            let matrix = std::array::from_fn(|i| [a, b, c][i / 4][i % 4]);
            batches[model].push(ModelInstance::new(at, matrix, 0xff00_0000 | shape.tint, shape.light, Overlay::NONE));
        };
        let (sin, cos) = shape.turn.sin_cos();
        if shape.tall == 0. {
            // The ring grows in its pictures. The model is a square of two blocks around its own middle.
            let half = shape.half;
            let (x, z) = (on(cos * half, sin * half, 0.), on(-sin * half, cos * half, 0.));
            let off = [-(x[0] + z[0]) * 0.5, -(x[1] + z[1]) * 0.5 + 0.03, -(x[2] + z[2]) * 0.5];
            put(RINGS + picture, [x, [0., 1., 0.], z], off);
            continue;
        }
        let tall = shape.tall * (std::f64::consts::PI * t.powf(0.75)).sin().max(0.3);
        let half = shape.half * (0.85 + 0.45 * t);
        // A part is four pixels wide, so this many keep the pixels about as large as those of a block.
        let parts = ((std::f64::consts::TAU * half * 4. / PARTS as f64).round() as usize).clamp(2, 10) * PARTS;
        // How far the wall has leaned out at the water, half way up and at its edge.
        let lean = [0., 0.1, 0.55].map(|lean| lean * tall);
        for part in 0..parts {
            let corner = |i: usize, out: f64| {
                let (sin, cos) = (shape.turn + i as f64 / parts as f64 * std::f64::consts::TAU).sin_cos();
                [cos * (half + out), sin * (half + out)]
            };
            for level in 0..HALVES {
                // Each piece spreads a little less than it should at its upper edge, which leaves gaps like a real one.
                let (from, to) = (corner(part, lean[level]), corner(part + 1, lean[level]));
                let middle = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
                let out = middle.map(|v| v / (half + lean[level]));
                let more = lean[level + 1] - lean[level];
                let along = on(to[0] - from[0], to[1] - from[1], 0.);
                let up = on(out[0] * more, out[1] * more, tall * 0.5);
                let off = on(from[0], from[1], tall * 0.5 * level as f64 - 0.03);
                let model = (picture * PARTS + part % PARTS) * HALVES + level;
                // Water in the air glows from both sides. The wall would be dark wherever its outside shows, which looks
                // down a little, so it is mirrored there and takes its light from above all the same.
                let eye: [f64; 3] = std::array::from_fn(|k| event.view.camera[k] - at[k] - off[k]);
                let outside = eye[0] * out[0] * tall * 0.5 - eye[1] * more + eye[2] * out[1] * tall * 0.5 > 0.;
                let turn = if outside { 1. } else { -1. };
                put(model, [along, up, [out[0] * turn, 0., out[1] * turn]], off);
            }
        }
    }
    drop(std::mem::take(&mut batches).into_iter().zip(&scene.models).filter(|(batch, _)| !batch.is_empty()).map(
        |(batch, model)| model.map(|model| event.draw.draw_model_instances(model, &batch)),
    ).collect::<Vec<_>>());
}

/// A number from 0 to 1 that belongs to a particle.
fn luck(p: &ModParticle) -> f64 {
    (p.position[0] * 91.7 + p.position[1] * 37.1 + p.position[2] * 53.3).rem_euclid(1.)
}

fn paint(p: &mut ModParticle) {
    let tint = p.state[2] as u32;
    for (k, shift) in [16, 8, 0].into_iter().enumerate() {
        p.rgba[k] = (tint >> shift & 255) as f32 / 255.;
    }
}

fn fly(p: &mut ModParticle, pull: f64, slows: f64) {
    p.velocity[1] -= pull;
    for (at, speed) in p.position.iter_mut().zip(&mut p.velocity) {
        *at += *speed;
        *speed *= slows;
    }
}

/// A puff that is thrown up, falls back on the water and lies there until it is gone. `state`: height of the water, size,
/// colour, and 1 for one that only lies or 2 for a fleck of a wave, which is heavy and soon gone.
struct Foam;
impl ParticleProvider for Foam {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            let luck = luck(p);
            p.lifetime = (luck * 14.) as i32 + if p.state[3] == 1. { 26 } else { 14 };
            if p.state[3] == 2. {
                p.lifetime /= 2;
            }
            paint(p);
            // From now on this chooses between the two big pictures.
            p.state[2] = f64::from(u32::from((luck * 77.).fract() > 0.5));
        }
        let pull = if p.state[3] == 2. { 0.035 } else { 0.016 };
        fly(p, pull, 0.91);
        let part = (f64::from(p.age) / f64::from(p.lifetime.max(1))).min(1.);
        p.size = (p.state[1] * (0.75 + 0.35 * ease(0., 0.4, part))) as f32;
        let low = p.state[0] + f64::from(p.size) * 0.45;
        if p.position[1] < low {
            (p.position[1], p.velocity[1]) = (low, 0.);
        }
        p.frame = match part {
            _ if part < 0.1 => 0,
            _ if part < 0.25 => 1,
            _ if part < 0.68 => 2 + p.state[2] as u32,
            _ if part < 0.86 => 4,
            _ => 5,
        };
    }
}

/// A drop that flies in an arc and splashes where it meets the water. `state` as for foam.
struct Drop;
impl ParticleProvider for Drop {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            p.frame = (luck(p) * 2.99) as u32;
            p.size = p.state[1] as f32;
            paint(p);
        }
        if p.frame == 3 {
            return;
        }
        fly(p, 0.045, 0.985);
        if p.position[1] <= p.state[0] && p.velocity[1] < 0. {
            (p.position[1], p.frame, p.lifetime) = (p.state[0] + 0.06, 3, p.age + 3);
        }
    }
}

/// `state`: size and how thick it is.
struct Mist;
impl ParticleProvider for Mist {
    fn tick(&self, p: &mut ModParticle) {
        if p.age <= 1 {
            let luck = luck(p);
            p.lifetime = 45 + (luck * 40.) as i32;
            p.frame = u32::from(luck > 0.5);
        }
        fly(p, 0., 0.975);
        let part = (f64::from(p.age) / f64::from(p.lifetime.max(1))).min(1.);
        p.size = (p.state[0] * (0.7 + part)) as f32;
        p.rgba[3] = (p.state[1] * ease(0., 0.15, part) * (1. - part)) as f32;
    }
}
