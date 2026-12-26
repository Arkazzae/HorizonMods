//! The echo of a room: sixteen delays that feed each other through a mixer which loses nothing, so that the only thing
//! that makes the sound die is the loss of each delay, and that is chosen for the wanted time.
//!
//! A bigger room needs longer delays, and those can't change while something is in them without a howl. So there are
//! two tanks: when the listener comes into a room of another size, the new sound goes into the other tank and the old
//! one rings out.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::{RATE, SILENCE, peak};
use crate::acoustics::Material;
use crate::tuning::{ECHO_LONGEST, ECHO_SHORTEST, ECHO_TREBLE, TREBLE, TREBLE_POWER};

const LINES: usize = 16;
/// Samples worked on at a time. Shorter than the shortest delay.
const STEP: usize = 32;
/// Room for one delay; a power of two.
const SIZE: usize = 8192;
/// Samples each delay should have in a room of size 1: 30 to 96 ms, evenly spread in octaves.
const LENGTHS: [f32; LINES] = [
    1427.0, 1543.0, 1667.0, 1801.0, 1949.0, 2111.0, 2281.0, 2467.0, 2671.0, 2887.0, 3121.0, 3373.0, 3643.0, 3943.0,
    4259.0, 4603.0,
];
/// Smears the sound before it goes in, so that a clap is no row of claps.
const SMEARS: [(f32, f32); 4] = [(142.0, 0.7), (107.0, 0.7), (379.0, 0.6), (277.0, 0.6)];
/// The first walls: samples in a room of size 1 and how much of the sound, for the left and the right ear.
const WALLS: [[(f32, f32); 6]; 2] = [
    [(397.0, 0.42), (811.0, -0.36), (1153.0, 0.33), (1523.0, 0.27), (2017.0, -0.23), (2731.0, 0.18)],
    [(463.0, 0.4), (709.0, 0.36), (1237.0, -0.31), (1627.0, 0.27), (1871.0, 0.23), (2549.0, -0.19)],
];
/// The tone at which the time is meant, and the high one that dies sooner: see [`treble`].
const MIDDLE_HZ: f32 = 700.0;
const HIGH_HZ: f32 = 5000.0;
/// The strongest damping of one pass; more than this would take the voice itself away.
const DULLEST: f32 = 0.85;
/// The delays breathe by so many samples, which keeps single tones from standing out.
const BREATH: f32 = 7.0;

/// Seconds in which the sound goes over from one tank to the other.
const CROSSING: f32 = 0.06;

pub struct Reverb {
    tanks: [Tank; 2],
    now: usize,
    /// How much of the sound goes into the tank of now, the rest goes into the other.
    share: f32,
}

impl Default for Reverb {
    fn default() -> Self {
        Self::new()
    }
}

impl Reverb {
    pub fn new() -> Self {
        Self { tanks: [Tank::new(), Tank::new()], now: 0, share: 1.0 }
    }

    /// Adds the echo of `send` to `out`. `seconds` is the time until it is 60 dB quieter, `bright` the highest notes that
    /// the walls throw back.
    pub fn run(&mut self, send: [&[f32]; 2], seconds: f32, bright: f32, out: [&mut [f32]; 2]) {
        let treble = treble(bright);
        let seconds = seconds.clamp(ECHO_SHORTEST, ECHO_LONGEST);
        let size = size_of(seconds);
        let sound = send.iter().any(|s| peak(s) > SILENCE);
        let other = 1 - self.now;
        if !self.tanks[self.now].awake && !self.tanks[other].awake {
            self.tanks[self.now].build(size, seconds, treble);
            self.share = 1.0;
        } else if !(0.72..1.4).contains(&(size / self.tanks[self.now].size)) && !self.tanks[other].awake && sound {
            self.tanks[other].build(size, seconds, treble);
            self.now = other;
            self.share = 0.0;
        }
        let [left, right] = out;
        let (n, from) = (left.len(), self.share);
        self.share = (from + n as f32 / (CROSSING * RATE)).min(1.0);
        let step = (self.share - from) / n as f32;
        for i in 0..2 {
            let current = i == self.now;
            let mut part = [[0.0; super::BLOCK]; 2];
            if current || from < 1.0 {
                for (part, send) in part.iter_mut().zip(send) {
                    for (s, (part, send)) in part.iter_mut().zip(send).enumerate() {
                        let share = from + step * s as f32;
                        *part = send * if current { share } else { 1.0 - share };
                    }
                }
                self.tanks[i].awake |= sound;
            }
            let tank = &mut self.tanks[i];
            let (seconds, treble) = if current { (seconds, treble) } else { (tank.seconds.min(1.0), tank.treble) };
            tank.run([&part[0][..n], &part[1][..n]], seconds, treble, [&mut *left, &mut *right]);
        }
    }

    pub fn awake(&self) -> bool {
        self.tanks.iter().any(|t| t.awake)
    }
}

/// How big the room is that echoes for so long, 1 is a hall.
fn size_of(seconds: f32) -> f32 {
    0.26 + 0.26 * seconds.powf(0.85)
}

/// In which share of the time the high notes die between walls that are as bright as this.
fn treble(bright: f32) -> f32 {
    let stone = Material::Stone.surface().bright;
    (ECHO_TREBLE * (bright.max(1.0) / stone).powf(TREBLE_POWER)).clamp(TREBLE[0], TREBLE[1])
}

struct Smear {
    past: Box<[f32; 512]>,
    at: usize,
    length: usize,
    back: f32,
}

impl Smear {
    fn run(&mut self, block: &mut [f32]) {
        for s in block {
            let old = self.past[self.at.wrapping_sub(self.length) & 511];
            let new = *s + old * self.back;
            self.past[self.at & 511] = new;
            self.at = self.at.wrapping_add(1);
            *s = old - new * self.back;
        }
    }
}

struct Tank {
    awake: bool,
    quiet: usize,
    size: f32,
    seconds: f32,
    treble: f32,
    /// All delays, one after another.
    past: Box<[f32]>,
    at: usize,
    length: [f32; LINES],
    /// What each delay leaves of the sound, and how much of the high notes it swallows.
    gain: [f32; LINES],
    dull: [f32; LINES],
    held: [f32; LINES],
    level: f32,
    breath: f32,
    smears: [[Smear; 4]; 2],
    walls: Box<[[f32; SIZE]; 2]>,
}

impl Tank {
    fn new() -> Self {
        let smear =
            |(length, back): (f32, f32)| Smear { past: Box::new([0.0; 512]), at: 0, length: length as usize, back };
        Self {
            awake: false,
            quiet: 0,
            size: 0.0,
            seconds: 0.0,
            treble: ECHO_TREBLE,
            past: vec![0.0; LINES * SIZE].into_boxed_slice(),
            at: 0,
            length: LENGTHS,
            gain: [0.0; LINES],
            dull: [0.0; LINES],
            held: [0.0; LINES],
            level: 0.0,
            breath: 0.0,
            smears: std::array::from_fn(|_| SMEARS.map(smear)),
            walls: Box::new([[0.0; SIZE]; 2]),
        }
    }

    /// Sets up an empty tank.
    fn build(&mut self, size: f32, seconds: f32, treble: f32) {
        if self.size != size {
            self.size = size;
            self.length = LENGTHS.map(|l| prime(l * size));
            for smears in &mut self.smears {
                for (smear, (length, _)) in smears.iter_mut().zip(SMEARS) {
                    smear.length = (length * size.min(1.0).powf(0.8)) as usize;
                }
            }
        }
        (self.gain, self.dull, self.level) = self.losses(seconds, treble);
        (self.seconds, self.treble) = (seconds, treble);
    }

    /// For every delay the gain and the damping with which the middle tones take `seconds` to die and the high ones
    /// less.
    fn losses(&self, seconds: f32, treble: f32) -> ([f32; LINES], [f32; LINES], f32) {
        let (mut gain, mut dull) = ([0.0; LINES], [0.0; LINES]);
        let [middle, high] = [MIDDLE_HZ, HIGH_HZ].map(|hz| (TAU * hz / RATE).cos());
        for i in 0..LINES {
            let bels = -3.0 * self.length[i] / (seconds * RATE);
            let ratio = 10f32.powf(2.0 * bels * (1.0 / treble - 1.0));
            // the one-pole filter whose answers at the two tones differ by that ratio
            let (a, b) = (1.0 - ratio, middle - ratio * high);
            let d = ((b - (b * b - a * a).max(0.0).sqrt()) / a.max(1e-9)).min(DULLEST);
            let answer = (1.0 - d) / (1.0 - 2.0 * d * middle + d * d).sqrt();
            dull[i] = d;
            gain[i] = (10f32.powf(bels) / answer).min(0.9995);
        }
        let mean = gain.iter().map(|g| g * g).sum::<f32>() / LINES as f32;
        (gain, dull, (1.0 - mean).sqrt())
    }

    fn run(&mut self, send: [&[f32]; 2], seconds: f32, treble: f32, out: [&mut [f32]; 2]) {
        if !self.awake {
            return;
        }
        let goal = if (seconds / self.seconds - 1.0).abs().max((treble / self.treble - 1.0).abs()) > 0.01 {
            // a quarter of a second to a new time
            self.seconds += (seconds - self.seconds) * 0.08;
            self.treble += (treble - self.treble) * 0.08;
            self.losses(self.seconds, self.treble)
        } else {
            (self.gain, self.dull, self.level)
        };
        let [left, right] = out;
        let mut loudest = 0.0f32;
        let steps = left.len().div_ceil(STEP) as f32;
        let change = |from: &[f32; LINES], to: &[f32; LINES]| std::array::from_fn(|i| (to[i] - from[i]) / steps);
        let (louder, duller): ([f32; LINES], [f32; LINES]) = (change(&self.gain, &goal.0), change(&self.dull, &goal.1));
        for (i, (l, r)) in left.chunks_mut(STEP).zip(right.chunks_mut(STEP)).enumerate() {
            let from = i * STEP;
            let part = [&send[0][from..from + l.len()], &send[1][from..from + l.len()]];
            self.gain.iter_mut().zip(louder).for_each(|(g, c)| *g += c);
            self.dull.iter_mut().zip(duller).for_each(|(d, c)| *d += c);
            self.level += (goal.2 - self.level) / (steps - i as f32);
            loudest = loudest.max(self.step(part, l, r));
        }
        (self.gain, self.dull, self.level) = goal;
        if loudest.max(peak(send[0])).max(peak(send[1])) > SILENCE {
            self.quiet = 0;
        } else {
            self.quiet += left.len();
            if self.quiet > SIZE {
                self.sleep();
            }
        }
    }

    /// Everything has died away.
    fn sleep(&mut self) {
        self.awake = false;
        self.quiet = 0;
        self.past.fill(0.0);
        self.held = [0.0; LINES];
        self.walls.iter_mut().for_each(|w| w.fill(0.0));
        self.smears.iter_mut().flatten().for_each(|s| s.past.fill(0.0));
    }

    fn step(&mut self, send: [&[f32]; 2], left: &mut [f32], right: &mut [f32]) -> f32 {
        let n = left.len();
        let mut fresh = [[0.0f32; STEP]; 2];
        let mut echo = [[0.0f32; STEP]; 2];
        for side in 0..2 {
            fresh[side][..n].copy_from_slice(send[side]);
            for (i, s) in send[side].iter().enumerate() {
                self.walls[side][(self.at + i) & (SIZE - 1)] = *s;
            }
            for (length, strength) in WALLS[side] {
                let from = self.at.wrapping_sub((length * self.size) as usize);
                for (i, e) in echo[side][..n].iter_mut().enumerate() {
                    *e += self.walls[side][from.wrapping_add(i) & (SIZE - 1)] * strength;
                }
            }
            self.smears[side].iter_mut().for_each(|s| s.run(&mut fresh[side][..n]));
        }

        let mut lines = [[0.0f32; STEP]; LINES];
        let before = self.breath;
        self.breath = (self.breath + n as f32 / RATE * 0.11).fract();
        for (i, line) in lines.iter_mut().enumerate() {
            // every delay breathes at its own speed, 3 to 9 times in 9 s
            let turns = (3 + i * 5 % 7) as f32;
            let sway = |t: f32| (TAU * (t * turns + i as f32 / LINES as f32)).sin() * BREATH * self.size.min(1.0);
            let (from, to) = (sway(before), sway(if self.breath < before { self.breath + 1.0 } else { self.breath }));
            let past = &self.past[i * SIZE..(i + 1) * SIZE];
            let (gain, dull, mut held) = (self.gain[i], self.dull[i], self.held[i]);
            for (s, x) in line[..n].iter_mut().enumerate() {
                let ago = self.length[i] + from + (to - from) * s as f32 / n as f32;
                let whole = ago as usize;
                let part = ago - whole as f32;
                let at = (self.at + s).wrapping_sub(whole);
                let (a, b) = (past[at & (SIZE - 1)], past[at.wrapping_sub(1) & (SIZE - 1)]);
                held += (a + (b - a) * part - held) * (1.0 - dull);
                *x = held * gain;
            }
            self.held[i] = if held.abs() < 1e-15 { 0.0 } else { held };
        }
        let level = self.level / (LINES as f32).sqrt();
        for (i, line) in lines.iter().enumerate() {
            let (l, r) = (if i & 2 == 0 { level } else { -level }, if (i + 1) & 2 == 0 { level } else { -level });
            for s in 0..n {
                echo[0][s] += line[s] * l;
                echo[1][s] += line[s] * r;
            }
        }
        // the mixer: every delay hears all the others, equally loud, some upside down
        let mut half = LINES / 2;
        while half > 0 {
            for block in lines.chunks_mut(half * 2) {
                let (a, b) = block.split_at_mut(half);
                for (a, b) in a.iter_mut().flatten().zip(b.iter_mut().flatten()) {
                    (*a, *b) = (*a + *b, *a - *b);
                }
            }
            half /= 2;
        }
        let share = 1.0 / (LINES as f32).sqrt();
        for (i, line) in lines.iter().enumerate() {
            let past = &mut self.past[i * SIZE..(i + 1) * SIZE];
            let sign = if i & 4 == 0 { 1.0 } else { -1.0 };
            for s in 0..n {
                past[(self.at + s) & (SIZE - 1)] = line[s] * share + fresh[i & 1][s] * sign;
            }
        }
        self.at = self.at.wrapping_add(n);
        for (out, echo) in [left, right].into_iter().zip(&echo) {
            out.iter_mut().zip(echo).for_each(|(o, e)| *o += e);
        }
        peak(&echo[0][..n]).max(peak(&echo[1][..n]))
    }
}

/// The next prime number, so that no two delays meet too often.
fn prime(at_least: f32) -> f32 {
    let mut n = (at_least as usize).max(3) | 1;
    while (3..).step_by(2).take_while(|d| d * d <= n).any(|d| n % d == 0) {
        n += 2;
    }
    n as f32
}

/// How much goes into the left and the right half of the echo from a side, -1 left to 1 right. Weaker than at the ear:
/// the walls answer from everywhere.
pub fn halves(side: f32) -> [f32; 2] {
    let (sin, cos) = ((0.5 + side.clamp(-1.0, 1.0) * 0.2) * FRAC_PI_2).sin_cos();
    [cos, sin]
}

#[cfg(test)]
mod tests {
    use super::super::BLOCK;
    use super::super::filter::Band;
    use super::super::test::*;
    use super::*;

    const STONE: f32 = 5500.0;

    /// The echo of a single click, in which all tones are equally strong.
    fn ring(seconds: f32) -> [Vec<f32>; 2] {
        ring_between(seconds, Material::Stone)
    }

    fn ring_between(seconds: f32, walls: Material) -> [Vec<f32>; 2] {
        let mut reverb = Reverb::new();
        let mut burst = vec![0.0; ((seconds * 1.6 + 0.4) * RATE) as usize / BLOCK * BLOCK];
        burst[0] = 1.0;
        let mut out = [vec![0.0; burst.len()], vec![0.0; burst.len()]];
        let [l, r] = &mut out;
        for ((b, l), r) in burst.chunks(BLOCK).zip(l.chunks_mut(BLOCK)).zip(r.chunks_mut(BLOCK)) {
            reverb.run([b, b], seconds, walls.surface().bright, [l, r]);
        }
        out
    }

    /// Seconds to fall by 60 dB around a tone, from the slope between -5 and -30 dB of what is still to come.
    fn time(signal: &[f32], hz: f32) -> f32 {
        let mut band = Band::new(hz, 1.4);
        let mut left: Vec<f64> = signal.iter().map(|s| f64::from(band.step(*s)).powi(2)).collect();
        for i in (0..left.len() - 1).rev() {
            left[i] += left[i + 1];
        }
        let all = left[0];
        let at = |db: f64| left.iter().position(|e| 10.0 * (e / all).log10() <= db).unwrap() as f32 / RATE;
        (at(-30.0) - at(-5.0)) * 60.0 / 25.0
    }

    #[test]
    fn it_dies_in_the_time_that_was_asked() {
        for seconds in [0.1, 0.2, 0.4, 0.8, 1.1, 1.9, 3.0, 4.0] {
            let measured = time(&ring(seconds)[0], MIDDLE_HZ);
            assert!((measured / seconds - 1.0).abs() < 0.15, "{seconds} s asked, {measured} measured");
        }
    }

    #[test]
    fn high_tones_die_first() {
        let echo = ring(2.0);
        assert!(time(&echo[0], 5000.0) < time(&echo[0], MIDDLE_HZ) * 0.7);
    }

    #[test]
    fn ice_rings_brighter_than_stone_and_wool_duller() {
        let [wool, stone, ice] = [Material::Cloth, Material::Stone, Material::Ice].map(|walls| {
            let echo = &ring_between(3.0, walls)[0];
            assert!((time(echo, MIDDLE_HZ) / 3.0 - 1.0).abs() < 0.15, "the time itself stays: {walls:?}");
            let mut high = echo[RATE as usize / 8..].to_vec();
            super::super::filter::Highpass::new(0.707).run(&mut high, 4000.0);
            (time(echo, HIGH_HZ), in_db(rms(&high)))
        });
        println!("5 kHz in seconds and all above 4 kHz in dB: wool {wool:.2?}, stone {stone:.2?}, ice {ice:.2?}");
        assert!(ice.0 > stone.0 * 1.25 && stone.0 > wool.0 * 1.5);
        assert!(ice.1 > stone.1 + 1.5 && stone.1 > wool.1 + 2.0);
    }

    #[test]
    fn it_is_dense_and_no_tone_stands_out() {
        for seconds in [0.4, 1.0, 2.0, 4.0] {
            let echo = ring(seconds);
            // after the first tenth of a second the echo is like noise: no single claps in it (kurtosis 3)
            let part: Vec<f32> =
                (0..4800).map(|i| echo[0][4800 + i] * 10f32.powf(3.0 * i as f32 / RATE / seconds)).collect();
            let square = part.iter().map(|s| f64::from(s * s)).sum::<f64>() / 4800.0;
            let fourth = part.iter().map(|s| f64::from(s * s).powi(2)).sum::<f64>() / 4800.0;
            let peaky = fourth / square.powi(2);
            assert!(peaky < 4.0, "{seconds} s: {peaky}");
            // and no line sticks out of its spectrum
            let from = (seconds * 0.3 * RATE) as usize;
            let part: Vec<f32> =
                (0..14_400).map(|i| echo[0][from + i] * 10f32.powf(3.0 * i as f32 / RATE / seconds)).collect();
            let lines: Vec<f32> = (0..600).map(|i| at_hz(&part, 250.0 + i as f32 * 4.0).powi(2)).collect();
            let highest = lines.windows(101).map(|w| w[50] / w.iter().sum::<f32>() * 101.0).fold(0.0, f32::max);
            // a small room has few tones of its own, as real ones do; ideal noise reaches 7 to 11 here
            assert!(highest < if seconds < 0.5 { 32.0 } else { 14.0 }, "{seconds} s: {highest}");
        }
    }

    #[test]
    fn both_ears_hear_different_walls() {
        let [l, r] = ring(1.5);
        let (l, r) = (&l[9600..40_000], &r[9600..40_000]);
        let alike = l.iter().zip(r).map(|(a, b)| a * b).sum::<f32>() / (rms(l) * rms(r) * l.len() as f32);
        assert!(alike.abs() < 0.25, "{alike}");
        assert!(in_db(rms(l) / rms(r)).abs() < 1.5);
    }

    #[test]
    fn every_room_is_about_as_loud() {
        for seconds in [0.3f32, 1.0, 4.0] {
            let mut reverb = Reverb::new();
            let signal = noise(4 * 48_000);
            let mut out = [vec![0.0; signal.len()], vec![0.0; signal.len()]];
            let [l, r] = &mut out;
            for ((b, l), r) in signal.chunks(BLOCK).zip(l.chunks_mut(BLOCK)).zip(r.chunks_mut(BLOCK)) {
                reverb.run([b, b], seconds, STONE, [l, r]);
            }
            let level = in_db(rms(&out[0][144_000..]) / rms(&signal));
            assert!((-8.0..2.0).contains(&level), "{seconds} s: {level} dB");
        }
    }

    #[test]
    fn walking_between_rooms_makes_no_noise() {
        // a steady low tone while the room changes every half second
        let signal: Vec<f32> = tone(200.0, 5 * 48_000);
        let mut reverb = Reverb::new();
        let mut out = [vec![0.0; signal.len()], vec![0.0; signal.len()]];
        let [l, r] = &mut out;
        for (i, ((b, l), r)) in signal.chunks(BLOCK).zip(l.chunks_mut(BLOCK)).zip(r.chunks_mut(BLOCK)).enumerate() {
            let bright = [5500.0, 13_000.0, 2000.0][i / 70 % 3];
            reverb.run([b, b], [0.2, 3.5, 1.0, 1.2, 4.0][i / 50 % 5], bright, [l, r]);
        }
        let mut high = [super::super::filter::Highpass::new(0.707), super::super::filter::Highpass::new(0.707)];
        let mut left = out[0].clone();
        blocks(&mut left, |_, b| high.iter_mut().for_each(|h| h.run(b, 2000.0)));
        let hiss = in_db(peak(&left[48_000..]) / 0.5);
        assert!(hiss < -44.0, "{hiss} dB above 2 kHz");
    }

    #[test]
    fn it_falls_asleep() {
        let mut reverb = Reverb::new();
        let burst = noise(BLOCK);
        let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
        reverb.run([&burst, &burst], 0.5, STONE, [&mut l, &mut r]);
        assert!(reverb.awake());
        let mut blocks = 0;
        while reverb.awake() {
            reverb.run([&[0.0; BLOCK]; 2], 0.5, STONE, [&mut l, &mut r]);
            blocks += 1;
            assert!(blocks < 200, "still ringing after 2 s");
        }
        assert!(blocks > 40);
    }
}
