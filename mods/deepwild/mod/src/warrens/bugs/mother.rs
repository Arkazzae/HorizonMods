//! The Brood Mother sleeps on her sack of eggs in the middle of the hall. Only a hit or somebody who reeks of her dead
//! brood wakes her.
use super::{Act, Bug, Cue, Move, Scene, ahead, flat};
use crate::mobs::{Point, animate, distance};
use mod_api::LivingRef;

pub static WAKE: Move = Move {
    clip: "wake",
    lasts: 72,
    cues: &[(8, Cue::Sound("wake")), (34, Cue::Sound("roar")), (36, Cue::Roar)],
};
pub static REAP: Move = Move {
    clip: "reap",
    lasts: 30,
    cues: &[(4, Cue::Sound("angry")), (13, Cue::Sound("reap")), (15, Cue::Hit { reach: 6., around: false, damage: 12., push: [0.8, 0.35] })],
};
pub static SLAM: Move = Move {
    clip: "slam",
    lasts: 36,
    cues: &[(3, Cue::Sound("angry")), (18, Cue::Sound("slam")), (18, Cue::Quake { reach: 10., damage: 8. })],
};
pub static LAY: Move = Move { clip: "lay", lasts: 40, cues: &[(10, Cue::Sound("lay")), (28, Cue::Lay)] };
// The same eased angles that mother.mjs uses to keep each supporting tripod planted.
include!("mother_turn.rs");
pub static LEFT: Move = Move { clip: "turn_left", lasts: TURN.len() as i64 - 1, cues: &[] };
pub static RIGHT: Move = Move { clip: "turn_right", ..LEFT };
/// She goes back to sleep when nobody has been in sight for so long, and heals so much of herself in every step then.
const TIRES: i64 = 300;
const HEALS: f32 = 0.4;
const LEASH: f64 = 26.;

pub(super) fn heading(doing: &Move, start: f32, age: i64) -> f32 {
    let turn = TURN[age.clamp(0, LEFT.lasts) as usize];
    match doing.clip {
        "turn_left" => start - turn,
        "turn_right" => start + turn,
        _ => start,
    }
}

pub(super) fn pose(s: &mut Scene<'_>, yaw: f32, look: f32) {
    s.e.set_rotation(s.h, yaw, 0.);
    let _ = s.e.set_body_yaw(s.h, yaw);
    s.e.set_head_yaw(s.h, yaw + look);
}

pub(super) fn in_sweep(at: Point, yaw: f32, to: Point) -> bool {
    // The tips sweep in from about thirty degrees either side of the centre line.
    ahead(at, yaw, to) >= 0.84
}

fn gap(at: Point, yaw: f32, to: Point) -> f32 {
    if flat(at, to) < 0.01 {
        return 0.;
    }
    let goal = (at[0] - to[0]).atan2(to[2] - at[2]).to_degrees() as f32;
    (goal - yaw + 180.).rem_euclid(360.) - 180.
}

/// One planted step at a time. Reconsider the target only once the weight is back on all six legs.
fn turn(s: &mut Scene<'_>, bug: &mut Bug, to: Point) -> bool {
    let delta = gap(bug.pos, bug.yaw, to);
    let pivot = delta.abs() > TURN[TURN.len() - 1] * 0.5 + 2.;
    if pivot {
        s.start(bug, if delta > 0. { &RIGHT } else { &LEFT });
    }
    pose(s, bug.yaw, if pivot { 0. } else { delta });
    pivot
}

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    let (home, yaw) = bug.home;
    if matches!(bug.act, Act::Rest) {
        animate(s.h, s.e, "sleep", s.now);
        bug.yaw = yaw;
        pose(s, yaw, 0.);
        LivingRef::new(s.e).heal(s.h, HEALS);
        let called = s.foes.iter().any(|foe| foe.player.prey && foe.scent >= 3 && distance(foe.player.pos, bug.pos) < 40.);
        if s.now % 32 < 4 {
            s.sound(bug, "heartbeat", 1.6);
        }
        if bug.hit || called {
            s.target(bug, 40.);
            s.start(bug, &WAKE);
            bug.trick = s.now + 160;
        }
        return;
    }
    let Some((to, away)) = s.target(bug, bug.kind.far()).filter(|_| distance(bug.pos, home) < LEASH) else {
        if s.now - bug.seen < TIRES {
            s.mob.stop(s.h);
            return;
        }
        if flat(bug.pos, home) < 1.5 || s.now - bug.seen > TIRES + 400 {
            s.mob.stop(s.h);
            s.e.teleport_to(s.h, home, None);
            (bug.act, bug.since) = (Act::Rest, s.now);
        } else if !turn(s, bug, home) && (s.now - bug.since) % 8 == 0 {
            s.mob.move_to(s.h, home, 0.8);
        }
        return;
    };
    if s.now >= bug.trick {
        s.start(bug, &LAY);
        bug.trick = s.now + 260;
    } else if turn(s, bug, to) {
        return;
    } else if s.now >= bug.ready && away < 9. {
        // Close by she reaps, further away and every third time the floor shakes.
        let reaps = away < 5.5 && s.dice % 3 != 0;
        s.start(bug, if reaps { &REAP } else { &SLAM });
        bug.ready = s.now + if reaps { 48 } else { 64 };
    } else if away > 4. {
        if (s.now - bug.since) % 8 == 0 {
            s.mob.move_to(s.h, to, 1.);
        }
    } else {
        s.mob.stop(s.h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversal_takes_several_steps_and_each_step_brakes_before_landing() {
        let start = 179.;
        let across = [1_f64.to_radians().sin(), 0., -1_f64.to_radians().cos()];
        assert!((gap([0.; 3], start, across) - 2.).abs() < 0.001);
        for (movement, sign) in [(&LEFT, -1.), (&RIGHT, 1.)] {
            let angles = (0..=movement.lasts).map(|t| heading(movement, start, t)).collect::<Vec<_>>();
            let speeds = angles.windows(2).map(|a| (a[1] - a[0]) * sign).collect::<Vec<_>>();
            assert_eq!(speeds[0], 0.);
            assert_eq!(speeds.last(), Some(&0.));
            assert!(speeds.iter().all(|v| (0. ..=6.).contains(v)));
            let peak = speeds.len() / 2;
            assert!(speeds[peak..].windows(2).all(|a| a[0] >= a[1]));
            assert!((angles.last().unwrap() - start).abs() < 60.);
        }
    }

    #[test]
    fn the_cut_stays_in_front_when_another_player_strikes_from_behind() {
        let start = 90.;
        let at = [0.; 3];
        let (tick, _) = REAP.cues.iter().find(|(_, cue)| matches!(cue, Cue::Hit { .. })).unwrap();
        assert_eq!(*tick, 15);
        for age in 0..=REAP.lasts {
            let yaw = heading(&REAP, start, age);
            assert_eq!(yaw, start);
            assert!(in_sweep(at, yaw, [-4., 0., 1.]));
            assert!(!in_sweep(at, yaw, [4., 0., 0.]));
            assert!(!in_sweep(at, yaw, [0.2, 0., 0.]));
            assert!(!in_sweep(at, yaw, [-1., 0., 3.]));
        }
    }
}
