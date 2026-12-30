//! The terrain mesher locates strands, including in an integrated world.
//! Draw the cable and the individual hanging models from the simulated joints.
use crate::hooks::{FACES, FreeEnd, Hook, peer, settled, valid_length};
use crate::interactive::{MAX_SPAN, STRANDS};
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
    face: Option<usize>,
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
    cables: HashMap<(Hook, Hook), Span>,
    target: Option<(Hook, Hook, Rope)>,
    last: f64,
}
static SCENE: Mutex<Option<Scene>> = Mutex::new(None);
static STATES: OnceLock<HashMap<BlockState, Lamp>> = OnceLock::new();
static SECTIONS: Mutex<BTreeMap<Pos, Vec<Pos>>> = Mutex::new(BTreeMap::new());

fn names() -> impl Iterator<Item = String> {
    std::iter::once("furnitureanddecor:hanging/wire".to_string())
        .chain(STRANDS.iter().flat_map(|&(id, count)| {
            (0..count).map(move |i| format!("furnitureanddecor:hanging/{id}_{i}"))
        }))
        .chain(std::iter::once(
            "furnitureanddecor:hanging/hook".to_string(),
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
                    let key = format!(
                        "furnitureanddecor:{id}[alternate={touched},facing={dir},mount=row]"
                    );
                    if let Some(state) = host.block_state_id(&key) {
                        states.insert(
                            state,
                            Lamp {
                                style,
                                turn,
                                touched,
                                face: None,
                            },
                        );
                    }
                    if turn == 0 {
                        for (face, (name, _)) in FACES.iter().enumerate() {
                            if let Some(state) = host
                                .block_state_id(&key.replace("mount=row", &format!("mount={name}")))
                            {
                                states.insert(
                                    state,
                                    Lamp {
                                        style,
                                        turn,
                                        touched,
                                        face: Some(face),
                                    },
                                );
                            }
                        }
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

// A hook can be synchronized before the terrain worker rebuilds its section.
// The worker also finds old standalone rows without a block entity.
pub fn locate(pos: Pos) {
    let origin = pos.map(|v| v & !15);
    let mut sections = SECTIONS.lock().unwrap();
    let points = sections.entry(origin).or_default();
    if !points.contains(&pos) {
        points.push(pos);
    }
}

pub fn reset() {
    SECTIONS.lock().unwrap().clear();
    if let Some(scene) = SCENE.lock().unwrap().as_mut() {
        scene.spans.clear();
        scene.cables.clear();
        scene.target = None;
    }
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
        self.advance(steps);
    }
    fn advance(&mut self, steps: usize) {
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
    let mut ends = BTreeMap::new();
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
                if let Some(face) = lamp.face {
                    ends.insert(p, (Hook { pos: p, face }, *lamp));
                } else {
                    positions.insert(p, *lamp);
                }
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
    let mut cables = HashMap::new();
    let clasp = batches.len() - 1;
    for (&pos, &(start, lamp)) in &ends {
        batches[clasp].push(instance(start.point(), 0, [1., 0., 0.], 0.));
        let Some(data) = host.block_entity(level, pos).and_then(|e| e.data(host)) else {
            continue;
        };
        let Some(other) = peer(&data) else { continue };
        let end = if let Some(&(end, last)) = ends.get(&other) {
            if last.style != lamp.style
                || host
                    .block_entity(level, other)
                    .and_then(|e| e.data(host))
                    .and_then(|d| peer(&d))
                    .is_some_and(|back| back != pos)
            {
                continue;
            }
            end
        } else {
            let Some(saved) = crate::hooks::saved_peer(&data) else {
                continue;
            };
            saved
        };
        // Keep the same simulation and pendant order as either end enters view.
        let (start, end) = start.ordered(end);
        let key = (start, end);
        // Either endpoint can supply the link while the other tag is in flight.
        if cables.contains_key(&key) || !valid_length(start, end) {
            continue;
        }
        let base = start.point();
        let mut cable = scene.cables.remove(&key).unwrap_or_else(|| {
            let mut rope = scene
                .target
                .take_if(|(a, b, _)| (*a, *b) == key)
                .map_or_else(|| settled(start, end), |(_, _, rope)| rope);
            rope.jostle(rope.width() / 2);
            Span {
                rope,
                switches: vec![lamp.touched],
                remaining: 480,
            }
        });
        if cable.switches[0] != lamp.touched {
            cable.switches[0] = lamp.touched;
            cable.rope.jostle(cable.rope.width() / 2);
            cable.remaining = 480;
        }
        cable.advance(ticks);
        draw_cable(&mut batches, &cable.rope, base, lamp);
        cables.insert(key, cable);
    }
    scene.cables = cables;
    if let Some((hook, end, style)) = crate::hooks::preview(host, event.view) {
        let lamp = Lamp {
            style,
            turn: 0,
            touched: false,
            face: Some(hook.face),
        };
        let base = hook.point();
        match end {
            FreeEnd::Held(point) => {
                let d: [f32; 3] = std::array::from_fn(|i| (point[i] - base[i]) as f32);
                let length = d[0].hypot(d[2]).hypot(d[1]);
                if (0.25..=MAX_SPAN).contains(&length) {
                    let width = length.round().max(1.) as usize;
                    batches[clasp].push(instance(base, 0, [1., 0., 0.], 0.));
                    draw_cable(&mut batches, &Rope::guide(width, d), base, lamp);
                }
            }
            FreeEnd::Target(end) => {
                if scene.cables.contains_key(&(hook, end)) {
                    crate::hooks::reset_preview();
                } else {
                    // Reuse the settled path while the aim stays on the same face.
                    if !scene
                        .target
                        .as_ref()
                        .is_some_and(|(a, b, _)| *a == hook && *b == end)
                    {
                        scene.target = Some((hook, end, settled(hook, end)));
                    }
                    for anchor in [hook, end] {
                        if !ends.contains_key(&anchor.pos) {
                            batches[clasp].push(instance(anchor.point(), 0, [1., 0., 0.], 0.));
                        }
                    }
                    draw_cable(&mut batches, &scene.target.as_ref().unwrap().2, base, lamp);
                }
            }
        }
    }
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

// Render the cable in the plane of the hooks. Only its first basis vector
// stretches along a link. The lanterns keep their vertical axis under gravity.
fn draw_cable(batches: &mut [Vec<ModelInstance>], rope: &Rope, base: [f64; 3], lamp: Lamp) {
    let width = rope.width();
    let joints = &rope.at;
    let [dx, _, dz] = *joints.last().unwrap();
    let length = dx.hypot(dz);
    let (c, s) = if length < 0.001 {
        (1., 0.)
    } else {
        (dx / length, dz / length)
    };
    let at = |point: [f32; 3]| std::array::from_fn(|i| base[i] + point[i] as f64);
    for pair in joints.windows(2) {
        let [x, y, z]: [f32; 3] = std::array::from_fn(|i| pair[1][i] - pair[0][i]);
        // Keep a square wire cross section even on a vertical drop.
        let len = x.hypot(z).hypot(y).max(1e-6);
        let up = [-c * y / len, (x * c + z * s) / len, -s * y / len];
        let h = 31. / 32.;
        let transform = [
            x,
            up[0],
            -s,
            0.5 * s - h * up[0],
            y,
            up[1],
            0.,
            -h * up[1],
            z,
            up[2],
            c,
            -0.5 * c - h * up[2],
        ];
        batches[0].push(ModelInstance::new(
            at(pair[0]),
            transform,
            0xffffffff,
            LightCoords::FULL_BRIGHT,
            Overlay::NONE,
        ));
    }
    let first = 1 + STRANDS[..lamp.style].iter().map(|s| s.1).sum::<usize>();
    let count = STRANDS[lamp.style].1;
    for j in 0..width * count {
        let t = (j as f32 + 0.5) * LINKS as f32 / count as f32;
        let i = t.floor() as usize;
        let point =
            std::array::from_fn(|k| joints[i][k] + (joints[i + 1][k] - joints[i][k]) * t.fract());
        let transform = [
            c,
            0.,
            -s,
            0.5 * s,
            0.,
            1.,
            0.,
            -15. / 16.,
            s,
            0.,
            c,
            -0.5 * c,
        ];
        let colour = if lamp.touched { 0xff797979 } else { 0xffffffff };
        batches[first + j % count].push(ModelInstance::new(
            at(point),
            transform,
            colour,
            LightCoords::FULL_BRIGHT,
            Overlay::NONE,
        ));
    }
}
