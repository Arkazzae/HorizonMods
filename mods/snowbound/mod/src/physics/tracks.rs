//! Tracks in the snow: two grooves behind a sled, prints behind hooves and paws. Every client keeps its own, nothing is
//! put into the world. They wear away with time, fastest in a blizzard.

use std::collections::{HashMap, VecDeque};

use crate::physics::maths::Vec3;
use crate::physics::tuning::tracks as n;

/// A flat mark on the snow.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    corners: [[f64; 2]; 4],
    /// Y of the snow under it.
    y: f64,
    /// 1 fresh, gone at 0.
    left: f64,
    dark: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foot {
    Hoof,
    Paw,
}

/// Where a ride touched the snow last.
#[derive(Clone, Copy, Debug, Default)]
struct Trace {
    runners: [Option<[f64; 2]>; 2],
    /// Blocks run since the last print, and whether the next one is a right foot.
    run: f64,
    right: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Tracks {
    marks: VecDeque<Mark>,
    rides: HashMap<u32, Trace>,
    /// The mark whose snow is looked at next.
    next: usize,
}

impl Tracks {
    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.marks.len()
    }

    /// The ride took off, or is gone: its next groove starts anew.
    pub fn lift(&mut self, ride: u32) {
        self.rides.remove(&ride);
    }

    fn add(&mut self, mark: Mark) {
        if self.marks.len() >= n::MOST {
            self.marks.pop_front();
            self.next = self.next.saturating_sub(1);
        }
        self.marks.push_back(mark);
    }

    /// Draws the groove of one runner on to where it is now. `snow` gives the height of the snow in a column, or `None`
    /// where there is none.
    pub fn groove(
        &mut self,
        ride: u32,
        runner: usize,
        to: [f64; 2],
        deep: bool,
        snow: impl Fn(f64, f64) -> Option<f64>,
    ) {
        let last = &mut self.rides.entry(ride).or_default().runners[runner];
        let Some(from) = *last else {
            *last = Some(to);
            return;
        };
        let way = [to[0] - from[0], to[1] - from[1]];
        let long = way[0].hypot(way[1]);
        if long < n::SHORTEST {
            return;
        }
        *last = Some(to);
        if long > n::LONGEST {
            return;
        }
        let half = if deep { n::DEEP_HALF } else { n::HALF };
        let side = [-way[1] / long * half, way[0] / long * half];
        let mut from_part = 0.0;
        for part in crossings(from, way) {
            let at = |k: f64| [from[0] + way[0] * k, from[1] + way[1] * k];
            let middle = at((from_part + part) / 2.0);
            if let Some(y) = snow(middle[0], middle[1]) {
                let (a, b) = (at(from_part), at(part));
                let corners = [
                    [a[0] + side[0], a[1] + side[1]],
                    [a[0] - side[0], a[1] - side[1]],
                    [b[0] - side[0], b[1] - side[1]],
                    [b[0] + side[0], b[1] + side[1]],
                ];
                self.add(Mark {
                    corners,
                    y,
                    left: 1.0,
                    dark: if deep { n::DEEP_DARK } else { n::DARK },
                });
            }
            from_part = part;
        }
    }

    /// Lets an animal that ran `way` blocks on leave a print, at `place(right)`, the middle of a left or right foot.
    pub fn feet(
        &mut self,
        ride: u32,
        way: f64,
        foot: Foot,
        heading: f64,
        place: impl Fn(bool) -> [f64; 2],
        snow: impl Fn(f64, f64) -> Option<f64>,
    ) {
        let stride = match foot {
            Foot::Hoof => n::HOOF_STRIDE,
            Foot::Paw => n::PAW_STRIDE,
        };
        let trace = self.rides.entry(ride).or_default();
        trace.run += way;
        if trace.run < stride {
            return;
        }
        trace.run %= stride;
        trace.right = !trace.right;
        let [x, z] = place(trace.right);
        let Some(y) = snow(x, z) else { return };
        let (sin, cos) = heading.sin_cos();
        let mut print = |corners: [[f64; 2]; 4]| {
            let corners = corners
                .map(|[left, front]| [x + front * sin + left * cos, z + front * cos - left * sin]);
            self.add(Mark {
                corners,
                y,
                left: 1.0,
                dark: n::PRINT_DARK,
            });
        };
        match foot {
            // two toes, spread a little at the front
            Foot::Hoof => {
                for s in [-1.0, 1.0] {
                    print([
                        [s * 0.02, -0.12],
                        [s * 0.1, -0.1],
                        [s * 0.12, 0.12],
                        [s * 0.05, 0.15],
                    ]);
                }
            }
            Foot::Paw => print([[-0.06, -0.07], [0.06, -0.07], [0.07, 0.08], [-0.07, 0.08]]),
        }
    }

    /// One tick passes. `storm` is 0 in calm weather and 1 in a blizzard. A few marks are checked against `snow`, so
    /// that none is left in the air over a hole.
    pub fn age(&mut self, storm: f64, snow: impl Fn(f64, f64, f64) -> bool) {
        let worn = 1.0
            / (20.0 * (n::SECONDS + (n::SECONDS_IN_STORM - n::SECONDS) * storm.clamp(0.0, 1.0)));
        for mark in &mut self.marks {
            mark.left -= worn;
        }
        while self.marks.front().is_some_and(|m| m.left <= 0.0) {
            self.marks.pop_front();
            self.next = self.next.saturating_sub(1);
        }
        for _ in 0..n::CHECKED.min(self.marks.len()) {
            if self.next >= self.marks.len() {
                self.next = 0;
            }
            let Some(mark) = self.marks.get(self.next) else {
                break;
            };
            let [x, z] = mark.middle();
            if snow(x, mark.y, z) {
                self.next += 1;
            } else {
                self.marks.remove(self.next);
            }
        }
    }

    /// Corners and strength, 0 to 1, of everything within sight of `eye`.
    pub fn seen(&self, eye: Vec3) -> impl Iterator<Item = ([Vec3; 4], f64)> + '_ {
        self.marks.iter().filter_map(move |mark| {
            let [x, z] = mark.middle();
            let away = (x - eye[0]).hypot(z - eye[2]);
            let near = ((n::SIGHT - away) / n::SIGHT_FADE).min(1.0);
            // it stays strong for most of its time and then fades
            let strength = mark.dark * (mark.left * 2.0).min(1.0) * near;
            (near > 0.0).then(|| {
                (
                    mark.corners.map(|[x, z]| [x, mark.y + n::ABOVE, z]),
                    strength,
                )
            })
        })
    }
}

impl Mark {
    fn middle(&self) -> [f64; 2] {
        [
            (self.corners[0][0] + self.corners[2][0]) / 2.0,
            (self.corners[0][1] + self.corners[2][1]) / 2.0,
        ]
    }
}

/// The parts of a way, 0 to 1, at which it enters another column of blocks, and its end.
fn crossings(from: [f64; 2], way: [f64; 2]) -> Vec<f64> {
    let mut parts = vec![1.0];
    for (start, long) in from.into_iter().zip(way) {
        if long == 0.0 {
            continue;
        }
        let (low, high) = if long > 0.0 {
            (start, start + long)
        } else {
            (start + long, start)
        };
        let mut edge = low.floor() + 1.0;
        while edge < high {
            parts.push((edge - start) / long);
            edge += 1.0;
        }
    }
    parts.sort_by(f64::total_cmp);
    parts.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: fn(f64, f64) -> Option<f64> = |_, _| Some(64.0);

    #[test]
    fn a_groove_follows_the_steps_of_the_ground() {
        let mut tracks = Tracks::default();
        let stairs = |x: f64, _: f64| Some(64.0 + x.floor());
        tracks.groove(1, 0, [0.5, 0.5], false, stairs);
        assert!(tracks.is_empty(), "one point is no line");
        tracks.groove(1, 0, [2.5, 0.5], false, stairs);
        let heights: Vec<f64> = tracks.marks.iter().map(|m| m.y).collect();
        assert_eq!(heights, [64.0, 65.0, 66.0]);
        for mark in &tracks.marks {
            let cells: Vec<f64> = mark
                .corners
                .iter()
                .map(|c| (c[0] - 1e-9 * (c[0] - mark.middle()[0]).signum()).floor())
                .collect();
            assert!(
                cells.iter().all(|c| *c == mark.middle()[0].floor()),
                "a strip hangs over an edge: {mark:?}"
            );
        }
    }

    #[test]
    fn there_are_none_without_snow_in_the_air_and_after_a_teleport() {
        let mut tracks = Tracks::default();
        for x in 0..5 {
            tracks.groove(1, 0, [f64::from(x), 0.5], false, |_, _| None);
        }
        assert!(tracks.is_empty());
        tracks.groove(1, 0, [4.5, 0.5], false, FLAT);
        let one = tracks.len();
        tracks.lift(1);
        tracks.groove(1, 0, [7.5, 0.5], false, FLAT);
        assert_eq!(tracks.len(), one, "it flew over that");
        tracks.groove(1, 0, [400.0, 0.5], false, FLAT);
        assert_eq!(tracks.len(), one);
    }

    #[test]
    fn a_long_ride_keeps_the_newest_tracks() {
        let mut tracks = Tracks::default();
        for i in 0..5000 {
            tracks.groove(1, 0, [f64::from(i) * 0.5, 0.5], false, FLAT);
            tracks.groove(1, 1, [f64::from(i) * 0.5, 1.2], false, FLAT);
        }
        assert_eq!(tracks.len(), n::MOST);
        assert!(tracks.marks.back().unwrap().middle()[0] > 2490.0);
        assert!(tracks.seen([2500.0, 65.0, 0.0]).count() > 50);
        assert_eq!(tracks.seen([0.0, 65.0, 0.0]).count(), 0, "too far away");
    }

    #[test]
    fn a_blizzard_wears_them_away_sooner() {
        let lasts = |storm: f64| {
            let mut tracks = Tracks::default();
            tracks.groove(1, 0, [0.2, 0.5], false, FLAT);
            tracks.groove(1, 0, [0.7, 0.5], false, FLAT);
            (0..100_000)
                .take_while(|_| (!tracks.is_empty(), tracks.age(storm, |_, _, _| true)).0)
                .count()
        };
        let (calm, storm) = (lasts(0.0), lasts(1.0));
        assert!(calm > 20 * 60 && storm < calm / 3, "{calm} {storm}");
    }

    #[test]
    fn a_mark_goes_with_the_block_under_it() {
        let mut tracks = Tracks::default();
        for x in 0..10 {
            tracks.groove(1, 0, [f64::from(x) + 0.01, 0.5], false, FLAT);
        }
        let in_column = |tracks: &Tracks, x: f64| {
            tracks
                .marks
                .iter()
                .filter(|m| m.middle()[0].floor() == x)
                .count()
        };
        assert!(in_column(&tracks, 4.0) > 0);
        let others = tracks.len() - in_column(&tracks, 4.0);
        for _ in 0..20 {
            tracks.age(0.0, |x, y, _| y == 64.0 && x.floor() != 4.0);
        }
        assert_eq!((in_column(&tracks, 4.0), tracks.len()), (0, others));
    }

    #[test]
    fn feet_go_left_and_right() {
        let mut tracks = Tracks::default();
        for _ in 0..40 {
            tracks.feet(
                7,
                0.5,
                Foot::Hoof,
                0.0,
                |right| [if right { -0.2 } else { 0.2 }, 0.0],
                FLAT,
            );
        }
        let left = tracks.marks.iter().filter(|m| m.middle()[0] > 0.0).count();
        let right = tracks.len() - left;
        assert!(
            left > 4 && left.abs_diff(right) <= 2,
            "{left} left and {right} right"
        );
    }

    #[test]
    fn crossings_split_a_slanting_way() {
        let parts = crossings([0.5, 0.5], [2.0, -1.0]);
        assert_eq!(parts, [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(crossings([0.2, 0.2], [0.0, 0.3]), [1.0]);
    }
}
