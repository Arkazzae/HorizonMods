//! The mixing desk: every voice with its tone and its way through the air, the echo they share, and the two ears.

use super::ear::{Arrival, Ears};
use super::filter::Lowpass;
use super::limiter::Limiter;
use super::reverb::{Reverb, halves};
use super::throat::Throat;
use super::{BLOCK, Glide, SILENCE, peak};
use crate::acoustics::Echo;
use crate::hiss::Hiss;
use crate::state::Tone;
use crate::tuning::{ECHO_LEVEL, LOUDEST, ONE_ROOM, OTHER_ROOM, UNDER_WATER_GAIN, UNDER_WATER_HZ};

type Pair = [[f32; BLOCK]; 2];

const EMPTY: Pair = [[0.0; BLOCK]; 2];

/// One speaker.
pub struct Voice {
    throat: Throat,
    way: Lowpass,
    ears: Ears,
    /// What goes into the echo around the listener and into that around the speaker, to the left and to the right.
    rooms: [[Glide; 2]; 2],
}

impl Voice {
    pub fn new(seed: u32) -> Self {
        Self {
            throat: Throat::new(seed),
            way: Lowpass::new(0.707),
            ears: Ears::new(),
            rooms: [[Glide::new(0.0, 0.02); 2]; 2],
        }
    }

    /// The last frame of an utterance has gone in.
    pub fn end(&mut self) {
        self.throat.end();
    }

    /// Nothing more will be heard of it but the echo.
    pub fn done(&self) -> bool {
        self.throat.done()
    }
}

/// The echo of a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    /// How long it lasts and how much of a sound goes into it, 0 to 1.
    pub seconds: f32,
    pub wet: f32,
    /// The highest notes that its walls throw back, in hertz.
    pub bright: f32,
}

impl From<Echo> for Room {
    fn from(echo: Echo) -> Self {
        Self { seconds: echo.seconds, wet: echo.wet, bright: echo.bright }
    }
}

impl Room {
    pub(super) fn is_real(self) -> bool {
        self.seconds.is_finite() && self.wet.is_finite() && self.bright.is_finite()
    }

    /// How much of a voice rings here, around the listener, and how much around the speaker. In one room it is all here:
    /// the same echo twice would be too much. In two, neither gets all of it: a voice from a cave rings there and is
    /// heard outside, and a voice from outside hardly gets into the cave.
    fn shares(self, there: Option<Self>) -> [f32; 2] {
        let Some(there) = there else { return [self.wet, 0.0] };
        let alike = |a: f32, b: f32| a.min(b) / a.max(b).max(1e-6);
        let alike = alike(self.wet, there.wet) * alike(self.seconds, there.seconds);
        let one = ((alike - ONE_ROOM[0]) / (ONE_ROOM[1] - ONE_ROOM[0])).clamp(0.0, 1.0);
        let other = OTHER_ROOM * OTHER_ROOM;
        [self.wet * (other + (1.0 - other) * one).sqrt(), there.wet * (other * (1.0 - one)).sqrt()]
    }
}

/// What the place of the listener does to all voices.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    pub room: Room,
    /// The listener's own head is under water.
    pub under_water: bool,
    /// Nothing is to be heard, the echo neither.
    pub silent: bool,
}

pub struct Desk {
    hiss: Hiss,
    /// What comes through the air, what goes into the echo and what goes straight into the ears.
    air: Pair,
    sends: [Pair; 2],
    wire: Pair,
    around: Around,
    /// The echo around the listener and one for all rooms of others: hardly ever two of them speak in two more rooms.
    reverbs: [Reverb; 2],
    /// That other room, and how much of it was heard in this block.
    there: Room,
    heard: f32,
    water: [[Lowpass; 2]; 2],
    drowned: Glide,
    loud: Glide,
    limiter: Limiter,
    /// Blocks since the last sound came out.
    quiet: usize,
}

impl Default for Desk {
    fn default() -> Self {
        Self::new()
    }
}

impl Desk {
    pub fn new() -> Self {
        Self {
            hiss: Hiss::new(),
            air: EMPTY,
            sends: [EMPTY; 2],
            wire: EMPTY,
            around: Around::default(),
            reverbs: [Reverb::new(), Reverb::new()],
            there: Room::default(),
            heard: 0.0,
            water: std::array::from_fn(|_| [Lowpass::new(0.541), Lowpass::new(1.307)]),
            drowned: Glide::new(0.0, 0.06),
            loud: Glide::new(1.0, 0.01),
            limiter: Limiter::new(LOUDEST, 0.25),
            quiet: usize::MAX / 2,
        }
    }

    /// Before the voices of a block.
    pub fn begin(&mut self, around: Around) {
        let room = if around.room.is_real() { around.room } else { Room::default() };
        self.around = Around { room, ..around };
        (self.air, self.sends, self.wire, self.heard) = (EMPTY, [EMPTY; 2], EMPTY, 0.0);
    }

    /// Adds a voice; `block` is changed on the way. `through_air` is false for a radio, which neither water nor walls
    /// touch.
    pub fn add(
        &mut self,
        voice: &mut Voice,
        block: &mut [f32; BLOCK],
        talking: bool,
        tone: &Tone,
        arrival: &Arrival,
        through_air: bool,
    ) {
        let arrival = &arrival.or_nothing();
        self.hiss.add(block);
        voice.throat.run(block, tone, talking);
        voice.way.run(block, arrival.lowpass);
        let [left, right] = if through_air { &mut self.air } else { &mut self.wire };
        voice.ears.run(block, arrival, [left, right]);
        let rooms = self.around.room.shares(arrival.there).map(|wet| arrival.room * tone.room * wet * ECHO_LEVEL);
        if let Some(there) = arrival.there.filter(|_| rooms[1] > 0.0) {
            // Whoever is louder in there says more about how it sounds.
            self.heard += rooms[1];
            let share = rooms[1] / self.heard;
            let mix = |a: f32, b: f32| a + (b - a) * share;
            self.there = Room {
                seconds: mix(self.there.seconds, there.seconds),
                wet: there.wet,
                bright: mix(self.there.bright, there.bright),
            };
        }
        for ((sends, glides), room) in self.sends.iter_mut().zip(&mut voice.rooms).zip(rooms) {
            if glides.iter_mut().fold(true, |rest, g| g.resting(room) && rest) {
                continue;
            }
            for ((send, glide), half) in sends.iter_mut().zip(glides).zip(halves(arrival.side)) {
                send.iter_mut().zip(&*block).for_each(|(o, s)| *o += s * glide.step(room * half));
            }
        }
    }

    /// After all voices: the block as the sound card wants it, left and right in turn.
    pub fn finish(&mut self, out: &mut [i16; BLOCK * 2]) {
        let [air_left, air_right] = &mut self.air;
        for ((reverb, [left, right]), room) in
            self.reverbs.iter_mut().zip(&self.sends).zip([self.around.room, self.there])
        {
            reverb.run([left, right], room.seconds, room.bright, [air_left, air_right]);
        }
        let under = if self.around.under_water { 1.0 } else { 0.0 };
        if !self.drowned.resting(under) {
            let mut wet = self.air;
            for (side, filters) in wet.iter_mut().zip(&mut self.water) {
                filters.iter_mut().for_each(|f| f.run(side, UNDER_WATER_HZ));
            }
            let [left, right] = &mut self.air;
            for ((l, r), (wet_l, wet_r)) in left.iter_mut().zip(right).zip(wet[0].iter().zip(&wet[1])) {
                let share = self.drowned.step(under);
                *l += (wet_l * UNDER_WATER_GAIN - *l) * share;
                *r += (wet_r * UNDER_WATER_GAIN - *r) * share;
            }
        }
        let mut sum = self.air;
        for (side, wire) in sum.iter_mut().zip(&self.wire) {
            side.iter_mut().zip(wire).for_each(|(s, w)| *s += w);
        }
        let [left, right] = &mut sum;
        let loud = if self.around.silent { 0.0 } else { 1.0 };
        for (l, r) in left.iter_mut().zip(&mut *right) {
            let loud = self.loud.step(loud);
            (*l, *r) = (*l * loud, *r * loud);
        }
        self.limiter.run(left, right);
        self.quiet = if peak(left).max(peak(right)) > SILENCE { 0 } else { self.quiet.saturating_add(1) };
        for (out, (l, r)) in out.chunks_exact_mut(2).zip(left.iter().zip(&*right)) {
            out[0] = (l * 32_767.0).round() as i16;
            out[1] = (r * 32_767.0).round() as i16;
        }
    }

    /// Whether the echo or anything else still sounds.
    pub fn sounding(&self) -> bool {
        self.quiet < 3 || self.reverbs.iter().any(Reverb::awake)
    }
}

#[cfg(test)]
mod tests {
    use super::super::ear::Head;
    use super::super::test::*;
    use super::*;
    use crate::state::{Condition, tone_of};

    const HALL: Around =
        Around { room: Room { seconds: 2.0, wet: 0.6, bright: 5500.0 }, under_water: false, silent: false };

    /// Plays a mono signal through one voice; left and right.
    fn play(signal: &[f32], set: impl Fn(usize) -> (Tone, Arrival, Around)) -> [Vec<f32>; 2] {
        let (mut desk, mut voice) = (Desk::new(), Voice::new(1));
        let mut out = [Vec::new(), Vec::new()];
        for (i, part) in signal.chunks_exact(BLOCK).enumerate() {
            let (tone, arrival, around) = set(i);
            let mut block = part.try_into().unwrap();
            let mut pcm = [0; BLOCK * 2];
            desk.begin(around);
            desk.add(&mut voice, &mut block, true, &tone, &arrival, arrival != Arrival::WIRE);
            desk.finish(&mut pcm);
            for (side, out) in out.iter_mut().enumerate() {
                out.extend(pcm.iter().skip(side).step_by(2).map(|s| f32::from(*s) / 32_768.0));
            }
        }
        out
    }

    fn three_blocks_away() -> Arrival {
        Arrival::air(&Head::default(), [0.0, 0.0, 3.0], 40.0, 1.0, 20_000.0, [0.0, 0.0, 3.0])
    }

    #[test]
    fn the_echo_stays_when_the_voice_has_gone() {
        let mut signal = speech(130.0, 48_000);
        signal.resize(96_000, 0.0);
        let field = play(&signal, |_| (Tone::PLAIN, three_blocks_away(), Around::default()));
        let hall = play(&signal, |_| (Tone::PLAIN, three_blocks_away(), HALL));
        assert!(rms(&field[0][52_800..]) < 1e-5);
        let after = in_db(rms(&hall[0][50_000..60_000]) / rms(&hall[0][..48_000]));
        assert!((-30.0..-6.0).contains(&after), "{after} dB");
    }

    /// The echo that is left after a word, against the word itself.
    fn after(around: Around, there: Option<Room>) -> f32 {
        let mut signal = speech(130.0, 48_000);
        signal.resize(96_000, 0.0);
        let [left, _] = play(&signal, |_| (Tone::PLAIN, three_blocks_away().in_rooms(1.0, there), around));
        in_db(rms(&left[50_000..70_000]) / rms(&left[..48_000]))
    }

    #[test]
    fn a_cave_is_heard_from_outside_and_hardly_from_inside_out() {
        let (field, cave) = (Room { seconds: 0.2, wet: 0.0, bright: 5500.0 }, HALL.room);
        let outside = Around { room: field, ..HALL };
        let together = after(HALL, Some(cave));
        let (from_cave, into_cave) = (after(outside, Some(cave)), after(HALL, Some(field)));
        println!("in one cave {together:.1} dB, out of it {from_cave:.1} dB, into it {into_cave:.1} dB");
        assert!((together - after(HALL, None)).abs() < 0.1, "in one room there is one echo");
        for one_outside in [from_cave, into_cave] {
            assert!((4.0..10.0).contains(&(together - one_outside)), "{one_outside} dB");
        }
        assert!(after(outside, Some(field)) < -60.0, "two in a field have none");
    }

    #[test]
    fn a_radio_is_not_in_the_room_and_not_under_water() {
        let signal = speech(130.0, 48_000);
        let radio = |around| play(&signal, move |_| (tone_of(Condition::RADIO, 1.0), Arrival::WIRE, around));
        assert_eq!(radio(Around::default()), radio(Around { under_water: true, ..HALL }));
        let [l, r] = radio(HALL);
        assert_eq!(l, r);
    }

    #[test]
    fn a_head_under_water_hears_dull() {
        let signal = noise(96_000);
        let high = |under_water| {
            let around = Around { under_water, ..Around::default() };
            let [left, _] = play(&signal, |_| (Tone::PLAIN, three_blocks_away(), around));
            at_hz(&left[48_000..72_000], 3000.0)
        };
        assert!(in_db(high(true) / high(false)) < -30.0);
    }

    #[test]
    fn nonsense_spoils_only_its_own_moment() {
        let signal = speech(130.0, 96_000);
        let nowhere = Arrival { gain: f32::NAN, lowpass: f32::INFINITY, side: f32::NAN, ..three_blocks_away() };
        let nothing = Around { room: Room { seconds: f32::NAN, wet: f32::NAN, bright: f32::NAN }, ..HALL };
        let [left, _] = play(&signal, |i| {
            if i == 50 { (Tone::PLAIN, nowhere, nothing) } else { (Tone::PLAIN, three_blocks_away(), HALL) }
        });
        assert!(rms(&left[72_000..]) > 0.01);
    }

    #[test]
    fn whoever_wants_silence_gets_it_at_once() {
        let signal = speech(130.0, 96_000);
        let silent = |i| Around { silent: i >= 100, ..HALL };
        let [left, _] = play(&signal, |i| (Tone::PLAIN, three_blocks_away(), silent(i)));
        assert!(rms(&left[24_000..48_000]) > 0.01);
        assert!(peak(&left[48_000 + 7200..]) < 1e-4);
    }

    #[test]
    fn four_who_shout_at_once_stay_whole() {
        let voices: Vec<Vec<f32>> = [100.0, 130.0, 180.0, 220.0].iter().map(|hz| speech(*hz, 96_000)).collect();
        let (mut desk, mut all) = (Desk::new(), [1, 2, 3, 4].map(Voice::new));
        for i in 0..96_000 / BLOCK {
            let mut pcm = [0; BLOCK * 2];
            desk.begin(HALL);
            for (voice, signal) in all.iter_mut().zip(&voices) {
                let mut block = std::array::from_fn(|s| signal[i * BLOCK + s] * 2.0);
                desk.add(voice, &mut block, true, &Tone::PLAIN, &three_blocks_away(), true);
            }
            desk.finish(&mut pcm);
            assert!(pcm.iter().all(|s| s.unsigned_abs() <= (LOUDEST * 32_768.0) as u16 + 40));
        }
    }

    #[test]
    fn silence_is_silent_and_known() {
        let (mut desk, mut voice) = (Desk::new(), Voice::new(1));
        assert!(!desk.sounding() && voice.done());
        let mut pcm = [0; BLOCK * 2];
        let mut signal = speech(130.0, 24_000);
        for block in signal.chunks_exact_mut(BLOCK) {
            desk.begin(HALL);
            desk.add(&mut voice, block.try_into().unwrap(), true, &Tone::PLAIN, &three_blocks_away(), true);
            desk.finish(&mut pcm);
        }
        assert!(desk.sounding() && !voice.done());
        for _ in 0..500 {
            desk.begin(HALL);
            desk.add(&mut voice, &mut [0.0; BLOCK], false, &Tone::PLAIN, &three_blocks_away(), true);
            desk.finish(&mut pcm);
        }
        assert!(!desk.sounding() && voice.done());
        assert_eq!(pcm, [0; BLOCK * 2]);
    }
}
