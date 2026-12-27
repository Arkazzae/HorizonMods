//! An encounter under a real ceiling, or a pause partway through a climb.
use super::{Point, high};
use crate::mob_models;
use mod_api::{EntityRef, LevelRef, ServerHost};

fn solid(host: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> bool {
    l.has_collisions(
        host,
        [x - 0.09, y + 3.19, z - 0.09, x + 0.09, y + 3.41, z + 0.09],
    ) == Some(true)
}

pub fn find(host: &dyn ServerHost, l: LevelRef, player: Point, view: Point) -> Option<Point> {
    let yaw = view[0].atan2(view[2]);
    for offset in [0., 0.65, -0.65, 1.4, -1.4] {
        let (dx, dz) = (yaw + offset).sin_cos();
        for d in [5.5, 4., 3., 7., 2.] {
            let x = (player[0] + d * dx).floor() + 0.5;
            let z = (player[2] + d * dz).floor() + 0.5;
            for h in 4..=11 {
                let y = player[1].floor() + f64::from(h) - 3.2;
                let at = [x, y, z];
                if solid(host, l, at)
                    && l.has_collisions(
                        host,
                        [x - 1.42, y + 0.02, z - 1.42, x + 1.42, y + 3.18, z + 1.42],
                    ) == Some(false)
                    && [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]]
                        .iter()
                        .all(|[u, v]| solid(host, l, [x + u, y, z + v]))
                    && l.line_of_sight(host, high(player, 1.62), high(at, 2.0)) == Some(true)
                {
                    return Some(at);
                }
            }
        }
    }
    None
}

pub struct Perch {
    yaw: f32,
    start: i64,
    wait: i64,
    pub quiet: bool,
    seen: bool,
}

pub enum Action {
    Hold,
    Fall,
    Vanish,
}

impl Perch {
    pub fn new(now: i64, yaw: f32, quiet: bool, seed: u64) -> Self {
        Self {
            yaw,
            start: now,
            wait: if quiet {
                104 + (seed % 90) as i64
            } else {
                40 + (seed % 48) as i64
            },
            quiet,
            seen: false,
        }
    }
    pub fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        l: LevelRef,
        e: EntityRef,
        now: i64,
        at: Point,
        eye: Point,
        watching: bool,
    ) -> Action {
        let age = now - self.start;
        self.seen |= watching;
        if !solid(host, l, at)
            || age >= self.wait
            || (self.quiet && self.seen && age > 64 && !watching)
        {
            e.set_no_gravity(host, false);
            e.reset_fall_distance(host);
            e.set_velocity(host, [0., -0.12, 0.]);
            return if self.quiet && !watching && solid(host, l, at) {
                Action::Vanish
            } else {
                Action::Fall
            };
        }
        if let Some(m) = host.mob(e) {
            m.stop(host);
        }
        e.set_no_gravity(host, true);
        e.reset_fall_distance(host);
        e.set_velocity(host, [0.; 3]);
        super::face(host, e, self.yaw);
        let y = self.yaw.to_radians() as f64;
        let head = [at[0] - y.sin() * 0.92, at[1] + 2.02, at[2] + y.cos() * 0.92];
        let (x, z) = (eye[0] - head[0], eye[2] - head[2]);
        let delta = (self.yaw - (-x).atan2(z).to_degrees() as f32 + 180.).rem_euclid(360.) - 180.;
        let down = (head[1] - eye[1]).atan2(x.hypot(z)).to_degrees() as f32;
        let sees = age % 3 == 0 && l.line_of_sight(host, head, eye) == Some(true);
        let _ = mob_models::look(host, e, |look| {
            if look.clip != "post_hang" {
                look.since = self.start;
                look.clip = "post_hang".into();
                look.gaze = [0, 24];
            }
            if sees {
                look.gaze = [delta, down].map(|a| (a / 3.).round() as i16 * 3);
            }
        });
        Action::Hold
    }
}
