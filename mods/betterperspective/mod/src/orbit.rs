use mod_api::*;
use std::sync::Mutex;

#[derive(Clone, Copy)]
struct Orbit {
    original: CameraType,
    yaw: f32,
    pitch: f32,
    radius: f64,
}

impl Orbit {
    fn new(original: CameraType, [yaw, pitch]: [f32; 2], radius: f64) -> Self {
        let front = original.is_mirrored();
        Self {
            original,
            yaw: yaw + if front { 180. } else { 0. },
            pitch: if front { -pitch } else { pitch },
            radius,
        }
    }
    fn turn(&mut self, x: f64, y: f64) {
        self.yaw = (self.yaw + (x * 0.15) as f32).rem_euclid(360.);
        self.pitch = (self.pitch + (y * 0.15) as f32).clamp(-85., 85.);
    }
    fn zoom(&mut self, steps: i32) {
        self.radius = (self.radius - f64::from(steps) * 0.25).clamp(1.5, 6.);
    }
    fn behind(self) -> [f64; 3] {
        let (sy, cy) = f64::from(self.yaw).to_radians().sin_cos();
        let (sp, cp) = f64::from(self.pitch).to_radians().sin_cos();
        [sy * cp, sp, -cy * cp]
    }
}

#[derive(Default)]
struct State {
    orbit: Option<Orbit>,
    radius: Option<f64>,
    wait_release: bool,
    walking: Option<f32>,
    aiming: u8,
    speed: f32,
    prev_speed: f32,
}
static STATE: std::sync::LazyLock<Mutex<State>> =
    std::sync::LazyLock::new(|| Mutex::new(State::default()));
fn state() -> std::sync::MutexGuard<'static, State> {
    STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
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
    let quick = s.orbit.is_some_and(|o| o.original.is_first_person());
    let enabled = if quick || mode.is_first_person() {
        pressed && !s.wait_release && host.mouse_grabbed()
    } else {
        host.setting_bool("free").unwrap_or(true) || pressed
    };
    let active = enabled
        && host
            .local_player()
            .is_some_and(|p| host.camera_entity() == Some(p.entity()));
    if !active {
        if quick {
            host.set_camera_type(CameraType::FirstPerson)
        }
        s.orbit = None;
        s.walking = None;
        s.aiming = 0;
    } else if s.orbit.is_none()
        && let Some(view) = host.local_rotation()
    {
        s.orbit = Some(Orbit::new(mode, view, s.radius.unwrap_or(3.25)));
        if mode.is_first_person() {
            host.set_camera_type(CameraType::ThirdPersonBack)
        }
    }
}

fn delta(target: f32, yaw: f32) -> f32 {
    (target - yaw + 180.).rem_euclid(360.) - 180.
}
fn relative(yaw: f32, view: f32, forward: f32, strafe: f32) -> (f32, f32, f32) {
    let direction = view - strafe.atan2(forward).to_degrees();
    let magnitude = forward.hypot(strafe).min(1.);
    let (sin, cos) = delta(direction, yaw).to_radians().sin_cos();
    (direction, magnitude * cos, -magnitude * sin)
}
pub fn movement(host: &dyn ClientHost, e: &mut MovementInputEvent) {
    let mut s = state();
    let Some(o) = s.orbit else { return };
    if o.original.is_first_person() {
        return;
    }
    if e.forward.hypot(e.strafe) < 0.001 {
        s.walking = None;
        return;
    }
    let Some([yaw, _]) = host.local_rotation() else {
        return;
    };
    if host.local_is_fall_flying()
        || host.local_is_swimming()
        || host
            .local_player()
            .is_some_and(|p| p.entity().vehicle(host).is_some())
    {
        s.walking = Some(o.yaw);
        return;
    }
    // Preserve the requested path during the turn, including diagonal input.
    let (target, f, l) = relative(yaw, o.yaw, e.forward, e.strafe);
    s.walking = Some(target);
    e.forward = f;
    e.strafe = l;
}
pub fn aim(host: &mut dyn ClientHost) {
    let mut s = state();
    let Some(o) = s.orbit else { return };
    if o.original.is_first_person() {
        return;
    }
    s.aiming = 3;
    let _ = host.set_local_rotation(o.yaw, o.pitch);
}
pub fn tick(host: &mut dyn ClientHost) {
    let mut s = state();
    let Some(o) = s.orbit else { return };
    let Some(p) = host.local_player() else { return };
    let speed = p
        .entity()
        .velocity(host)
        .map_or(0., |[x, _, z]| (x.hypot(z) * 5.).min(1.) as f32);
    s.prev_speed = s.speed;
    s.speed += (speed - s.speed) * 0.25;
    if o.original.is_first_person() || !host.mouse_grabbed() {
        return;
    }
    if s.aiming > 0 {
        s.aiming -= 1;
        let _ = host.set_local_rotation(o.yaw, o.pitch);
    } else if host.local_is_fall_flying() || host.local_is_swimming() {
        let _ = host.set_local_rotation(o.yaw, o.pitch);
    } else if let (Some(target), Some([yaw, pitch])) = (s.walking, host.local_rotation()) {
        let _ = host.set_local_rotation(yaw + delta(target, yaw).clamp(-45., 45.), pitch * 0.68);
    }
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
fn noise(host: &dyn ClientHost, partial: f32) -> (f32, f64) {
    let Some(clock) = host.clock() else {
        return (0., 0.);
    };
    let s = state();
    let t = (clock.game_time as f64 + f64::from(partial)) / 20.;
    let speed = s.prev_speed + (s.speed - s.prev_speed) * partial;
    sway(
        t,
        speed,
        host.setting_f64("sway").unwrap_or(35.) as f32 / 100.,
    )
}
pub fn roll(host: &dyn ClientHost, e: &mut CameraRollEvent) {
    if state().orbit.is_some() {
        e.roll += noise(host, e.partial).0;
    }
}
pub fn stop(host: &dyn ClientHost) {
    let mut s = state();
    if s.orbit.is_some_and(|o| o.original.is_first_person()) {
        host.set_camera_type(CameraType::FirstPerson)
    }
    *s = State::default();
}
pub fn cycle() {
    let mut s = state();
    s.orbit = None;
    s.walking = None;
    s.aiming = 0;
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
pub fn scroll(host: &dyn ClientHost, e: &MouseScrollingEvent) -> Flow {
    let mut s = state();
    if !held(host) {
        return Flow::Continue;
    }
    if let Some(o) = s.orbit.as_mut() {
        o.zoom(e.accumulated[1]);
        s.radius = Some(o.radius);
        return Flow::Cancel;
    }
    Flow::Continue
}
pub fn distance(e: &mut CameraDistanceEvent<'_>) {
    // Let Horizon interpolate the pivot, even when crouching or riding.
    // The usual wall test would run along the player's aim, not the orbit.
    if state().orbit.is_some() {
        e.distance = 0.
    }
}
pub fn camera(host: &dyn ClientHost, e: &mut CameraPoseEvent<'_>) {
    let Some(o) = state().orbit else { return };
    let Some(level) = host.local_player().and_then(|p| p.entity().level(host)) else {
        return;
    };
    let ray = o.behind();
    let mut distance = o.radius + noise(host, e.partial).1;
    for corner in 0..8 {
        let start = std::array::from_fn(|i| {
            e.position[i] + if corner & (1 << i) == 0 { -0.1 } else { 0.1 }
        });
        let end = std::array::from_fn(|i| start[i] + ray[i] * distance);
        let Some(hit) = level.clip(host, start, end, ClipBlock::Visual, ClipFluid::None) else {
            return;
        };
        if !hit.miss {
            let length = (0..3)
                .map(|i| (hit.location[i] - start[i]).powi(2))
                .sum::<f64>()
                .sqrt();
            distance = distance.min((length - 0.05).max(0.));
        }
    }
    for (x, d) in e.position.iter_mut().zip(ray) {
        *x += d * distance
    }
    e.yaw = o.yaw;
    e.pitch = o.pitch;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_is_relative_to_the_initial_view() {
        let mut o = Orbit::new(CameraType::FirstPerson, [0., 0.], 3.);
        assert_eq!(o.behind(), [0., 0., -1.]);
        o.turn(600., 0.);
        assert!((o.behind()[0] - 1.).abs() < 1e-6);
        let front = Orbit::new(CameraType::ThirdPersonFront, [0., 20.], 3.);
        assert!(front.behind()[2] > 0.9 && front.pitch == -20.);
    }
    #[test]
    fn scroll_and_pitch_are_bounded() {
        let mut o = Orbit::new(CameraType::ThirdPersonBack, [0., 0.], 3.);
        o.turn(-7000., 9000.);
        o.zoom(999);
        assert_eq!((o.radius, o.pitch), (1.5, 85.));
        o.zoom(-999);
        assert_eq!(o.radius, 6.);
        assert!((o.behind().map(|n| n * n).iter().sum::<f64>() - 1.).abs() < 1e-6);
    }
}

#[cfg(test)]
mod movement_tests {
    use super::*;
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
        assert_eq!(delta(1., 359.), 2.);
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
