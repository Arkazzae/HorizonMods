//! How a ride looks from the seat: smooth over the steps of the blocks, and a little alive.

use crate::physics::tuning::view as n;

/// Takes the jolts out of a way over blocks. The game's player goes up and down with every step; what is drawn follows
/// with a height and a speed of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smooth {
    y: f64,
    rise: f64,
}

impl Smooth {
    pub fn new(feet: f64) -> Self {
        Self { y: feet, rise: 0.0 }
    }

    /// The next tick, with the feet at the given height. Returns how far above them the ride is drawn.
    pub fn step(&mut self, feet: f64, airborne: bool) -> f64 {
        if (feet - self.y).abs() > n::JUMP_CUT {
            *self = Self::new(feet);
            return 0.0;
        }
        let (follow, learn) = if airborne { n::FOLLOW_AIR } else { n::FOLLOW };
        let ahead = self.y + self.rise;
        let off = feet - ahead;
        self.y = (ahead + off * follow).clamp(feet - n::BELOW, feet + n::ABOVE);
        self.rise += off * learn;
        self.y - feet
    }
}

/// What the driver's camera does besides following.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    /// Degrees, leaning into the turn.
    pub lean: f64,
    /// The view is this many times wider.
    pub wide: f64,
    /// Degrees the view nods, down first.
    pub nod: f64,
    nod_speed: f64,
}

impl Feel {
    pub fn new() -> Self {
        Self {
            wide: 1.0,
            ..Self::default()
        }
    }

    /// The next tick: speed in blocks a second, steering 1 to the left, and the knocks of [`crate::physics::Look`].
    pub fn step(&mut self, speed: f64, steer: f64, landed: f64, bumped: f64) {
        let lean = steer * (speed / n::LEAN_FULL_AT).clamp(0.0, 1.0) * n::LEAN;
        self.lean += (lean - self.lean) * n::EASE;
        let wide = 1.0 + ((speed - n::WIDER_FROM) / n::WIDER_OVER).clamp(0.0, 1.0) * n::WIDER;
        self.wide += (wide - self.wide) * n::EASE;
        self.nod_speed += (landed - n::NOD_FROM).max(0.0) * n::NOD_LANDING + bumped * n::NOD_BUMP;
        // a spring that swings once
        self.nod_speed += -self.nod * n::NOD_SPRING - self.nod_speed * n::NOD_DAMPING;
        self.nod = (self.nod + self.nod_speed).clamp(-n::NOD_MOST, n::NOD_MOST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How unsteady a line is: the greatest change of its speed in one tick.
    fn jolt(line: &[f64]) -> f64 {
        line.windows(3)
            .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
            .fold(0.0, f64::max)
    }

    #[test]
    fn stairs_of_blocks_are_drawn_as_a_slope() {
        // 8 blocks a second down stairs with a step every 3 blocks; the ride itself already rounds the edges a little
        let feet: Vec<f64> = (0..200)
            .map(|i| -(f64::from(i) * 0.4 / 3.0).floor())
            .collect();
        let mut smooth = Smooth::new(feet[0]);
        let drawn: Vec<f64> = feet.iter().map(|y| y + smooth.step(*y, false)).collect();
        assert!(
            jolt(&drawn[20..]) < jolt(&feet) * 0.65,
            "{} of {}",
            jolt(&drawn[20..]),
            jolt(&feet)
        );
        for (y, feet) in drawn.iter().zip(&feet) {
            assert!((-n::BELOW - 1e-9..=n::ABOVE + 1e-9).contains(&(y - feet)));
        }
    }

    #[test]
    fn it_stays_with_the_feet_on_the_flat_in_a_fall_and_after_a_teleport() {
        let mut smooth = Smooth::new(10.0);
        assert!((0..50).all(|_| smooth.step(10.0, false) == 0.0));
        let mut y = 10.0;
        for i in 0..30 {
            y -= 0.05 * f64::from(i);
            assert!(smooth.step(y, true).abs() < 0.2);
        }
        assert_eq!(smooth.step(300.0, false), 0.0);
        for _ in 0..40 {
            smooth.step(300.0, false);
        }
        assert!(smooth.step(300.0, false).abs() < 1e-3);
    }

    #[test]
    fn the_view_comes_to_rest() {
        let mut feel = Feel::new();
        let mut deepest = 0.0_f64;
        feel.step(20.0, 1.0, 15.0, 0.0);
        for _ in 0..30 {
            feel.step(20.0, 1.0, 0.0, 0.0);
            deepest = deepest.max(feel.nod);
        }
        assert!((0.5..=n::NOD_MOST).contains(&deepest), "{deepest}");
        assert!(feel.lean > n::LEAN * 0.9 && feel.wide > 1.0 + n::WIDER * 0.9);
        for _ in 0..80 {
            feel.step(0.0, 0.0, 0.0, 0.0);
        }
        assert!(
            feel.lean.abs() < 0.01 && (feel.wide - 1.0).abs() < 0.001 && feel.nod.abs() < 0.01,
            "{feel:?}"
        );
    }
}
