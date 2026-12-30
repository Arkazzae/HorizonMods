//! Predict one ordinary player move. The engine resolves walls, steps and jumps.
use crate::{gear_models::Part, heading_of, lock, maths::wrap, outfit};
use mod_api::*;
use std::sync::Mutex;

pub fn on_ice(h: &dyn Host, level: LevelRef, at: [f64; 3]) -> bool {
    let below = [at[0], at[1] - 0.06, at[2]].map(|v| v.floor() as i32);
    level
        .block(h, below)
        .is_some_and(|b| h.block_in_tag(b, "minecraft:ice") == Some(true))
}

// Blocks per tick. Ordinary walks and the tail of a bounce should settle.
fn rebound(dy: f64, landed: bool, sneak: bool) -> Option<f64> {
    (landed && !sneak && dy < -0.28).then(|| (-dy * 0.8).min(1.2))
}

#[derive(Default, Clone, Copy)]
struct Blades {
    phase: f64,
    bank: f64,
    push: f64,
    brake: f64,
}

impl Blades {
    // Speed and direction come from the distance actually travelled. Nothing
    // stored here can propel a skater out of a wall or across a teleport.
    fn step(
        &mut self,
        [x, z]: [f64; 2],
        look: f64,
        forward: bool,
        turn: f64,
        stop: bool,
    ) -> [f64; 2] {
        let speed = x.hypot(z).min(0.7);
        let mut heading = if speed > 0.014 { x.atan2(z) } else { look };
        let carve = if turn != 0. {
            turn
        } else if forward {
            (wrap(look - heading) * 2.).clamp(-1., 1.)
        } else {
            0.
        };
        let pumping = forward && !stop;
        let braking = stop && speed > 0.035;
        self.push += (f64::from(pumping) - self.push) * 0.3;
        self.bank += (carve * (speed / 0.42).min(1.) - self.bank) * 0.24;
        self.brake += (f64::from(braking) - self.brake) * 0.38;
        let mut next = (speed * 0.99 - 0.0015).max(0.);
        if stop {
            next = (next - 0.06).max(0.);
        } else {
            // Wider arcs at speed. Each half cycle is a push from one leg.
            heading += carve * 0.17 / (1. + 2. * speed);
            if pumping {
                self.phase += 0.32;
                let stride = self.phase.sin();
                next += (0.008 + 0.038 * stride * stride) * (1. - next / 0.64).max(0.);
                heading += stride * 0.009;
            }
        }
        [next * heading.sin(), next * heading.cos()]
    }
}

#[derive(Default)]
struct Skate {
    last: [f64; 3],
    before: Blades,
    now: Blades,
}
static SKATE: Mutex<Option<Skate>> = Mutex::new(None);
static FALL: Mutex<Option<f64>> = Mutex::new(None);

pub fn reset() {
    lock(&SKATE).take();
    lock(&FALL).take();
}

pub fn skating() -> bool {
    lock(&SKATE).is_some()
}

fn sound(h: &dyn ClientHost, at: [f64; 3], sound: &str, pitch: f32) {
    h.play_local_sound(
        &SoundPlay::at(sound, SoundSource::Players, at)
            .with_volume(0.45)
            .with_pitch(pitch),
        0,
    );
}

pub fn tick(h: &mut dyn ClientHost, p: PlayerRef) {
    let mut skate = lock(&SKATE).take();
    lock(&FALL).take();
    let e = p.entity();
    let Some(shoes) = outfit::shoes(h, e) else {
        return;
    };
    if e.is_passenger(h) == Some(true)
        || e.is_in_water(h) == Some(true)
        || h.local_is_flying()
        || h.local_is_fall_flying()
        || e.is_alive(h) != Some(true)
        || e.spectator(h) == Some(true)
        || crate::server_activity::fallen(h, p.uuid())
        || crate::hook::carrying()
        || crate::gear::flying()
    {
        return;
    }
    let Some([vx, vy, vz]) = e.velocity(h) else {
        return;
    };
    if shoes == Part::SlimeBoot {
        if !h.local_is_on_ground() {
            *lock(&FALL) = Some(vy);
        }
        return;
    }
    let (Some(level), Some(at), Some(turn)) = (e.level(h), e.position(h), e.rotation(h)) else {
        return;
    };
    if !h.local_is_on_ground() || !on_ice(h, level, at) || vy > 0.03 {
        return;
    }
    let down = |key| h.mapping(key).ok().flatten().is_some_and(|key| key.down);
    let steering = f64::from(down("key.left")) - f64::from(down("key.right"));
    let stop = down("key.back") || down("key.sneak");
    let moving = skate
        .as_ref()
        .filter(|s| crate::hook::distance(s.last, at) < 1.)
        .map_or([vx, vz], |s| [at[0] - s.last[0], at[2] - s.last[2]]);
    let s = skate.get_or_insert_default();
    s.last = at;
    s.before = s.now;
    let [x, z] = s.now.step(
        moving,
        heading_of(turn[0]),
        down("key.forward"),
        steering,
        stop,
    );
    if s.before.brake < 0.3 && s.now.brake >= 0.3 {
        sound(h, at, "minecraft:item.axe.scrape", 1.65);
    }
    h.set_local_player_velocity([x, vy, z]);
    *lock(&SKATE) = skate;
}

pub fn moved(h: &mut dyn ClientHost, p: PlayerRef) {
    let Some(dy) = lock(&FALL).take() else { return };
    let sneak = h
        .mapping("key.sneak")
        .ok()
        .flatten()
        .is_some_and(|k| k.down);
    let Some(bounce) = rebound(dy, h.local_is_on_ground(), sneak) else {
        return;
    };
    let e = p.entity();
    if let Some([x, y, z]) = e.velocity(h)
        && y <= 0.
        && e.is_in_water(h) != Some(true)
    {
        h.set_local_player_velocity([x, bounce, z]);
        h.reset_local_fall_distance();
        if let Some(at) = e.position(h) {
            sound(h, at, "minecraft:block.slime_block.fall", 1.1);
        }
    }
}

pub fn pose(h: &dyn ClientHost, e: &mut SetPlayerPoseEvent<'_>) {
    let (stroke, bank, brake) = if e.who.local {
        let skate = lock(&SKATE);
        let Some(s) = skate.as_ref() else { return };
        let mix = |f: fn(Blades) -> f64| {
            crate::feel::mix(f(s.before) as f32, f(s.now) as f32, e.player.partial)
        };
        (
            mix(|s| s.phase.sin() * s.push),
            mix(|s| s.bank),
            mix(|s| s.brake),
        )
    } else {
        let who = e.player_ref.entity();
        let (Some(level), Some(at)) = (who.level(h), who.position(h)) else {
            return;
        };
        if !e.player.on_ground || !on_ice(h, level, at) {
            return;
        }
        let speed = e.player.walk_speed.clamp(0., 1.);
        (
            (e.player.age * 0.32).sin() * speed,
            (-e.player.head_yaw / 35.).clamp(-1., 1.) * speed,
            0.,
        )
    };
    if let Some(mut torso) = e.pose.get(HumanoidPart::Body) {
        torso.z_rot += bank * 0.25 + stroke * 0.055;
        torso.x_rot += stroke.abs() * 0.12 + brake * 0.2;
        let _ = e.pose.set(HumanoidPart::Body, torso);
    }
    for (leg, sign) in [(HumanoidPart::LeftLeg, 1.), (HumanoidPart::RightLeg, -1.)] {
        if let Some(mut p) = e.pose.get(leg) {
            let press = (stroke * sign).max(0.);
            p.x_rot = press * 0.34 - brake * 0.15;
            p.y_rot = brake * 1.17 - sign * (0.06 + press * 0.34);
            p.z_rot = -sign * press * 0.25 + bank * 0.07;
            let _ = e.pose.set(leg, p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_downward_landing_bounces_and_the_tail_settles() {
        assert_eq!(rebound(-0.4, false, false), None);
        assert_eq!(rebound(0.5, true, false), None);
        assert_eq!(rebound(-0.2, true, false), None);
        assert_eq!(rebound(-1.1, true, true), None);
        assert!((rebound(-0.4, true, false).unwrap() - 0.32).abs() < 1e-6);
        assert_eq!(rebound(-3., true, false), Some(1.2));
    }

    #[test]
    fn alternating_pushes_build_speed_and_the_brake_shortens_the_glide() {
        let mut blades = Blades::default();
        let mut v = [0.; 2];
        let mut signs = [false; 2];
        for _ in 0..80 {
            v = blades.step(v, 0., true, 0., false);
            signs[usize::from(blades.phase.sin() > 0.)] = true;
        }
        assert_eq!(signs, [true; 2]);
        assert!((0.4..0.65).contains(&v[1]));
        let coast = |stop| {
            let (mut blades, mut v) = (blades, v);
            let mut distance = 0.;
            for _ in 0..20 {
                v = blades.step(v, 0., false, 0., stop);
                distance += v[1];
            }
            (distance, v)
        };
        let (glide, end) = coast(false);
        let (braking, stopped) = coast(true);
        assert!(glide > 3. * braking && end[1] > 0.3);
        assert_eq!(stopped, [0.; 2]);
    }

    #[test]
    fn a_turn_is_an_arc_and_a_blocked_skater_stops() {
        let mut blades = Blades::default();
        let mut v = [0., 0.5];
        for _ in 0..8 {
            let next = blades.step(v, 0., false, 1., false);
            assert!(next[0] > v[0] && next[0] - v[0] < 0.05);
            v = next;
        }
        assert!(blades.bank > 0.6);
        assert_eq!(blades.step([0.; 2], 0., false, 0., false), [0.; 2]);
    }
}
