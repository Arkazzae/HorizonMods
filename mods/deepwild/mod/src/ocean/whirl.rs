//! The whirl that a Leviathan stirs up. It draws swimmers in and down. Every player's game moves its own player, so the
//! server only says where the water turns and until when.
use super::{noise::ease, stream::TURN};
use crate::{mobs::Point, place::Dice};
use mod_api::*;
use std::{
    f64::consts::TAU,
    sync::{Arc, Mutex, OnceLock, PoisonError},
};

/// How far it reaches, to the side and below. Above it reaches half as far.
pub const WIDE: f64 = 19.;
const DEEP: f64 = 16.;
/// What it adds to somebody's speed each tick at its strongest: inwards, around and down.
const PULL: [f64; 3] = [0.019, 0.03, 0.014];
/// Ticks until it is at its full strength, and for which it dies down.
const GROWS: f32 = 30.;

#[derive(PayloadCodec)]
struct Told {
    x: i32,
    y: i32,
    z: i32,
    from: i64,
    until: i64,
}
#[derive(Clone, Copy, Debug)]
pub struct Whirl {
    pub at: Point,
    pub from: i64,
    pub until: i64,
}
static CHANNEL: OnceLock<ToClient<Told>> = OnceLock::new();
/// Bubbles, and the silt that it sweeps up from the bottom.
const LOOKS: [&str; 2] = ["deepwild:whirl", "deepwild:whirl_silt"];
static KEYS: OnceLock<[ParticleKey; 2]> = OnceLock::new();
/// What this player's game knows, and the time there.
static HERE: Mutex<Option<(Whirl, i64)>> = Mutex::new(None);

impl Whirl {
    fn strength(&self, now: i64) -> f32 {
        ease((now - self.from) as f32 / GROWS) * ease((self.until - now) as f32 / GROWS)
    }
    /// What it does to somebody there in a tick.
    pub fn pull(&self, at: Point, now: i64) -> Option<Point> {
        let [x, y, z]: Point = std::array::from_fn(|i| at[i] - self.at[i]);
        let far = x.hypot(z);
        if far > WIDE || y > DEEP / 2. || y < -DEEP || self.strength(now) <= 0. {
            return None;
        }
        let strong = f64::from(self.strength(now)) * (1. - (far / WIDE).powi(3));
        let [inward, around, down] = PULL.map(|v| v * strong);
        // In the eye it lets go, so that one can get out below.
        let hold = (far / 3.).min(1.);
        let [x, z] = [x, z].map(|v| v / far.max(0.1) * hold);
        Some([-x * inward - z * around, -down, -z * inward + x * around])
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(LOOKS.map(|id| r.particle_key(id)));
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Told>(PayloadId("deepwild:whirl".into()), |told, _| {
        let whirl = Whirl { at: [told.x, told.y, told.z].map(|v| f64::from(v) + 0.5), from: told.from, until: told.until };
        *HERE.lock().unwrap_or_else(PoisonError::into_inner) = (told.until - told.from < TURN).then_some((whirl, told.from));
        Ok(())
    });
    let _ = CHANNEL.set(channel);
}
pub fn reset() {
    *HERE.lock().unwrap_or_else(PoisonError::into_inner) = None;
}
pub fn tell(h: &mut dyn ServerHost, who: PlayerRef, whirl: &Whirl) {
    let [x, y, z] = whirl.at.map(|v| v.floor() as i32);
    if let Some(channel) = CHANNEL.get() {
        let _ = channel.send(h, who, &Told { x, y, z, from: whirl.from, until: whirl.until });
    }
}

/// Belongs to `local_player_moved`.
pub fn moved(h: &mut dyn ClientHost) {
    let Some((whirl, now)) = *HERE.lock().unwrap_or_else(PoisonError::into_inner) else { return };
    let Some(me) = h.local_player() else { return };
    let body = me.entity();
    if me.is_spectator(h) != Some(false) || h.local_is_flying() || body.is_in_water(h) != Some(true) || body.is_passenger(h) != Some(false) {
        return;
    }
    let (Some(at), Some(v)) = (body.position(h), body.velocity(h)) else { return };
    if let Some(pull) = whirl.pull(at, now) {
        h.set_local_player_velocity(std::array::from_fn(|i| v[i] + pull[i]));
    }
}
/// Belongs to `client_tick_post`: bubbles that go round and down.
pub fn client_tick(h: &mut dyn ClientHost) {
    let now = h.local_player().and_then(|me| me.entity().level(h)).and_then(|l| l.game_time(h));
    let whirl = {
        let mut here = HERE.lock().unwrap_or_else(PoisonError::into_inner);
        let (Some((whirl, seen)), Some(now)) = (here.as_mut(), now) else { return };
        *seen = now;
        let whirl = *whirl;
        if now > whirl.until {
            *here = None;
            return;
        }
        whirl
    };
    let (Some(now), Some(&[bubble, silt])) = (now, KEYS.get()) else { return };
    let mut dice = Dice(now as u64 ^ 0x3817);
    for i in 0..(f64::from(whirl.strength(now)) * 34.) as i32 {
        // Three streaks wind down a funnel, wide above and narrow below.
        let low = dice.unit();
        let far = 2.2 + 11.5 * (1. - low).powf(1.3) + dice.unit() * 1.6;
        let angle = f64::from(i % 3) * TAU / 3. + now as f64 * 0.09 + low * 3.2 + (dice.unit() - 0.5) * 0.7;
        let (sin, cos) = angle.sin_cos();
        let at = [whirl.at[0] + cos * far, whirl.at[1] + DEEP * (0.45 - 1.2 * low), whirl.at[2] + sin * far];
        let key = if i % 4 == 3 { silt } else { bubble };
        h.add_particle(&ParticleOptions::simple(key), at, [0.; 3]);
    }
}

pub fn providers(providers: &mut dyn ParticleProviders) {
    providers.register(LOOKS[0].into(), Arc::new(Swirl { tint: [1.; 3], thick: 0.9 }));
    providers.register(LOOKS[1].into(), Arc::new(Swirl { tint: [0.47, 0.5, 0.47], thick: 0.32 }));
}
/// Goes round in the whirl, closer and deeper all the time. Its file lets it start unseen, it has its colour a tick later.
struct Swirl {
    tint: [f32; 3],
    thick: f64,
}
fn swirled(middle: Point, at: Point) -> Point {
    let [x, z] = [at[0] - middle[0], at[2] - middle[2]];
    let (sin, cos) = (0.055 + 0.3 / (x.hypot(z) + 1.5)).sin_cos();
    [middle[0] + (x * cos - z * sin) * 0.984, at[1] - 0.14, middle[2] + (x * sin + z * cos) * 0.984]
}
impl ParticleProvider for Swirl {
    fn tick(&self, p: &mut ModParticle) {
        let Some((whirl, _)) = *HERE.lock().unwrap_or_else(PoisonError::into_inner) else {
            p.removed = true;
            return;
        };
        p.position = swirled(whirl.at, p.position);
        let part = f64::from(p.age) / f64::from(p.lifetime.max(1));
        let shows = (part * 5.).min(1.) * ((1. - part) * 3.).min(1.) * self.thick;
        p.rgba = [self.tint[0], self.tint[1], self.tint[2], shows as f32];
    }
}

#[test]
fn a_whirl_draws_in_and_down_and_lets_go_in_its_eye() {
    let whirl = Whirl { at: [0., 40., 0.], from: 0, until: 180 };
    let [x, y, z] = whirl.pull([10., 40., 0.], 90).unwrap();
    assert!(x < 0. && y < 0. && z > 0.);
    let eye = whirl.pull([0.05, 40., 0.], 90).unwrap();
    assert!(eye[0].abs() < 0.001 && eye[2].abs() < 0.001);
    assert!(whirl.pull([WIDE + 1., 40., 0.], 90).is_none() && whirl.pull([10., 40., 0.], 181).is_none());
}
#[test]
fn bubbles_go_the_way_that_swimmers_are_drawn() {
    let whirl = Whirl { at: [0., 40., 0.], from: 0, until: 180 };
    let (from, pull) = ([10., 40., 0.], whirl.pull([10., 40., 0.], 90).unwrap());
    let to = swirled(whirl.at, from);
    assert!((0..3).all(|i| (to[i] - from[i]) * pull[i] > 0.), "{to:?}");
    let end = (0..45).fold(from, |at, _| swirled(whirl.at, at));
    assert!(end[0].hypot(end[2]) < 6. && end[1] < 35.);
}
