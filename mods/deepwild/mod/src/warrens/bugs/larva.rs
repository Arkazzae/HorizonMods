//! The larva: weak, quick and never alone.
use super::{Act, Bug, Cue, Move, Scene};

pub static HATCH: Move = Move { clip: "hatch", lasts: 24, cues: &[(2, Cue::Sound("hatch"))] };
pub static LEAP: Move = Move {
    clip: "leap",
    lasts: 18,
    cues: &[
        (3, Cue::Sound("attack")),
        (6, Cue::Leap(0.45, 0.3)),
        (9, Cue::Hit { reach: 1.5, around: false, damage: 3., push: [0., 0.] }),
    ],
};

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    let Some((to, away)) = s.target(bug, bug.kind.far()) else {
        if !matches!(bug.act, Act::Rest) {
            s.mob.stop(s.h);
            s.go(bug, Act::Rest);
        }
        return s.stroll(bug);
    };
    if matches!(bug.act, Act::Rest) {
        s.sound(bug, "ambient", 1.);
        s.go(bug, Act::Hunt);
    }
    if away < 2.6 && s.now >= bug.ready {
        s.face(bug, to);
        s.start(bug, &LEAP);
        bug.ready = s.now + 34;
    } else {
        s.walk(bug, to, 1.15);
    }
}
