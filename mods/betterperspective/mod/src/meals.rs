use crate::offer::{self, Action};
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
#[cfg(test)]
use crate::arm_pose::ARM_SCALE;
use crate::arm_pose::{Wrist, arms, reach, right};
use crate::hands;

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
    // The generator samples one animation track per item.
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
fn gesture_hand(
    host: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    g: offer::Gesture,
    amount: f32,
) -> Flow {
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
    let side = if right(host, g.hand) { 1. } else { -1. };
    let at = g.action.wrist(amount, side);
    let id = g.stack.item().id(host).to_string();
    let (lift, size, pitch) = match g.action {
        Action::Whistle => (0.03, 0.44, 12. - 25. * amount),
        Action::SetDown => (0.02, 0.45, 12.),
        Action::Offer if id == "snowbound:dog_food" => (0.04, 0.37, 8.),
        Action::Offer if id.starts_with("angler:") => (0.065, 0.19, 7.),
        Action::Offer => (0.065, 0.31, 7.),
    };
    let draw = &mut *e.draw;
    draw.push();
    draw.translate([at[0], at[1] + lift, at[2] - 0.055]);
    draw.rotate_about(Y, side * (15. - 12. * amount), ZERO);
    draw.rotate_about(X, pitch, ZERO);
    draw.scale([size; 3]);
    let drawn = draw.item(
        &g.stack,
        ItemDisplayContext::None,
        None,
        e.render.player_entity_id,
    );
    draw.pop();
    if !drawn {
        return Flow::Continue;
    }
    Wrist::new(at, side).draw(draw, skin, &arms[usize::from(side < 0.)], slim, side);
    Flow::Cancel
}

/// Whether the hand shows this item as a meal.
pub fn known(host: &dyn ClientHost, stack: &ItemStack) -> bool {
    host.setting_bool("meals").unwrap_or(true) && lookup(host, stack).is_some()
}
/// Draws a meal and the hands that hold it. `moves` is what the hand would do
/// with any other item.
pub fn hand(
    host: &dyn ClientHost,
    e: &mut RenderHandEvent<'_, '_>,
    moves: Option<&hands::Frame>,
) -> Flow {
    if !host.setting_bool("meals").unwrap_or(true) {
        return Flow::Continue;
    }
    let h = &e.render;
    let active = host.local_item_use();
    if active.is_none()
        && let Some((g, amount)) = offer::frame(h.partial)
        && g.hand == h.hand
        && h.stack.is_none_or(|s| s.item() == g.stack.item())
    {
        return gesture_hand(host, e, g, amount);
    }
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
    if using.is_none() && h.swing > 0. && moves.is_none()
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
    if let Some(moves) = moves {
        draw.translate(moves.shift(using.is_some()));
    } else if using.is_none() {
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
impl Meal {
    // Forearm offsets to the visible contact point, in skin pixels. The
    // vanilla potion uses a flat sprite. The remaining bottles use a cork.
    fn grip(&self) -> [f32; 2] {
        let from_food_mod = self.id.starts_with("foodandfestivities:");
        match self.style {
            Style::Bottle if self.id == "minecraft:potion" => [5., 8.85],
            Style::Bottle => [4., 7.],
            Style::Mug => [5.6, 6.45],
            Style::Bucket => [5.5, 6.65],
            Style::Bowl if from_food_mod => [7.65, 5.9],
            Style::Bowl => [6.58, 5.94],
            _ if from_food_mod => [5., 5.],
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

/// Bends an elbow a part of the way from where the body has it.
fn bend_to(pose: &mut PlayerBodyPose, part: HumanoidPart, bend: f32, amount: f32) {
    let (axis, angle) = pose.bend(part).unwrap_or_default();
    let left = 1. - amount;
    let _ = pose.set_bend(part, axis * left, angle * left + bend * amount);
}

fn gesture_body(host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    let Some((g, amount)) = offer::frame(e.player.partial) else {
        return;
    };
    if host
        .local_held_stack(g.hand)
        .is_some_and(|s| s.item() != g.stack.item())
    {
        return;
    }
    let side = if right(host, g.hand) { 1. } else { -1. };
    let part = if side > 0. {
        HumanoidPart::RightArm
    } else {
        HumanoidPart::LeftArm
    };
    let (Some(mut arm), Some(head)) = (e.pose.get(part), e.pose.get(HumanoidPart::Head)) else {
        return;
    };
    let slim = host.local_player_arm_skin().is_some_and(|(_, slim)| slim);
    let target = match g.action {
        Action::Whistle => {
            let [x, y, z] = mouth(head);
            [x - side - arm.x, y + 0.6 - arm.y, z - 1. - arm.z]
        }
        Action::SetDown => [side * 1.5, 6.5, -8.],
        Action::Offer => {
            let (sin, cos) = head.x_rot.clamp(-0.4, 1.1).sin_cos();
            [side * 2.7, 1. + 9. * sin, -9. * cos]
        }
    };
    let [pitch, yaw, bend] = reach(target, side, slim, [5., 3.]);
    arm.x_rot += (pitch - arm.x_rot) * amount;
    arm.y_rot += (yaw - arm.y_rot) * amount;
    arm.z_rot *= 1. - amount;
    let _ = e.pose.set(part, arm);
    bend_to(e.pose, part, bend, amount);
}

pub fn body(host: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    if !e.who.local || !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let Some(u) = host.local_item_use() else {
        return gesture_body(host, e);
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
        bend_to(e.pose, part, bend, lift);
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
        let mut ids = std::collections::HashSet::new();
        for m in MEALS {
            assert!(ids.insert(m.id), "duplicate meal {}", m.id);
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
    fn all_angler_catches_have_three_distinct_bite_models() {
        let fish: Vec<_> = MEALS
            .iter()
            .filter(|m| m.id.starts_with("angler:"))
            .collect();
        assert!(!fish.is_empty());
        for m in fish {
            let mut pieces: Vec<_> = m
                .frames
                .iter()
                .filter_map(|f| usize::try_from(f[0]).ok())
                .collect();
            pieces.dedup();
            assert_eq!(pieces.len(), 3);
            for (n, i) in pieces.into_iter().enumerate() {
                let id = m.id.strip_prefix("angler:").unwrap();
                assert_eq!(MODELS[i], format!("betterperspective:meal/angler_{id}_{n}"));
            }
            assert_eq!(m.frames[60][0], -1);
        }
    }
    #[test]
    fn apple_loses_three_bites_and_soup_needs_both_hands() {
        let get = |id: &str| MEALS.iter().find(|meal| meal.id == id).unwrap();
        let apple = get("minecraft:apple");
        let phase = [0., 0.3, 0.6, 0.92].map(|t| apple.sample(t).parts[0]);
        assert!(phase[0] != phase[1] && phase[1] != phase[2] && phase[2] != phase[3]);
        assert_eq!(phase[3], -1);
        let bowl = get("foodandfestivities:borscht");
        assert!(bowl.sample(0.).other.is_none());
        assert!(bowl.sample(0.5).other.is_some());
        assert!(bowl.sample(0.75).offset[1] < bowl.sample(0.25).offset[1]);
    }
    #[test]
    fn polar_dishes_have_separate_servings_and_a_moving_lid() {
        let get = |id: &str| MEALS.iter().find(|meal| meal.id == id).unwrap();
        let pierogi = get("foodandfestivities:polar_pierogi");
        let models: std::collections::BTreeSet<_> = pierogi.frames.iter().map(|f| f[0]).collect();
        assert_eq!(models.len(), 4);
        let tea = get("foodandfestivities:echo_blossom_tea");
        assert!(tea.sample(0.8).offset[1] < tea.sample(0.2).offset[1]);
        let flask = get("foodandfestivities:flask_glacier_chowder");
        assert_ne!(flask.sample(0.).cork, flask.sample(0.7).cork);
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
