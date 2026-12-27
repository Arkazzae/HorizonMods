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
/// Arms are drawn at this share of their size: what they hold is small and near.
const ARM: f32 = 0.62;
/// Where the elbows are, in the hands' view space.
pub const RIGHT_ELBOW: Spot = [0.62, -0.78, -0.05];
pub const LEFT_ELBOW: Spot = [-0.42, -0.86, -0.22];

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

/// An arm of the player from its elbow to where its hand holds on.
pub fn arm(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    right: bool,
    hand: Spot,
    elbow: Spot,
) {
    let Some((skin, slim)) = host.local_player_arm_skin() else {
        return;
    };
    let mut arms = lock(&ARMS);
    if arms.as_ref().is_none_or(|(kept, _)| *kept != slim) {
        let layer = if slim {
            "minecraft:player_slim#main"
        } else {
            "minecraft:player#main"
        };
        let baked = host.bake_layer(layer).and_then(|body| {
            let part = |name: &str| {
                let mut part = body.get_child(name)?.clone();
                part.set_pos(0.0, 0.0, 0.0);
                part.set_rotation(0.0, 0.0, 0.0);
                Some(part)
            };
            Some([part("right_arm")?, part("left_arm")?])
        });
        *arms = baked.map(|baked| (slim, baked));
    }
    let Some((_, both)) = arms.as_ref() else {
        return;
    };
    let way: Spot = std::array::from_fn(|i| hand[i] - elbow[i]);
    let long = way.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-4);
    let [x, y, z] = way.map(|v| v / long);
    draw.push();
    draw.translate(hand);
    // the arm hangs down +y in its own frame, with the fingers at 10
    draw.rotate_about(Z, (-x).atan2(y).to_degrees(), [0.0; 3]);
    draw.rotate_about(X, z.clamp(-1.0, 1.0).asin().to_degrees(), [0.0; 3]);
    draw.rotate_about(Y, if right { -20.0 } else { 20.0 }, [0.0; 3]);
    draw.scale([ARM; 3]);
    let middle = if slim { 0.5 } else { 1.0 } * if right { 1.0 } else { -1.0 };
    draw.translate([middle / 16.0, -9.0 / 16.0, 0.0]);
    let _ = draw.model_part(&both[usize::from(!right)], skin, 0xff_ffff);
    draw.pop();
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
