//! The camera behind the player. It orbits freely, follows smoothly and keeps
//! the crosshair above the player's head. Whoever acts turns to what the
//! crosshair shows.
use crate::actor::{self, SELF};
use crate::math::{V3, delta, times};
use crate::outline;
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

type P3 = [f64; 3];

/// How far above the eyes the crosshair passes, in blocks.
const LIFT: f64 = 0.45;
/// How far away it stands until the player zooms.
const DISTANCE: f64 = 3.75;
/// How far to the side the shoulder setting moves the camera at most.
const SHOULDER: f64 = 0.9;
/// How far the crosshair looks for something to turn to.
const SIGHT: f64 = 64.;
/// How many ticks the player faces the crosshair after acting.
const ATTENTION: u8 = 8;
/// What a crosshair passes through.
const LOOSE: [&str; 10] = [
    "area_effect_cloud",
    "arrow",
    "block_display",
    "experience_orb",
    "fishing_bobber",
    "item",
    "item_display",
    "marker",
    "spectral_arrow",
    "text_display",
];
/// Mounts that walk where their rider looks.
const MOUNTS: [&str; 9] = [
    "camel",
    "camel_husk",
    "donkey",
    "horse",
    "mule",
    "pig",
    "skeleton_horse",
    "strider",
    "zombie_horse",
];

#[derive(Clone, Copy)]
struct Orbit {
    original: CameraType,
    yaw: f32,
    pitch: f32,
}
impl Orbit {
    fn new(original: CameraType, [yaw, pitch]: [f32; 2]) -> Self {
        let front = original.is_mirrored();
        Self {
            original,
            yaw: yaw + if front { 180. } else { 0. },
            pitch: if front { -pitch } else { pitch },
        }
    }
    /// A glance round from first person, which leaves the player alone.
    fn glance(&self) -> bool {
        self.original.is_first_person()
    }
    fn turn(&mut self, x: f64, y: f64) {
        self.yaw = (self.yaw + (x * 0.15) as f32).rem_euclid(360.);
        self.pitch = (self.pitch + (y * 0.15) as f32).clamp(-85., 85.);
    }
}

/// What the camera carries over from one frame to the next.
#[derive(Default)]
struct Follow {
    at: f64,
    /// The distance without anything in the way, and with it.
    radius: f64,
    clear: f64,
    /// How far the camera stands off the eyes, over the head or the shoulder.
    off: f64,
    trail: Option<P3>,
    yaw: f32,
    bank: f32,
}

#[derive(Default)]
struct State {
    orbit: Option<Orbit>,
    follow: Follow,
    /// The distance chosen by scrolling.
    radius: Option<f64>,
    wait_release: bool,
    walking: Option<f32>,
    aiming: u8,
    /// Where the player has to look to hit what the crosshair shows.
    look: Option<[f32; 2]>,
    target: Option<([i32; 3], BlockState)>,
    /// When the HUD was last drawn.
    hud: f64,
    speed: f32,
    prev_speed: f32,
}
impl State {
    /// The orbit that also steers the player.
    fn steers(&self) -> Option<Orbit> {
        self.orbit.filter(|o| !o.glance())
    }
    fn rest(&mut self) {
        self.orbit = None;
        self.walking = None;
        self.aiming = 0;
        self.look = None;
        self.target = None;
    }
}
static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| Mutex::new(State::default()));
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new("orbit", "key.keyboard.left.alt")
            .label("key.betterperspective.orbit")
            .category("key.betterperspective.category"),
    );
}

fn held(host: &dyn ClientHost) -> bool {
    let Some((key, m)) = host.mod_key("betterperspective", "orbit") else {
        return false;
    };
    host.is_key_down(&key) && host.modifiers().bits & m.bits == m.bits
}
pub fn update(host: &dyn ClientHost) {
    let mode = host.camera_type();
    let pressed = held(host);
    let mut s = state();
    if !pressed {
        s.wait_release = false
    }
    let glance = s.orbit.is_some_and(|o| o.glance());
    let enabled = if glance || mode.is_first_person() {
        pressed && !s.wait_release && host.mouse_grabbed()
    } else {
        host.setting_bool("free").unwrap_or(true) || pressed
    };
    let active = enabled
        && host
            .local_player()
            .is_some_and(|p| host.camera_entity() == Some(p.entity()));
    if !active {
        if glance {
            host.set_camera_type(CameraType::FirstPerson)
        }
        s.rest();
    } else if s.orbit.is_none()
        && let Some(view) = host.local_rotation()
    {
        s.orbit = Some(Orbit::new(mode, view));
        s.follow = Follow::default();
        if mode.is_first_person() {
            host.set_camera_type(CameraType::ThirdPersonBack)
        }
    }
}

/// The direction that a yaw and a pitch look in.
fn way(yaw: f32, pitch: f32) -> P3 {
    let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
    let (sp, cp) = f64::from(pitch).to_radians().sin_cos();
    [-sy * cp, -sp, cy * cp]
}
/// The yaw and pitch that look along `way`.
fn angles([x, y, z]: P3) -> [f32; 2] {
    [
        (-x).atan2(z).to_degrees() as f32,
        (-y).atan2(x.hypot(z)).to_degrees() as f32,
    ]
}
fn along(p: P3, way: P3, distance: f64) -> P3 {
    std::array::from_fn(|i| p[i] + way[i] * distance)
}
fn between(a: P3, b: P3) -> P3 {
    std::array::from_fn(|i| b[i] - a[i])
}
fn length(v: P3) -> f64 {
    v.iter().map(|n| n * n).sum::<f64>().sqrt()
}

fn relative(yaw: f32, view: f32, forward: f32, strafe: f32) -> (f32, f32, f32) {
    let direction = view - strafe.atan2(forward).to_degrees();
    let magnitude = forward.hypot(strafe).min(1.);
    let (sin, cos) = delta(direction, yaw).to_radians().sin_cos();
    (direction, magnitude * cos, -magnitude * sin)
}
fn flies(host: &dyn ClientHost) -> bool {
    host.local_is_fall_flying() || host.local_is_swimming()
}
/// Whether `entity` is one of the game's own `kinds`.
fn is_one(host: &dyn ClientHost, entity: EntityRef, kinds: &[&str]) -> bool {
    entity.kind(host).is_some_and(|k| {
        let id = k.id(host);
        id.strip_prefix("minecraft:")
            .is_some_and(|id| kinds.contains(&id))
    })
}
pub fn movement(host: &dyn ClientHost, e: &mut MovementInputEvent) {
    let mut s = state();
    let Some(o) = s.steers() else { return };
    if e.forward.hypot(e.strafe) < 0.001 {
        s.walking = None;
        return;
    }
    let (Some([yaw, _]), Some(player)) = (host.local_rotation(), host.local_player()) else {
        return;
    };
    let vehicle = player.entity().vehicle(host);
    if flies(host) || vehicle.is_some_and(|v| !is_one(host, v, &MOUNTS)) {
        s.walking = Some(o.yaw);
        return;
    }
    // Preserve the requested path during the turn, including diagonal input.
    let (target, forward, strafe) = relative(yaw, o.yaw, e.forward, e.strafe);
    s.walking = Some(target);
    // A sprint only lasts straight ahead, so that one takes the turn as a curve.
    let sprints = player.entity().is_sprinting(host) == Some(true);
    [e.forward, e.strafe] = if sprints && s.aiming == 0 && delta(target, yaw).abs() < 100. {
        [forward.hypot(strafe), 0.]
    } else {
        [forward, strafe]
    };
}

/// Turns the player the shorter way.
fn face(host: &mut dyn ClientHost, [yaw, pitch]: [f32; 2]) {
    if let Some([now, _]) = host.local_rotation() {
        let _ = host.set_local_rotation(now + delta(yaw, now), pitch);
    }
}
pub fn aim(host: &mut dyn ClientHost) {
    let mut s = state();
    let Some(o) = s.steers() else { return };
    s.aiming = ATTENTION;
    face(host, s.look.unwrap_or([o.yaw, o.pitch]));
}
/// How much of a turn one tick makes.
fn turning(left: f32) -> f32 {
    if left.abs() < 2. { left } else { left * 0.55 }
}
pub fn tick(host: &mut dyn ClientHost) {
    let mut s = state();
    let Some(player) = host.local_player() else {
        return;
    };
    let speed = player
        .entity()
        .velocity(host)
        .map_or(0., |[x, _, z]| (x.hypot(z) * 5.).min(1.) as f32);
    s.prev_speed = s.speed;
    s.speed += (speed - s.speed) * 0.25;
    let Some(o) = s.steers() else { return };
    if !host.mouse_grabbed() {
        return;
    }
    if s.aiming > 0 {
        s.aiming -= 1;
        face(host, s.look.unwrap_or([o.yaw, o.pitch]));
    } else if flies(host) {
        face(host, [o.yaw, o.pitch]);
    } else if let (Some(target), Some([yaw, pitch])) = (s.walking, host.local_rotation()) {
        face(host, [yaw + turning(delta(target, yaw)), pitch * 0.68]);
    }
}
/// Where the free camera looks, as seen from a body that faces `yaw`, when the
/// head can follow it.
pub fn gaze(yaw: f32) -> Option<[f32; 2]> {
    let o = state().steers()?;
    let turn = delta(o.yaw, yaw);
    (turn.abs() < 115.).then(|| [turn.clamp(-65., 65.), o.pitch.clamp(-50., 50.) * 0.8])
}

// Continuous low-frequency noise. Roll and distance keep the center ray fixed.
fn sway(seconds: f64, speed: f32, amount: f32) -> (f32, f64) {
    let wave = |rate: f64| (seconds * rate).sin();
    let drift = 0.56 * wave(1.43) + 0.29 * wave(2.31) + 0.15 * wave(3.87);
    let step = f64::from(speed) * (0.7 * wave(8.7) + 0.3 * wave(11.9));
    let roll = (0.24 * drift + 0.38 * step) as f32 * amount;
    let depth = f64::from(amount) * (0.035 * wave(1.73) + 0.013 * wave(3.19) + 0.038 * step);
    (roll, depth)
}
fn setting(host: &dyn ClientHost, key: &str, default: f64) -> f64 {
    host.setting_f64(key).unwrap_or(default) / 100.
}
fn noise(host: &dyn ClientHost, s: &State, partial: f32) -> (f32, f64) {
    let Some(clock) = host.clock() else {
        return (0., 0.);
    };
    let t = (clock.game_time as f64 + f64::from(partial)) / 20.;
    let speed = s.prev_speed + (s.speed - s.prev_speed) * partial;
    sway(t, speed, setting(host, "sway", 35.) as f32)
}
/// Pitch, yaw and roll that a blow gives the view.
fn kick(host: &dyn ClientHost) -> V3 {
    if !crate::animated() {
        return [0.; 3];
    }
    let part = if host.camera_type().is_first_person() {
        1.
    } else {
        0.5
    };
    let [pitch, yaw, roll] = times(
        actor::with(SELF, |a| a.kick(crate::now(0.))),
        part * setting(host, "kick", 60.) as f32,
    );
    let left = host
        .local_player()
        .is_some_and(|p| p.entity().main_arm(host) == Some(MainHand::Left));
    if left {
        [pitch, -yaw, -roll]
    } else {
        [pitch, yaw, roll]
    }
}
pub fn roll(host: &dyn ClientHost, e: &mut CameraRollEvent) {
    e.roll += kick(host)[2];
    let s = state();
    if s.orbit.is_some() {
        e.roll += noise(host, &s, e.partial).0 + s.follow.bank;
    }
}
pub fn stop(host: &dyn ClientHost) {
    let mut s = state();
    if s.orbit.is_some_and(|o| o.glance()) {
        host.set_camera_type(CameraType::FirstPerson)
    }
    *s = State::default();
}
pub fn cycle() {
    let mut s = state();
    s.rest();
    s.wait_release = true;
}
pub fn turn(host: &dyn ClientHost, e: &PlayerTurnEvent) -> Flow {
    update(host);
    if let Some(o) = state().orbit.as_mut() {
        if e.xo.is_finite() && e.yo.is_finite() {
            o.turn(e.xo, e.yo)
        }
        return Flow::Cancel;
    }
    Flow::Continue
}
fn zoomed(radius: f64, steps: i32) -> f64 {
    (radius - f64::from(steps) * 0.25).clamp(1.5, 6.)
}
pub fn scroll(host: &dyn ClientHost, e: &MouseScrollingEvent) -> Flow {
    let mut s = state();
    if !held(host) || s.orbit.is_none() {
        return Flow::Continue;
    }
    s.radius = Some(zoomed(s.radius.unwrap_or(DISTANCE), e.accumulated[1]));
    Flow::Cancel
}
pub fn distance(e: &mut CameraDistanceEvent<'_>) {
    // Let Horizon interpolate the pivot, even when crouching or riding.
    // The usual wall test would run along the player's aim, not the orbit.
    if state().orbit.is_some() {
        e.distance = 0.
    }
}

/// How far the camera can go from `from` along `way` before it meets a wall.
fn free(host: &dyn ClientHost, level: LevelRef, from: P3, way: P3, wanted: f64) -> f64 {
    let mut free = wanted;
    for corner in 0..8 {
        let start =
            std::array::from_fn(|i| from[i] + if corner & (1 << i) == 0 { -0.1 } else { 0.1 });
        let end = along(start, way, free);
        let Some(hit) = level.clip(host, start, end, ClipBlock::Visual, ClipFluid::None) else {
            return 0.;
        };
        if !hit.miss {
            free = free.min((length(between(start, hit.location)) - 0.05).max(0.));
        }
    }
    free
}
/// Comes closer at once and moves away smoothly.
fn give(value: &mut f64, free: f64, part: f64) {
    *value = if free < *value {
        free
    } else {
        *value + (free - *value) * part
    };
}
impl Follow {
    /// The camera's place for this frame, and the point beside the player that
    /// it looks past.
    fn step(&mut self, host: &dyn ClientHost, level: LevelRef, want: &Want) -> [P3; 2] {
        let ticks = (want.now - self.at).clamp(0., 3.);
        self.at = want.now;
        let part = |rate: f64| 1. - (-rate * ticks).exp();
        self.radius += (want.radius - self.radius) * part(0.45);

        // A player who runs off leaves the camera behind for a moment.
        let mut trail = self.trail.unwrap_or(want.eye);
        if length(between(trail, want.eye)) > 4. {
            trail = want.eye;
        }
        trail = along(trail, between(trail, want.eye), part(0.35));
        self.trail = Some(trail);
        let behind = want.view.map(|n| -n);
        let late = between(want.eye, trail);
        let lag: f64 = (0..3).map(|i| late[i] * behind[i]).sum();

        let turned = delta(want.yaw, std::mem::replace(&mut self.yaw, want.yaw));
        if ticks > 0. {
            let bank = (-1.4 * turned / ticks as f32).clamp(-14., 14.) * want.bank;
            self.bank += (bank - self.bank) * part(0.2) as f32;
        }

        let (sin, cos) = f64::from(want.yaw).to_radians().sin_cos();
        let off = [-cos * want.side, LIFT, -sin * want.side];
        let wide = length(off);
        let off = off.map(|n| n / wide);
        give(
            &mut self.off,
            free(host, level, want.eye, off, wide),
            part(0.3),
        );
        let pivot = along(want.eye, off, self.off);
        let wanted = (self.radius + 0.6 * lag.clamp(-1., 1.) + want.depth).max(0.);
        give(
            &mut self.clear,
            free(host, level, pivot, behind, wanted),
            part(0.6),
        );
        [along(pivot, behind, self.clear), pivot]
    }
}
/// What the camera is asked for in this frame.
struct Want {
    now: f64,
    eye: P3,
    view: P3,
    yaw: f32,
    radius: f64,
    side: f64,
    depth: f64,
    /// How much the view leans into a turn.
    bank: f32,
}

/// How far along a ray a box begins.
fn enters(from: P3, way: P3, [low, high]: [P3; 2]) -> Option<f64> {
    let (mut near, mut far) = (0_f64, f64::MAX);
    for i in 0..3 {
        if way[i].abs() < 1e-9 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        let [a, b] = [low[i], high[i]].map(|edge| (edge - from[i]) / way[i]);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}
/// What a ray meets first.
struct Seen {
    distance: f64,
    block: Option<[i32; 3]>,
}
fn see(
    host: &dyn ClientHost,
    level: LevelRef,
    [from, way]: [P3; 2],
    boxes: &[[P3; 2]],
    [blocks, entities]: [f64; 2],
) -> Seen {
    let hit = level
        .clip(
            host,
            from,
            along(from, way, blocks),
            ClipBlock::Outline,
            ClipFluid::None,
        )
        .filter(|hit| !hit.miss && !hit.world_border);
    let mut seen = Seen {
        distance: hit.map_or(blocks, |hit| length(between(from, hit.location))),
        block: hit.map(|hit| hit.block),
    };
    for distance in boxes.iter().filter_map(|b| enters(from, way, *b)) {
        if distance < seen.distance.min(entities) {
            seen = Seen {
                distance,
                block: None,
            };
        }
    }
    seen
}
pub fn camera(host: &dyn ClientHost, e: &mut CameraPoseEvent<'_>) {
    let mut s = state();
    if let Some(o) = s.orbit
        && let Some(player) = host.local_player()
        && let Some(level) = player.entity().level(host)
    {
        let eye = *e.position;
        let view = way(o.yaw, o.pitch);
        let want = Want {
            now: crate::now(e.partial),
            eye,
            view,
            yaw: o.yaw,
            radius: s.radius.unwrap_or(DISTANCE),
            side: SHOULDER * setting(host, "shoulder", 0.),
            depth: noise(host, &s, e.partial).1,
            bank: if host.local_is_fall_flying() {
                (setting(host, "sway", 35.) / 0.35).min(1.) as f32
            } else {
                0.
            },
        };
        let [place, pivot] = s.follow.step(host, level, &want);
        *e.position = place;
        [e.yaw, e.pitch] = [o.yaw, o.pitch];
        if !o.glance() {
            let own = player.entity();
            let reach = ["block", "entity"].map(|kind| {
                host.living(own)
                    .and_then(|l| {
                        l.attribute_value(host, &format!("minecraft:{kind}_interaction_range"))
                    })
                    .unwrap_or(4.5)
            });
            // Whatever is near enough to hit, seen from the eyes or the camera's line.
            let near = reach[1] + 1.5;
            let vehicle = own.vehicle(host);
            let boxes: Vec<_> = level
                .entities_in(host, eye.map(|n| n - near), eye.map(|n| n + near))
                .unwrap_or_default()
                .into_iter()
                .filter(|x| *x != own && Some(*x) != vehicle && !is_one(host, *x, &LOOSE))
                .filter_map(|x| x.bounding_box(host))
                .collect();
            let shown = see(host, level, [pivot, view], &boxes, [SIGHT, near]);
            let point = along(pivot, view, shown.distance.max(0.5));
            let look = angles(between(eye, point));
            let hit = see(host, level, [eye, way(look[0], look[1])], &boxes, reach);
            s.look = Some(look);
            s.target = hit
                .block
                .and_then(|at| Some((at, level.block_state(host, at)?)));
        }
    }
    drop(s);
    let [pitch, yaw, _] = kick(host);
    e.pitch += pitch;
    e.yaw += yaw;
}

/// The game draws a crosshair in first person only.
pub fn crosshair(host: &dyn ClientHost, e: &mut GuiLayerPreEvent<'_>) {
    let mut s = state();
    if e.layer != "minecraft:hotbar" || s.steers().is_none() {
        return;
    }
    s.hud = crate::now(0.);
    if !host.setting_bool("crosshair").unwrap_or(true) {
        return;
    }
    let [x, y] = e.draw.size().map(|n| (n as i32 - 15) / 2);
    let _ = e.draw.gui_paint(&[GuiDraw::Sprite {
        sprite: "hud/crosshair".into(),
        x,
        y,
        w: 15,
        h: 15,
        region: None,
        color: 0xffff_ffff,
        blend: client::hud_layout::Blend::Crosshair,
    }]);
}
pub fn highlight() -> Flow {
    if state().steers().is_some() {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
pub fn outline(host: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
    if e.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let s = state();
    let builds = matches!(
        host.local_player().and_then(|p| p.game_mode(host)),
        Some(GameMode::Survival | GameMode::Creative)
    );
    if s.steers().is_some()
        && builds
        && crate::now(0.) - s.hud < 3.
        && let Some((at, block)) = s.target
    {
        drop(s);
        outline::draw(host, e.draw, at, block);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_orbit_starts_from_the_view_it_replaces() {
        let mut o = Orbit::new(CameraType::FirstPerson, [0., 0.]);
        assert_eq!(way(o.yaw, o.pitch), [0., 0., 1.]);
        o.turn(600., 0.);
        assert!((way(o.yaw, o.pitch)[0] + 1.).abs() < 1e-6);
        let front = Orbit::new(CameraType::ThirdPersonFront, [0., 20.]);
        assert!(way(front.yaw, front.pitch)[2] < -0.9 && front.pitch == -20.);
        o.turn(-7000., 9000.);
        assert_eq!(o.pitch, 85.);
        assert_eq!((zoomed(3., 999), zoomed(3., -999)), (1.5, 6.));
    }
    #[test]
    fn a_look_is_read_back_from_its_direction() {
        for (yaw, pitch) in [(0., 0.), (90., 30.), (-120., -60.), (179., 84.)] {
            let [y, p] = angles(way(yaw, pitch));
            assert!(delta(yaw, y).abs() < 1e-3 && (p - pitch).abs() < 1e-3);
        }
    }
    #[test]
    fn eight_directions_preserve_input_when_camera_faces_forward() {
        for f in [-1_f32, 0., 1.] {
            for l in [-1_f32, 0., 1.] {
                if f == 0. && l == 0. {
                    continue;
                }
                let (target, a, b) = relative(23., 23., f, l);
                let length = f.hypot(l);
                assert!((a - f / length).abs() < 0.0001 && (b - l / length).abs() < 0.0001);
                let (_, forward, side) = relative(target, 23., f, l);
                assert!((forward - 1.).abs() < 0.0001 && side.abs() < 0.0001);
            }
        }
        let (_, f, l) = relative(0., 90., 1., 0.);
        assert!(f.abs() < 0.0001 && (l + 1.).abs() < 0.0001);
    }
    #[test]
    fn a_ray_enters_a_box_at_its_near_side() {
        let cube = [[1., -1., -1.], [2., 1., 1.]];
        assert_eq!(enters([0.; 3], [1., 0., 0.], cube), Some(1.));
        assert_eq!(enters([0.; 3], [-1., 0., 0.], cube), None);
        assert_eq!(enters([1.5, 0., 0.], [0., 1., 0.], cube), Some(0.));
        assert_eq!(enters([0., 3., 0.], [1., 0., 0.], cube), None);
    }
    #[test]
    fn a_wall_pulls_the_camera_in_at_once_and_lets_it_out_slowly() {
        let mut distance = 3.;
        give(&mut distance, 1., 0.2);
        assert_eq!(distance, 1.);
        give(&mut distance, 3., 0.2);
        assert!((distance - 1.4).abs() < 1e-9);
    }
    #[test]
    fn noise_is_bounded_continuous_and_optional() {
        for i in 0..6000 {
            let t = i as f64 / 60.;
            assert_eq!(sway(t, 1., 0.), (0., 0.));
            let (roll, depth) = sway(t, 1., 0.35);
            assert!(roll.abs() < 0.22 && depth.abs() < 0.031);
            let next = sway(t + 1. / 60., 1., 0.35);
            assert!((roll - next.0).abs() < 0.03 && (depth - next.1).abs() < 0.003);
        }
    }
}
