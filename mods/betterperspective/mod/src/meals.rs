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
fn arm(
    draw: &mut dyn BlockEntityDrawContext,
    skin: &str,
    model: &ModelPart,
    slim: bool,
    side: f32,
    hand: Vec3f,
) {
    // Aim the baked skin's +Y axis from the elbow to the grip.
    let mut line = [hand[0] - side * 0.57, hand[1] + 0.79, hand[2] + 0.11];
    let length = line.map(|v| v * v).iter().sum::<f32>().sqrt().max(0.0001);
    line = line.map(|v| v / length);
    draw.push();
    draw.translate(hand);
    draw.rotate_about(Z, (-line[0]).atan2(line[1]).to_degrees(), ZERO);
    draw.rotate_about(X, line[2].clamp(-1., 1.).asin().to_degrees(), ZERO);
    draw.rotate_about(Y, -20. * side, ZERO);
    draw.scale([0.62; 3]);
    draw.translate([side * if slim { 0.03125 } else { 0.0625 }, -9. / 16., 0.]);
    draw.model_part(model, skin, 0xffffff);
    draw.pop();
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
        if let Some([x, y, z]) = pt {
            arm(
                draw,
                skin,
                &arms[usize::from(sign < 0.)],
                slim,
                sign,
                [x * side, y, z],
            )
        }
    }
    draw.pop();
    Flow::Cancel
}

fn smooth(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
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
    let t = progress(u, e.player.partial);
    let lifting = smooth(t / 0.18) * (1. - smooth((t - 0.88) / 0.12));
    let bite = (std::f32::consts::PI * 3. * (t / 0.9).min(1.))
        .sin()
        .powi(2);
    let drink = matches!(
        meal.style,
        Style::Bowl | Style::Bucket | Style::Mug | Style::Bottle
    );
    let sip = smooth(t);
    let side = if right(host, u.hand) { 1. } else { -1. };
    let mut pose = |part: HumanoidPart, angles: Vec3f, bend: f32| {
        if let Some(mut p) = e.pose.get(part) {
            p.x_rot += (angles[0] - p.x_rot) * lifting;
            p.y_rot += (angles[1] - p.y_rot) * lifting;
            p.z_rot += (angles[2] - p.z_rot) * lifting;
            let _ = e.pose.set(part, p);
            if bend != 0. {
                let _ = e.pose.set_bend(part, 0., bend * lifting);
            }
        }
    };
    let head = if drink {
        -0.24 * sip
    } else {
        0.10 + 0.07 * bite
    };
    pose(
        HumanoidPart::Head,
        [head, e.player.head_yaw.to_radians() * 0.22, 0.04 * side],
        0.,
    );
    for support in [false, true] {
        let s = if support { -side } else { side };
        let part = if s > 0. {
            HumanoidPart::RightArm
        } else {
            HumanoidPart::LeftArm
        };
        let plate = meal.style == Style::Plate;
        let two = matches!(meal.style, Style::Bowl | Style::Bucket);
        if support && !two && !plate {
            continue;
        }
        let reach = if plate && !support {
            0.
        } else if drink {
            0.74 + 0.26 * sip
        } else {
            bite
        };
        pose(
            part,
            [
                -0.86 - 0.38 * reach,
                -s * if two { 0.47 } else { 0.38 },
                s * 0.08,
            ],
            -0.83 - 0.58 * reach,
        );
    }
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
}
