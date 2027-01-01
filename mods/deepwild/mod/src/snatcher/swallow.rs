//! The client side of a Vine Snatcher: lays its limbs, and shows its prey the jaws from inside.

use super::rig::{BITES, CHEW, Mood, Rig, Scene, view};
use crate::mob_models::{self, Frame, Limbs, Pose};
use crate::models::Model;
use mod_api::*;
use std::{
    sync::{Mutex, PoisonError},
    time::Instant,
};

const LAYER: &str = "deepwild:maw";
/// Size of the pictures of the jaws, and how far they reach past the edges of the screen.
const PICTURE: [f32; 2] = [128., 72.];
const OVERSIZE: f32 = 1.25;
/// Its head is in front of the camera from this distance on, in sixteenths of a block.
const NEAR: f32 = 26.;

struct Reach {
    rig: Rig,
    /// What would hang right in front of the eyes of its prey.
    head: Vec<usize>,
}

/// Belongs to `client_setup`.
pub fn setup() {
    mob_models::limbs(|model: &'static Model| {
        if let Some(limbs) = crate::gravity::legs::limbs(model).or_else(|| crate::bud::stalk::limbs(model)) {
            return Some(limbs);
        }
        let rig = Rig::new(model)?;
        let head = ["maw", "neck3"].iter().filter_map(|name| model.bone(name));
        Some(Box::new(Reach {
            rig,
            head: head.collect(),
        }))
    });
}

impl Limbs for Reach {
    fn place(&mut self, frame: &Frame<'_>, poses: &mut [Pose]) {
        let mood = Mood::of(frame.clip);
        let places = self.rig.step(&Scene {
            rooted: frame.rooted,
            mood,
            age: frame.age,
            now: frame.now,
            dt: frame.dt,
            prey: frame.prey,
            rest: 0.35,
        });
        for place in places {
            poses[place.bone] = Pose {
                at: place.at,
                turn: place.turn,
                size: place.size,
            };
        }
        let gap = frame.prey.map_or(f32::MAX, |eye| eye[0].hypot(eye[2]));
        let covers = match mood {
            Mood::Chew => true,
            Mood::Reel => gap < NEAR,
            Mood::Spit => frame.age < 5. && gap < NEAR,
            _ => false,
        };
        if frame.own && covers {
            for &bone in &self.head {
                poses[bone].size = [0.; 3];
            }
        }
    }
}

/// What holds the player of this client.
#[derive(Clone)]
struct Caught {
    mood: Mood,
    since: i64,
    skin: String,
    /// Sixteenths of a block to the plant, a tick ago and now.
    gap: [f32; 2],
    now: i64,
    ticked: Instant,
    first_person: bool,
}

static CAUGHT: Mutex<Option<Caught>> = Mutex::new(None);

fn caught() -> Option<Caught> {
    CAUGHT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

impl Caught {
    /// Ticks since the mood changed, between two ticks as well.
    fn age(&self) -> f32 {
        let part = (self.ticked.elapsed().as_secs_f32() * 20.).min(1.);
        ((self.now - self.since) as f32 + part).max(0.)
    }
    /// How fresh the last bite is, from 1 down to 0.
    fn bite(&self) -> f32 {
        if self.mood != Mood::Chew || self.age() >= CHEW * BITES as f32 {
            return 0.;
        }
        (-self.age().rem_euclid(CHEW) / 3.).exp()
    }
}

/// Belongs to `client_tick_post`, after the mobs have been read.
pub fn client_tick(host: &mut dyn ClientHost) {
    let old = caught();
    let new = look(host, old.as_ref());
    if let Some(new) = &new
        && new.mood.holds()
        && (new.now - new.since) % 12 == 0
    {
        host.play_local_sound(&SoundPlay::ui("minecraft:entity.warden.heartbeat"), 0);
    }
    *CAUGHT.lock().unwrap_or_else(PoisonError::into_inner) = new;
}

fn look(host: &dyn ClientHost, old: Option<&Caught>) -> Option<Caught> {
    let me = host.local_player()?.entity();
    let (hunter, look) = mob_models::hunter(me.id())?;
    let mood = Mood::of(&look.clip);
    if !mood.holds() && mood != Mood::Spit {
        return None;
    }
    let plant = host.entity(hunter)?.position(host)?;
    let eye = me.eye_position(host)?;
    let gap = ((eye[0] - plant[0]).hypot(eye[2] - plant[2]) * 16.) as f32;
    Some(Caught {
        mood,
        since: look.since,
        skin: look.skin,
        gap: [old.map_or(gap, |old| old.gap[1]), gap],
        now: me.level(host)?.game_time(host)?,
        ticked: Instant::now(),
        first_person: host.camera_type().is_first_person(),
    })
}

/// Belongs to `client_player_logging_out`.
pub fn reset() {
    *CAUGHT.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Under the crosshair and the hearts: the player should see how the bites count down.
pub fn layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer {
        id: LAYER.into(),
        placement: GuiLayerPlacement::BelowAll,
    });
}

pub fn draw(layer: &str, draw: &mut dyn DrawContext) {
    if layer != LAYER {
        return;
    }
    let Some(caught) = caught().filter(|caught| caught.first_person) else {
        return;
    };
    let age = caught.age();
    let part = (caught.ticked.elapsed().as_secs_f32() * 20.).min(1.);
    let gap = caught.gap[0] + (caught.gap[1] - caught.gap[0]) * part;
    let open = view(caught.mood, age, gap);
    if open >= 1.15 {
        return;
    }
    let [w, h] = draw.size();
    let dark = (1. - open).clamp(0., 1.);
    let ink = |alpha: f32, rgb: u32| ((alpha.clamp(0., 1.) * 255.) as u32) << 24 | rgb;
    let (rim, heart) = (ink(dark * 0.95, 0x080002), ink(dark * 0.45, 0x140004));
    draw.fill_gradient([0., 0., w, h / 2.], rim, heart);
    draw.fill_gradient([0., h / 2., w, h / 2.], heart, rim);

    let scale = (w / PICTURE[0]).max(h / PICTURE[1]) * OVERSIZE;
    let [wide, high] = PICTURE.map(|side| side * scale);
    let bite = caught.bite();
    let worry = (age * 1.9).sin() * h * 0.012 * bite;
    let x = (w - wide) / 2.;
    let skin = if caught.skin.is_empty() {
        "default"
    } else {
        &caught.skin
    };
    // The big teeth of the upper jaw close over the lower one.
    for (jaw, at) in [
        ("lower", [x - worry, h - high + open * h]),
        ("upper", [x + worry, -open * h]),
    ] {
        draw.sprite(
            &format!("deepwild:maw/{jaw}_{skin}"),
            [0., 0., PICTURE[0], PICTURE[1]],
            [at[0], at[1], wide, high],
            None,
        );
    }
    if bite > 0.02 {
        draw.fill([0., 0., w, h], ink(bite * 0.34, 0xaa0a10));
    }
}

/// Belongs to `camera_shake`: the plant worries the head it holds.
pub fn shake(event: &mut CameraShakeEvent<'_>) {
    let Some(caught) = caught().filter(|caught| caught.first_person) else {
        return;
    };
    let bite = caught.bite();
    let age = caught.age();
    event.shake.roll += (age * 1.55).sin() * 7. * bite;
    event.shake.pitch += (age * 2.1).cos() * 3. * bite;
    event.shake.yaw += (age * 1.7).sin() * 3.5 * bite;
}
