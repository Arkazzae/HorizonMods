//! What a scolopendra does to the player of this client: the colours fade, a heart beats, many claws scratch on stone, and
//! whoever is held shakes with every bite.
use super::{
    body::{BITES, LOOKS, Mood, bitten},
    draw::{self, seen},
    trail::smooth,
};
use mod_api::*;
use std::{
    sync::{Mutex, PoisonError},
    time::Instant,
};

const LAYER: &str = "deepwild:coils";
/// Blocks from which one hears its claws.
const HEARD: f64 = 20.;

pub use draw::{draw as body, register};

#[derive(Clone, Copy)]
struct Held {
    mood: Mood,
    /// Ticks since the mood began, at the last tick.
    age: i64,
    ticked: Instant,
}
#[derive(Clone, Copy, Default)]
struct Mind {
    held: Option<Held>,
    dread: f64,
}
static MIND: Mutex<Mind> = Mutex::new(Mind { held: None, dread: 0. });
fn mind() -> Mind {
    *MIND.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Held {
    fn age(&self) -> f64 {
        self.age as f64 + (self.ticked.elapsed().as_secs_f64() * 20.).min(1.)
    }
    /// How fresh the last bite is, from 1 down to 0.
    fn bite(&self) -> f64 {
        let age = self.age();
        let bites = bitten(age as i64);
        if self.mood != Mood::Hold || bites == 0 {
            return 0.;
        }
        (-(age - (LOOKS + BITES * (bites - 1)) as f64) / 5.).exp()
    }
}

/// How close the horror is, from 0 to 1. At rest nobody notices it.
pub fn dread() -> f64 {
    mind().dread
}

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &mut dyn ClientHost) {
    draw::client_tick(host);
    let Some(me) = host.local_player().map(|me| me.entity()) else { return reset() };
    let Some(now) = me.level(host).and_then(|l| l.game_time(host)) else { return };
    let first_person = host.camera_type().is_first_person();
    let mut new = Mind::default();
    let mut claws = Vec::new();
    for one in seen().values_mut() {
        let age = now - one.body.since;
        if one.body.prey == Some(me.id()) && first_person {
            new.held = Some(Held { mood: one.body.mood, age, ticked: Instant::now() });
        }
        let strong = match one.body.mood {
            Mood::Rest | Mood::Die => 0.,
            Mood::Wake => smooth((age as f64 - 12.) / 20.),
            _ => 1.,
        };
        new.dread = new.dread.max(strong * (1. - smooth((one.near - 4.) / 10.)));
        // So many claws for every block that it goes.
        let [at, before] = one.place;
        let gone = super::trail::long(super::trail::sub(at, before)).min(1.);
        if one.near < HEARD && one.body.mood != Mood::Die {
            one.claw -= gone * 4.5;
            if one.claw < 0. {
                let n = (now as u32).wrapping_mul(0x9E37_79B9).rotate_left(9);
                one.claw = 0.5 + f64::from(n % 100) / 125.;
                let ring = f64::from(n >> 8 & 15) * 0.7;
                let s = one.body.run.at(now as f64) - ring;
                claws.push((one.body.trail.at(s).at, 0.85 + (n >> 16 & 63) as f32 / 160.));
            }
        }
    }
    for (at, pitch) in claws {
        let sound = SoundPlay::at("deepwild:entity.crystal_scolopendra.claws", SoundSource::Hostile, at);
        host.play_local_sound(&sound.with_volume(0.7).with_pitch(pitch), 0);
    }
    let beat = if new.held.is_some() { 10 } else { 19 };
    if (new.held.is_some() || new.dread > 0.6) && now % beat == 0 {
        host.play_local_sound(&SoundPlay::ui("minecraft:entity.warden.heartbeat"), 0);
    }
    *MIND.lock().unwrap_or_else(PoisonError::into_inner) = new;
}

/// Belongs to `client_player_logging_out`.
pub fn reset() {
    seen().clear();
    *MIND.lock().unwrap_or_else(PoisonError::into_inner) = Mind::default();
}

pub fn layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer { id: LAYER.into(), placement: GuiLayerPlacement::BelowAll });
}

/// It gets dark around whoever is held, and red with every bite.
pub fn draw(layer: &str, draw: &mut dyn DrawContext) {
    if layer != LAYER {
        return;
    }
    let Some(held) = mind().held else { return };
    let [w, h] = draw.size();
    let ink = |alpha: f64, rgb: u32| ((alpha.clamp(0., 1.) * 255.) as u32) << 24 | rgb;
    let dark = if held.mood == Mood::Coil { smooth(held.age() / 20.) } else { 1. } * 0.5;
    let (rim, clear) = (ink(dark, 0x050308), ink(0., 0x050308));
    draw.fill_gradient([0., 0., w, h * 0.3], rim, clear);
    draw.fill_gradient([0., h * 0.7, w, h * 0.3], clear, rim);
    let bite = held.bite();
    if bite > 0.02 {
        draw.fill([0., 0., w, h], ink(bite * 0.34, 0xaa0a10));
    }
}

/// Belongs to `camera_shake`.
pub fn shake(event: &mut CameraShakeEvent<'_>) {
    let Some(held) = mind().held else { return };
    let age = held.age() as f32;
    let much = if held.mood == Mood::Coil { 0.45 } else { held.bite() as f32 };
    event.shake.roll += (age * 1.9).sin() * 3.5 * much;
    event.shake.pitch += (age * 2.5).cos() * 2. * much;
    event.shake.yaw += (age * 2.1).sin() * 2.5 * much;
}
