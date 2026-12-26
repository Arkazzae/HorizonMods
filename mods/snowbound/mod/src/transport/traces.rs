//! Verlet chains in sled space. Endpoints are fixed to harnesses, loose links have inertia.
//! Integrate once per game tick, even when both player cameras submit the layer.
use super::{parked, team};
use crate::physics::{
    TICK, Vehicle,
    maths::{Vec3, add, length, scale, sub, unit},
};
use mod_api::BlockEntityDrawContext;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};

fn mix(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    add(a, scale(sub(b, a), t))
}

// Displacements from the unposed harness anchors, in blocks. Use the same bones
// and clip time as the rendered animal, including the stagger between dogs.
#[derive(Default)]
pub(crate) struct Anchors([[Vec3; 2]; team::DOGS]);

impl Anchors {
    pub fn attach(&mut self, animal: &str, index: usize, poses: &[crate::mob_models::Pose]) {
        let Some(model) = crate::models::Model::find(animal) else {
            return;
        };
        let moved = |name: &str, point: [f32; 3]| {
            let mut i = model.bone(name).expect("harness bone");
            let mut p = [0, 1, 2].map(|j| point[j] - model.bones[i].pivot[j]);
            loop {
                let pose = poses[i];
                p = [0, 1, 2].map(|j| p[j] * pose.size[j]);
                for axis in 0..3 {
                    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                    let (s, c) = pose.turn[axis].sin_cos();
                    (p[u], p[v]) = (c * p[u] - s * p[v], s * p[u] + c * p[v]);
                }
                p = [0, 1, 2].map(|j| p[j] + pose.at[j]);
                let Some(parent) = model.bones[i].parent else {
                    break;
                };
                i = usize::from(parent);
            }
            [0, 1, 2].map(|j| f64::from(p[j] * model.scale - point[j]) / 16.)
        };
        if animal == "husky" {
            self.0[index] = [moved("body", [0., 15., -6.8]), moved("neck", [0., 13., 7.])];
        } else {
            for (i, x) in [-1., 1.].into_iter().enumerate() {
                self.0[i] = [
                    moved("body", [x * 7., 18.4, 8.]),
                    moved("head", [x * 2.6, 31.4, 12.]),
                ];
            }
        }
    }
}

/// The baked reins belong to the free gallop. Connect the hands to the actual posed bridle.
pub(super) fn reins(ctx: &mut dyn BlockEntityDrawContext, poses: &[crate::mob_models::Pose]) {
    ctx.set_shade(false);
    let mut anchors = Anchors::default();
    anchors.attach("reindeer", 0, poses);
    for (i, x) in [-1., 1.].into_iter().enumerate() {
        let hand = scale([5.6 * x, 28.5, 6.5], 1. / 16.);
        let bit = add(scale([2.6 * x, 31.4, 12.], 1. / 16.), anchors.0[i][1]);
        strap(ctx, 6, |j| {
            let t = j as f64 / 6.;
            let mut b = mix(hand, bit, t);
            b[1] -= 0.26 * t * (1. - t);
            b
        });
    }
    ctx.set_shade(true);
}

type Ring = [Vec3; 4];

fn rectangle(center: Vec3, u: Vec3, v: Vec3) -> Ring {
    let a = sub(center, v);
    let b = add(center, v);
    [sub(a, u), add(a, u), add(b, u), sub(b, u)]
}

// Adjacent faces share their exact vertices. A second reversed quad in the
// same plane would compete for depth with the first under directional lighting.
fn join(ctx: &mut dyn BlockEntityDrawContext, a: Ring, b: Ring, colors: [u32; 2]) {
    for i in 0..4 {
        let j = (i + 1) % 4;
        let pts = [a[i], a[j], b[j], b[i]].map(|p| p.map(|v| v as f32));
        // A small, flat swatch avoids squeezing the iron block's border into a pixel.
        if !ctx.quad("block/iron_block", pts, [7., 7., 9., 9.], colors[i % 2]) {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| eprintln!("snowbound: missing link texture"));
        }
    }
}

fn frame(d: Vec3) -> (Vec3, Vec3) {
    let side = if d[0].hypot(d[2]) < 1e-8 {
        [1., 0., 0.]
    } else {
        unit([d[2], 0., -d[0]])
    };
    let up = unit([
        d[1] * side[2],
        d[2] * side[0] - d[0] * side[2],
        -d[1] * side[0],
    ]);
    (side, up)
}

// Each bend has just one cross-section, shared by both segments of the strap.
fn strap(ctx: &mut dyn BlockEntityDrawContext, n: usize, point: impl Fn(usize) -> Vec3) {
    let section = |i: usize| {
        let (side, up) = frame(sub(point((i + 1).min(n)), point(i.saturating_sub(1))));
        rectangle(point(i), scale(side, 0.024), scale(up, 0.019))
    };
    let mut a = section(0);
    for i in 1..=n {
        let b = section(i);
        join(ctx, a, b, [0x764126, 0x673820]);
        a = b;
    }
}

// One hollow rectangular link, with no overlapping rails or open corners.
fn link(ctx: &mut dyn BlockEntityDrawContext, a: Vec3, b: Vec3, upright: bool) {
    let d = sub(b, a);
    let (side, up) = frame(d);
    let (across, normal) = if upright {
        (up, scale(side, -1.))
    } else {
        (side, up)
    };
    let half = (length(d) * 0.5 + 0.020).max(0.047);
    let rim = |sign: f64, inset: f64| {
        let center = add(mix(a, b, 0.5), scale(normal, sign * 0.018));
        rectangle(
            center,
            scale(unit(d), half - inset),
            scale(across, 0.064 - inset),
        )
    };
    let outer = [-1., 1.].map(|s| rim(s, 0.));
    let inner = [-1., 1.].map(|s| rim(s, 0.036));
    join(ctx, outer[0], outer[1], [0x455164; 2]);
    join(ctx, outer[1], inner[1], [0x566174; 2]);
    join(ctx, inner[1], inner[0], [0x3f495a; 2]);
    join(ctx, inner[0], outer[0], [0x566174; 2]);
}

struct Line {
    nodes: Vec<Vec3>,
    previous: Vec<Vec3>,
    before: Vec<Vec3>,
    iron: bool,
}
impl Line {
    fn new(a: Vec3, b: Vec3, n: usize, iron: bool) -> Self {
        let nodes: Vec<_> = (0..=n).map(|i| mix(a, b, i as f64 / n as f64)).collect();
        Self {
            previous: nodes.clone(),
            before: nodes.clone(),
            nodes,
            iron,
        }
    }
    fn step(&mut self, a: Vec3, b: Vec3, slack: f64, force: Vec3) {
        self.before.clone_from(&self.nodes);
        let p = &mut self.nodes;
        let n = p.len() - 1;
        let link = (length(sub(b, a)) + slack) / n as f64;
        p[0] = a;
        p[n] = b;
        let impulse = scale(force, (TICK / 5.).powi(2));
        for _ in 0..5 {
            for (cur, prev) in p[1..n].iter_mut().zip(&mut self.previous[1..n]) {
                let v = scale(sub(*cur, *prev), 0.966);
                *prev = *cur;
                *cur = add(add(*cur, v), impulse);
            }
            for round in 0..12 {
                for k in 1..=n {
                    let i = if round % 2 == 0 { k } else { n + 1 - k };
                    let d = sub(p[i], p[i - 1]);
                    let r = length(d);
                    if r <= link {
                        continue;
                    }
                    let adjust =
                        scale(d, (1. - link / r) * if i == 1 || i == n { 1. } else { 0.5 });
                    if i > 1 {
                        p[i - 1] = add(p[i - 1], adjust);
                    }
                    if i < n {
                        p[i] = sub(p[i], adjust);
                    }
                }
            }
            for joint in &mut p[1..n] {
                joint[1] = joint[1].max(0.055);
            }
        }
    }
    fn render(&self, ctx: &mut dyn BlockEntityDrawContext, t: f64, offset: Vec3) {
        let n = self.nodes.len() - 1;
        let point = |i: usize| {
            add(
                mix(self.before[i], self.nodes[i], t),
                scale(offset, i as f64 / n as f64),
            )
        };
        if self.iron {
            for i in 1..=n {
                link(ctx, point(i - 1), point(i), i % 2 == 1);
            }
        } else {
            strap(ctx, n, point);
        }
    }
}

#[derive(Default)]
struct Rig {
    tick: Option<i64>,
    lines: Vec<Line>,
    speed: f64,
    resting: u32,
}
impl Rig {
    const SETTLED: u32 = 33;

    fn settle(&mut self) {
        self.resting = Self::SETTLED;
        for line in &mut self.lines {
            line.before.clone_from(&line.nodes);
            line.previous.clone_from(&line.nodes);
        }
    }

    fn update(&mut self, tick: i64, count: i8, speed: f64, turn: f64, driven: bool) {
        if self.tick == Some(tick) {
            return;
        }
        let skipped = self.tick.map_or(10, |t| tick.saturating_sub(t));
        if !(1..=5).contains(&skipped) {
            self.lines.clear();
            self.speed = speed;
        }
        // Residual constraint error otherwise shimmers indefinitely at rest.
        self.resting = if speed.abs() < 0.01 && self.speed.abs() < 0.01 && !self.lines.is_empty() {
            self.resting.saturating_add(1)
        } else {
            0
        };
        if self.resting >= Self::SETTLED {
            self.tick = Some(tick);
            if self.resting == Self::SETTLED {
                self.settle();
            }
            return;
        }
        let parked = self.lines.is_empty() && speed.abs() < 0.01;
        let accel = ((speed - self.speed) / TICK).clamp(-18., 18.);
        let steps = if self.lines.is_empty() { 10 } else { skipped };
        for _ in 0..steps {
            let force = [-turn * speed, -20., -accel];
            let slack = 0.012 + 0.128 * (1. - speed.abs() / 8.).clamp(0., 1.);
            let mut index = 0;
            let mut trace = |a: Vec3, b: Vec3, n: usize, iron: bool| {
                if index == self.lines.len() {
                    self.lines.push(Line::new(a, b, n, iron));
                }
                let line = &mut self.lines[index];
                index += 1;
                line.step(a, b, slack * if iron { 1. } else { 0.44 }, force);
            };
            let deer = count < 0;
            let vehicle = if deer {
                Vehicle::ReindeerSleigh
            } else {
                Vehicle::DogSled
            };
            let ahead = parked::ahead(vehicle);
            let px = |x, y, z| scale([x, y, z], 1. / 16.);
            if deer {
                let z = ahead * 16. + team::places(vehicle)[0][1];
                for x in [-1., 1.] {
                    trace(px(x * 7., 8., 17.4), px(x * 7., 18.4, z + 8.), 16, true);
                    if driven {
                        trace(px(x * 5.8, 12., 0.4), px(x * 2.6, 31.4, z + 12.), 10, false);
                    }
                }
            } else {
                if driven {
                    for x in [-1., 1.] {
                        trace(px(x * 5.8, 12., 0.4), px(x * 2., 8., 19.), 10, false);
                    }
                }
                if count > 0 {
                    let lead = if count > 2 { 33. } else { 8. };
                    trace(px(0., 7.4, 19.), px(0., 9., ahead * 16. + lead), 16, true);
                    let spine = self.lines[index - 1].nodes.clone();
                    for &[x, z] in team::PLACES.iter().take(count as usize) {
                        for (y, dz, hook) in [
                            (15., -6.8, z - 13.),
                            (13., 7., if z > 20. { z } else { z + 5. }),
                        ] {
                            let j = (((hook + 15.) * 16. / (lead + 15.)).round() as usize).min(16);
                            let (a, b) = (spine[j], px(x, y, z + dz + ahead * 16.));
                            if index == self.lines.len() {
                                self.lines.push(Line::new(a, b, 5, false));
                            }
                            self.lines[index].step(a, b, slack * 0.44, force);
                            index += 1;
                        }
                    }
                }
            }
        }
        // A freshly visible parked team has already been standing here.
        // Do not play the solver's initial settling oscillations on screen.
        if parked {
            self.settle();
        }
        self.tick = Some(tick);
        self.speed = speed;
    }
}
// The key changes when hitching, mounting or dismounting, since these change the topology.
type Key = (u32, i8, bool);
static RIGS: LazyLock<Mutex<HashMap<Key, Rig>>> = LazyLock::new(Mutex::default);
pub(crate) fn draw(
    ctx: &mut dyn BlockEntityDrawContext,
    id: u32,
    count: i8,
    speed: f32,
    turn: f32,
    anchors: Option<&Anchors>,
) {
    let driven = anchors.is_some();
    if count == 0 && !driven {
        return;
    }
    let tick = ctx.game_time();
    let mut rigs = RIGS.lock().unwrap();
    rigs.retain(|_, r| r.tick.is_some_and(|t| tick.abs_diff(t) < 40));
    let rig = rigs.entry((id, count, driven)).or_default();
    rig.update(tick, count, speed.into(), turn.into(), driven);
    let partial = f64::from(ctx.partial());
    ctx.set_shade(false);
    for (i, line) in rig.lines.iter().enumerate() {
        // Deer have a chain and a rein per side. Dog branches follow two reins and one central chain.
        let branch = if count < 0 { Some(i) } else { i.checked_sub(3) };
        let offset = anchors
            .zip(branch)
            .map_or([0.; 3], |(a, j)| a.0[j / 2][j % 2]);
        line.render(ctx, partial, offset);
    }
    ctx.set_shade(true);
}
#[test]
fn taut_under_load_and_pinned_on_turns() {
    for count in [-1, 1, 2, 3, 4] {
        let mut rig = Rig::default();
        for tick in 0..100 {
            rig.update(tick, count, 0., 0., false);
        }
        let mid = rig.lines[0].nodes[8];
        let start = rig.lines[0].nodes[0];
        for tick in 100..180 {
            rig.update(tick, count, 13., 1., false);
        }
        assert!(rig.lines[0].nodes[8][1] > mid[1]);
        assert_eq!(rig.lines[0].nodes[0], start);
        for line in &rig.lines {
            assert!(line.nodes.iter().all(|p| p[1] > 0. && length(*p) < 6.));
        }
    }
}

#[test]
fn reins_and_branches_keep_their_ends_between_frames() {
    for (count, lines) in [(-1, 4), (0, 2), (4, 11)] {
        let mut rig = Rig::default();
        rig.update(100, count, 12., 1., true);
        assert_eq!(rig.lines.len(), lines);
        let before = rig.lines[0].nodes.clone();
        rig.update(100, count, 0., 0., true);
        assert_eq!(rig.lines[0].nodes, before);
        rig.update(101, count, 0., 0., true);
        assert_eq!(rig.lines[0].before, before);
        assert_eq!(rig.lines[0].nodes.first(), before.first());
        assert_eq!(rig.lines[0].nodes.last(), before.last());
        rig.update(1, count, 0., 0., true);
        assert_eq!(rig.lines.len(), lines);
    }
}

#[test]
fn parked_links_stop_moving_and_wake_up_on_departure() {
    for count in [-1, 4] {
        let mut rig = Rig::default();
        for tick in 0..50 {
            rig.update(tick, count, 0., 0., false);
        }
        let parked = rig.lines[0].nodes.clone();
        for tick in 50..90 {
            rig.update(tick, count, 0., 0., false);
            assert_eq!(rig.lines[0].before, parked);
            assert_eq!(rig.lines[0].nodes, parked);
        }
        rig.update(90, count, 8., 1., false);
        assert_ne!(rig.lines[0].nodes, parked);
    }
}

#[test]
fn parked_harness_is_still_on_first_view_and_after_culling() {
    for count in [-1, 1, 2, 3, 4] {
        let mut rig = Rig::default();
        for tick in [1, 2, 3, 40, 41] {
            rig.update(tick, count, 0., 0., false);
            for line in &rig.lines {
                assert_eq!(line.before, line.nodes);
                assert_eq!(line.previous, line.nodes);
            }
        }
    }
}
