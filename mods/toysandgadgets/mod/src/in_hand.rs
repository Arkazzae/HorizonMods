use std::sync::Mutex;

use crate::feel::{Pose, SCALE, Spot};
use mod_api::{BlockEntityDrawContext, ClientHost, ModelPart};

use crate::gear_models::{Part, model};

type Point = [f64; 3];

pub const X: Spot = [1.0, 0.0, 0.0];
pub const Y: Spot = [0.0, 1.0, 0.0];
pub const Z: Spot = [0.0, 0.0, 1.0];
pub const WHITE: u32 = 0xffff_ffff;
/// The field of view the hands are drawn with, in degrees.
pub const HAND_FOV: f64 = 70.0;
/// The arms of the player's model: right and left, by whether they are slim.
static ARMS: Mutex<Option<(bool, [ModelPart; 2])>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Belongs to `client_resources_reloaded`.
pub fn forget_arms() {
    lock(&ARMS).take();
}

/// A place on a thing that is held by `grip`, in view space.
pub fn place(pose: Pose, grip: Spot, spot: Spot) -> Spot {
    let from_grip = std::array::from_fn(|i| (spot[i] - grip[i]) / 16.0 * SCALE);
    let by = pose.way(from_grip);
    std::array::from_fn(|i| pose.at[i] + by[i])
}

pub struct Pen<'a> {
    pub draw: &'a mut dyn BlockEntityDrawContext,
    pub grip: Spot,
}

impl Pen<'_> {
    /// Into the space of the thing: one block is 16 of its pixels, its grip at the hand.
    pub fn enter(&mut self, pose: Pose) {
        self.draw.push();
        self.draw.translate(pose.at);
        self.draw.rotate_about(Y, pose.turn[1], [0.0; 3]);
        self.draw.rotate_about(X, pose.turn[0], [0.0; 3]);
        self.draw.rotate_about(Z, pose.turn[2], [0.0; 3]);
        self.draw.scale([SCALE; 3]);
        self.draw.translate(self.grip.map(|v| -v / 16.0));
    }

    pub fn part(&mut self, part: Part) {
        self.tinted(part, WHITE);
    }

    /// A part whose model leaves its colour open, `0xAARRGGBB`.
    pub fn tinted(&mut self, part: Part, colour: u32) {
        if let Some(model) = model(part) {
            let _ = self.draw.model(model, colour);
        }
    }

    /// A part moved by so many pixels.
    pub fn moved(&mut self, part: Part, by: Spot) {
        self.draw.push();
        self.draw.translate(by.map(|v| v / 16.0));
        self.part(part);
        self.draw.pop();
    }

    /// A part turned about a place given in pixels.
    pub fn turned(&mut self, part: Part, axis: Spot, degrees: f32, pivot: Spot) {
        self.draw.push();
        self.draw
            .rotate_about(axis, degrees, pivot.map(|v| v / 16.0));
        self.part(part);
        self.draw.pop();
    }

    /// What burns or shines is as bright from every side, however dark it is around it.
    pub fn shining(&mut self, draw: impl FnOnce(&mut Self)) {
        self.draw.unlit(true);
        draw(self);
        self.draw.unlit(false);
    }

    /// Makes what is drawn next bigger or smaller about a place given in pixels, until the pose is popped.
    pub fn sized(&mut self, size: Spot, pivot: Spot) {
        let pivot = pivot.map(|v| v / 16.0);
        self.draw.translate(pivot);
        self.draw.scale(size);
        self.draw.translate(pivot.map(|v| -v));
    }

    /// A part that flies, with its point ahead: its tail comes to this place.
    pub fn headed(&mut self, part: Part, at: Spot, size: f32) {
        self.draw.push();
        self.draw.translate(at.map(|v| v / 16.0));
        self.draw.rotate_about(Y, 180.0, [0.0; 3]);
        self.draw.scale([size; 3]);
        self.draw.translate([-0.5, -0.5, 0.0]);
        self.part(part);
        self.draw.pop();
    }
}

// A reload can put the wrist more than a block from the camera. Continue
// just the last texel of the sleeve toward the shoulder so its cap is out
// of view, preserving the original skin and proportions around the hand.
fn extend_sleeve(part: &mut ModelPart) {
    let mut pieces = Vec::new();
    for face in &mut part.polygons {
        let top = face
            .vertices
            .iter()
            .map(|v| v.pos[1])
            .fold(f32::INFINITY, f32::min);
        if top > 0. {
            continue;
        }
        let old = face.vertices;
        let mut extension = face.clone();
        let mut side = false;
        for (i, v) in face.vertices.iter_mut().enumerate() {
            if v.pos[1] != top {
                continue;
            }
            if let Some(below) = [old[(i + 1) % 4], old[(i + 3) % 4]]
                .into_iter()
                .find(|other| other.pos[1] > top + 1.)
            {
                side = true;
                let j = if old[(i + 1) % 4].pos[1] > top + 1. {
                    (i + 1) % 4
                } else {
                    (i + 3) % 4
                };
                let f = 1. / (below.pos[1] - top);
                v.pos[1] += 1.;
                v.u += (below.u - v.u) * f;
                v.v += (below.v - v.v) * f;
                extension.vertices[j] = *v;
                extension.vertices[i].pos[1] -= 48.;
            } else {
                v.pos[1] -= 48.;
            }
        }
        if side {
            pieces.push(extension);
        }
    }
    part.polygons.extend(pieces);
    for (_, child) in part.children_mut() {
        extend_sleeve(child)
    }
}

pub fn arm(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    side: f32,
    hand: Spot,
    wall: Option<(Spot, Spot, f32)>,
) {
    let Some((skin, slim)) = host.local_player_arm_skin() else {
        return;
    };
    let mut arms = lock(&ARMS);
    if arms.as_ref().is_none_or(|(kept, _)| *kept != slim) {
        *arms = crate::arm_pose::arms(host, slim).map(|mut pair| {
            for arm in &mut pair {
                extend_sleeve(arm)
            }
            (slim, pair)
        });
    }
    let Some((_, both)) = arms.as_ref() else {
        return;
    };
    let mut wrist = crate::arm_pose::Wrist::new(hand, side);
    if let Some((center, normal, radius)) = wall {
        wrist.outside(center, normal, radius, slim);
    }
    wrist.draw(draw, skin, &both[usize::from(side < 0.)], slim, side);
}

/// The axes of the view in the world: right, up and back.
pub fn axes(view: &[f32; 16]) -> [Point; 3] {
    std::array::from_fn(|i| std::array::from_fn(|k| f64::from(view[k * 4 + i])))
}

/// How much wider the world is seen than the hands, which have a field of view of their own.
fn wider(degrees: f64) -> f64 {
    (degrees / 2.0).to_radians().tan() / (HAND_FOV / 2.0).to_radians().tan()
}

/// Where a place of the hands' view space is seen in the world.
pub fn in_world(host: &dyn ClientHost, [x, y, z]: Spot) -> Option<Point> {
    let camera = host.camera()?;
    let [right, up, back] = axes(&camera.view);
    let wide = wider(f64::from(camera.fov_degrees));
    let (x, y, z) = (f64::from(x) * wide, f64::from(y) * wide, f64::from(z));
    Some(std::array::from_fn(|i| {
        camera.position[i] + right[i] * x + up[i] * y + back[i] * z
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleeve_continues_up_the_arm_without_moving_the_hand() {
        use mod_api::{ModelPolygon, ModelVertex, PartPose};
        let side = ModelPolygon::new(
            [[0., -2., 0.], [4., -2., 0.], [4., 10., 0.], [0., 10., 0.]]
                .map(|p| ModelVertex::new(p, p[0] / 64., p[1] / 64.)),
            Z,
        );
        let original = side.vertices;
        let mut part = ModelPart::new(vec![side], vec![], PartPose::default());
        extend_sleeve(&mut part);
        assert_eq!(part.polygons.len(), 2);
        let [front, back] = [&part.polygons[0].vertices, &part.polygons[1].vertices];
        for i in [0, 1] {
            assert_eq!(front[3 - i].pos, original[3 - i].pos);
            assert_eq!(front[3 - i].v, original[3 - i].v);
            assert_eq!(front[i].pos, back[3 - i].pos);
            assert!(back[i].pos[1] < -45.);
        }
    }
}
