//! Lays the head, twenty rings and a tail along the trail. The bones move by formulas instead of clips, because every leg
//! has to know how far its ring has gone.
use super::{
    body::{self, BITES, Body, LOOKS, Mood},
    fall::Fall,
    trail::{MIDDLE, RING, RINGS, Stand, V, add, dot, long, mix, smooth, square, sub},
};
use crate::mob_models::{Pose, Puppet};
use crate::{Pos, crystal};
use mod_api::*;
use std::{
    collections::HashMap,
    f64::consts::{PI, TAU},
    sync::{Arc, LazyLock, Mutex, MutexGuard, Once, PoisonError},
};

const HURT: u32 = 0xff7a7a;
/// Farther away than this its light and its sounds don't change.
const CLOSE: f64 = 64.;
/// How fast it gives way when its trail changes under it, per second.
const GIVES: f64 = 7.;

/// How it holds itself. Every number goes smoothly to where it should be.
#[derive(Clone, Copy, Default)]
struct Bearing {
    /// The legs lie at its sides.
    fold: f64,
    /// The legs close around somebody.
    curl: f64,
    /// Its venom claws and its mouth.
    open: f64,
    gape: f64,
    /// How much it feels around.
    feel: f64,
    pace: f64,
    /// How wide its steps are. In a strike nobody could follow them.
    stride: f64,
    tilt: V,
}

/// One that this client sees.
pub(super) struct Seen {
    pub body: Body,
    bearing: Bearing,
    /// Where the head was and when, in ticks.
    head: f64,
    drawn: f64,
    /// How far each part still is from where its new trail wants it: its place, its way and its back.
    slip: Vec<[V; 3]>,
    /// Sky and block light of the head, the rings and the tail.
    light: Vec<[f32; 2]>,
    /// How it comes down when it is dead.
    fall: Option<Fall>,
    hurt: bool,
    /// Until the next claw is heard.
    pub claw: f64,
    /// The head now, where it was a tick ago, and the nearest part of it.
    pub place: [V; 2],
    pub near: f64,
}

static SEEN: LazyLock<Mutex<HashMap<u32, Seen>>> = LazyLock::new(Mutex::default);
pub(super) fn seen() -> MutexGuard<'static, HashMap<u32, Seen>> {
    SEEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// From 0 to 1, the same for the same numbers.
fn dice(a: usize, b: i32) -> f64 {
    let n = (a as u32 * 7919 + b as u32 * 104_729).wrapping_mul(0x9E37_79B9).rotate_left(11).wrapping_mul(0x85EB_CA6B);
    f64::from(n ^ n >> 13) / f64::from(u32::MAX)
}

impl Bearing {
    fn new(mood: Mood) -> Self {
        let rests = f64::from(mood == Mood::Rest);
        Self { fold: rests, feel: 1. - rests, curl: f64::from(mood.holds()), stride: 1., ..Self::default() }
    }
    /// One step of `dt` seconds. `t` are the seconds since the mood began.
    fn step(&mut self, body: &Body, t: f64, dt: f64, speed: f64) {
        let go = |v: &mut f64, goal: f64, rate: f64| *v += (goal - *v) * (1. - (-dt * rate).exp());
        let mut tilt = ([0.; 3], 5.);
        let (mut fold, mut curl, mut open, mut gape, mut feel) = ((0., 3.4), (0., 1.6), (0., 3.), (0., 5.), (1., 2.));
        match body.mood {
            Mood::Rest => (fold, feel) = ((1., 3.), (0., 3.)),
            Mood::Wake | Mood::Walk => {}
            Mood::Hang => open = (0.2, 3.),
            Mood::Feel => {
                feel = (1.25, 2.);
                open = (0.35 + 0.3 * (t * 2.2).sin(), 4.);
                gape = (if (2.6..3.9).contains(&t) { 0.8 } else { 0. }, 4.);
                let side = [0., 14., -18., 9., 0.][((t * 1.05) as usize).min(4)];
                tilt = ([(t * 1.7).sin() * 4., side, side * 0.9], 5.);
            }
            Mood::Freeze => feel = (0.15, 5.),
            Mood::Pull => (open, tilt.1) = ((1., 12.), 12.),
            Mood::Coil => (open, curl, tilt.1) = ((1., 12.), (1., 2.6), 12.),
            Mood::Hold => {
                curl = (1., 4.);
                gape = (0.35 + 0.65 * smooth((t - 0.7) / 0.9), 5.);
                open = (if snap(t) > 0.3 { 0. } else { 0.75 + 0.25 * (t * 5.).sin() }, 14.);
                let roll = if t < 0.5 { 0. } else if t < 1.5 { 24. } else { -8. };
                tilt = ([(t * 1.3).sin() * 3., (t * 0.9).sin() * 5., roll], 3.5);
            }
            Mood::Free => {
                (open, gape) = ((0.6, 6.), (0., 6.));
                tilt = (if body.hit && t < 0.4 { [-38., 20., 0.] } else { [0.; 3] }, 10.);
            }
            Mood::Die => (curl, fold, feel, open) = ((1., 2.), (0.3, 2.), (0., 2.), (0.3, 2.)),
        }
        for (v, (goal, rate)) in [(&mut self.fold, fold), (&mut self.curl, curl), (&mut self.open, open), (&mut self.gape, gape), (&mut self.feel, feel)] {
            go(v, goal, rate);
        }
        for i in 0..3 {
            go(&mut self.tilt[i], tilt.0[i], tilt.1);
        }
        go(&mut self.pace, (speed / 1.2).min(1.), 8.);
        go(&mut self.stride, if speed > 6. { 0.25 } else { 1. }, 8.);
    }
}

/// How far it is in a bite, from 0 to 1 and back.
fn snap(t: f64) -> f64 {
    let beat = (t * 20. - LOOKS as f64) / BITES as f64;
    let part = beat.rem_euclid(1.);
    if beat > 0. && part < 0.2 { (part / 0.2 * PI).sin() } else { 0. }
}
/// How the head moves by itself, without leaving its place.
fn sway(mood: Mood, t: f64) -> f64 {
    match mood {
        Mood::Feel => (t * 1.4).sin() * 0.05 + 0.12 * smooth((t - 2.4) / 0.8) - 0.12 * smooth((t - 3.8) / 0.6),
        Mood::Hold => 0.16 * smooth(t / 1.6) + snap(t) * 0.24,
        _ => 0.,
    }
}

type Turns = Vec<(String, [f64; 3])>;

/// The legs of one ring. They go in waves, and a foot stays where it stands.
fn legs(s: f64, ring: usize, b: &Bearing, time: f64) -> Turns {
    let last = ring == RINGS;
    let (curl, reach) = if last { (b.curl * 0.3, 0.35) } else { (b.curl, 1.) };
    let out = 1. - b.fold;
    let mut turns = Vec::with_capacity(6);
    for (name, side, half) in [("leg_l", 1., 0.), ("leg_r", -1., PI)] {
        let phase = s / 1.28 * TAU + ring as f64 * 0.66 + half;
        let own = half as i32;
        let twitch = ((time * (2.1 + dice(ring, own + 4)) + dice(ring, own) * 40.).sin() - 0.93).max(0.) * 120. * out;
        let swing = phase.sin() * 23. * reach * out * b.stride;
        let lift = phase.cos().max(0.) * 17. * b.pace * out * b.stride + twitch;
        let hip = if last { [0., side * 52. * out, side * -8.] } else { [0.; 3] };
        turns.push((format!("{name}_1"), [0., side * (84. * b.fold - swing) + hip[1], side * (lift - 30. * b.fold - 34. * curl) + hip[2]]));
        turns.push((format!("{name}_2"), [0., 0., side * (70. * b.fold - 22. * curl - lift * 0.5)]));
        turns.push((format!("{name}_3"), [0., 0., side * (20. * b.fold - 26. * curl)]));
    }
    turns
}

/// The mouth, the claws and the feelers.
fn face(b: &Bearing, time: f64) -> Turns {
    let mut turns = Vec::with_capacity(18);
    for (name, side, k) in [("l", 1., 0.), ("r", -1., 1.7)] {
        let mut put = |bone: &str, turn| turns.push((format!("{bone}_{name}"), turn));
        put("lip", [0., side * 78. * b.gape, 0.]);
        put("palp", [(time * 9. + k).sin() * 9. * b.feel, side * 14. * b.gape, 0.]);
        put("hook", [0., side * (26. * b.open - 6. * b.fold), 0.]);
        put("fang", [0., side * 4. * b.open, 0.]);
        put("tip", [0., side * -8. * b.open, 0.]);
        for i in 0..4 {
            let wave = |speed: f64, lag: f64| (time * speed - f64::from(i) * lag + k * 2.3).sin();
            // At rest they lie under the body.
            let turn = if i == 0 {
                [wave(1.9, 0.) * 17. * b.feel + 176. * b.fold, side * (wave(1.3, 0.) * 15. * b.feel - 20. * b.fold), 0.]
            } else {
                [wave(3.1, 0.9) * 13. * b.feel, side * wave(2.3, 0.8) * 12. * b.feel, 0.]
            };
            turns.push((format!("feel_{name}{i}"), turn));
        }
    }
    turns
}

type Axes = [V; 3];
fn combine(a: Axes, b: Axes) -> Axes {
    b.map(|v| [0, 1, 2].map(|i| a[0][i] * v[0] + a[1][i] * v[1] + a[2][i] * v[2]))
}
/// Turns about x, then y, then z, in degrees.
fn turn([x, y, z]: V) -> Axes {
    let [(sx, cx), (sy, cy), (sz, cz)] = [x, y, z].map(|v| v.to_radians().sin_cos());
    let a = [[1., 0., 0.], [0., cx, sx], [0., -sx, cx]];
    let b = [[cy, 0., -sy], [0., 1., 0.], [sy, 0., cy]];
    let c = [[cz, sz, 0.], [-sz, cz, 0.], [0., 0., 1.]];
    combine(c, combine(b, a))
}
/// The same turn as the game wants it.
fn angles([x, y, z]: Axes) -> [f32; 3] {
    [y[2].atan2(z[2]), (-x[2]).clamp(-1., 1.).asin(), x[1].atan2(x[0])].map(|v| v as f32)
}

/// Half of the turn from a part to the one before it, as the part sees it.
fn half(part: &Stand, before: &Stand) -> [f32; 3] {
    let mean = square(part.at, mix(part.back, before.back, 0.5), mix(part.way, before.way, 0.5));
    angles([mean.left, mean.back, mean.way].map(|v| [part.left, part.back, part.way].map(|axis| dot(v, axis))))
}

struct Parts([Puppet; 3]);
impl Parts {
    fn new() -> Self {
        Self(["head", "ring", "tail"].map(|part| {
            let id = format!("scolopendra_{part}");
            Puppet::new(crate::models::all().find(|m| m.id == id).expect("a part of the scolopendra"))
        }))
    }
}

/// Everything about one part before it is drawn.
struct Piece {
    stand: Stand,
    tilt: V,
    /// The soft skin in the joint before a ring, which turns half as far as the joint.
    hinge: [f32; 3],
    turns: Turns,
    sizes: Vec<(&'static str, f64)>,
}

impl Seen {
    fn new(body: Body, now: f64) -> Self {
        let bearing = Bearing::new(body.mood);
        let head = body.run.at(now);
        let at = body.trail.at(head).at;
        Self { body, bearing, head, drawn: now, slip: Vec::new(), light: Vec::new(), fall: None, hurt: false, claw: 1., place: [at; 2], near: f64::MAX }
    }
    /// The places of the head, the rings and the tail at a time in ticks.
    fn stands(&self, now: f64, s: f64) -> Vec<Stand> {
        if let Some(fall) = &self.fall {
            return fall.stands(now);
        }
        let mut stands = self.body.trail.chain(s);
        for (stand, [at, way, back]) in stands.iter_mut().zip(&self.slip) {
            *stand = square(add(stand.at, *at, 1.), add(stand.back, *back, 1.), add(stand.way, *way, 1.));
        }
        stands
    }
    /// Takes over what the server tells. Nothing jumps to where the new trail wants it.
    fn hear(&mut self, body: Body) {
        let s = |body: &Body| body.run.at(self.drawn);
        let old = self.stands(self.drawn, s(&self.body));
        self.body = body;
        if self.fall.is_some() {
            return;
        }
        self.slip.clear();
        let new = self.stands(self.drawn, s(&self.body));
        // After a pause without drawing it is simply there.
        if old.iter().zip(&new).all(|(a, b)| long(sub(a.at, b.at)) < RING * 3.) {
            self.slip = old.iter().zip(&new).map(|(a, b)| [sub(a.at, b.at), sub(a.way, b.way), sub(a.back, b.back)]).collect();
        }
    }

    fn pieces(&mut self, now: f64) -> Vec<Piece> {
        let body = &self.body;
        let t = ((now - body.since as f64) / 20.).max(0.);
        let s = body.run.at(now) + sway(body.mood, t);
        let dt = (now - self.drawn).clamp(0., 5.) / 20.;
        if dt > 0. {
            self.bearing.step(body, t, dt, (s - self.head).abs() / dt);
            (self.head, self.drawn) = (s, now);
            let left = (-dt * GIVES).exp();
            for v in self.slip.iter_mut().flatten().flatten() {
                *v *= left;
            }
        }
        let (b, time) = (self.bearing, now / 20.);
        // At rest the mouth and the claws are drawn in, and only the black plate shows.
        let out = smooth((0.96 - b.fold) * 1.6);
        let before = self.stands(now, s);
        let whole = before.clone().into_iter().enumerate();
        whole
            .map(|(i, stand)| {
                let Some(ring) = i.checked_sub(1) else {
                    let mut sizes: Vec<_> = ["maw", "lip_l", "lip_r", "hook_l", "hook_r", "palp_l", "palp_r"].map(|name| (name, out)).into();
                    sizes.extend([("gema", 0.8), ("gemb", 0.8)]);
                    return Piece { stand, tilt: b.tilt, hinge: [0.; 3], turns: face(&b, time), sizes };
                };
                let mut sizes = Vec::new();
                if ring < RINGS {
                    // Crystals grow on it here and there, and the plates show in between. Those near the ends are small.
                    let size = (0.4 + 0.15 * ring.min(RINGS - 1 - ring) as f64).min(1.) * (0.62 + 0.45 * dice(ring, 3));
                    let here = |own: bool, size: f64| if own { size } else { 0. };
                    let grown = [
                        here(ring % 3 == 1 || dice(ring, 8) > 0.86, size),
                        here(ring % 3 == 2 || dice(ring, 5) > 0.7, size * 0.85),
                        here(ring % 3 == 0 || dice(ring, 6) > 0.6, size * 0.8),
                    ];
                    let names = [["gem_0a", "gem_0b"], ["gem_1a", "gem_1b"], ["gem_2a", "gem_2b"]];
                    sizes.extend(names.into_iter().zip(grown).flat_map(|(two, size)| two.map(|name| (name, size))));
                }
                let step = self.body.run.at(now);
                Piece { stand, tilt: [0.; 3], hinge: half(&stand, &before[ring]), turns: legs(step, ring, &b, time), sizes }
            })
            .collect()
    }
}

/// Belongs to `register_entity_renderers`.
pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(super::ID.to_owned(), Arc::new(Nothing));
}

/// The mob itself is where one can hit it, and is not seen.
struct Nothing;
impl EntityRenderer for Nothing {
    fn submit(&self, _: &EntityRenderState, _: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        Ok(())
    }
}

static PARTS: LazyLock<Parts> = LazyLock::new(Parts::new);

/// Belongs to `render_non_living_pre`. Nothing else is drawn of the entity that carries the body.
pub fn draw(event: &mut RenderNonLivingPreEvent<'_>) -> Flow {
    let id = event.entity.id;
    if event.kind != body::ID || !seen().contains_key(&id) {
        return Flow::Continue;
    }
    if let Err(error) = show(event.entity, event.draw) {
        static TOLD: Once = Once::new();
        TOLD.call_once(|| eprintln!("deepwild: the scolopendra can't be drawn: {error}"));
    }
    Flow::Cancel
}

fn show(entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
    let mut seen = seen();
    let (Some(one), Some(place)) = (seen.get_mut(&entity.id), draw.entity_transform().map(|tr| tr.position_at(entity.partial))) else {
        return Ok(());
    };
    let now = draw.game_time() as f64 + f64::from(draw.partial());
    let pieces = one.pieces(now);
    let last = pieces.len() - 1;
    let old = draw.light();
    for (i, piece) in pieces.iter().enumerate() {
        let puppet = &PARTS.0[usize::from(i > 0) + usize::from(i == last)];
        let model = puppet.model;
        let mut poses: Vec<_> = (0..model.bones.len()).map(|bone| Pose::rest(model, bone)).collect();
        let Stand { at, left, back, way } = piece.stand;
        let sides = combine([left, back, way], turn(piece.tilt));
        // The head turns in its neck and not on the ground.
        let at = add(add(at, back, MIDDLE), sides[1], -MIDDLE);
        poses[0].at = sub(at, place).map(|v| (v * 16.) as f32);
        poses[0].turn = angles(sides);
        if let Some(skin) = model.bone("skin") {
            poses[skin].turn = piece.hinge;
        }
        for (name, by) in &piece.turns {
            if let Some(bone) = model.bone(name) {
                for k in 0..3 {
                    poses[bone].turn[k] += by[k].to_radians() as f32;
                }
            }
        }
        for (name, size) in &piece.sizes {
            if let Some(bone) = model.bone(name) {
                poses[bone].size = [*size as f32; 3];
            }
        }
        if let Some([sky, block]) = one.light.get(i) {
            draw.set_light((sky * 16.) as u32 | ((block * 16.) as u32) << 8);
        }
        let skin = model.skin(crystal::HUES[usize::from(one.body.hue)]).unwrap_or(0);
        let tint = if one.hurt { HURT } else { 0xff_ffff };
        puppet.draw(draw, &poses, &model.shown(model.default_options()), skin, tint, 0.)?;
    }
    draw.set_light(old);
    Ok(())
}

fn solid(host: &dyn ClientHost, l: LevelRef, at: V) -> bool {
    let cell: Pos = at.map(|v| v.floor() as i32);
    l.block_state(host, cell)
        .and_then(|state| host.block_states().collision(state))
        .is_some_and(|shape| matches!(shape, StateCollision::Fixed(boxes) if !boxes.is_empty()))
}

/// The light at any place in the air, without steps from block to block. Rock is dark and doesn't count.
fn light(host: &dyn ClientHost, l: LevelRef, at: V) -> [f32; 2] {
    let low = at.map(|v| (v - 0.5).floor());
    let part = [0, 1, 2].map(|i| at[i] - 0.5 - low[i]);
    let (mut sum, mut all) = ([0.; 2], 0.);
    for n in 0..8 {
        let on = [0, 1, 2].map(|i| n >> i & 1);
        let cell: Pos = [0, 1, 2].map(|i| low[i] as i32 + on[i]);
        let found = [LightLayer::Sky, LightLayer::Block].map(|layer| l.brightness(host, layer, cell).unwrap_or(0));
        if found == [0; 2] {
            continue;
        }
        let share: f64 = (0..3).map(|i| if on[i] == 1 { part[i] } else { 1. - part[i] }).product();
        for (sum, level) in sum.iter_mut().zip(found) {
            *sum += f64::from(level) * share;
        }
        all += share;
    }
    sum.map(|v| (v / f64::max(all, 0.05)) as f32)
}

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    let camera = host.camera().map(|camera| camera.position);
    let level = host.local_player().and_then(|me| me.entity().level(host));
    let (Some(camera), Some(l)) = (camera, level) else { return seen().clear() };
    let Some(now) = l.game_time(host).map(|now| now as f64) else { return };
    let bodies = body::all(host);
    let mut seen = seen();
    seen.retain(|id, _| bodies.iter().any(|(other, _)| other == id));
    for (id, body) in bodies {
        let one = seen.entry(id).or_insert_with(|| Seen::new(body.clone(), now));
        if one.body != body {
            one.hear(body);
        }
        one.hurt = host.entity(one.body.mob).and_then(|mob| mob.hurt_time(host)).is_some_and(|ticks| ticks > 0);
        let stands = one.stands(now, one.body.run.at(now));
        one.place = [stands[0].at, one.place[0]];
        one.near = stands.iter().map(|stand| long(sub(stand.at, camera))).fold(f64::MAX, f64::min);
        if one.near > CLOSE {
            continue;
        }
        if one.body.mood == Mood::Die {
            one.fall.get_or_insert_with(|| Fall::new(&stands, now)).tick(now, |at| solid(host, l, at));
        }
        let fresh: Vec<_> = stands.iter().map(|stand| light(host, l, add(stand.at, stand.back, 0.45))).collect();
        if one.light.len() == fresh.len() {
            for (old, new) in one.light.iter_mut().zip(fresh) {
                *old = [0, 1].map(|i| old[i] + (new[i] - old[i]) * 0.4);
            }
        } else {
            one.light = fresh;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{body::Run, trail::{Trail, key}};
    use super::*;

    fn seen(mood: Mood) -> Seen {
        let trail = Trail::new(&(0..30).map(|x| key([f64::from(x), 70., 0.], [0., -1., 0.])).collect::<Vec<_>>());
        Seen::new(Body { mood, run: Run { from: 20., to: 26., pace: 0.1, since: 0 }, trail, ..Body::default() }, 0.)
    }

    /// Every name that the formulas turn is a bone, or the part would stay stiff without a word.
    #[test]
    fn every_bone_exists() {
        let parts = Parts::new();
        let pieces = seen(Mood::Feel).pieces(3.);
        assert_eq!(pieces.len(), RINGS + 2);
        for (i, piece) in pieces.iter().enumerate() {
            let model = parts.0[usize::from(i > 0) + usize::from(i == RINGS + 1)].model;
            assert_eq!(model.bones[0].name, "body");
            assert!((model.scale - 1.).abs() < 1e-6 && model.lift == 0.);
            let names = piece.turns.iter().map(|t| &*t.0).chain(piece.sizes.iter().map(|s| s.0));
            for name in names {
                assert!(model.bone(name).is_some(), "{} has no {name}", model.id);
            }
            for hue in crystal::HUES {
                assert!(model.skin(hue).is_some(), "{} is never {hue}", model.id);
            }
        }
    }

    #[test]
    fn a_turn_comes_back_from_its_angles() {
        let given = [20., -35., 110.];
        let back = angles(turn(given)).map(|v| f64::from(v).to_degrees());
        for i in 0..3 {
            assert!((back[i] - given[i]).abs() < 1e-3, "{back:?}");
        }
    }

    #[test]
    fn it_folds_at_rest_and_unfolds_before_it_walks() {
        let mut one = seen(Mood::Wake);
        one.bearing = Bearing::new(Mood::Rest);
        for tick in 1..=30 {
            one.pieces(f64::from(tick));
        }
        assert!(one.bearing.fold < 0.02, "{}", one.bearing.fold);
    }

    #[test]
    fn nothing_jumps_when_its_trail_changes() {
        let mut one = seen(Mood::Walk);
        one.pieces(20.);
        let before = one.stands(20., one.head);
        let mut body = one.body.clone();
        body.trail.cut(one.head);
        body.trail.extend(&[key([22., 70., 1.5], [0., -1., 0.]), key([20., 70., 4.], [0., -1., 0.])]);
        body.run = Run { from: one.head, to: body.trail.end(), pace: 0.1, since: 20 };
        one.hear(body);
        for (a, b) in before.iter().zip(one.stands(20., one.head)) {
            assert!(long(sub(a.at, b.at)) < 0.05 && dot(a.way, b.way) > 0.99, "{a:?} {b:?}");
        }
        for tick in 21..60 {
            one.pieces(f64::from(tick));
        }
        assert!(one.slip.iter().flatten().all(|v| long(*v) < 1e-3));
    }

    #[test]
    fn the_skin_of_a_joint_turns_half_as_far() {
        let stand = |deg: f64| square([0.; 3], [0., 1., 0.], [deg.to_radians().sin(), 0., deg.to_radians().cos()]);
        let [x, y, z] = half(&stand(10.), &stand(50.)).map(f32::to_degrees);
        assert!(x.abs() < 0.1 && (y - 20.).abs() < 0.1 && z.abs() < 0.1, "{x} {y} {z}");
    }

    #[test]
    fn a_bite_is_short() {
        let first = LOOKS as f64 / 20.;
        assert_eq!(snap(first - 0.1), 0.);
        assert!(snap(first + 0.11) > 0.9);
        assert_eq!(snap(first + 0.5), 0.);
    }
}
