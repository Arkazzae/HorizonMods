//! The Postman can only pull himself up on actual collision shapes.
use super::mob_models;
use mod_api::{EntityRef, LevelRef, ServerHost, SoundSource};

#[derive(Default, PartialEq, Clone, Copy)]
enum Grip {
    #[default]
    Free,
    Wall,
    Roof,
    Glass,
    Window,
    Watch,
}

#[derive(Default)]
pub struct Claws {
    grip: Grip,
    since: i64,
    drop_until: i64,
    knock_after: i64,
    next_watch: i64,
    shoulders: f32,
    pub watch_once: bool,
}

fn pane(
    host: &dyn ServerHost,
    level: LevelRef,
    [x, y, z]: [f64; 3],
    dx: f64,
    dz: f64,
    flat: f64,
) -> Option<[f64; 3]> {
    let mut last = None;
    for i in 1..=12 {
        let t = i as f64 * 0.15;
        if t >= flat {
            break;
        }
        let p = [x + dx * t, y + 1.6, z + dz * t];
        let at = p.map(|v| v.floor() as i32);
        if last == Some(at) {
            continue;
        }
        last = Some(at);
        let name = host.block_state_string(level.block_state(host, at)?)?;
        let id = name.split('[').next()?;
        if id.ends_with("glass") || id.ends_with("glass_pane") {
            return Some(p);
        }
        if !id.ends_with("air") {
            break;
        }
    }
    None
}

impl Claws {
    pub fn release(&mut self, host: &mut dyn ServerHost, e: EntityRef) {
        if self.grip == Grip::Free {
            return;
        }
        if matches!(self.grip, Grip::Wall | Grip::Roof) {
            e.set_no_gravity(host, false);
            e.reset_fall_distance(host);
        }
        if mob_models::playing(host, e).starts_with("post_") {
            let _ = mob_models::stop(host, e);
        }
        self.grip = Grip::Free;
    }

    pub fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        e: EntityRef,
        now: i64,
        prey: Option<[f64; 3]>,
        hunt: bool,
    ) -> bool {
        let Some(([x, y, z], target)) = e
            .position(host)
            .zip(prey)
            .filter(|_| mob_models::postman_form(host, e))
        else {
            self.release(host, e);
            return false;
        };
        let (a, b, dy) = (target[0] - x, target[2] - z, target[1] - y);
        let flat = a.hypot(b).max(0.001);
        let (dx, dz) = (a / flat, b / flat);
        let elapsed = now - self.since;
        let window = matches!(self.grip, Grip::Glass | Grip::Window);
        let glass = (flat < 11.
            && dy.abs() < 2.
            && (window || now >= self.knock_after && (self.grip == Grip::Free || now % 4 == 0)))
            .then(|| pane(host, level, [x, y, z], dx, dz, flat))
            .flatten();
        let seed =
            (now as u64 ^ u64::from(e.id()).wrapping_mul(137)).wrapping_mul(0x9e3779b97f4a7c15);
        let idle = self.grip == Grip::Free && flat > 3.2 && flat < 19. && dy.abs() < 1.75;
        let watch = idle && now >= self.next_watch && (self.watch_once || seed % 100 < 31);
        if idle && now >= self.next_watch {
            self.next_watch = now + 125 + (seed % 143) as i64;
        }
        let hits = |bounds| level.has_collisions(host, bounds) == Some(true);
        let climbing = matches!(self.grip, Grip::Wall | Grip::Roof);
        let can = hunt && now >= self.drop_until && flat < 22. && dy.abs() < 32.;
        let ceiling = |low, high| hits([x - 0.46, y + low, z - 0.46, x + 0.46, y + high, z + 0.46]);
        let roof = can && ceiling(3.19, 3.43);
        let high = dy > 1.45 && flat < 7.;
        let seek = can && !roof && (high || climbing || flat > 4. && ceiling(3.44, 10.));
        let mut face = [dx, dz];
        let mut velocity = [0.; 3];
        let mode = if self.grip == Grip::Window && elapsed < 135 && flat < 12. && dy.abs() < 3. {
            Grip::Window
        } else if self.grip == Grip::Watch
            && elapsed < 94
            && flat > 2.25
            && flat < 22.
            && dy.abs() < 2.1
        {
            Grip::Watch
        } else if self.grip != Grip::Window
            && glass.is_some()
            && !climbing
            && (self.grip != Grip::Glass || elapsed < 45)
        {
            if !window && (self.watch_once || seed % 5 < 2) {
                Grip::Window
            } else {
                Grip::Glass
            }
        } else if watch {
            Grip::Watch
        } else if can
            && roof
            && flat > 1.55
            && (climbing || dy < -1.)
            && (self.grip != Grip::Roof || elapsed < 140)
        {
            velocity = [dx, 0.055, dz];
            Grip::Roof
        } else if seek
            && self.grip != Grip::Roof
            && (!climbing || elapsed < 120)
            && let Some(side) = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]]
                .into_iter()
                .filter(|&[u, v]| {
                    let (i, k) = (x + u * 0.86, z + v * 0.86);
                    hits([i - 0.2, y + 0.05, k - 0.2, i + 0.2, y + 2.6, k + 0.2])
                })
                .max_by(|u, v| ((u[0] - v[0]) * dx + (u[1] - v[1]) * dz).total_cmp(&0.))
        {
            face = side;
            velocity = [side[0] * 0.065, 0., side[1] * 0.065];
            Grip::Wall
        } else {
            if climbing {
                self.drop_until = now + 23;
                e.set_velocity(
                    host,
                    [
                        dx * 0.28,
                        if self.grip == Grip::Roof { -0.21 } else { 0.15 },
                        dz * 0.28,
                    ],
                );
            }
            self.release(host, e);
            if high && can && !climbing && flat > 1. && flat < 5. && dy > 2.5 {
                // Reach the foot of a pillar even when the ground pathfinder gives up.
                if let Some(m) = host.mob(e) {
                    m.stop(host);
                }
                let vy = e.velocity(host).map_or(0., |v| v[1]);
                e.set_velocity(host, [dx * 0.19, vy, dz * 0.19]);
                return true;
            }
            return false;
        };
        if let Some(m) = host.mob(e) {
            m.stop(host);
        }
        if self.grip != mode {
            self.since = now;
            self.grip = mode;
            self.shoulders = (-face[0]).atan2(face[1]).to_degrees() as f32;
            self.watch_once = false;
            let clip = match mode {
                Grip::Wall => {
                    let [u, v] = face;
                    let narrow = [-1., 1.].iter().all(|&s| {
                        let (i, k) = (x + u * 0.9 + v * s, z + v * 0.9 - u * s);
                        level.has_collisions(
                            host,
                            [i - 0.18, y + 0.12, k - 0.18, i + 0.18, y + 2., k + 0.18],
                        ) == Some(false)
                    });
                    if narrow { "post_pillar" } else { "post_wall" }
                }
                Grip::Window => {
                    self.knock_after = now + 340;
                    "post_window"
                }
                Grip::Watch => "post_watch",
                Grip::Roof => "post_roof",
                Grip::Glass => {
                    self.knock_after = now + 280;
                    "post_glass"
                }
                Grip::Free => unreachable!(),
            };
            let _ = mob_models::play(host, e, clip);
        }
        let age = now - self.since;
        let aim = (-face[0]).atan2(face[1]).to_degrees() as f32;
        let watching = matches!(mode, Grip::Window | Grip::Watch);
        let yaw = if watching { self.shoulders } else { aim };
        if watching && age % 3 == 0 {
            let up = if mode == Grip::Window { 2.1 } else { 2.9 };
            let pitch = (up - 1.62 - dy).atan2(flat).to_degrees() as f32;
            let delta = (yaw - aim + 180.).rem_euclid(360.) - 180.;
            let gaze = [delta, pitch].map(|d| (d / 3.).round() as i16 * 3);
            let _ = mob_models::look(host, e, |l| l.gaze = gaze);
        }
        e.set_rotation(host, yaw, 0.);
        let _ = e.set_body_yaw(host, yaw);
        e.set_head_yaw(host, yaw);
        if watching || mode == Grip::Glass {
            if !watching
                && matches!(age, 14 | 23)
                && let Some(p) = glass
            {
                level.play_sound(
                    host,
                    "minecraft:block.glass.hit",
                    p,
                    SoundSource::Hostile,
                    1.3,
                    0.53,
                );
                level.play_sound(
                    host,
                    "minecraft:block.wood.hit",
                    p,
                    SoundSource::Hostile,
                    0.75,
                    0.68,
                );
            }
            velocity[1] = e.velocity(host).map_or(0., |v| v[1]);
        } else {
            e.set_no_gravity(host, true);
            e.reset_fall_distance(host);
            let pull = mcc_models::crawl_speed(age);
            if mode == Grip::Wall {
                velocity[1] = pull;
            } else {
                velocity[0] *= pull;
                velocity[2] *= pull;
            }
            if mcc_models::claw_strike(age) {
                level.play_sound(
                    host,
                    "minecraft:block.stone.hit",
                    [x, y + 2.8, z],
                    SoundSource::Hostile,
                    0.6,
                    0.64,
                );
            }
        }
        e.set_velocity(host, velocity);
        true
    }
}
