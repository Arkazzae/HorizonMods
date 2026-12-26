//! Where a voice comes from: how loud it is over a distance, and what each of the two ears gets of it.
//!
//! The ear on the far side hears a sound a little later, quieter and duller, because the head is in the way. What comes
//! from behind is duller on both sides, and the folds of the ear give away what comes from above or below. A sound right
//! ahead is left as it is.

use super::desk::Room;
use super::filter::Tint;
use super::{BLOCK, Past, RATE, db, filter};
use crate::acoustics::air;
use crate::tuning::{
    ABOVE, BACK_FROM, BACK_GAIN, BACK_HZ, BEHIND_DB, BEHIND_HZ, BELOW, BELOW_DB, NEAR_SHARE, ROOM_CARRIES, THINNER,
};

/// The time a sound needs around the head, in samples (0.62 ms).
const AROUND: f32 = 30.0;
/// How much of the difference between the ears remains when a sound comes exactly from one side: 1 leaves the far one
/// nothing.
const WIDTH: f32 = 0.82;
/// Corner of the shadow of the head, in hertz.
const SHADOW: f32 = 3200.0;
/// Within this many blocks a voice is inside one's head rather than on one side.
const TOUCH: f32 = 0.8;

/// The listener.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    pub at: [f64; 3],
    /// Degrees as in the game: yaw 0 looks to +z and 90 to -x, pitch 90 looks down.
    pub yaw: f32,
    pub pitch: f32,
}

/// How a voice arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival {
    pub gain: f32,
    pub lowpass: f32,
    /// -1 from the left to 1 from the right.
    pub side: f32,
    /// -1 from behind to 1 from the front.
    pub front: f32,
    /// -1 from below to 1 from above, as the head is tilted.
    pub up: f32,
    /// What goes into the echo of the room, and the room of the speaker when it is known.
    pub room: f32,
    pub there: Option<Room>,
}

impl Arrival {
    /// Straight into the ears, as from a radio.
    pub const WIRE: Self =
        Self { gain: 1.0, lowpass: filter::OPEN, side: 0.0, front: 1.0, up: 0.0, room: 0.0, there: None };

    /// Through the air. `gain`, `lowpass` and `from` are what the walls leave of it and where it seems to come from. The
    /// echo hears no walls yet: see [`Self::in_rooms`].
    pub fn air(head: &Head, mouth: [f64; 3], reach: f32, gain: f32, lowpass: f32, from: [f64; 3]) -> Self {
        let distance = length(between(head.at, mouth));
        let loud = loudness(distance, reach);
        let (side, front) = head.direction(from);
        Self {
            gain: loud * gain,
            lowpass: lowpass.min(air(distance)),
            side,
            front,
            up: head.above(from),
            room: loud.powf(ROOM_CARRIES),
            there: None,
        }
    }

    /// With what the walls leave for the echo, and the room around the speaker.
    #[must_use]
    pub fn in_rooms(self, left: f32, there: Option<Room>) -> Self {
        Self { room: self.room * left, there, ..self }
    }

    /// For a mouth that points elsewhere: `towards` is 1 when it points at the listener and -1 when it points straight
    /// away. What the walls let through (`free`, 0 to 1) decides too, for what comes round corners has been everywhere.
    /// The room gets as much of the voice as ever, so its echo carries more of it.
    #[must_use]
    pub fn turned(self, towards: f32, free: f32, distance: f32) -> Self {
        let far = ((distance - BACK_FROM[0]) / (BACK_FROM[1] - BACK_FROM[0])).clamp(0.0, 1.0);
        // To the side it is still nearly as in front.
        let away = ((1.0 - towards) / 2.0).clamp(0.0, 1.0).powi(2) * far * free.clamp(0.0, 1.0);
        let highest = filter::OPEN * (BACK_HZ / filter::OPEN).powf(away);
        Self { gain: self.gain * BACK_GAIN.powf(away), lowpass: self.lowpass.min(highest), ..self }
    }

    /// A single value that is no number would stay in the filters and the echo for good.
    #[must_use]
    pub fn or_nothing(self) -> Self {
        let Self { gain, lowpass, side, front, up, room, there } = self;
        if [gain, lowpass, side, front, up, room].iter().all(|v| v.is_finite()) && there.is_none_or(Room::is_real) {
            self
        } else {
            Self { gain: 0.0, ..Self::WIRE }
        }
    }
}

fn between(a: [f64; 3], b: [f64; 3]) -> [f32; 3] {
    std::array::from_fn(|i| (b[i] - a[i]) as f32)
}

fn length(v: [f32; 3]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

impl Head {
    /// How far to the side and to the front a place is, as a turned head sees it.
    pub fn direction(&self, place: [f64; 3]) -> (f32, f32) {
        let d = between(self.at, place);
        let ((sin, cos), (down, level)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        let ahead = [-sin * level, -down, cos * level];
        let right = [-cos, 0.0, -sin];
        let far = length(d).max(TOUCH);
        let along = |v: [f32; 3]| v.iter().zip(d).map(|(a, b)| a * b).sum::<f32>() / far;
        // Inside one's head it is in front, without a jump on the way there.
        let front = along(ahead) + 1.0 - length(d) / far;
        (along(right).clamp(-1.0, 1.0), front.clamp(-1.0, 1.0))
    }

    /// How far above the ears a place is, -1 to 1. What a head looks up at is in front of it.
    pub fn above(&self, place: [f64; 3]) -> f32 {
        let d = between(self.at, place);
        let ((sin, cos), (down, level)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        let top = [-sin * down, level, cos * down];
        (top.iter().zip(d).map(|(a, b)| a * b).sum::<f32>() / length(d).max(TOUCH)).clamp(-1.0, 1.0)
    }
}

/// How loud a voice with this reach is at a distance, 1 right in front of the mouth and 0 at the end of its reach.
pub fn loudness(distance: f32, reach: f32) -> f32 {
    if reach <= 0.0 || distance >= reach {
        return 0.0;
    }
    let near = reach * NEAR_SHARE;
    let part = distance / reach;
    (near / distance.max(near)).powf(THINNER) * (1.0 - part * part * part)
}

/// Two ears for one voice.
pub struct Ears {
    past: Past<64>,
    now: [Side; 2],
    /// What the folds of the ear do: to all high notes, and around two tones of their own.
    shelf: Tint,
    folds: [Tint; 2],
}

#[derive(Clone, Copy, Debug)]
struct Side {
    gain: f32,
    late: f32,
    /// Of the shadow's filter: how much of a new sample gets through, and what it holds.
    bright: f32,
    held: f32,
}

impl Default for Ears {
    fn default() -> Self {
        Self::new()
    }
}

impl Ears {
    pub fn new() -> Self {
        Self {
            past: Past::new(),
            now: [Side { gain: 0.0, late: 0.0, bright: 1.0, held: 0.0 }; 2],
            shelf: Tint::new(BEHIND_HZ, 0.707),
            folds: [Tint::new(ABOVE[0], 1.4), Tint::new(BELOW[0], 1.4)],
        }
    }

    /// Adds the voice to what the ears hear. Everything glides over the block to the new arrival.
    pub fn run(&mut self, block: &[f32], arrival: &Arrival, out: [&mut [f32]; 2]) {
        let goals = [-1.0, 1.0].map(|ear: f32| {
            let towards = arrival.side * ear;
            let shadow = (-towards).max(0.0);
            let hz = filter::OPEN * (1.0 - shadow) + SHADOW * shadow;
            Side {
                gain: arrival.gain * (0.5 + 0.5 * WIDTH * towards).sqrt(),
                late: shadow * AROUND,
                bright: 1.0 - (-std::f32::consts::TAU * hz / RATE).exp(),
                held: 0.0,
            }
        });
        let mut coloured = [0.0; BLOCK];
        let coloured = &mut coloured[..block.len()];
        coloured.copy_from_slice(block);
        let (behind, above, below) = ((-arrival.front).max(0.0), arrival.up.max(0.0), (-arrival.up).max(0.0));
        self.shelf.above(coloured, db(BEHIND_DB * behind + BELOW_DB * below));
        self.folds[0].around(coloured, db(ABOVE[1] * above));
        self.folds[1].around(coloured, db(BELOW[1] * below));
        let steps = 1.0 / block.len() as f32;
        let [left, right] = out;
        let change = |i: usize| {
            let (a, b) = (self.now[i], goals[i]);
            [(b.gain - a.gain) * steps, (b.late - a.late) * steps, (b.bright - a.bright) * steps]
        };
        let changes = [change(0), change(1)];
        for ((s, l), r) in coloured.iter().zip(left).zip(right) {
            self.past.push(*s);
            for (i, out) in [l, r].into_iter().enumerate() {
                let ear = &mut self.now[i];
                ear.gain += changes[i][0];
                ear.late = (ear.late + changes[i][1]).max(0.0);
                ear.bright += changes[i][2];
                ear.held += (self.past.at(ear.late) - ear.held) * ear.bright;
                *out += ear.held * ear.gain;
            }
        }
        for (now, goal) in self.now.iter_mut().zip(goals) {
            (now.gain, now.late, now.bright) = (goal.gain, goal.late, goal.bright);
            if now.held.abs() < 1e-15 {
                now.held = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::BLOCK;
    use super::super::test::*;
    use super::*;

    const NOBODY: Arrival =
        Arrival { gain: 1.0, lowpass: 20_000.0, side: 0.0, front: 1.0, up: 0.0, room: 0.0, there: None };

    #[test]
    fn a_voice_gets_quieter_all_the_way_to_its_reach() {
        for reach in [8.0, 24.0, 40.0, 72.0] {
            let steps: Vec<f32> = (0..=100).map(|i| loudness(reach * i as f32 / 100.0, reach)).collect();
            assert!(steps.windows(2).all(|w| w[1] <= w[0]));
            assert_eq!((steps[0], steps[100]), (1.0, 0.0));
        }
        assert!(in_db(loudness(20.0, 40.0)) > -14.0, "half way it is still a voice");
        assert!(loudness(5.0, 8.0) < loudness(5.0, 40.0) && loudness(20.0, 40.0) < loudness(20.0, 72.0));
    }

    #[test]
    fn a_mouth_that_points_away_is_quieter_and_duller() {
        let at = |towards, free, distance| NOBODY.turned(towards, free, distance);
        assert_eq!(at(1.0, 1.0, 10.0), Arrival { lowpass: filter::OPEN, ..NOBODY });
        let steps: Vec<Arrival> = (0..=20).map(|i| at(1.0 - i as f32 / 10.0, 1.0, 10.0)).collect();
        assert!(steps.windows(2).all(|w| w[1].gain < w[0].gain && w[1].lowpass < w[0].lowpass));
        assert!(in_db(steps[10].gain) > -2.0, "beside the speaker little is missing");
        assert!((in_db(steps[20].gain) + 6.0).abs() < 0.1 && (steps[20].lowpass - BACK_HZ).abs() < 1.0);
        assert!(steps.iter().all(|arrival| arrival.room == NOBODY.room), "the room hears it all");
        assert_eq!(at(-1.0, 1.0, 1.0).gain, 1.0, "nobody is hard to understand close by");
        assert!(at(-1.0, 0.2, 10.0).gain > at(-1.0, 1.0, 10.0).gain, "behind a wall it matters less");
    }

    #[test]
    fn left_is_left() {
        let head = Head { at: [10.0, 5.0, 10.0], yaw: 0.0, pitch: 0.0 };
        // looking to +z the west is on the right hand
        assert!(head.direction([0.0, 5.0, 10.0]).0 > 0.99);
        assert!(head.direction([20.0, 5.0, 10.0]).0 < -0.99);
        assert!(head.direction([10.0, 5.0, 30.0]).1 > 0.99);
        // to the west the north is on the right hand
        let west = Head { yaw: 90.0, ..head };
        assert!(west.direction([10.0, 5.0, 0.0]).0 > 0.99);
        assert!(west.direction([0.0, 5.0, 10.0]).1 > 0.99);
        assert!(west.direction([20.0, 5.0, 10.0]).1 < -0.99);
        // straight down, the one below is in front
        assert!(Head { pitch: 90.0, ..head }.direction([10.0, 0.0, 10.0]).1 > 0.99);
        // in the same place it is nowhere
        assert_eq!(head.direction(head.at), (0.0, 1.0));
    }

    fn hear(signal: &[f32], mut arrival: impl FnMut(usize) -> Arrival) -> [Vec<f32>; 2] {
        let mut ears = Ears::new();
        let mut out = [vec![0.0; signal.len()], vec![0.0; signal.len()]];
        let [l, r] = &mut out;
        for (i, ((b, l), r)) in signal.chunks(BLOCK).zip(l.chunks_mut(BLOCK)).zip(r.chunks_mut(BLOCK)).enumerate() {
            ears.run(b, &arrival(i), [l, r]);
        }
        out
    }

    #[test]
    fn the_far_ear_hears_less_and_later() {
        let signal = noise(48_000);
        let [l, r] = hear(&signal, |_| Arrival { side: 1.0, front: 0.0, ..NOBODY });
        let (l, r) = (&l[4800..], &r[4800..]);
        assert!((8.0..20.0).contains(&in_db(rms(r) / rms(l))), "{}", in_db(rms(r) / rms(l)));
        let alike = |by: usize| l[by..].iter().zip(r).map(|(a, b)| a * b).sum::<f32>();
        let late = (0..60).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
        assert!((28..36).contains(&late), "{late} samples");
        let [l, r] = hear(&signal, |_| NOBODY);
        assert_eq!(l, r, "from the front both hear the same");
        assert!(in_db(rms(&l[4800..]) * 2f32.sqrt() / rms(&signal)).abs() < 0.7);
    }

    #[test]
    fn above_below_and_behind_sound_different_and_ahead_like_itself() {
        let head = Head { at: [10.0, 5.0, 10.0], yaw: 30.0, pitch: 0.0 };
        assert!(head.above([10.0, 9.0, 10.0]) > 0.99 && head.above([10.0, 1.0, 10.0]) < -0.99);
        // Looking up at somebody, they are in front, and what was in front is below.
        let up = Head { pitch: -90.0, ..head };
        assert!(up.above([10.0, 9.0, 10.0]).abs() < 0.01 && up.direction([10.0, 9.0, 10.0]).1 > 0.99);
        assert!(Head { yaw: 0.0, ..up }.above([10.0, 5.0, 20.0]) < -0.99);

        let signal = noise(48_000);
        let heard = |up: f32, front: f32| hear(&signal, |_| Arrival { up, front, ..NOBODY })[0][4800..].to_vec();
        let ahead = heard(0.0, 1.0);
        let against = |other: &[f32], hz: f32| {
            let power = |s: &[f32]| (0..40).map(|i| at_hz(s, hz * (0.95 + i as f32 / 400.0)).powi(2)).sum::<f32>();
            10.0 * (power(other) / power(&ahead)).log10()
        };
        let [above, below, behind] = [(1.0, 0.0), (-1.0, 0.0), (0.0, -1.0)].map(|(up, front)| {
            let heard = heard(up, front);
            [500.0, 4000.0, 6000.0, 8000.0].map(|hz| against(&heard, hz))
        });
        println!("at 0.5, 4, 6 and 8 kHz\nabove {above:.1?} dB\nbelow {below:.1?} dB\nbehind {behind:.1?} dB");
        assert!([above, below, behind].iter().all(|v| v[0].abs() < 1.0), "the voice itself stays");
        assert!(above[2] - below[2] > 6.0 && above[3] - below[3] > 6.0 && above[3] > 3.0);
        assert!(behind[1] < -2.5 && behind[3] < -4.0);
    }

    #[test]
    fn turning_the_head_does_not_click() {
        let signal = tone(300.0, 96_000);
        let calm = roughest(&signal);
        let [l, r] = hear(&signal, |i| {
            // a whole turn in half a second
            let (sin, cos) = (i as f32 / 50.0 * std::f32::consts::TAU).sin_cos();
            Arrival { side: sin * 0.8, front: cos, up: (i as f32 / 31.0).sin(), ..NOBODY }
        });
        for side in [l, r] {
            assert!(roughest(&side[480..]) < calm * 1.5 + 2e-4, "{} after {calm}", roughest(&side[480..]));
        }
    }
}
