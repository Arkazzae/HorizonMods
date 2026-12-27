//! Hand placement shared by the food and gadget renderers.
use mod_api::*;
type Vec3f = [f32; 3];
const X: Vec3f = [1., 0., 0.];
const Y: Vec3f = [0., 1., 0.];
const Z: Vec3f = [0., 0., 1.];
const ZERO: Vec3f = [0.; 3];
pub(crate) fn right(host: &dyn ClientHost, hand: Hand) -> bool {
    let left = host.local_player().and_then(|p| p.entity().main_arm(host)) == Some(MainHand::Left);
    (hand == Hand::Main) != left
}
pub(crate) fn arms(host: &dyn ClientHost, slim: bool) -> Option<[ModelPart; 2]> {
    let layer = if slim {
        "minecraft:player_slim#main"
    } else {
        "minecraft:player#main"
    };
    let body = host.bake_layer(layer)?;
    let get = |name: &str| {
        let mut part = body.get_child(name)?.clone();
        part.set_pos(0., 0., 0.);
        part.set_rotation(0., 0., 0.);
        Some(part)
    };
    Some([get("right_arm")?, get("left_arm")?])
}
pub(crate) const ARM_SCALE: f32 = 0.62;
pub(crate) struct Wrist {
    pub(crate) at: Vec3f,
    pub(crate) rotation: Vec3f,
}

impl Wrist {
    pub(crate) fn new(hand: Vec3f, side: f32) -> Self {
        let [x, y, z] = [hand[0] - side * 0.57, hand[1] + 0.79, hand[2] + 0.11];
        Self {
            at: hand,
            rotation: [
                z.atan2(x.hypot(y)),
                (-20_f32 * side).to_radians(),
                (-x).atan2(y),
            ],
        }
    }
    // Project the whole forearm, including the outer sleeve, onto the
    // normal of the bowl wall. The fingers extend one pixel past the grip.
    fn clearance(&self, normal: Vec3f, slim: bool) -> f32 {
        let [x, y, z] = self.rotation;
        let (sx, cx) = x.sin_cos();
        let (sy, cy) = y.sin_cos();
        let (sz, cz) = z.sin_cos();
        let [u, v, w] = normal;
        let (a, b) = (cz * u + sz * v, -sz * u + cz * v);
        let (b, c) = (cx * b + sx * w, -sx * b + cx * w);
        let (a, c) = (cy * a - sy * c, sy * a + cy * c);
        let width = if slim { 1.75 } else { 2.25 };
        (width * a.abs() + 2.25 * c.abs() + (11.25 * b).max(-1.25 * b)) * ARM_SCALE / 16.
    }
    pub(crate) fn outside(&mut self, center: Vec3f, normal: Vec3f, radius: f32, slim: bool) {
        let distance = (0..3)
            .map(|i| (self.at[i] - center[i]) * normal[i])
            .sum::<f32>();
        let push = (radius + self.clearance(normal, slim) - distance).max(0.);
        for (x, n) in self.at.iter_mut().zip(normal) {
            *x += n * push
        }
    }
    pub(crate) fn draw(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        skin: &str,
        model: &ModelPart,
        slim: bool,
        side: f32,
    ) {
        draw.push();
        draw.translate(self.at);
        let [pitch, yaw, roll] = self.rotation;
        for (axis, angle) in [(Z, roll), (X, pitch), (Y, yaw)] {
            draw.rotate_about(axis, angle.to_degrees(), ZERO)
        }
        draw.scale([ARM_SCALE; 3]);
        draw.translate([side * if slim { 0.03125 } else { 0.0625 }, -9. / 16., 0.]);
        draw.model_part(model, skin, 0xffffff);
        draw.pop();
    }
}

// Horizon poses the elbow four pixels below the shoulder. The item
// origin is another six pixels down and two forward, before the held
// model's display translation. Solve the bend first, then aim that chain.
pub(crate) fn reach(
    [dx, dy, dz]: Vec3f,
    side: f32,
    slim: bool,
    [down, forward]: [f32; 2],
) -> [f32; 3] {
    let lateral = if slim { 0.5 } else { 1. };
    let radius = dx.hypot(dz);
    let z = -(radius * radius - lateral * lateral).max(0.).sqrt();
    let length = down.hypot(forward);
    let cosine = ((dy * dy + z * z - 16. - length * length) / (8. * length)).clamp(-1., 1.);
    let theta = -cosine.acos();
    let bend = theta + forward.atan2(down);
    let pitch = z.atan2(dy) - (length * theta.sin()).atan2(4. + length * theta.cos());
    let yaw = (-side * lateral).atan2(-z) - dx.atan2(-dz);
    [pitch, yaw, bend.min(0.)]
}
