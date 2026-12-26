//! Free end of the Postman's list. The clip owns the folds from the beard to the ground.
//! The last seven folds stay in world space so they lag behind turns and slide to a stop.

use crate::turn::{add, length, sub};

pub const FOLDS: usize = 7;
type Point = [f64; 3];

#[derive(Default)]
pub struct Paper {
    anchor: Point,
    ends: [Point; FOLDS],
    speed: [Point; FOLDS],
    ground: [f64; FOLDS],
    time: Option<f64>,
}

impl Paper {
    /// Sample block collision once per tick, outside rendering.
    pub fn terrain(&mut self, height: impl Fn(Point) -> Option<f64>) {
        for (ground, end) in self.ground.iter_mut().zip(self.ends) {
            // A fold pushed into a wall can sample the top of the next glass
            // block every tick. Keep its old support until it clears the wall.
            let surface = height(end).unwrap_or(self.anchor[1] - 3.0);
            if surface <= end[1] + 0.6 {
                *ground = surface;
            }
        }
    }

    /// The anchor and lengths are in blocks. Repeated passes at the same instant
    /// (including shadows) must see exactly the same state.
    pub fn pull(&mut self, now: f64, anchor: Point, yaw: f64, segment: f64) -> &[Point; FOLDS] {
        let elapsed = now - self.time.replace(now).unwrap_or(f64::NEG_INFINITY);
        if !(0.0..=0.25).contains(&elapsed) || length(sub(anchor, self.anchor)) > 2.0 {
            self.speed.fill([0.0; 3]);
            self.ground.fill(anchor[1] - 0.02);
            let back = [yaw.sin(), 0.0, -yaw.cos()];
            self.ends = std::array::from_fn(|i| add(anchor, back, segment * (i + 1) as f64));
        } else if elapsed > 0.0 {
            let steps = (elapsed * 90.0).ceil() as usize;
            let dt = elapsed / steps as f64;
            let delta = sub(anchor, self.anchor);
            for j in 1..=steps {
                let mut pin = add(self.anchor, delta, j as f64 / steps as f64);
                for i in 0..FOLDS {
                    let old = self.ends[i];
                    let floor = self.ground[i] + 0.02;
                    let friction = if old[1] <= floor + 0.01 { 15.0 } else { 4.0 };
                    let mut next = add(old, self.speed[i], dt * (-friction * dt).exp());
                    next[1] = (next[1] - 18.0 * dt * dt).max(floor);
                    // The preceding fold pulls this one. Limit the rise over a
                    // ledge to the length of one strip so the paper stays joined.
                    let d = sub(next, pin);
                    let dy = d[1].clamp(-segment * 0.98, segment * 0.98);
                    let span = (segment * segment - dy * dy).sqrt();
                    let horizontal = d[0].hypot(d[2]);
                    let (x, z) = if horizontal > 1e-8 {
                        (d[0] / horizontal, d[2] / horizontal)
                    } else {
                        (yaw.sin(), -yaw.cos())
                    };
                    pin = add(pin, [x * span, dy, z * span], 1.0);
                    self.speed[i] = sub(pin, old).map(|v| (v / dt).clamp(-9.0, 9.0));
                    self.ends[i] = pin;
                }
            }
        }
        self.anchor = anchor;
        &self.ends
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn free_folds_are_consecutive_and_relative_to_the_feet() {
        let model = crate::Model::find("krampus_postman").unwrap();
        let first = model.bone("list5").unwrap();
        for i in 0..FOLDS {
            let bone = &model.bones[first + i];
            assert_eq!(bone.name, format!("list{}", i + 5));
            assert_eq!(bone.parent, None);
            assert_eq!(bone.pivot, [0.0; 3]);
        }
    }

    #[test]
    fn list_drags_around_a_corner_stops_and_resets_after_a_jump() {
        let mut paper = Paper::default();
        let size = 7.0 / 16.0;
        paper.pull(0.0, [0.0; 3], 0.0, size);
        let at = [-0.5, 0.0, 0.0];
        let bent = *paper.pull(0.1, at, FRAC_PI_2, size);
        assert!(bent[6][2] < -2.0 && bent[6][0].abs() < 0.3);
        assert_eq!(bent, *paper.pull(0.1, at, FRAC_PI_2, size));
        let mut pin = at;
        for end in bent {
            assert!((length(sub(end, pin)) - size).abs() < 1e-6);
            pin = end;
        }
        for tick in 2..20 {
            paper.pull(tick as f64 / 10.0, at, FRAC_PI_2, size);
        }
        let stopped = paper.ends;
        paper.pull(2.0, at, FRAC_PI_2, size);
        assert!(stopped.iter().zip(paper.ends).all(|(&a, b)| length(sub(a, b)) < 0.001));
        let moved = paper.pull(2.1, [300.0, 5.0, 0.0], FRAC_PI_2, size);
        assert!((moved[6][0] - 300.0 - 7.0 * size).abs() < 1e-6);
    }

    #[test]
    fn a_window_cannot_lift_the_list_one_block_per_tick() {
        let mut paper = Paper::default();
        let anchor = [0.0, 0.02, 0.0];
        let rest = *paper.pull(0.0, anchor, 0.0, 7.0 / 16.0);
        for tick in 1..=135 {
            paper.terrain(|[_, y, z]| Some(if z < -1.0 { y.floor() + 1.0 } else { 0.0 }));
            let ends = paper.pull(tick as f64 / 20.0, anchor, 0.0, 7.0 / 16.0);
            assert!(ends.iter().zip(rest).all(|(&a, b)| length(sub(a, b)) < 1e-6));
        }
    }

    #[test]
    fn folds_follow_the_snow_and_hang_over_a_drop() {
        let mut paper = Paper::default();
        paper.pull(0.0, [0.0; 3], 0.0, 0.44);
        paper.terrain(|p| Some(if p[2] < -1.0 { -1.0 } else { 0.125 }));
        for i in 1..=10 {
            paper.pull(i as f64 / 10.0, [0.0; 3], 0.0, 0.44);
        }
        assert!(paper.ends[0][1] > 0.125 && paper.ends[6][1] < -0.9);
    }
}
