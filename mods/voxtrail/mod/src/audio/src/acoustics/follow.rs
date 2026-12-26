//! How the way of a voice changes over time: at once when it is near, slowly when it is far away, where the copy of the
//! blocks ends and walls come into it from one moment to the next.

use super::Heard;
use crate::tuning::{WALLS_FOLLOW, WALLS_FOLLOW_AT};

/// The way of one voice, as it was a moment ago.
#[derive(Clone, Copy, Debug, Default)]
pub struct Trail {
    now: Option<Now>,
}

#[derive(Clone, Copy, Debug)]
struct Now {
    gain: f32,
    echo: f32,
    /// The lowpass in octaves.
    octaves: f32,
    /// How far aside of the mouth the voice seems to come from.
    aside: [f64; 3],
}

impl Trail {
    /// The voice is somewhere else now: nothing glides there.
    pub fn forget(&mut self) {
        self.now = None;
    }

    /// Goes on by so many seconds towards what is `heard` of a mouth at `mouth`.
    pub fn step(&mut self, seconds: f32, ear: [f64; 3], mouth: [f64; 3], heard: Heard) -> Heard {
        let numbers = [heard.gain, heard.echo, heard.lowpass];
        if numbers.iter().any(|v| !v.is_finite()) || heard.from.iter().chain(&mouth).any(|v| !v.is_finite()) {
            // It would never glide away from there again.
            return heard;
        }
        let goal = Now {
            gain: heard.gain.clamp(0.0, 1.0),
            echo: heard.echo.clamp(0.0, 1.0),
            octaves: heard.lowpass.max(10.0).log2(),
            aside: std::array::from_fn(|i| heard.from[i] - mouth[i]),
        };
        let was = self.now.unwrap_or(goal);
        let far = (0..3).map(|i| (mouth[i] - ear[i]).powi(2)).sum::<f64>().sqrt() as f32;
        let [near, edge] = WALLS_FOLLOW_AT;
        let slow = ((far - near) / (edge - near)).clamp(0.0, 1.0);
        let share = 1.0 - (-seconds / (WALLS_FOLLOW[0] + (WALLS_FOLLOW[1] - WALLS_FOLLOW[0]) * slow)).exp();
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let now = Now {
            gain: mix(was.gain, goal.gain),
            echo: mix(was.echo, goal.echo),
            octaves: mix(was.octaves, goal.octaves),
            aside: std::array::from_fn(|i| was.aside[i] + (goal.aside[i] - was.aside[i]) * f64::from(share)),
        };
        self.now = Some(now);
        Heard {
            gain: now.gain,
            echo: now.echo,
            lowpass: now.octaves.exp2(),
            from: std::array::from_fn(|i| mouth[i] + now.aside[i]),
        }
    }
}
