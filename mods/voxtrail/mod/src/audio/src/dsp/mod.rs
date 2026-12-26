//! Sound processing: filters, reverb, radio, bubbles. All of it works on blocks of samples in place, at most
//! [`BLOCK`] at a time, and allocates only when it is made.

pub mod bubbles;
pub mod desk;
pub mod ear;
pub mod filter;
pub mod limiter;
pub mod radio;
pub mod reverb;
pub mod stretch;
pub mod throat;

/// The longest block, 10 ms: what is mixed at a time.
pub const BLOCK: usize = crate::FRAME / 2;

const RATE: f32 = crate::RATE as f32;

/// Below this nobody hears anything: -100 dB.
pub(crate) const SILENCE: f32 = 1e-5;

/// Decibels to a factor.
pub fn db(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// How much of the way to go per step, to be there (to 1/e) after `seconds`.
fn pace(seconds: f32, steps_per_second: f32) -> f32 {
    1.0 - (-1.0 / (seconds * steps_per_second)).exp()
}

/// The loudest sample.
pub fn peak(block: &[f32]) -> f32 {
    block.iter().fold(0.0, |m, s| m.max(s.abs()))
}

/// White noise and dice for sounds. Needn't be good, only quick.
#[derive(Clone, Debug)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// -1 to 1.
    pub fn sample(&mut self) -> f32 {
        self.next() as i32 as f32 / 2_147_483_648.0
    }

    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.next() as f32 / 4_294_967_296.0
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// A value that goes to its goal in steps too small to hear.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub now: f32,
    pace: f32,
}

impl Glide {
    pub fn new(now: f32, seconds: f32) -> Self {
        Self { now, pace: pace(seconds, RATE) }
    }

    pub fn step(&mut self, goal: f32) -> f32 {
        self.now += (goal - self.now) * self.pace;
        self.now
    }

    /// Settled at zero: nothing to do.
    pub fn resting(&mut self, goal: f32) -> bool {
        if goal == 0.0 && self.now.abs() < SILENCE {
            self.now = 0.0;
            return true;
        }
        false
    }
}

/// Wanders between 0 and 1 without a rhythm: a new goal after every `shortest` to `longest` seconds, a soft curve there.
#[derive(Clone, Debug)]
pub struct Wander {
    from: f32,
    to: f32,
    at: f32,
    speed: f32,
    shortest: f32,
    longest: f32,
}

impl Wander {
    pub fn new(shortest: f32, longest: f32) -> Self {
        Self { from: 0.5, to: 0.5, at: 1.0, speed: 0.0, shortest, longest }
    }

    pub fn step(&mut self, noise: &mut Noise) -> f32 {
        self.at += self.speed;
        if self.at >= 1.0 {
            (self.from, self.to, self.at) = (self.to, noise.unit(), 0.0);
            self.speed = 1.0 / (noise.range(self.shortest, self.longest) * RATE);
        }
        self.from + (self.to - self.from) * self.at * self.at * (3.0 - 2.0 * self.at)
    }
}

/// How loud a voice is right now: up at once, down slowly.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    pub now: f32,
    up: f32,
    down: f32,
}

impl Follow {
    pub fn new(up: f32, down: f32) -> Self {
        Self { now: 0.0, up: pace(up, RATE), down: pace(down, RATE) }
    }

    pub fn step(&mut self, sample: f32) -> f32 {
        let loud = sample.abs();
        self.now += (loud - self.now) * if loud > self.now { self.up } else { self.down };
        self.now
    }
}

/// The last `N` samples, readable between two of them. `N` is a power of two.
#[derive(Clone)]
pub struct Past<const N: usize> {
    samples: [f32; N],
    /// Where the next one goes.
    head: usize,
}

impl<const N: usize> Past<N> {
    pub fn new() -> Self {
        const { assert!(N.is_power_of_two()) };
        Self { samples: [0.0; N], head: 0 }
    }

    pub fn push(&mut self, sample: f32) {
        self.samples[self.head & (N - 1)] = sample;
        self.head = self.head.wrapping_add(1);
    }

    /// The sample `ago` steps back, 0 is the newest.
    pub fn back(&self, ago: usize) -> f32 {
        self.samples[self.head.wrapping_sub(1 + ago) & (N - 1)]
    }

    /// Between samples, on a curve through four of them. Exact when `ago` is whole; needs `ago` from 0 to N - 4.
    pub fn at(&self, ago: f32) -> f32 {
        let whole = ago as usize;
        let t = ago - whole as f32;
        if t == 0.0 {
            return self.back(whole);
        }
        curve(self.back(whole.saturating_sub(1)), self.back(whole), self.back(whole + 1), self.back(whole + 2), t)
    }
}

impl<const N: usize> Default for Past<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// From `b` to `c` by `t`, with the neighbours on both sides (Catmull and Rom).
fn curve(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let (u, v, w) = (c - a, 2.0 * a - 5.0 * b + 4.0 * c - d, 3.0 * (b - c) + d - a);
    b + 0.5 * t * (u + t * (v + t * w))
}

#[cfg(test)]
pub(crate) mod test {
    //! Signals to try things on, and ways to look at what came out.

    use super::*;

    pub fn tone(hz: f32, samples: usize) -> Vec<f32> {
        (0..samples).map(|i| (std::f32::consts::TAU * hz * i as f32 / RATE).sin() * 0.5).collect()
    }

    pub fn noise(samples: usize) -> Vec<f32> {
        let mut noise = Noise::new(7);
        (0..samples).map(|_| noise.sample() * 0.5).collect()
    }

    /// Something like a voice: pulses of a throat through three resonances, in syllables.
    pub fn speech(hz: f32, samples: usize) -> Vec<f32> {
        let mut formants = [600.0, 1300.0, 2700.0].map(|hz| filter::Band::new(hz, 8.0));
        let (mut phase, mut noise) = (0.0f32, Noise::new(3));
        (0..samples)
            .map(|i| {
                let t = i as f32 / RATE;
                let syllable = (std::f32::consts::TAU * 3.0 * t).sin().max(0.0).sqrt();
                phase += hz * (1.0 + 0.05 * (5.0 * t).sin()) / RATE;
                let pulse = if phase >= 1.0 { 1.0 } else { 0.0 };
                phase = phase.fract();
                let throat = (pulse * 6.0 + noise.sample() * 0.02) * syllable;
                (formants[0].step(throat) + formants[1].step(throat) * 0.5 + formants[2].step(throat) * 0.25)
                    .clamp(-1.0, 1.0)
            })
            .collect()
    }

    pub fn rms(signal: &[f32]) -> f32 {
        (signal.iter().map(|s| f64::from(s * s)).sum::<f64>() / signal.len().max(1) as f64).sqrt() as f32
    }

    pub fn in_db(ratio: f32) -> f32 {
        20.0 * ratio.max(1e-12).log10()
    }

    /// How much of one frequency there is, as the height of a sine.
    pub fn at_hz(signal: &[f32], hz: f32) -> f32 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, s) in signal.iter().enumerate() {
            let window = 1.0 - (std::f64::consts::TAU * i as f64 / signal.len() as f64).cos();
            let (sin, cos) = (std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(RATE)).sin_cos();
            re += f64::from(*s) * cos * window;
            im += f64::from(*s) * sin * window;
        }
        (2.0 * re.hypot(im) / signal.len() as f64) as f32
    }

    /// The hardest corner in a signal: a click is one, a low tone has none. The third difference, so that whatever is
    /// smooth almost disappears.
    pub fn roughest(signal: &[f32]) -> f32 {
        signal.windows(4).map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs()).fold(0.0, f32::max)
    }

    /// Runs something block by block.
    pub fn blocks(signal: &mut [f32], mut run: impl FnMut(usize, &mut [f32])) {
        for (i, block) in signal.chunks_mut(BLOCK).enumerate() {
            run(i, block);
        }
    }

    #[test]
    fn the_past_can_be_read_between_samples() {
        let mut past = Past::<256>::new();
        let signal = tone(1000.0, 200);
        signal.iter().for_each(|s| past.push(*s));
        assert_eq!(past.at(0.0), signal[199]);
        assert_eq!(past.at(50.0), signal[149]);
        let between = (std::f32::consts::TAU * 1000.0 * 148.5 / RATE).sin() * 0.5;
        assert!((past.at(50.5) - between).abs() < 1e-3);
    }
}
