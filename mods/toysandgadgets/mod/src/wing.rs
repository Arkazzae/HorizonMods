//! The glider over the player's head: a canopy on a wooden frame, and the player hanging below it by two handles. Both
//! cameras draw the same one. In blocks: +x right, +y up, the front along -z.

use crate::feel::{Pose, Spot, cross, dot, ease, mix, mix3, unit, wobble};
use crate::gear::Flight;
use crate::gear_models::Part;
use crate::in_hand::{Pen, X, Y, Z};

/// From the ridge to an eave and from the middle to either end, in the pixels of `glider_wing`.
const EAVE: f32 = 14.5;
const END: f32 = 8.1;
/// How steep the cloth hangs from the ridge, folded and spread, in degrees.
const FOLDED: f32 = 84.0;
const SPREAD: f32 = 23.0;
/// From the middle of a handle to the cords at its ends, in its pixels.
const HANDLE: f32 = 3.4;

/// How fast it flies, 0 to 1.
pub fn fast(speed: f32) -> f32 {
    (speed / 24.0).clamp(0.0, 1.0)
}
/// The arms go up with the bundle, then it unfolds and the cords come down to the hands.
pub fn raised(open: f32) -> f32 {
    ease(open, 0.0, 0.45)
}
fn unfolded(open: f32) -> f32 {
    ease(open, 0.4, 0.95)
}
/// The jerk with which the cloth catches the air.
pub fn caught(aloft: f32) -> f32 {
    wobble(aloft - 0.36, 12.0, 0.17)
}

pub struct Wing {
    /// The middle of the ridge.
    pub top: Pose,
    pub size: f32,
    pub flight: Flight,
    /// Seconds, for what the wind does.
    pub time: f32,
    /// How far the handles are turned out of the way of the flight, in degrees.
    pub across: f32,
}

impl Wing {
    /// The slope of the right half, `side` 1, or of the left one, -1, in degrees, and how much of its width is out.
    fn half(&self, side: f32) -> [f32; 2] {
        let Flight {
            open, bank, speed, ..
        } = self.flight;
        let out = unfolded(open);
        let fast = fast(speed);
        let flaps = (0.7 + 0.8 * fast) * (self.time * (3.0 + 6.0 * fast) + side).sin()
            + 0.9 * fast * (self.time * 31.0 - side).sin();
        let slope = mix(FOLDED, SPREAD, out)
            + out * (flaps + 3.0 * bank * side - 9.0 * caught(self.flight.aloft));
        [slope, mix(0.3, 1.0, out)]
    }
    fn point(&self, spot: Spot) -> Spot {
        let by = self.top.way(spot.map(|v| v / 16.0 * self.size));
        std::array::from_fn(|i| self.top.at[i] + by[i])
    }
    /// A corner of the frame: right or left, back or front.
    pub fn corner(&self, side: f32, end: f32) -> Spot {
        let [slope, out] = self.half(side);
        let (sin, cos) = slope.to_radians().sin_cos();
        self.point([side * EAVE * out * cos, -EAVE * out * sin, end * END])
    }

    /// `hands` are the right and the left one. The handles in them have this size.
    pub fn draw(&self, pen: &mut Pen<'_>, hands: [Spot; 2], handle: f32) {
        let out = unfolded(self.flight.open);
        if out <= 0.0 {
            return;
        }
        pen.draw.push();
        turned(pen, self.top);
        pen.draw.scale([self.size; 3]);
        for side in [1.0, -1.0] {
            let [slope, width] = self.half(side);
            pen.draw.push();
            if side < 0.0 {
                pen.draw.rotate_about(Y, 180.0, [0.0; 3]);
            }
            pen.draw.rotate_about(Z, -slope, [0.0; 3]);
            pen.draw.scale([width, 1.0, 1.0]);
            pen.draw.translate([-0.5; 3]);
            pen.part(Part::GliderWing);
            pen.draw.pop();
        }
        pen.draw.translate([-0.5; 3]);
        pen.part(Part::GliderRidge);
        pen.draw.pop();

        for end in [-1.0, 1.0] {
            let [right, left] = [1.0, -1.0].map(|side| self.corner(side, end));
            stretched(pen, Part::GliderBeam, left, right, self.size);
            let middle = mix3(left, right, 0.5);
            let ridge = self.point([0.0, 0.0, end * END]);
            stretched(pen, Part::GliderBeam, middle, ridge, self.size);
        }
        let down = ease(self.flight.open, 0.45, 0.75);
        if down <= 0.0 {
            return;
        }
        for (side, hand) in [1.0, -1.0].into_iter().zip(hands) {
            let corners = [-1.0, 1.0].map(|end| self.corner(side, end));
            // The handle lies along the frame and hangs where the two cords pull it.
            let back = unit(std::array::from_fn(|i| corners[1][i] - corners[0][i]));
            let out = self.top.way([side, 0.0, 0.0]);
            let (sin, cos) = self.across.to_radians().sin_cos();
            let along = unit(std::array::from_fn(|i| back[i] * cos + out[i] * sin));
            let up = std::array::from_fn(|i| (corners[0][i] + corners[1][i]) * 0.5 - hand[i]);
            let across = unit(cross(up, along));
            let pose = Pose::of(hand, across, cross(along, across));
            for (corner, end) in corners.into_iter().zip([-1.0, 1.0]) {
                let to: Spot =
                    std::array::from_fn(|i| hand[i] + along[i] * end * HANDLE / 16.0 * handle);
                stretched(
                    pen,
                    Part::GliderCord,
                    corner,
                    mix3(corner, to, down),
                    handle,
                );
                pen.draw.push();
                pen.draw.translate(corner);
                pen.draw.scale([self.size; 3]);
                pen.draw.translate([-0.5; 3]);
                pen.part(Part::GliderJoint);
                pen.draw.pop();
            }
            if down > 0.9 {
                pen.draw.push();
                turned(pen, pose);
                pen.draw.scale([handle; 3]);
                pen.draw.translate([-0.5; 3]);
                pen.part(Part::GliderHandle);
                pen.draw.pop();
            }
        }
    }
}

/// Into the space of something that is turned like this about its middle.
fn turned(pen: &mut Pen<'_>, pose: Pose) {
    pen.draw.translate(pose.at);
    for (axis, angle) in [(Y, pose.turn[1]), (X, pose.turn[0]), (Z, pose.turn[2])] {
        pen.draw.rotate_about(axis, angle, [0.0; 3]);
    }
}

/// A part that is one block long, from one place to another.
fn stretched(pen: &mut Pen<'_>, part: Part, from: Spot, to: Spot, thick: f32) {
    let way: Spot = std::array::from_fn(|i| to[i] - from[i]);
    let long = dot(way, way).sqrt();
    if long < 1e-3 {
        return;
    }
    let y = way.map(|v| v / long);
    // any way across it, but not one that jumps while it swings
    let x = unit(cross(y, if y[2].abs() < 0.8 { Z } else { X }));
    pen.draw.push();
    turned(pen, Pose::of(from, x, y));
    pen.draw.scale([thick, long, thick]);
    pen.draw.translate([-0.5, 0.0, -0.5]);
    pen.part(part);
    pen.draw.pop();
}

/// The bundle on its way from the hand, where it is held like `from`, to the ridge, where it lies like `to`. The sizes
/// are those at both ends.
pub fn bundle(pen: &mut Pen<'_>, [from, to]: [Pose; 2], sizes: [f32; 2], open: f32) {
    let thin = 1.0 - ease(open, 0.35, 0.6);
    if thin <= 0.0 {
        return;
    }
    let up = raised(open);
    let mut pose = from.towards(to, up);
    // round the head, not through it
    pose.at[2] -= 1.2 * up * (1.0 - up);
    let size = mix(sizes[0], sizes[1], up);
    pen.draw.push();
    turned(pen, pose);
    pen.draw.scale([size, size * thin, size * thin]);
    pen.draw.translate([-0.5; 3]);
    pen.part(Part::GliderRoll);
    pen.draw.pop();
}

/// Where the hands are in the own view, for one on the right, `side` 1, or on the left, -1. `pitch` is that of the view,
/// down positive: the hands stay with the glider when the player looks up or down, but not so far that they leave the
/// picture.
pub fn hand_in_view(flight: &Flight, side: f32, pitch: f32, time: f32) -> Spot {
    let fast = fast(flight.speed);
    let shakes = 0.004 * fast * ((time * 41.0).sin() + 0.6 * (time * 67.0 + side).sin());
    let at = [
        side * (0.55 - 0.05 * flight.flare),
        0.17 + 0.012 * (time * 1.9).sin() + shakes + 0.075 * caught(flight.aloft)
            - 0.11 * flight.flare
            + 0.075 * flight.bank * side,
        -0.62 + 0.05 * flight.flare - 0.035 * flight.bank * side,
    ];
    let (sin, cos) = (pitch * 0.3).clamp(-13.0, 13.0).to_radians().sin_cos();
    [at[0], at[1] * cos - at[2] * sin, at[1] * sin + at[2] * cos]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wing(open: f32, bank: f32) -> Wing {
        Wing {
            top: Pose {
                at: [0.0, 2.75, 0.0],
                turn: [0.0; 3],
            },
            size: 1.0,
            flight: Flight {
                open,
                bank,
                speed: 9.0,
                aloft: 9.0,
                ..Flight::default()
            },
            time: 1.3,
            across: 0.0,
        }
    }

    #[test]
    fn it_spreads_over_the_head_and_never_in_front_of_the_face() {
        for step in 0..=20 {
            let wing = wing(step as f32 / 20.0, 0.0);
            for (side, end) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let [x, y, z] = wing.corner(side, end);
                assert!(x * side > 0.0 && z * end > 0.0);
                // the head ends at 2, folded it hangs lower but over the crown
                assert!(y > 2.05, "{y} at {step}");
                assert!(z.abs() < 0.6);
            }
        }
        let wing = wing(1.0, 0.0);
        let wide = wing.corner(1.0, 1.0)[0] - wing.corner(-1.0, 1.0)[0];
        assert!((1.5..1.9).contains(&wide), "{wide}");
    }

    #[test]
    fn a_turn_lifts_the_outer_hand() {
        let mut flight = wing(1.0, 1.0).flight;
        let [right, left] = [1.0, -1.0].map(|side| hand_in_view(&flight, side, 0.0, 0.0)[1]);
        assert!(right > left + 0.1);
        flight.bank = -1.0;
        assert!(hand_in_view(&flight, 1.0, 0.0, 0.0)[1] < left + 0.01);
    }
}
