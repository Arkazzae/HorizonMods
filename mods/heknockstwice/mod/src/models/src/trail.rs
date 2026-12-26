//! A long body goes the way its head went. The leviathan is 80 blocks long, so no clip can bend it around a corner.

use std::collections::VecDeque;

use crate::turn::{add, ahead, angles, dot, length, look, sub, times, transposed, turn};

/// Blocks between two remembered places.
const STEP: f64 = 0.5;
/// A head that moves further than this in one tick was put there, so the whole body goes with it.
const JUMP: f64 = 8.0;
/// The most one piece bends from the one in front of it, in radians.
const BEND: f64 = 0.45;

/// Where the head of a long body was. Places are in blocks, in the world.
#[derive(Clone, Debug)]
pub struct Trail {
    /// The head at the start of this tick and at its end.
    was: [f64; 3],
    now: [f64; 3],
    /// Older places, from the newest to the oldest.
    behind: VecDeque<[f64; 3]>,
    length: f64,
}

impl Trail {
    /// The body lies straight behind a head that looks this way (degrees, 0 is south and 90 west).
    pub fn new(head: [f64; 3], yaw: f32, length: f64) -> Self {
        let [x, _, z] = ahead(&look([f64::from(-yaw.to_radians()), 0.0]));
        Self { was: head, now: head, behind: [[head[0] - x * length, head[1], head[2] - z * length]].into(), length }
    }

    /// The head is here now. Belongs to every tick.
    pub fn follow(&mut self, head: [f64; 3]) {
        if length(sub(head, self.now)) > JUMP {
            let by = sub(head, self.now);
            self.behind.iter_mut().for_each(|p| *p = add(*p, by, 1.0));
            self.now = head;
        }
        if self.behind.front().is_none_or(|p| length(sub(self.now, *p)) >= STEP) {
            self.behind.push_front(self.now);
            self.behind.truncate((self.length / STEP) as usize + 2);
        }
        (self.was, self.now) = (self.now, head);
    }

    /// How every piece of the body is turned (radians around x, y and z) compared to the one in front of it.
    ///
    /// `yaw` is the way the body faces, `head` how the head is turned on it and `pieces` their lengths in blocks.
    pub fn bends(&self, partial: f32, yaw: f32, head: [f32; 3], pieces: &[f64]) -> Vec<[f32; 3]> {
        let mut at = add(self.was, sub(self.now, self.was), f64::from(partial));
        let mut before = times(&look([f64::from(-yaw.to_radians()), 0.0]), &turn(head.map(f64::from)));
        let (start, mut from_head) = (at, 0.0);
        let bend = |piece: &f64| {
            from_head += piece;
            let old = ahead(&before);
            let mut front = sub(at, self.place(start, from_head));
            let size = length(front);
            front = if size > 1e-6 { front.map(|v| v / size) } else { old };
            // A head that turns on the spot swings the body behind it instead of breaking its neck.
            let angle = dot(front, old).clamp(-1.0, 1.0).acos();
            if angle > BEND {
                let aside = add(front, old, -dot(front, old));
                let aside = if length(aside) > 1e-6 { aside } else { before[0] };
                let size = length(aside);
                front = add(old.map(|v| v * BEND.cos()), aside, BEND.sin() / size);
            }
            at = add(at, front, -piece);
            let now = look([front[0].atan2(front[2]), -front[1].clamp(-1.0, 1.0).asin()]);
            let bend = angles(&times(&transposed(&before), &now));
            before = now;
            bend
        };
        pieces.iter().map(bend).collect()
    }

    /// The place this far behind the head, measured along the way it went.
    fn place(&self, head: [f64; 3], mut far: f64) -> [f64; 3] {
        let (mut from, mut way) = (head, [0.0; 3]);
        for &to in &self.behind {
            let (step, size) = (sub(to, from), length(sub(to, from)));
            if size < 1e-6 {
                continue;
            }
            way = step.map(|v| v / size);
            if size >= far {
                return add(from, way, far);
            }
            far -= size;
            from = to;
        }
        add(from, way, far)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIECES: [f64; 6] = [4.0; 6];

    /// Ends of the pieces as the renderer would put them, from the bends alone.
    fn body(trail: &Trail, yaw: f32, head: [f32; 3]) -> Vec<[f64; 3]> {
        let mut frame = times(&look([f64::from(-yaw.to_radians()), 0.0]), &turn(head.map(f64::from)));
        let mut at = trail.now;
        let mut ends = vec![at];
        for (bend, piece) in trail.bends(1.0, yaw, head, &PIECES).into_iter().zip(PIECES) {
            frame = times(&frame, &turn(bend.map(f64::from)));
            at = add(at, ahead(&frame), -piece);
            ends.push(at);
        }
        ends
    }

    fn near(a: [f64; 3], b: [f64; 3], far: f64) -> bool {
        length(sub(a, b)) < far
    }

    #[test]
    fn a_new_body_is_straight() {
        let trail = Trail::new([0.0, 50.0, 0.0], 90.0, 30.0);
        assert!(trail.bends(0.5, 90.0, [0.0; 3], &PIECES).iter().flatten().all(|v| v.abs() < 1e-4));
        // It looks west, so the body lies to the east.
        assert!(near(body(&trail, 90.0, [0.0; 3])[6], [24.0, 50.0, 0.0], 1e-3));
        // A head that looks around doesn't swing the body, only its neck.
        let ends = body(&trail, 90.0, [0.2, 0.4, 0.1]);
        assert!(near(ends[6], [24.0, 50.0, 0.0], 1e-3), "{ends:?}");
    }

    #[test]
    fn the_body_goes_around_the_corner_after_the_head() {
        let mut trail = Trail::new([0.0, 50.0, 0.0], 0.0, 30.0);
        // South, then a wide turn to the west, going down all the time.
        let mut at = [0.0, 50.0, 0.0];
        let mut way = Vec::new();
        for tick in 0..260 {
            let yaw = ((f64::from(tick) - 100.0) / 80.0).clamp(0.0, 1.0) * 90.0;
            at = [at[0] - yaw.to_radians().sin() * 0.2, at[1] - 0.03, at[2] + yaw.to_radians().cos() * 0.2];
            trail.follow(at);
            way.push(at);
        }
        for (i, end) in body(&trail, 90.0, [0.0; 3]).into_iter().enumerate().skip(1) {
            assert!(way.iter().any(|p| near(*p, end, 0.5)), "piece {i} is off the way: {end:?}");
        }
    }

    #[test]
    fn nothing_breaks_when_it_turns_back_or_is_moved() {
        let mut trail = Trail::new([0.0; 3], 0.0, 30.0);
        for bend in trail.bends(1.0, 180.0, [0.0; 3], &PIECES) {
            assert!(
                turn(bend.map(f64::from))
                    .iter()
                    .zip([1.0, 1.0, 1.0])
                    .enumerate()
                    .all(|(i, (row, one))| row[i] > BEND.cos() * one - 0.2)
            );
        }
        trail.follow([500.0, 80.0, -20.0]);
        assert!(near(body(&trail, 0.0, [0.0; 3])[6], [500.0, 80.0, -44.0], 1e-3));
        for _ in 0..500 {
            trail.follow([500.0, 80.0, -20.0]);
        }
        assert!(trail.behind.len() < 70);
    }
}
