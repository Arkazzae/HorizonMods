//! The burrower waits in the flesh of the floor with only its feelers out, and bursts from it under somebody's feet.
use super::{Act, Bug, Cue, Move, Scene, soft};
use crate::mobs::{animate, distance};

pub static BURST: Move = Move {
    clip: "burst",
    lasts: 16,
    cues: &[(0, Cue::Sound("burst")), (11, Cue::Hit { reach: 2.4, around: true, damage: 5., push: [0.35, 0.55] })],
};
const BLOW: Cue = Cue::Hit { reach: 2.5, around: false, damage: 4., push: [0., 0.] };
pub static SLASH: Move = Move {
    clip: "slash",
    lasts: 20,
    cues: &[(5, Cue::Sound("attack")), (7, BLOW), (11, Cue::Sound("attack")), (13, BLOW)],
};
pub static DIG: Move = Move { clip: "dig", lasts: 30, cues: &[(3, Cue::Sound("dig")), (17, Cue::Sound("dig"))] };
/// Who comes this close to its feelers, and how close when they have a scent.
const FEELS: [f64; 2] = [2.6, 7.];

pub fn step(s: &mut Scene<'_>, bug: &mut Bug) {
    if matches!(bug.act, Act::Rest) {
        if !soft(s, bug.pos) {
            return s.go(bug, Act::Hunt);
        }
        animate(s.h, s.e, "lurk", s.now);
        let felt = s.foes.iter().find(|foe| {
            let near = distance(foe.player.pos, bug.pos) < FEELS[usize::from(foe.scent > 0)];
            foe.player.prey && !foe.friend && near && (foe.scent > 0 || !foe.player.quiet)
        });
        if let Some(foe) = felt {
            (bug.target, bug.seen) = (Some(foe.player.entity.id()), s.now);
        }
        if felt.is_some() || bug.hit {
            s.start(bug, &BURST);
        }
        return;
    }
    let Some((to, away)) = s.target(bug, bug.kind.far()) else {
        if soft(s, bug.pos) && s.now >= bug.trick {
            // Down again. It rests when it is under.
            if s.now - bug.since < 60 || s.e.on_ground(s.h) != Some(true) {
                return;
            }
            s.start(bug, &DIG);
            bug.trick = s.now + 200;
        } else if s.now < bug.trick {
            s.mob.stop(s.h);
            (bug.act, bug.since) = (Act::Rest, s.now);
        } else {
            s.stroll(bug);
        }
        return;
    };
    if away < 2.5 && s.now >= bug.ready {
        s.face(bug, to);
        s.start(bug, &SLASH);
        bug.ready = s.now + 32;
    } else {
        s.walk(bug, to, 1.1);
    }
}
