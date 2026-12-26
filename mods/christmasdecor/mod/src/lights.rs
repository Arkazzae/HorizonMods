//! The terrain mesher locates strands, including in an integrated world.
//! Draw the cable and the individual hanging models from the simulated joints.
use crate::interactive::STRANDS;
use crate::rope::{LINKS, Rope, STEP};
use mod_api::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};

type Pos = [i32; 3];
#[derive(Clone, Copy)]
struct Lamp {
    style: usize,
    turn: usize,
    touched: bool,
}
struct Span {
    rope: Rope,
    switches: Vec<bool>,
    remaining: usize,
}
#[derive(Default)]
struct Scene {
    models: Vec<Option<ModelRef>>,
    spans: HashMap<(Pos, usize, usize), Span>,
    last: f64,
}
static SCENE: Mutex<Option<Scene>> = Mutex::new(None);
static STATES: OnceLock<HashMap<BlockState, Lamp>> = OnceLock::new();
static SECTIONS: Mutex<BTreeMap<Pos, Vec<Pos>>> = Mutex::new(BTreeMap::new());

fn names() -> impl Iterator<Item = String> {
    std::iter::once("christmasdecor:hanging/wire".to_string()).chain(STRANDS.iter().flat_map(
        |&(id, count)| (0..count).map(move |i| format!("christmasdecor:hanging/{id}_{i}")),
    ))
}

pub fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend(names());
}

pub fn load(host: &dyn ClientHost) {
    STATES.get_or_init(|| {
        let mut states = HashMap::new();
        for (style, (id, _)) in STRANDS.iter().enumerate() {
            for (turn, dir) in ["south", "west", "north", "east"].iter().enumerate() {
                for touched in [false, true] {
                    let key = format!("christmasdecor:{id}[alternate={touched},facing={dir}]");
                    if let Some(state) = host.block_state_id(&key) {
                        states.insert(
                            state,
                            Lamp {
                                style,
                                turn,
                                touched,
                            },
                        );
                    }
                }
            }
        }
        states
    });
    let assets = host.render_assets();
    let models = names()
        .map(|name| {
            assets
                .model(&Identifier::parse(&name).ok()?)
                .map_err(|why| eprintln!("{name}: {why:?}"))
                .ok()
        })
        .collect();
    *SCENE.lock().unwrap() = Some(Scene {
        models,
        ..Scene::default()
    });
}

pub struct Locate;
impl SectionGeometry for Locate {
    fn add(&self, origin: Pos, context: &mut dyn SectionGeometryContext) {
        let Some(states) = STATES.get() else { return };
        let level = context.level();
        let mut found = Vec::new();
        for x in origin[0]..origin[0] + 16 {
            for y in origin[1]..origin[1] + 16 {
                for z in origin[2]..origin[2] + 16 {
                    if states.contains_key(&level.block_state([x, y, z])) {
                        found.push([x, y, z]);
                    }
                }
            }
        }
        let mut sections = SECTIONS.lock().unwrap();
        if found.is_empty() {
            sections.remove(&origin);
        } else {
            sections.insert(origin, found);
        }
    }
}

fn instance(at: [f64; 3], turn: usize, delta: [f32; 3], offset: f32) -> ModelInstance {
    let (c, s) = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)][turn];
    let [x, y, z] = delta;
    let matrix = [
        x * c - z * s,
        0.,
        -s,
        offset * s,
        y,
        1.,
        0.,
        -offset * 31. / 16.,
        x * s + z * c,
        0.,
        c,
        -offset * c,
    ];
    ModelInstance::new(
        at,
        matrix,
        0xffffffff,
        LightCoords::FULL_BRIGHT,
        Overlay::NONE,
    )
}

impl Span {
    fn update(&mut self, lamps: &[Lamp], steps: usize) {
        for (i, lamp) in lamps.iter().enumerate() {
            if self.switches[i] != lamp.touched {
                self.switches[i] = lamp.touched;
                self.rope.jostle(i);
                self.remaining = 480;
            }
        }
        let steps = steps.min(self.remaining);
        for _ in 0..steps {
            self.rope.step();
        }
        self.remaining -= steps;
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let Some(states) = STATES.get() else { return };
    let camera = event.view.camera;
    let mut positions = BTreeMap::new();
    // Validate positions against the active level so unloaded columns cannot leave ghosts.
    for (origin, points) in SECTIONS.lock().unwrap().iter() {
        if (0..3).any(|i| (origin[i] as f64 + 8. - camera[i]).abs() > 72.) {
            continue;
        }
        for &p in points {
            if let Some(lamp) = level
                .block_state(host, p)
                .and_then(|state| states.get(&state))
            {
                positions.insert(p, *lamp);
            }
        }
    }
    let mut locked = SCENE.lock().unwrap();
    let Some(scene) = locked.as_mut() else { return };
    let now = (event.view.game_time as f64 + event.view.partial_tick as f64) / 20.;
    let elapsed = now - scene.last;
    let ticks = (elapsed.clamp(0., 0.1) / STEP as f64) as usize;
    if !(0.0..=0.1).contains(&elapsed) {
        scene.last = now;
    } else {
        scene.last += ticks as f64 * STEP as f64;
    }
    let mut batches = vec![Vec::new(); scene.models.len()];
    let mut active = HashMap::new();
    while let Some((start, first)) = positions.pop_first() {
        let axis = 2 * (first.turn % 2);
        let mut lamps = vec![first];
        let mut next = start;
        while lamps.len() < 8 {
            next[axis] += 1;
            if !positions
                .get(&next)
                .is_some_and(|l| l.turn % 2 == first.turn % 2)
            {
                break;
            }
            lamps.push(positions.remove(&next).unwrap());
        }
        let key = (start, axis, lamps.len());
        let mut span = scene.spans.remove(&key).unwrap_or_else(|| Span {
            rope: Rope::new(lamps.len()),
            switches: lamps.iter().map(|l| l.touched).collect(),
            remaining: 0,
        });
        span.update(&lamps, ticks);
        let at = |[x, y, z]: [f32; 3]| {
            let mut p = start.map(f64::from);
            p[axis] += x as f64;
            p[1] += 0.96 + y as f64;
            p[2 - axis] += 0.5 + if axis == 0 { z } else { -z } as f64;
            p
        };
        let joints = &span.rope.at;
        for pair in joints.windows(2) {
            let delta = std::array::from_fn(|i| pair[1][i] - pair[0][i]);
            batches[0].push(instance(at(pair[0]), axis / 2, delta, 0.5));
        }
        for (i, lamp) in lamps.iter().enumerate() {
            let index = 1 + STRANDS[..lamp.style].iter().map(|s| s.1).sum::<usize>();
            let count = STRANDS[lamp.style].1;
            for j in 0..count {
                let u = (j as f32 + 0.5) / count as f32;
                let t = LINKS as f32 * (if lamp.turn < 2 { u } else { 1. - u });
                let a = i * LINKS + t.floor() as usize;
                let mut p = std::array::from_fn(|k| {
                    joints[a][k] + (joints[a + 1][k] - joints[a][k]) * t.fract()
                });
                p[1] -= 15. / 16.;
                p[2] -= if lamp.turn < 2 { 0.5 } else { -0.5 };
                batches[index + j].push(instance(at(p), lamp.turn, [1., 0., 0.], 0.));
            }
        }
        active.insert(key, span);
    }
    scene.spans = active;
    for (model, batch) in scene.models.iter().zip(batches) {
        if let Some(model) = model
            && !batch.is_empty()
        {
            let _ = event.draw.draw_model_instances(*model, &batch);
        }
    }
}
