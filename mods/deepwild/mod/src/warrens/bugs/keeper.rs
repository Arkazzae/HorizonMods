//! The keeper is the door of the mother's hall. Nobody gets past its plate, unless it takes them for a bug. Who smells of
//! dead ones makes it charge, and then its plate is out of the way for a moment.
use super::{Act, Bug, Cue, Move, Scene, flat, toward};
use crate::mobs::{Point, animate, distance};

pub static PEEK: Move = Move { clip: "peek", lasts: 48, cues: &[(2, Cue::Sound("open")), (39, Cue::Sound("close"))] };
pub static RAM: Move = Move {
    clip: "ram",
    lasts: 24,
    cues: &[
        (0, Cue::Sound("angry")),
        (9, Cue::Leap(0.8, 0.05)),
        (12, Cue::Hit { reach: 2.8, around: false, damage: 8., push: [1.1, 0.4] }),
        (13, Cue::Sound("ram")),
    ],
};
/// Ticks after a charge in which its plate hangs down.
const OPEN: i64 = 30;
/// Blocks from its gate to the middle of the room behind it, and how fast it squeezes through.
const BEHIND: f64 = 10.;
const PACE: f64 = 0.14;
/// So far it goes from its gate.
const LEASH: f64 = 16.;

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    bug.guarded = s.now >= bug.ready;
    let (home, yaw) = bug.home;
    let radians = f64::from(yaw).to_radians();
    let out = [-radians.sin(), radians.cos()];
    match bug.act {
        Act::Rest => {
            let friend = s.foes.iter().any(|foe| foe.friend && distance(foe.player.pos, bug.pos) < 5.5);
            if friend {
                s.sound(bug, "open", 1.);
                return s.go(bug, Act::Yield);
            }
            let called = s.foes.iter().any(|foe| foe.player.prey && foe.scent >= 2 && distance(foe.player.pos, bug.pos) < 14.);
            if (called || bug.hit) && s.target(bug, 14.).is_some() {
                return s.go(bug, Act::Hunt);
            }
            animate(s.h, s.e, "shut", s.now);
            if flat(bug.pos, home) > 0.05 {
                s.e.teleport_to(s.h, home, None);
            }
            s.face(bug, [home[0] + out[0], home[1], home[2] + out[1]]);
            hold(s, bug, out);
            let knocks = |far: f64| s.foes.iter().any(|foe| foe.player.prey && distance(foe.player.pos, bug.pos) < far);
            if s.now >= bug.trick && knocks(5.5) {
                s.start(bug, &PEEK);
                bug.trick = s.now + 240;
            }
        }
        // It stands behind its gate, next to the way in, until its friend has gone.
        Act::Yield => {
            let aside = [home[0] - out[0] * BEHIND - out[1] * 3.5, home[1], home[2] - out[1] * BEHIND + out[0] * 3.5];
            if s.foes.iter().any(|foe| foe.player.prey && foe.scent > 0 && distance(foe.player.pos, bug.pos) < 14.) {
                return s.go(bug, Act::Hunt);
            }
            let friend = s.foes.iter().any(|foe| foe.friend && distance(foe.player.pos, home) < 12.);
            if !friend && s.now - bug.since >= 100 {
                back(s, bug, home, out);
            } else if !squeeze(s, bug, home, out, true) && flat(bug.pos, aside) > 0.8 {
                s.walk(bug, aside, 1.);
            }
        }
        _ => {
            let near = distance(bug.pos, home) < LEASH;
            let Some((to, away)) = s.target(bug, bug.kind.far()).filter(|_| near) else {
                return back(s, bug, home, out);
            };
            if s.now < bug.ready || squeeze(s, bug, home, out, false) {
                return;
            }
            if away < 6. {
                s.face(bug, to);
                s.start(bug, &RAM);
                bug.guarded = false;
                bug.ready = s.now + RAM.lasts + OPEN;
            } else {
                s.walk(bug, to, 1.1);
            }
        }
    }
}

/// The gate is just as wide as the keeper, so it doesn't walk through by itself: it is led along the middle, in or out.
/// Says whether that is still going on.
fn squeeze(s: &mut Scene<'_>, bug: &mut Bug, home: Point, out: [f64; 2], inwards: bool) -> bool {
    let [x, z] = [home[0] - bug.pos[0], home[2] - bug.pos[2]];
    let [deep, off] = [x * out[0] + z * out[1], z * out[0] - x * out[1]];
    let gate = if inwards { -0.9..BEHIND - 0.3 } else { 0.1..BEHIND + 0.9 };
    if !gate.contains(&deep) || !(-0.8..1.3).contains(&(bug.pos[1] - home[1])) {
        return false;
    }
    s.mob.stop(s.h);
    let side = off.clamp(-PACE, PACE);
    let ahead = if off.abs() > 0.04 { 0. } else { PACE * if inwards { -1. } else { 1. } };
    let [_, fall, _] = s.e.velocity(s.h).unwrap_or_default();
    s.e.set_velocity(s.h, [out[0] * ahead - out[1] * side, fall, out[1] * ahead + out[0] * side]);
    let way = if off.abs() > 0.6 { [-out[1] * off, out[0] * off] } else { out.map(|n| if inwards { -n } else { n }) };
    s.face(bug, [bug.pos[0] + way[0], bug.pos[1], bug.pos[2] + way[1]]);
    true
}

fn back(s: &mut Scene<'_>, bug: &mut Bug, home: Point, out: [f64; 2]) {
    bug.target = None;
    if squeeze(s, bug, home, out, false) {
        return;
    }
    let gap = flat(bug.pos, home);
    if gap < 0.15 {
        s.mob.stop(s.h);
        s.sound(bug, "close", 1.);
        (bug.act, bug.since) = (Act::Rest, s.now);
    } else if gap < 2. && (bug.pos[1] - home[1]).abs() < 0.5 {
        // A path only leads to the right block.
        s.mob.stop(s.h);
        let [x, _, z] = toward([0.; 3], [home[0] - bug.pos[0], 0., home[2] - bug.pos[2]], gap.min(0.12));
        s.e.set_velocity(s.h, [x, -0.08, z]);
    } else if s.now - bug.since > 600 {
        // It could not find the way.
        s.e.teleport_to(s.h, home, None);
    } else {
        s.walk(bug, home, 1.);
    }
}

/// Pushes away whoever tries to squeeze past from outside.
fn hold(s: &mut Scene<'_>, bug: &Bug, out: [f64; 2]) {
    for foe in s.foes.iter().filter(|foe| foe.player.prey) {
        let [x, y, z]: Point = std::array::from_fn(|i| foe.player.pos[i] - bug.pos[i]);
        let front = x * out[0] + z * out[1];
        let side = (x * out[1] - z * out[0]).abs();
        if (-0.6..1.7).contains(&front) && side < 2.4 && (-1.0..2.6).contains(&y) {
            let [x, _, z] = toward([0.; 3], [out[0], 0., out[1]], 0.42);
            foe.player.who.set_velocity(s.h, [x, 0.08, z]);
        }
    }
}
