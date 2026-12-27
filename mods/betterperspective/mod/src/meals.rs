use mod_api::*;
use std::sync::Mutex;

#[path = "generated.rs"]
mod generated;
use generated::{MEALS, MODELS};
type Vec3f = [f32; 3];
const X: Vec3f = [1., 0., 0.];
const Y: Vec3f = [0., 1., 0.];
const Z: Vec3f = [0., 0., 1.];
const ZERO: Vec3f = [0.; 3];
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Snack,
    Bowl,
    Mug,
    Bottle,
    Bucket,
    Plate,
    Candy,
    Toss,
}
struct Meal {
    id: &'static str,
    style: Style,
    frames: &'static [[i16; 28]; 61],
}
#[derive(Default)]
struct Assets {
    models: Vec<Option<ModelRef>>,
    arms: Option<(bool, [ModelPart; 2])>,
}
static ASSETS: Mutex<Assets> = Mutex::new(Assets {
    models: Vec::new(),
    arms: None,
});
fn assets() -> std::sync::MutexGuard<'static, Assets> {
    ASSETS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
pub fn declare(e: &mut StandaloneModelsEvent<'_>) {
    e.models.extend(MODELS.iter().map(|id| id.to_string()))
}
pub fn reload(host: &dyn ClientHost) {
    let pack = host.render_assets();
    let models = MODELS
        .iter()
        .map(|id| pack.model(&Identifier::parse(id).ok()?).ok())
        .collect();
    *assets() = Assets { models, arms: None };
}
fn lookup(host: &dyn ClientHost, stack: &ItemStack) -> Option<&'static Meal> {
    let id = stack.item().id(host).to_string();
    MEALS.iter().find(|meal| meal.id == id)
}
pub fn eating(host: &dyn ClientHost) -> bool {
    host.local_item_in_use()
        .or_else(|| host.local_held_stack(Hand::Main))
        .as_ref()
        .and_then(|stack| lookup(host, stack))
        .is_some()
}
fn progress(use_item: ItemUse, partial: f32) -> f32 {
    let total = (use_item.ticks_used + use_item.ticks_remaining).max(1);
    ((use_item.ticks_used as f32 + partial) / total as f32).clamp(0., 1.)
}
fn right(host: &dyn ClientHost, hand: Hand) -> bool {
    let left = host.local_player().and_then(|p| p.entity().main_arm(host)) == Some(MainHand::Left);
    (hand == Hand::Main) != left
}
fn arms(host: &dyn ClientHost, slim: bool) -> Option<[ModelPart; 2]> {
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
const ARM_SCALE: f32 = 0.62;
struct Wrist {
    at: Vec3f,
    rotation: Vec3f,
}

impl Wrist {
    fn new(hand: Vec3f, side: f32) -> Self {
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
    fn outside(&mut self, center: Vec3f, normal: Vec3f, radius: f32, slim: bool) {
        let distance = (0..3)
            .map(|i| (self.at[i] - center[i]) * normal[i])
            .sum::<f32>();
        let push = (radius + self.clearance(normal, slim) - distance).max(0.);
        for (x, n) in self.at.iter_mut().zip(normal) {
            *x += n * push
        }
    }
    fn draw(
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

struct Frame {
    parts: [i16; 3],
    at: Vec3f,
    turn: Vec3f,
    grip: Vec3f,
    size: f32,
    hand: Vec3f,
    other: Option<Vec3f>,
    offset: Vec3f,
    scale: Vec3f,
    cork: Vec3f,
}
impl Frame {
    fn wrist(&self, style: Style, side: f32, sign: f32, [x, y, z]: Vec3f, slim: bool) -> Wrist {
        let mut wrist = Wrist::new([x * side, y, z], sign);
        if matches!(style, Style::Bowl | Style::Bucket) {
            let radius = if style == Style::Bowl { 6. } else { 7. };
            let (sin, cos) = self.turn[1].to_radians().sin_cos();
            let [cx, cy, cz] = self.at;
            wrist.outside(
                [side * cx, cy, cz],
                [sign * cos, 0., -side * sign * sin],
                radius * self.size / 32.,
                slim,
            );
        }
        wrist
    }
}
impl Meal {
    // One track per item, sampled from the same pose curves as the browser.
    // Positions are in blocks, grip and part translations in model pixels.
    fn sample(&self, t: f32) -> Frame {
        let at = t * 60.;
        let n = (at as usize).min(59);
        let f = at - n as f32;
        let a = &self.frames[n];
        let b = &self.frames[n + 1];
        let nearest = if f < 0.5 { a } else { b };
        let val = |i: usize, units: f32| (a[i] as f32 * (1. - f) + b[i] as f32 * f) / units;
        let xyz = |i: usize, units: f32| std::array::from_fn(|j| val(i + j, units));
        let other = if a[16..19].iter().all(|n| *n == 0) || b[16..19].iter().all(|n| *n == 0) {
            None
        } else {
            Some(xyz(16, 10000.))
        };
        Frame {
            parts: [nearest[0], nearest[1], nearest[2]],
            at: xyz(3, 10000.),
            turn: xyz(6, 100.),
            grip: xyz(9, 100.),
            size: val(12, 1000.),
            hand: xyz(13, 10000.),
            other,
            offset: xyz(19, 100.),
            scale: xyz(22, 1000.),
            cork: xyz(25, 100.),
        }
    }
}
pub fn hand(host: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
    if !host.setting_bool("meals").unwrap_or(true) {
        return Flow::Continue;
    }
    let h = &e.render;
    let active = host.local_item_use();
    if let Some(u) = active
        && u.hand != h.hand
        && host
            .local_item_in_use()
            .as_ref()
            .and_then(|s| lookup(host, s))
            .is_some_and(|meal| {
                matches!(
                    meal.style,
                    Style::Plate | Style::Bowl | Style::Bucket | Style::Bottle | Style::Candy
                )
            })
    {
        return Flow::Cancel;
    }
    let Some(meal) = h.stack.and_then(|s| lookup(host, s)) else {
        return Flow::Continue;
    };
    let using = active.filter(|u| u.hand == h.hand);
    if using.is_none() && h.swing > 0.
        || host
            .local_item_in_use()
            .is_some_and(|s| Some(s.item()) != h.stack.map(|held| held.item()))
    {
        return Flow::Continue;
    }
    let t = using.map_or(0., |u| progress(u, h.partial));
    let frame = meal.sample(t);
    let Some((skin, slim)) = host.local_player_arm_skin() else {
        return Flow::Continue;
    };
    let mut cache = assets();
    if cache.arms.as_ref().is_none_or(|(s, _)| slim != *s) {
        cache.arms = arms(host, slim).map(|pair| (slim, pair));
    }
    let Some((_, arms)) = &cache.arms else {
        return Flow::Continue;
    };
    let parts = frame
        .parts
        .map(|i| cache.models.get(i as usize).copied().flatten());
    if frame
        .parts
        .iter()
        .zip(parts)
        .any(|(i, m)| *i >= 0 && m.is_none())
    {
        return Flow::Continue;
    }
    let side = if right(host, h.hand) { 1. } else { -1. };
    let draw = &mut *e.draw;
    draw.push();
    // The animation already lifts the food. Applying the equip dip on the
    // first use tick briefly puts both the meal and its hand below the view.
    if using.is_none() {
        draw.translate([0., -0.64 * h.equip, 0.]);
    }
    draw.push();
    draw.scale([side, 1., 1.]);
    draw.translate(frame.at);
    for (axis, angle) in [(Y, frame.turn[1]), (X, frame.turn[0]), (Z, frame.turn[2])] {
        draw.rotate_about(axis, angle, ZERO);
    }
    draw.scale([frame.size * 0.5; 3]);
    draw.translate(frame.grip.map(|v| -v / 16.));
    for (i, model) in parts.iter().enumerate() {
        let Some(model) = model else { continue };
        draw.push();
        if i == 1 {
            draw.translate(frame.offset.map(|v| v / 16.));
            draw.scale(frame.scale);
        } else if i == 2 {
            draw.translate(frame.cork.map(|v| v / 16.));
        }
        let _ = draw.model(*model, 0xffffffff);
        draw.pop();
    }
    draw.pop();
    for (sign, pt) in [(side, Some(frame.hand)), (-side, frame.other)] {
        if let Some(point) = pt {
            let wrist = frame.wrist(meal.style, side, sign, point, slim);
            wrist.draw(draw, skin, &arms[usize::from(sign < 0.)], slim, sign);
        }
    }
    draw.pop();
    Flow::Cancel
}

fn smooth(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
// Horizon poses the elbow four pixels below the shoulder. The item
// origin is another six pixels down and two forward, before the held
// model's display translation. Solve the bend first, then aim that chain.
fn reach([dx, dy, dz]: Vec3f, side: f32, slim: bool, [down, forward]: [f32; 2]) -> [f32; 3] {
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

impl Meal {
    // Forearm offsets to the visible contact point, in skin pixels. The
    // vanilla potion uses a flat sprite. The remaining bottles use a cork.
    fn grip(&self) -> [f32; 2] {
        let holiday = self.id.starts_with("christmasfestivities:");
        match self.style {
            Style::Bottle if self.id == "minecraft:potion" => [5., 8.85],
            Style::Bottle => [4., 7.],
            Style::Mug => [5.6, 6.45],
            Style::Bucket => [5.5, 6.65],
            Style::Bowl if holiday => [7.65, 5.9],
            Style::Bowl => [6.58, 5.94],
            _ if holiday => [5., 5.],
            _ => [5., 4.5],
        }
    }
}

fn mouth(head: PartPose) -> Vec3f {
    let (sin, cos) = head.x_rot.sin_cos();
    [
        head.x,
        head.y - 1.6 * cos + 4. * sin,
        head.z - 1.6 * sin - 4. * cos,
    ]
}

fn bite(t: f32) -> f32 {
    let phase = (t / 0.30).min(3.).fract();
    smooth(phase / 0.42) * (1. - smooth((phase - 0.58) / 0.42))
}

// Wait until both arms have lifted the plate before taking the first piece.
fn plate_time(t: f32) -> f32 {
    ((t - 0.125) * 0.9 / (0.89 - 0.125)).clamp(0., 0.9)
}

fn pickup(t: f32) -> Vec3f {
    let close = bite(plate_time(t));
    [1.65 - 0.7 * close, 5.6 - 4.25 * close, 4.2 - 2.6 * close]
}

pub fn body(host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    if !e.who.local || !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let Some(u) = host.local_item_use() else {
        return;
    };
    let Some(meal) = host
        .local_item_in_use()
        .as_ref()
        .and_then(|s| lookup(host, s))
    else {
        return;
    };
    let Some(mut head) = e.pose.get(HumanoidPart::Head) else {
        return;
    };
    let slim = host.local_player_arm_skin().is_some_and(|(_, slim)| slim);
    let t = progress(u, e.player.partial);
    let lift = smooth(t / 0.125) * (1. - smooth((t - 0.89) / 0.11));
    let bite = bite(t);
    let drink = matches!(
        meal.style,
        Style::Bowl | Style::Bucket | Style::Mug | Style::Bottle
    );
    let two = matches!(meal.style, Style::Bowl | Style::Bucket);
    let sip = smooth(t);
    let main = if right(host, u.hand) { 1. } else { -1. };
    let nod = if drink {
        -0.18 * sip
    } else {
        0.08 + 0.07 * bite
    };
    head.x_rot += (nod - head.x_rot) * lift;
    head.y_rot *= 1. - lift;
    head.z_rot *= 1. - lift;
    let _ = e.pose.set(HumanoidPart::Head, head);
    let lips = mouth(head);
    for support in [false, true] {
        let plate = meal.style == Style::Plate;
        if support && !two && !plate {
            continue;
        }
        let side = if support { -main } else { main };
        let part = if side > 0. {
            HumanoidPart::RightArm
        } else {
            HumanoidPart::LeftArm
        };
        let Some(mut p) = e.pose.get(part) else {
            continue;
        };
        let grip = if support { [5., 0.] } else { meal.grip() };
        // The support arm stays outside a bowl or carries a bite from the plate.
        let [out, below, depth] = match meal.style {
            Style::Plate if support => pickup(t),
            Style::Plate => [1.4, 6.6, 3.8],
            Style::Bucket | Style::Bowl if support => [3.65, 3.55, 3.4],
            Style::Bucket | Style::Bowl => [0., 0.3 - 0.32 * sip, 1.15],
            Style::Mug => [0., 0.1 - 0.15 * sip, 1.05],
            Style::Bottle => [0., -0.32 - 0.25 * sip, 0.68],
            _ => [2.4 - 2.30 * bite, 4.2 - 3.55 * bite, 3.9 - 2.1 * bite],
        };
        let target = [
            lips[0] - side * out - p.x,
            lips[1] + below - p.y,
            lips[2] - depth - p.z,
        ];
        let [pitch, yaw, bend] = reach(target, side, slim, grip);
        p.x_rot += (pitch - p.x_rot) * lift;
        p.y_rot += (yaw - p.y_rot) * lift;
        p.z_rot *= 1. - lift;
        let _ = e.pose.set(part, p);
        let _ = e.pose.set_bend(part, 0., bend * lift);
    }
}

// The main hand keeps holding the plate. The small portion travels
// with the free hand until the bite reaches the mouth.
pub fn portion(host: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
    if !e.who.local || !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let Some(u) = host.local_item_use() else {
        return;
    };
    let Some(meal) = host
        .local_item_in_use()
        .as_ref()
        .and_then(|s| lookup(host, s))
    else {
        return;
    };
    if meal.style != Style::Plate {
        return;
    }
    let Some(head) = e.parts.and_then(|parts| parts.get(HumanoidPart::Head)) else {
        return;
    };
    let t = progress(u, e.player.partial);
    let phase = (plate_time(t) / 0.30).fract();
    if t >= 0.89 || !(0.08..0.60).contains(&phase) {
        return;
    }
    let piece = meal.frames.iter().find_map(|f| usize::try_from(f[1]).ok());
    let Some(model) = piece.and_then(|i| assets().models.get(i).copied().flatten()) else {
        return;
    };
    let [x, y, z] = mouth(head.pose);
    let [out, below, depth] = pickup(t);
    let side = if right(host, u.hand) { 1. } else { -1. };
    let draw = &mut *e.draw;
    draw.push();
    draw.translate([
        (x + side * (out - 0.65)) / 16.,
        (24. - y - below + 0.32) / 16.,
        (depth - z) / 16.,
    ]);
    draw.scale([0.48; 3]);
    draw.translate([-0.5; 3]);
    let _ = draw.model(model, 0xffffffff);
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_and_model_indices_match() {
        assert_eq!(
            MEALS
                .iter()
                .filter(|m| m.id.starts_with("minecraft:"))
                .count(),
            43
        );
        assert_eq!(
            MEALS
                .iter()
                .filter(|m| m.id.starts_with("christmasfestivities:"))
                .count(),
            24
        );
        for m in MEALS {
            assert!(m.frames[0][0] >= 0 || m.frames[0][1] >= 0);
            for f in &m.frames[..] {
                assert!(
                    f[..3]
                        .iter()
                        .all(|i| *i == -1 || (*i as usize) < MODELS.len())
                );
                assert!(f[12] > 0);
            }
        }
    }
    #[test]
    fn apple_loses_three_bites_and_soup_needs_both_hands() {
        let get = |id: &str| MEALS.iter().find(|meal| meal.id == id).unwrap();
        let apple = get("minecraft:apple");
        let phase = [0., 0.3, 0.6, 0.92].map(|t| apple.sample(t).parts[0]);
        assert!(phase[0] != phase[1] && phase[1] != phase[2] && phase[2] != phase[3]);
        assert_eq!(phase[3], -1);
        let bowl = get("christmasfestivities:borscht");
        assert!(bowl.sample(0.).other.is_none());
        assert!(bowl.sample(0.5).other.is_some());
        assert!(bowl.sample(0.75).offset[1] < bowl.sample(0.25).offset[1]);
    }
    #[test]
    fn item_duration_controls_playback() {
        assert_eq!(progress(ItemUse::new(Hand::Main, 16, 16), 0.), 0.5);
        assert_eq!(progress(ItemUse::new(Hand::Off, 8, 8), 0.), 0.5);
    }
    #[test]
    fn rim_stays_clear_of_both_sleeves_throughout_each_sip() {
        for meal in MEALS
            .iter()
            .filter(|m| matches!(m.style, Style::Bowl | Style::Bucket))
        {
            for tick in 0..=120 {
                let frame = meal.sample(tick as f32 / 120.);
                let radius = if meal.style == Style::Bowl { 6. } else { 7. } * frame.size / 32.;
                let (sin, cos) = frame.turn[1].to_radians().sin_cos();
                for side in [-1., 1.] {
                    for (sign, point) in [(side, Some(frame.hand)), (-side, frame.other)] {
                        let Some(point) = point else { continue };
                        for slim in [false, true] {
                            let wrist = frame.wrist(meal.style, side, sign, point, slim);
                            let width = if slim { 1.75 } else { 2.25 };
                            let [pitch, yaw, roll] = wrist.rotation;
                            // Transform every sleeve corner in draw order, then
                            // undo mirroring and the vessel's yaw.
                            for x in [-width, width] {
                                for y in [-11.25, 1.25] {
                                    for z in [-2.25, 2.25] {
                                        let (x, z) = (
                                            x * yaw.cos() + z * yaw.sin(),
                                            z * yaw.cos() - x * yaw.sin(),
                                        );
                                        let (y, z) = (
                                            y * pitch.cos() - z * pitch.sin(),
                                            y * pitch.sin() + z * pitch.cos(),
                                        );
                                        let x = x * roll.cos() - y * roll.sin();
                                        let dx = side * (wrist.at[0] + x * ARM_SCALE / 16.)
                                            - frame.at[0];
                                        let dz = wrist.at[2] + z * ARM_SCALE / 16. - frame.at[2];
                                        let distance = side * sign * (dx * cos - dz * sin);
                                        assert!(
                                            distance + 1e-5 >= radius,
                                            "{} frame {tick}: {distance} < {radius}",
                                            meal.id
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bent_arm_reaches_contact_point_for_either_hand() {
        for side in [-1., 1.] {
            for slim in [false, true] {
                for meal in MEALS {
                    let [down, forward] = meal.grip();
                    let target = [side * 4.9, -3.1, -5.7];
                    let [pitch, yaw, bend] = reach(target, side, slim, [down, forward]);
                    // Reconstruct the held point from the shoulder and elbow.
                    let x = -side * if slim { 0.5 } else { 1. };
                    let y = 4. + down * bend.cos() + forward * bend.sin();
                    let z = down * bend.sin() - forward * bend.cos();
                    let (y, z) = (
                        y * pitch.cos() - z * pitch.sin(),
                        y * pitch.sin() + z * pitch.cos(),
                    );
                    let actual = [
                        x * yaw.cos() + z * yaw.sin(),
                        y,
                        z * yaw.cos() - x * yaw.sin(),
                    ];
                    for (got, want) in actual.into_iter().zip(target) {
                        assert!((got - want).abs() < 1e-4, "{}: {actual:?}", meal.id);
                    }
                }
            }
        }
    }

    #[test]
    fn three_bites_return_to_rest_and_plate_lifts_before_pickup() {
        for t in [0.15, 0.45, 0.75] {
            assert_eq!(bite(t), 1.);
        }
        for t in [0., 0.3, 0.6, 0.9, 1.] {
            assert!(bite(t) < 1e-5);
        }
        assert_eq!(pickup(0.), pickup(0.125));
        assert_eq!(pickup(1.), pickup(0.));
    }
}
