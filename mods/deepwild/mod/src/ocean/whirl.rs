//! The whirl that a Leviathan stirs up. It draws swimmers in and down. Every player's game moves its own player, so the
//! server only says where the water turns and until when.
use super::{noise::ease, stream::TURN};
use crate::{mobs::Point, place::Dice};
use mod_api::*;
use std::sync::{Mutex, OnceLock, PoisonError};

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
static BUBBLE: OnceLock<ParticleKey> = OnceLock::new();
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
    let _ = BUBBLE.set(r.particle_key("deepwild:current"));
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
    let (Some(now), Some(key)) = (now, BUBBLE.get()) else { return };
    let mut dice = Dice(now as u64 ^ 0x3817);
    for _ in 0..(f64::from(whirl.strength(now)) * 46.) as i32 {
        // A funnel, wide above and narrow below.
        let low = dice.unit();
        let far = 2. + (WIDE - 3.) * (1. - low).powf(1.5) + dice.unit() * 2.5;
        let (sin, cos) = (dice.unit() * std::f64::consts::TAU).sin_cos();
        let at = [whirl.at[0] + cos * far, whirl.at[1] + DEEP * (0.45 - 1.3 * low), whirl.at[2] + sin * far];
        let fast = 0.2 + 0.35 * low;
        h.add_particle(&ParticleOptions::simple(*key), at, [-sin * fast - cos * 0.05, -0.09, cos * fast - sin * 0.05]);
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
