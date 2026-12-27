//! The rope as it is seen: links with weight that trail behind the hook, sag, lie on blocks and hum when they are
//! pulled tight. Only a picture. What holds the player is in the parent module.

use crate::TICK;
use crate::maths::{Vec3, add, length, scale, sub};
use crate::tuning::line::*;

/// The joints of the rope, from the hook to the hand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub at: Vec<Vec3>,
    /// The joints a tick ago, for drawing between two ticks.
    pub before: Vec<Vec3>,
    was: Vec<Vec3>,
}

/// The place this far along a path.
fn along(path: &[Vec3], mut way: f64) -> Vec3 {
    for pair in path.windows(2) {
        let long = length(sub(pair[1], pair[0]));
        if way <= long && long > 0.0 {
            return add(pair[0], scale(sub(pair[1], pair[0]), way / long));
        }
        way -= long;
    }
    path.last().copied().unwrap_or_default()
}

impl Line {
    /// One tick. `path` goes from the hook over the corners to the hand, `out` is how much rope is out. `free` gives
    /// the nearest place to a point where the rope fits, `None` where it already does.
    pub fn step(&mut self, path: &[Vec3], out: f64, free: impl Fn(Vec3) -> Option<Vec3>) {
        let (Some(&hook), Some(&hand)) = (path.first(), path.last()) else {
            return;
        };
        let straight: f64 = path.windows(2).map(|p| length(sub(p[1], p[0]))).sum();
        let out = out.max(straight);
        let count = (out / LINK).ceil().clamp(2.0, MOST as f64) as usize + 1;
        // rope leaves and enters the launcher, so links come and go at the hand
        for joints in [&mut self.at, &mut self.was] {
            joints.resize(count, hand);
        }
        self.before.clone_from(&self.at);
        let link = out / (count - 1) as f64;
        // 1 when it is pulled tight, 0 when it hangs freely
        let tight = (1.0 - (out - straight) / (out * SLACK).max(1e-6)).clamp(0.0, 1.0);
        let dt = TICK / f64::from(STEPS);
        for _ in 0..STEPS {
            for i in 1..count - 1 {
                let now = self.at[i];
                let mut next = add(now, scale(sub(now, self.was[i]), AIR));
                next[1] -= WEIGHT * dt * dt;
                if tight > 0.0 {
                    let place = along(path, straight * i as f64 / (count - 1) as f64);
                    next = add(next, scale(sub(place, next), tight * STIFF));
                }
                (self.was[i], self.at[i]) = (now, next);
            }
            for round in 0..ROUNDS {
                (self.at[0], self.at[count - 1]) = (hook, hand);
                for k in 1..count {
                    // from either end in turns, or the rope would drift towards one of them
                    let i = if round % 2 == 0 { k } else { count - k };
                    let way = sub(self.at[i], self.at[i - 1]);
                    let long = length(way);
                    if long <= link || long == 0.0 {
                        continue;
                    }
                    let (a, b) = match i {
                        1 if count == 2 => (0.0, 0.0),
                        1 => (0.0, 1.0),
                        _ if i == count - 1 => (1.0, 0.0),
                        _ => (0.5, 0.5),
                    };
                    let back = scale(way, (long - link) / long);
                    self.at[i - 1] = add(self.at[i - 1], scale(back, a));
                    self.at[i] = sub(self.at[i], scale(back, b));
                }
            }
            for i in 1..count - 1 {
                if let Some(place) = free(self.at[i]) {
                    self.at[i] = place;
                    // it rubs against what it lies on
                    self.was[i] = add(self.was[i], scale(sub(place, self.was[i]), RUB));
                }
            }
        }
        (self.at[0], self.at[count - 1]) = (hook, hand);
        (self.was[0], self.was[count - 1]) = (hook, hand);
    }

    /// The joints between two ticks, with the ends where they are drawn this frame.
    pub fn frame(&self, partial: f64, hook: Vec3, hand: Vec3) -> Vec<Vec3> {
        let count = self.at.len();
        let mut joints: Vec<Vec3> = (0..count)
            .map(|i| {
                let before = self.before.get(i).copied().unwrap_or(self.at[i]);
                add(before, scale(sub(self.at[i], before), partial))
            })
            .collect();
        let (Some(first), Some(last)) = (joints.first().copied(), joints.last().copied()) else {
            return joints;
        };
        let (from, to) = (sub(hook, first), sub(hand, last));
        for (i, joint) in joints.iter_mut().enumerate() {
            let t = i as f64 / (count - 1).max(1) as f64;
            *joint = add(*joint, add(scale(from, 1.0 - t), scale(to, t)));
        }
        joints
    }

    /// Shakes the rope sideways: the hook just bit.
    pub fn pluck(&mut self, by: f64) {
        let count = self.at.len();
        for i in 1..count.saturating_sub(1) {
            let t = i as f64 / (count - 1) as f64;
            // two waves that don't meet, so that it isn't a neat curve
            let up = (t * 9.4).sin() * (1.0 - t) + (t * 23.0).sin() * 0.4;
            self.was[i][1] -= up * by;
            self.was[i][0] -= (t * 14.0).cos() * by * 0.4;
        }
    }
}
