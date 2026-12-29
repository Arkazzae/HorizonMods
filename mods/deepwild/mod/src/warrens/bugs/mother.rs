//! The Brood Mother sleeps on her sack of eggs in the middle of the hall. Only a hit or somebody who reeks of her dead
//! brood wakes her.
use super::{Act, Bug, Cue, Move, Scene, flat};
use crate::mobs::{animate, distance};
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
/// She goes back to sleep when nobody has been in sight for so long, and heals so much of herself in every step then.
const TIRES: i64 = 300;
const HEALS: f32 = 0.4;
const LEASH: f64 = 26.;

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    let (home, yaw) = bug.home;
    if matches!(bug.act, Act::Rest) {
        animate(s.h, s.e, "sleep", s.now);
        s.e.set_rotation(s.h, yaw, 0.);
        let _ = s.e.set_body_yaw(s.h, yaw);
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
        } else {
            s.walk(bug, home, 0.8);
        }
        return;
    };
    if s.now >= bug.trick {
        s.start(bug, &LAY);
        bug.trick = s.now + 260;
    } else if s.now >= bug.ready && away < 9. {
        s.face(bug, to);
        // Close by she reaps, further away and every third time the floor shakes.
        let reaps = away < 5.5 && s.dice % 3 != 0;
        s.start(bug, if reaps { &REAP } else { &SLAM });
        bug.ready = s.now + if reaps { 48 } else { 64 };
    } else if away > 4. {
        s.walk(bug, to, 1.);
    } else {
        s.mob.stop(s.h);
        s.face(bug, to);
    }
}
