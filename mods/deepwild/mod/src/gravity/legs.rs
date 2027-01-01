//! The legs of the Ring Keeper. No clip moves them: each foot feels for a hold on the rock around with rays, and two joints
//! bend so that the leg reaches it. The server only says where the body is and which way is up for it.
use super::{
    fauna::keeper,
    field,
    ways::{Cell, V, add, cross, dot, eased, long, mix, sub, unit},
};
use crate::{
    Pos,
    mob_models::{Frame, Limbs, Pose},
    models::Model,
    place::Dice,
};
use mod_api::*;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

/// Where the legs of one side begin on the body (to the side, ahead), and the angle and length at which they reach out.
const HIPS: [[f64; 2]; 4] = [[6.5, 4.5], [7., 1.5], [7., -1.5], [6.5, -4.5]];
const SPREAD: [[f64; 2]; 4] = [[34., 29.], [70., 27.], [108., 27.], [146., 30.]];
/// Lengths of the pieces of a leg, in blocks.
const HIP: f64 = 7. / 16.;
const THIGH: f64 = 17. / 16.;
const SHIN: f64 = 20. / 16.;
const FOOT: f64 = 11.5 / 16.;
/// How far around a keeper its rock is known, and for how many ticks.
const AROUND: i32 = 6;
const WIDE: i32 = AROUND * 2 + 1;
const FRESH: u32 = 10;
/// Ticks in which the pieces find each other again.
const MENDS: f64 = 30.;

/* ------------------------------------------------------------- rock */

/// The rock around a keeper.
struct Rock {
    low: Pos,
    solid: Vec<bool>,
}
impl Rock {
    fn solid(&self, at: Pos) -> bool {
        let [x, y, z]: Pos = std::array::from_fn(|i| at[i] - self.low[i]);
        [x, y, z].iter().all(|n| (0..WIDE).contains(n)) && self.solid[((y * WIDE + z) * WIDE + x) as usize]
    }
    /// Where a ray enters rock, and the side it comes through.
    fn ray(&self, from: V, way: V, far: f64) -> Option<(V, V)> {
        let mut at: Pos = from.map(|n| n.floor() as i32);
        if self.solid(at) {
            return None;
        }
        let mut next: V = std::array::from_fn(|i| match way[i] {
            n if n > 1e-9 => (f64::from(at[i]) + 1. - from[i]) / n,
            n if n < -1e-9 => (f64::from(at[i]) - from[i]) / n,
            _ => f64::INFINITY,
        });
        loop {
            let axis = (0..3).min_by(|a, b| next[*a].total_cmp(&next[*b]))?;
            let gone = next[axis];
            if gone > far {
                return None;
            }
            at[axis] += way[axis].signum() as i32;
            next[axis] += 1. / way[axis].abs();
            if self.solid(at) {
                let mut normal = [0.; 3];
                normal[axis] = -way[axis].signum();
                return Some((add(from, way, gone), normal));
            }
        }
    }
}

/// What a keeper that is being drawn needs to know. It asks for it, and the next tick of the client brings it.
struct Asked {
    middle: Pos,
    /// Ticks since it was drawn, and since its rock was looked at.
    drawn: u32,
    looked: u32,
    rock: Option<Arc<Rock>>,
    up: V,
    pull: f64,
}
static ASKED: Mutex<Option<HashMap<u32, Asked>>> = Mutex::new(None);
fn asked() -> MutexGuard<'static, Option<HashMap<u32, Asked>>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Belongs to `client_tick_post`.
pub fn client_tick(h: &dyn ClientHost) {
    let mut asked = asked();
    let Some(asked) = asked.as_mut() else { return };
    asked.retain(|_, keeper| {
        keeper.drawn += 1;
        keeper.drawn < 100
    });
    let Some(level) = h.local_player().and_then(|me| me.entity().level(h)) else { return };
    let pull = level.game_time(h).map_or(1., field::tide);
    let mut known = HashMap::new();
    let ups = keeper::ups(h);
    for (id, keeper) in asked {
        keeper.pull = pull;
        keeper.up = ups.get(id).copied().unwrap_or(keeper.up);
        keeper.looked += 1;
        let low = keeper.middle.map(|n| n - AROUND);
        if keeper.looked < FRESH && keeper.rock.as_ref().is_some_and(|rock| rock.low == low) {
            continue;
        }
        let mut solid = Vec::with_capacity((WIDE * WIDE * WIDE) as usize);
        for (y, z, x) in (0..WIDE).flat_map(|y| (0..WIDE).flat_map(move |z| (0..WIDE).map(move |x| (y, z, x)))) {
            let state = level.block_state(h, [low[0] + x, low[1] + y, low[2] + z]);
            solid.push(state.is_some_and(|state| *known.entry(state).or_insert_with(|| keeper::cell(h, state) == Cell::Rock)));
        }
        keeper.rock = Some(Arc::new(Rock { low, solid }));
        keeper.looked = 0;
    }
}

/* ------------------------------------------------------------- bones */

/// Where a piece is and how it lies: the directions of its own axes.
#[derive(Clone, Copy)]
struct Lie {
    at: V,
    axes: [V; 3],
}
impl Lie {
    const HERE: Self = Self { at: [0.; 3], axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] };
    fn turn(&self, v: V) -> V {
        add(add(self.axes[0].map(|n| n * v[0]), self.axes[1], v[1]), self.axes[2], v[2])
    }
    fn back(&self, v: V) -> V {
        self.axes.map(|axis| dot(axis, v))
    }
    /// A piece in the frame of this one.
    fn then(&self, next: &Self) -> Self {
        Self { at: add(self.at, self.turn(next.at), 1.), axes: next.axes.map(|axis| self.turn(axis)) }
    }
    fn within(&self, outer: &Self) -> Self {
        Self { at: outer.back(sub(self.at, outer.at)), axes: self.axes.map(|axis| outer.back(axis)) }
    }
    /// From a place to another one, with its back towards `over`.
    fn along(from: V, to: V, over: V, or: V) -> Self {
        let z = unit(sub(to, from));
        let side = cross(over, z);
        let x = unit(if long(side) < 0.05 { cross(or, z) } else { side });
        Self { at: from, axes: [x, cross(z, x), z] }
    }
    fn of(pose: &Pose) -> Self {
        let [(a, b), (c, d), (e, f)] = pose.turn.map(|n| f64::from(n).sin_cos());
        let axes = [[f * d, e * d, -c], [f * c * a - e * b, e * c * a + f * b, d * a], [f * c * b + e * a, e * c * b - f * a, d * b]];
        Self { at: pose.at.map(f64::from), axes }
    }
    fn put(&self, pose: &mut Pose) {
        let [x, y, z] = self.axes;
        pose.at = self.at.map(|n| n as f32);
        pose.turn = [y[2].atan2(z[2]), (-x[2]).clamp(-1., 1.).asin(), x[1].atan2(x[0])].map(|n| n as f32);
    }
    fn mix(&self, to: &Self, by: f64) -> Self {
        let z = unit(mix(self.axes[2], to.axes[2], by));
        let x = unit(cross(mix(self.axes[1], to.axes[1], by), z));
        Self { at: mix(self.at, to.at, by), axes: [x, cross(z, x), z] }
    }
    /// Turns it around an axis through its middle.
    fn spin(&self, axis: V, angle: f64) -> Self {
        let (sin, cos) = angle.sin_cos();
        let axes = self.axes.map(|v| add(add(v.map(|n| n * cos), cross(axis, v), sin), axis, dot(axis, v) * (1. - cos)));
        Self { at: self.at, axes }
    }
}

struct Leg {
    foot: V,
    normal: V,
    from: V,
    /// 1 when it stands.
    step: f64,
    held: bool,
}
struct Hold {
    at: V,
    normal: V,
    held: bool,
}

/// A piece of a keeper that has come apart.
struct Loose {
    lie: Lie,
    speed: V,
    axis: V,
    spin: f64,
}

pub struct Legs {
    /// Bones by what they are: chest, belly, shells, jaws, and the four pieces of each leg.
    parents: Vec<Option<usize>>,
    chest: usize,
    belly: usize,
    shells: [usize; 3],
    jaws: [usize; 2],
    pieces: [[usize; 4]; 8],
    body: Option<Body>,
}
struct Body {
    at: V,
    place: V,
    up: V,
    ahead: V,
    drift: V,
    legs: [Leg; 8],
    loose: Vec<Loose>,
}

pub fn limbs(model: &'static Model) -> Option<Box<dyn Limbs>> {
    let bone = |name: &str| model.bone(name);
    let mut pieces = [[0; 4]; 8];
    for (i, leg) in pieces.iter_mut().enumerate() {
        for (piece, name) in leg.iter_mut().zip(["hip", "thigh", "shin", "foot"]) {
            *piece = bone(&format!("{name}{i}"))?;
        }
    }
    Some(Box::new(Legs {
        parents: model.bones.iter().map(|bone| bone.parent.map(usize::from)).collect(),
        chest: bone("chest")?,
        belly: bone("belly")?,
        shells: [bone("shell_up")?, bone("shell_l")?, bone("shell_r")?],
        jaws: [bone("jaw_l")?, bone("jaw_r")?],
        pieces,
        body: None,
    }))
}

fn sided(leg: usize) -> f64 {
    if leg < 4 { 1. } else { -1. }
}
/// Legs of one turn move while those of the other stand.
fn turn_of(leg: usize) -> usize {
    (if leg < 4 { leg } else { leg + 1 }) % 2
}

impl Body {
    fn side(&self) -> V {
        unit(cross(self.up, self.ahead))
    }
    fn hip(&self, leg: usize) -> V {
        let [x, z] = HIPS[leg % 4];
        add(add(self.at, self.side(), sided(leg) * x / 16.), self.ahead, z / 16.)
    }
    /// Where a foot wants to be: on a wall in front of it, on the ground, or around an edge.
    fn reach(&self, rock: &Rock, leg: usize) -> Hold {
        let [angle, far] = SPREAD[leg % 4];
        let (sin, cos) = angle.to_radians().sin_cos();
        let far = far / 16.;
        let hip = self.hip(leg);
        let out = unit(add(self.side().map(|n| n * sided(leg) * sin), self.ahead, cos));
        let hold = |(at, normal): (V, V)| Hold { at, normal, held: true };
        if let Some((at, normal)) = rock.ray(hip, out, far) {
            return Hold { at: add(at, self.up, 0.1), normal, held: true };
        }
        let down = self.up.map(|n| -n);
        let back = out.map(|n| -n);
        let tip = |far: f64| add(add(hip, out, far), self.drift, 0.16);
        // On something narrow it holds on to what is closer.
        let closer = [1., 0.66, 0.33].into_iter().find_map(|part| {
            let (far, tip) = (far * part, tip(far * part));
            rock.ray(add(tip, self.up, 0.3), down, 2.5).or_else(|| rock.ray(add(tip, down, 1.45), back, far + 0.3))
        });
        closer.map_or_else(|| Hold { at: add(add(tip(far), down, 0.75), out, -0.3), normal: self.up, held: false }, hold)
    }
    fn new(at: V, place: V, up: V, rock: &Rock) -> Self {
        let other = if up[1].abs() > 0.5 { [1., 0., 0.] } else { [0., 1., 0.] };
        let legs = std::array::from_fn(|_| Leg { foot: at, normal: up, from: at, step: 1., held: true });
        let mut body = Self { at, place, up, ahead: unit(cross(up, other)), drift: [0.; 3], legs, loose: Vec::new() };
        for i in 0..8 {
            let Hold { at, normal, held } = body.reach(rock, i);
            body.legs[i] = Leg { foot: at, normal, from: at, step: 1., held };
        }
        body
    }
    fn walk(&mut self, rock: &Rock, at: V, up: V, prey: Option<V>, dt: f64, now: f64, angry: bool) {
        let moved = sub(at, self.place);
        self.place = at;
        self.drift = mix(self.drift, moved.map(|n| n / dt.max(0.001)), eased(dt, 8.));
        // The body hangs between its legs: it leans to where they stand.
        let feet: [f64; 8] = std::array::from_fn(|i| dot(sub(self.legs[i].foot, at), up) + keeper::HIGH);
        let level = feet.iter().map(|n| n.clamp(-0.5, 0.7)).sum::<f64>() / 8.;
        let lean = (feet[..4].iter().sum::<f64>() - feet[4..].iter().sum::<f64>()) / 8.;
        let high = level * 0.45 + 0.03 * (now * 1.9).sin() - if angry { 0.1 } else { 0. };
        self.at = mix(add(self.at, moved, 1.), add(at, up, high), eased(dt, 9.));
        let tilt = -lean.clamp(-0.4, 0.4) * 0.5;
        self.up = unit(mix(self.up, add(up, self.side(), tilt), eased(dt, 7.)));
        let flat = |v: V| add(v, self.up, -dot(v, self.up));
        let go = flat(self.drift);
        let look = prey.map(|prey| flat(sub(prey, self.at)));
        let way = look.filter(|look| long(*look) > 0.5).or((long(go) > 0.35).then_some(go));
        let ahead = way.map_or(self.ahead, |way| mix(self.ahead, unit(way), eased(dt, 5.)));
        // Somebody who turns right around has to begin somewhere.
        let ahead = if long(flat(ahead)) < 0.1 { add(self.ahead, self.side(), 0.3) } else { ahead };
        self.ahead = unit(flat(ahead));
        let speed = long(self.drift);
        for i in 0..8 {
            let want = self.reach(rock, i);
            let off = long(sub(self.legs[i].foot, want.at));
            if self.legs[i].step >= 1. {
                let others = (0..8).any(|j| turn_of(j) != turn_of(i) && self.legs[j].step < 0.75);
                let beside = [i.wrapping_sub(1), i + 1].into_iter().any(|j| j / 4 == i / 4 && self.legs.get(j).is_some_and(|leg| leg.step < 0.8));
                let leg = &mut self.legs[i];
                if off > 0.5 && !others && !beside || off > 1.25 || !leg.held && want.held {
                    (leg.step, leg.from) = (0., leg.foot);
                } else if !want.held {
                    leg.foot = mix(leg.foot, want.at, eased(dt, 6.));
                    leg.held = false;
                }
            }
            let up = self.up;
            let leg = &mut self.legs[i];
            if leg.step < 1. {
                leg.step = (leg.step + dt / (0.24 - speed * 0.022).max(0.11)).min(1.);
                (leg.normal, leg.held) = (want.normal, want.held);
                let t = leg.step * leg.step * (3. - 2. * leg.step);
                leg.foot = add(mix(leg.from, want.at, t), up, (std::f64::consts::PI * leg.step).sin() * 0.42);
            }
        }
    }
    fn chest(&self) -> Lie {
        Lie { at: self.at, axes: [self.side(), self.up, self.ahead] }
    }
    /// The four pieces of a leg. `raised` and `blow` lift the front ones and bring them down.
    fn leg(&self, i: usize, raised: Option<f64>, now: f64) -> [Lie; 4] {
        let hip = self.hip(i);
        let (up, ahead) = (self.up, self.ahead);
        let mut foot = self.legs[i].foot;
        if let (0, Some(blow)) = (i % 4, raised) {
            let high = 1.15 - blow * 1.5 + 0.1 * (now * 7. + i as f64).sin();
            foot = add(add(add(hip, ahead, 1.1 + blow * 0.9), up, high), self.side(), sided(i) * (0.5 - blow * 0.3));
        }
        let way = sub(foot, hip);
        let out = unit(add(way, up, -dot(way, up)));
        let ankle = add(foot, unit(add(add(up.map(|n| n * 0.55), self.legs[i].normal, 0.5), out, -0.3)), FOOT);
        let root = add(hip, unit(add(out, up, 0.35)), HIP);
        let way = sub(ankle, root);
        let far = long(way);
        let knee = if far >= THIGH + SHIN - 0.01 {
            add(root, way, THIGH / (THIGH + SHIN))
        } else {
            let x = (far * far + THIGH * THIGH - SHIN * SHIN) / (2. * far.max(0.01));
            let z = unit(way);
            let pole = unit(add(up, z, -dot(up, z)));
            add(add(root, z, x), pole, (THIGH * THIGH - x * x).max(0.).sqrt())
        };
        [
            Lie::along(hip, root, up, ahead),
            Lie::along(root, knee, up, ahead),
            Lie::along(knee, ankle, add(up, out, 0.4), ahead),
            Lie::along(ankle, foot, out, ahead),
        ]
    }
    /// What held it together lets go.
    fn shatter(&mut self, whole: &[Lie], id: u32) {
        let mut dice = Dice(u64::from(id));
        let mut any = || std::array::from_fn(|_| dice.unit() - 0.5);
        let middle = self.at;
        self.loose = whole
            .iter()
            .map(|lie| {
                let [a, b, _]: V = any();
                let speed = add(unit(sub(lie.at, middle)).map(|n| n * (0.95 + a * 0.9)), [0., 0.3, 0.], 1.);
                Loose { lie: *lie, speed, axis: unit(any()), spin: (b + 0.2) * 1.6 }
            })
            .collect();
    }
    fn fall(&mut self, rock: &Rock, pull: f64, dt: f64) {
        for piece in &mut self.loose {
            piece.speed[1] -= pull * 2.6 * dt;
            piece.speed = piece.speed.map(|n| n * (-dt * 0.35).exp());
            for i in 0..3 {
                let mut to = piece.lie.at;
                to[i] += piece.speed[i] * dt;
                let mut probe = to;
                probe[i] += piece.speed[i].signum() * 0.12;
                if rock.solid(probe.map(|n| n.floor() as i32)) {
                    piece.speed[i] *= -0.3;
                    piece.spin *= 0.7;
                    if i == 1 && pull.abs() > 0.3 {
                        piece.speed = [piece.speed[0] * 0.8, piece.speed[1], piece.speed[2] * 0.8];
                    }
                } else {
                    piece.lie.at = to;
                }
            }
            piece.lie = piece.lie.spin(piece.axis, piece.spin * dt);
        }
    }
}

impl Legs {
    /// Every bone in the frame of the world, from how each one lies in its parent.
    fn whole(&self, poses: &[Pose], model: &Lie) -> Vec<Lie> {
        let mut all: Vec<Lie> = Vec::with_capacity(poses.len());
        for (pose, parent) in poses.iter().zip(&self.parents) {
            let mut own = Lie::of(pose);
            own.at = own.at.map(|n| n / 16.);
            all.push(parent.map_or(model, |parent| &all[parent]).then(&own));
        }
        all
    }
    fn write(&self, all: &[Lie], model: &Lie, poses: &mut [Pose]) {
        for (i, pose) in poses.iter_mut().enumerate() {
            let mut own = all[i].within(self.parents[i].map_or(model, |parent| &all[parent]));
            own.at = own.at.map(|n| n * 16.);
            own.put(pose);
        }
    }
}

impl Limbs for Legs {
    fn place(&mut self, frame: &Frame<'_>, poses: &mut [Pose]) {
        let Some(place) = frame.place else { return };
        let middle = add(place, [0., keeper::MIDDLE, 0.], 1.);
        let (rock, up, pull) = {
            let mut asked = asked();
            let keeper = asked.get_or_insert_default().entry(frame.id).or_insert_with(|| Asked {
                middle: [0; 3],
                drawn: 0,
                looked: FRESH,
                rock: None,
                up: [0., 1., 0.],
                pull: 1.,
            });
            keeper.drawn = 0;
            keeper.middle = middle.map(|n| n.floor() as i32);
            (keeper.rock.clone(), keeper.up, keeper.pull)
        };
        // For one tick nobody knows where it stands.
        let Some(rock) = rock else {
            for pose in poses {
                pose.size = [0.; 3];
            }
            return;
        };
        let (sin, cos) = f64::from(frame.yaw).to_radians().sin_cos();
        let model = Lie { at: place, axes: [[cos, 0., sin], [0., 1., 0.], [-sin, 0., cos]] };
        let dt = (f64::from(frame.dt) / 20.).min(0.25);
        let now = f64::from(frame.now) / 20.;
        let angry = frame.prey.is_some();
        let prey = frame.prey.map(|at| model.then(&Lie { at: at.map(|n| f64::from(n) / 16.), ..Lie::HERE }).at);
        if self.body.as_ref().is_none_or(|body| long(sub(body.place, middle)) > 8.) {
            self.body = Some(Body::new(middle, middle, up, &rock));
        }
        let Some(mut body) = self.body.take() else { return };
        let broken = matches!(frame.clip, "broken" | "die");
        if body.loose.is_empty() || !broken {
            body.walk(&rock, middle, up, prey, dt, now, angry);
        }

        // The back of the body lags behind, its shells breathe and its jaws work.
        let [aside, over, _] = body.chest().back(body.drift);
        let sway = |v: f64| (v * 7.).clamp(-14., 14.);
        let belly = [sway(over) + 3. * (now * 1.9 + 1.).sin() - if angry { 12. } else { 4. }, sway(-aside)];
        let mut nudge = |bone: usize, by: V, turn: [f64; 2]| {
            let pose: &mut Pose = &mut poses[bone];
            pose.at = std::array::from_fn(|i| pose.at[i] + by[i] as f32);
            pose.turn[0] += turn[0].to_radians() as f32;
            pose.turn[1] += turn[1].to_radians() as f32;
        };
        nudge(self.belly, [0., 0.4 * (now * 1.9).sin(), 0.], belly);
        nudge(self.shells[0], [0., 0.5 + 0.5 * (now * 2.2).sin(), 0.], [0.; 2]);
        let gape = if angry { 14. + 10. * (now * 16.).sin() } else { 4. + 4. * (now * 2.6).sin() };
        for (i, s) in [(0, 1.), (1, -1.)] {
            nudge(self.shells[i + 1], [s * (0.4 + 0.5 * (now * 2.2 + 1.).sin()), 0., 0.], [0.; 2]);
            nudge(self.jaws[i], [0.; 3], [0., s * gape]);
        }
        let to_model = |lie: &Lie, pose: &mut Pose| {
            let mut own = lie.within(&model);
            own.at = own.at.map(|n| n * 16.);
            own.put(pose);
        };
        to_model(&body.chest(), &mut poses[self.chest]);
        let blow = if frame.clip == "strike" { (std::f64::consts::PI * (f64::from(frame.age) / 8.).min(1.)).sin() } else { 0. };
        let raised = (angry && (long(body.drift) < 0.6 || blow > 0.)).then_some(blow);
        for (i, bones) in self.pieces.iter().enumerate() {
            for (bone, lie) in bones.iter().zip(body.leg(i, raised, now)) {
                to_model(&lie, &mut poses[*bone]);
            }
        }

        if broken || !body.loose.is_empty() {
            let whole = self.whole(poses, &model);
            if body.loose.is_empty() {
                body.shatter(&whole, frame.id);
            }
            let t = if broken { 0. } else { (f64::from(frame.age) / MENDS).min(1.) };
            if broken {
                // Few frames a second shouldn't throw pieces through the rock.
                let steps = (dt / 0.05).ceil().max(1.);
                (0..steps as u32).for_each(|_| body.fall(&rock, pull, dt / steps));
            }
            if t >= 1. || !broken && frame.clip != "mend" {
                body.loose.clear();
            } else {
                let t = t * t * (3. - 2. * t);
                let all: Vec<_> = body.loose.iter().zip(&whole).map(|(piece, whole)| piece.lie.mix(whole, t)).collect();
                self.write(&all, &model, poses);
            }
        }
        self.body = Some(body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor below y = 0 and a wall from x = 3 on.
    fn rock() -> Rock {
        let low = [-AROUND; 3];
        let cells = (0..WIDE).flat_map(|y| (0..WIDE).flat_map(move |_| (0..WIDE).map(move |x| (x, y))));
        Rock { low, solid: cells.map(|(x, y)| y - AROUND < 0 || x - AROUND >= 3).collect() }
    }
    fn near(a: V, b: V) -> bool {
        long(sub(a, b)) < 1e-4
    }

    #[test]
    fn rays_stop_at_rock() {
        let rock = rock();
        let (at, normal) = rock.ray([0.5, 2.5, 0.5], [0., -1., 0.], 5.).unwrap();
        assert!(near(at, [0.5, 0., 0.5]) && normal == [0., 1., 0.]);
        let (at, normal) = rock.ray([0.5, 2.5, 0.5], [1., 0., 0.], 5.).unwrap();
        assert!(near(at, [3., 2.5, 0.5]) && normal == [-1., 0., 0.]);
        assert!(rock.ray([0.5, 2.5, 0.5], [0., -1., 0.], 2.).is_none());
    }

    #[test]
    fn a_lie_survives_the_way_into_a_pose_and_back() {
        let mut pose = Pose { at: [1., 2., 3.], turn: [0.4, -0.7, 2.1], size: [1.; 3] };
        let lie = Lie::of(&pose);
        assert!(near(cross(lie.axes[0], lie.axes[1]), lie.axes[2]));
        lie.put(&mut pose);
        assert!([0.4, -0.7, 2.1].iter().zip(pose.turn).all(|(a, b): (&f32, f32)| (a - b).abs() < 1e-5));
        let outer = lie.spin(unit([1., 2., 0.5]), 0.8);
        let back = outer.then(&lie.within(&outer));
        assert!(near(back.at, lie.at) && (0..3).all(|i| near(back.axes[i], lie.axes[i])));
    }

    #[test]
    fn feet_stand_on_the_rock_while_it_walks() {
        let rock = rock();
        let up = [0., 1., 0.];
        let at = |t: f64| [-3. + t * 1.5, keeper::HIGH, 0.5];
        let mut body = Body::new(at(0.), at(0.), up, &rock);
        let mut most = 0;
        for i in 1..120 {
            let now = f64::from(i) / 60.;
            body.walk(&rock, at(now), up, None, 1. / 60., now, false);
            let standing: Vec<_> = body.legs.iter().filter(|leg| leg.step >= 1.).collect();
            // First it turns to where it goes. The last quarter of a step is when the other legs may set off.
            if i > 60 {
                most = most.max(body.legs.iter().filter(|leg| leg.step < 0.75).count());
            }
            assert!(standing.iter().all(|leg| leg.foot[1].abs() < 1e-6 || (leg.foot[0] - 3.).abs() < 1e-6), "a foot hangs in the air");
            for i in 0..8 {
                let [hip, thigh, shin, foot] = body.leg(i, None, now);
                assert!((long(sub(thigh.at, hip.at)) - HIP).abs() < 1e-6 && (long(sub(foot.at, shin.at)) - SHIN).abs() < 0.9);
            }
        }
        assert!((1..=5).contains(&most), "{most} legs in the air at once");
        // It looks where it goes.
        assert!(body.ahead[0] > 0.9);
    }
}
