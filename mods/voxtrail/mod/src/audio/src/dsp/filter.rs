//! Filters whose corner can move while a voice goes through (state variable, solved without a delay in the loop, so
//! that it stays stable and quiet at any speed).

use super::{RATE, pace};

/// Samples between two looks at where the corner should be.
const STEP: usize = 32;
/// How quickly it gets there, in seconds.
const SECONDS: f32 = 0.02;

const LOWEST: f32 = 10.0;
/// As good as open.
pub const OPEN: f32 = 20_000.0;

#[derive(Clone, Copy, Debug, Default)]
struct State {
    a: f32,
    b: f32,
}

#[derive(Clone, Copy, Debug)]
struct Shape {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Shape {
    /// The way from this shape to another in so many equal steps.
    fn steps(&self, to: &Self, steps: usize) -> Self {
        let part = |a: f32, b: f32| (b - a) / steps as f32;
        Self { k: 0.0, a1: part(self.a1, to.a1), a2: part(self.a2, to.a2), a3: part(self.a3, to.a3) }
    }

    fn add(&mut self, step: &Self) {
        self.a1 += step.a1;
        self.a2 += step.a2;
        self.a3 += step.a3;
    }

    fn new(hz: f32, q: f32) -> Self {
        let g = (std::f32::consts::PI * hz.clamp(LOWEST, OPEN) / RATE).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        Self { k, a1, a2: g * a1, a3: g * g * a1 }
    }

    /// Band and low part of a sample.
    fn step(&self, state: &mut State, x: f32) -> (f32, f32) {
        let v3 = x - state.b;
        let band = self.a1 * state.a + self.a2 * v3;
        let low = state.b + self.a2 * state.a + self.a3 * v3;
        state.a = 2.0 * band - state.a;
        state.b = 2.0 * low - state.b;
        (band, low)
    }
}

impl State {
    /// Numbers too small to matter make a processor slow.
    fn rest(&mut self) {
        if self.a.abs() + self.b.abs() < 1e-15 {
            *self = Self::default();
        }
    }
}

/// The corner on its way, in octaves so that it moves evenly.
#[derive(Clone, Debug)]
struct Corner {
    now: f32,
    shape: Shape,
    q: f32,
    pace: f32,
}

impl Corner {
    fn new(hz: f32, q: f32) -> Self {
        let hz = hz.clamp(LOWEST, OPEN);
        Self { now: hz.log2(), shape: Shape::new(hz, q), q, pace: pace(SECONDS, RATE / STEP as f32) }
    }

    /// Runs samples through while the corner moves on: `out` makes one of what came in, the band and the low part.
    fn run(&mut self, state: &mut State, block: &mut [f32], hz: f32, out: impl Fn(f32, f32, f32, f32) -> f32) {
        let goal = hz.clamp(LOWEST, OPEN).log2();
        for part in block.chunks_mut(STEP) {
            let mut shape = self.shape;
            if self.now == goal {
                for s in part {
                    let (band, low) = shape.step(state, *s);
                    *s = out(*s, shape.k, band, low);
                }
            } else {
                self.now += (goal - self.now) * self.pace;
                if (self.now - goal).abs() < 0.002 {
                    self.now = goal;
                }
                let next = Shape::new(self.now.exp2(), self.q);
                let step = shape.steps(&next, part.len());
                for s in part {
                    shape.add(&step);
                    let (band, low) = shape.step(state, *s);
                    *s = out(*s, shape.k, band, low);
                }
                self.shape = next;
            }
            state.rest();
        }
    }
}

/// Takes away what is above, 12 dB per octave.
#[derive(Clone, Debug)]
pub struct Lowpass {
    corner: Corner,
    state: State,
}

impl Lowpass {
    pub fn new(q: f32) -> Self {
        Self { corner: Corner::new(OPEN, q), state: State::default() }
    }

    pub fn run(&mut self, block: &mut [f32], hz: f32) {
        self.corner.run(&mut self.state, block, hz, |_, _, _, low| low);
    }
}

/// Takes away what is below, 12 dB per octave.
#[derive(Clone, Debug)]
pub struct Highpass {
    corner: Corner,
    state: State,
}

impl Highpass {
    pub fn new(q: f32) -> Self {
        Self { corner: Corner::new(LOWEST, q), state: State::default() }
    }

    pub fn run(&mut self, block: &mut [f32], hz: f32) {
        self.corner.run(&mut self.state, block, hz, |s, k, band, low| s - k * band - low);
    }
}

/// Makes the high notes, or those around one tone, a little louder or softer. The corner stays where it is and only the
/// strength glides, so that it never clicks, and with nothing to do it leaves every sample alone.
#[derive(Clone, Debug)]
pub struct Tint {
    shape: Shape,
    state: State,
    now: f32,
}

impl Tint {
    pub fn new(hz: f32, q: f32) -> Self {
        Self { shape: Shape::new(hz, q), state: State::default(), now: 1.0 }
    }

    /// All notes above the corner, `gain` times as loud from the end of the block on.
    pub fn above(&mut self, block: &mut [f32], gain: f32) {
        // The part around the corner goes only half the way in decibels: without it the two parts would cancel there.
        self.run(block, gain.sqrt(), |now, high, band| (now * now - 1.0) * high + (now - 1.0) * band);
    }

    /// The notes around the corner.
    pub fn around(&mut self, block: &mut [f32], gain: f32) {
        self.run(block, gain, |now, _, band| (now - 1.0) * band);
    }

    fn run(&mut self, block: &mut [f32], goal: f32, more: impl Fn(f32, f32, f32) -> f32) {
        if goal == 1.0 && self.now == 1.0 {
            self.state = State::default();
            return;
        }
        let step = (goal - self.now) / block.len() as f32;
        for s in block {
            self.now += step;
            let (band, low) = self.shape.step(&mut self.state, *s);
            let band = self.shape.k * band;
            *s += more(self.now, *s - band - low, band);
        }
        self.now = goal;
        self.state.rest();
    }
}

/// Lets a band through, as loud in the middle as it came. For noises made sample by sample.
#[derive(Clone, Debug)]
pub struct Band {
    shape: Shape,
    state: State,
}

impl Band {
    pub fn new(hz: f32, q: f32) -> Self {
        Self { shape: Shape::new(hz, q), state: State::default() }
    }

    pub fn tune(&mut self, hz: f32, q: f32) {
        self.shape = Shape::new(hz, q);
    }

    pub fn step(&mut self, x: f32) -> f32 {
        self.shape.step(&mut self.state, x).0 * self.shape.k
    }

    pub fn rest(&mut self) {
        self.state.rest();
    }
}

#[cfg(test)]
mod tests {
    use super::super::test::*;
    use super::*;

    fn through(hz: f32, mut run: impl FnMut(&mut [f32])) -> f32 {
        let mut signal = tone(hz, 24_000);
        blocks(&mut signal, |_, b| run(b));
        in_db(rms(&signal[12_000..]) / rms(&tone(hz, 12_000)))
    }

    #[test]
    fn they_take_away_what_they_should() {
        let (mut low, mut high) = (Lowpass::new(0.707), Highpass::new(0.707));
        let mut l = |hz| through(hz, |b| low.run(b, 1000.0));
        assert!(l(100.0).abs() < 0.2);
        assert!((l(1000.0) + 3.0).abs() < 0.3);
        assert!((l(4000.0) + 24.0).abs() < 1.5);
        let mut h = |hz| through(hz, |b| high.run(b, 1000.0));
        assert!(h(10_000.0).abs() < 0.2);
        assert!((h(1000.0) + 3.0).abs() < 0.3);
        assert!((h(250.0) + 24.0).abs() < 1.5);
    }

    #[test]
    fn open_ones_change_nothing_one_hears() {
        let (mut low, mut high) = (Lowpass::new(0.707), Highpass::new(0.707));
        for hz in [80.0, 1000.0, 8000.0, 12_000.0] {
            let db = through(hz, |b| {
                low.run(b, OPEN);
                high.run(b, 0.0);
            });
            assert!(db.abs() < 0.5, "{hz} Hz: {db} dB");
        }
    }

    #[test]
    fn a_corner_that_jumps_does_not_click() {
        // the filter's corner jumps over the whole range eight times a second
        let mut signal = tone(300.0, 48_000);
        let still = roughest(&signal);
        let mut low = Lowpass::new(0.707);
        let mut high = Highpass::new(0.707);
        blocks(&mut signal, |i, b| {
            low.run(b, if (i / 12) % 2 == 0 { OPEN } else { 400.0 });
            high.run(b, if (i / 9) % 2 == 0 { 0.0 } else { 500.0 });
        });
        let moving = roughest(&signal[100..]);
        assert!(moving < still + 0.0015, "{still} still, {moving} moving");
    }

    #[test]
    fn silence_goes_to_real_zero() {
        let mut low = Lowpass::new(0.707);
        let mut signal = noise(4800);
        signal.resize(48_000, 0.0);
        blocks(&mut signal, |_, b| low.run(b, 500.0));
        assert!(signal[40_000..].iter().all(|s| *s == 0.0));
    }
}
