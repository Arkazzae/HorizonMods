//! A part that always turns its face to whoever looks at it: the bar over the face of Krampus.

use crate::turn::{Turn, add, angles, cross, length, sub, times, transposed, turn, turned};

/// Where a bone is in its parent (sixteenths of a block), how it is turned (radians) and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub at: [f32; 3],
    pub turn: [f32; 3],
    /// The same along every axis.
    pub size: f32,
}

fn frame_of(chain: &[Joint]) -> ([f64; 3], Turn, f64) {
    let (mut at, mut frame, mut size) = ([0.0; 3], turn([0.0; 3]), 1.0);
    for joint in chain {
        at = add(at, turned(&frame, joint.at.map(f64::from)), size);
        frame = times(&frame, &turn(joint.turn.map(f64::from)));
        size *= f64::from(joint.size);
    }
    (at, frame, size)
}

/// Express a desired orientation in the local frame of an animated parent.
pub fn relative_turn(parents: &[[f32; 3]], desired: [f32; 3]) -> [f32; 3] {
    let frame = parents.iter().fold(turn([0.; 3]), |a, b| times(&a, &turn(b.map(f64::from))));
    angles(&times(&transposed(&frame), &turn(desired.map(f64::from))))
}

/// Eye line and forward direction in the frame of the feet, including the animated head tilt.
pub fn eye_line(chain: &[Joint], offset: [f64; 3]) -> ([f64; 3], [f64; 3], f64) {
    let (at, frame, size) = frame_of(chain);
    (add(at, turned(&frame, offset), size), crate::turn::ahead(&frame), size)
}

/// Where a part has to be in the last bone of the `chain` (from the root on) and how it has to be turned there, so that
/// it hangs `away` from the `middle` of that bone towards the `eye` and faces it, upright. The eye is in the frame of
/// the root, the middle in the frame of the bone. `None` when the bone is squeezed to nothing.
pub fn facing(chain: &[Joint], middle: [f32; 3], away: f32, eye: [f64; 3]) -> Option<Joint> {
    let (at, frame, size) = frame_of(chain);
    let to = |v: [f64; 3]| {
        let long = length(v);
        (long > 1e-6).then(|| v.map(|c| c / long))
    };
    let middle = add(at, turned(&frame, middle.map(f64::from)), size);
    let z = to(sub(eye, middle)).filter(|_| size > 1e-3)?;
    // From straight above any way is up.
    let x = to([z[2], 0.0, -z[0]]).unwrap_or([1.0, 0.0, 0.0]);
    let y = cross(z, x);
    let (back, face): (Turn, Turn) = (transposed(&frame), [0, 1, 2].map(|i| [x[i], y[i], z[i]]));
    let place = turned(&back, sub(add(middle, z, f64::from(away) * size), at)).map(|v| (v / size) as f32);
    Some(Joint { at: place, turn: angles(&times(&back, &face)), size: 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point of the last joint in the frame of the root.
    fn seen(chain: &[Joint], point: [f64; 3]) -> [f64; 3] {
        chain.iter().rev().fold(point, |p, joint| {
            add(joint.at.map(f64::from), turned(&turn(joint.turn.map(f64::from)), p), f64::from(joint.size))
        })
    }

    #[test]
    fn the_bar_is_between_the_face_and_the_eye_whatever_the_head_does() {
        let body = Joint { at: [0.0, 24.0, 1.0], turn: [0.4, -0.2, 0.1], size: 1.0 };
        for (turn, eye) in [
            ([0.0; 3], [0.0, 30.0, 200.0]),
            ([1.1, -0.7, 0.5], [-90.0, 26.0, -40.0]),
            ([-0.4, 2.5, 0.9], [3.0, 300.0, 8.0]),
        ] {
            let head = Joint { at: [2.0, 20.0, -1.0], turn, size: 1.2 };
            let middle = [0.0, 5.0, 0.0];
            let bar = facing(&[body, head], middle, 9.0, eye).unwrap();
            let chain = [body, head, bar];
            let (face, front) = (seen(&chain[..2], middle.map(f64::from)), seen(&chain, [0.0; 3]));
            let way = sub(eye, face);
            let far = 9.0 * 1.2;
            assert!(length(sub(front, add(face, way, far / length(way)))) < 1e-3, "{front:?}");
            // Its own z shows at the eye and its x lies level.
            let (ahead, side) = (seen(&chain, [0.0, 0.0, 1.0]), seen(&chain, [1.0, 0.0, 0.0]));
            assert!(length(cross(sub(ahead, front), way)) / length(way) < 1e-3);
            assert!((side[1] - front[1]).abs() < 1e-3 && seen(&chain, [0.0, 1.0, 0.0])[1] > front[1]);
        }
    }

    #[test]
    fn a_head_that_is_gone_has_no_bar() {
        let head = Joint { at: [0.0; 3], turn: [0.0; 3], size: 0.0 };
        assert_eq!(facing(&[head], [0.0; 3], 9.0, [0.0, 0.0, 50.0]), None);
    }
}
