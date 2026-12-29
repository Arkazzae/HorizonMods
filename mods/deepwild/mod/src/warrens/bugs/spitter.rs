//! The spitter keeps its distance and shoots acid in an arc. Whoever comes close makes it hop back.
use super::{Act, Bug, Cue, Move, Scene, toward};

pub static SPIT: Move = Move {
    clip: "spit",
    lasts: 30,
    cues: &[(2, Cue::Sound("charge")), (18, Cue::Sound("spit")), (18, Cue::Spit)],
};
pub static DODGE: Move = Move { clip: "dodge", lasts: 12, cues: &[(1, Cue::Sound("dodge")), (2, Cue::Leap(-0.6, 0.36))] };
/// It shoots from this far, and goes back when somebody is closer than the first.
const RANGE: std::ops::Range<f64> = 4.5..17.;

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    let Some((to, away)) = s.target(bug, bug.kind.far()) else {
        if !matches!(bug.act, Act::Rest) {
            s.mob.stop(s.h);
            s.go(bug, Act::Rest);
        }
        return s.stroll(bug);
    };
    if matches!(bug.act, Act::Rest) {
        s.go(bug, Act::Hunt);
    }
    if away < RANGE.start && s.now >= bug.trick {
        s.face(bug, to);
        s.start(bug, &DODGE);
        bug.trick = s.now + 60;
    } else if RANGE.contains(&away) && s.now >= bug.ready && bug.seen == s.now {
        s.face(bug, to);
        s.start(bug, &SPIT);
        bug.ready = s.now + 55;
    } else if away < 8. {
        s.walk(bug, toward(bug.pos, to, -5.), 1.);
    } else if away > 13. {
        s.walk(bug, to, 1.);
    } else {
        s.mob.stop(s.h);
        s.face(bug, to);
    }
}
