//! Leave obstacle avoidance to vanilla. The shoulders follow the next stride,
//! not the destination on the other side of a wall.
use super::{
    Point,
    mind::{Mind, Phase, distance},
};
use mod_api::{EntityRef, ServerHost};

pub struct Walk {
    yaw: f32,
    postman: bool,
    speed: f64,
    previous: Point,
    target: Option<Point>,
    requested: i64,
    stalled: u8,
}

fn angle(from: Point, to: Point) -> f32 {
    (from[0] - to[0]).atan2(to[2] - from[2]).to_degrees() as f32
}
fn delta(yaw: f32, desired: f32) -> f32 {
    (desired - yaw + 180.).rem_euclid(360.) - 180.
}
fn steering(yaw: f32, heading: f32, running: bool) -> (f32, f32, f64) {
    let gap = delta(yaw, heading);
    let limit = if running { 24. } else { 13. };
    let body = yaw + (gap * 0.52).clamp(-limit, limit);
    let head = body + delta(body, heading).clamp(-32., 32.);
    let speed = (1.0 - f64::from(gap.abs()) / 112.).clamp(0.12, 1.);
    (body, head, speed)
}

impl Walk {
    pub fn new(at: Point, yaw: f32, postman: bool) -> Self {
        Self {
            yaw,
            postman,
            speed: 0.,
            previous: at,
            target: None,
            requested: 0,
            stalled: 0,
        }
    }
    pub fn pause(&mut self, host: &mut dyn ServerHost, e: EntityRef, at: Point) {
        if self.target.is_some()
            && let Some(m) = host.mob(e)
        {
            m.stop(host);
        }
        *self = Self::new(at, e.body_yaw(host).unwrap_or(self.yaw), self.postman);
    }
    pub fn step(
        &mut self,
        host: &mut dyn ServerHost,
        e: EntityRef,
        mind: &mut Mind,
        at: Point,
        to: Point,
        now: i64,
    ) {
        use Phase::*;
        let Some(m) = host.mob(e) else { return };
        let running = self.postman && mind.phase == Chase;
        let cruise = match mind.phase {
            // Searching for a lost target should never speed the Sack up.
            _ if !self.postman => 0.70,
            Chase => 1.35,
            Hide | Feint => 1.24,
            Retreat => 1.03,
            Investigate => 0.93,
            Stalk => 0.66,
            Circle => 0.92,
            _ => 0.78,
        };
        let moved = (at[0] - self.previous[0]).hypot(at[2] - self.previous[2]);
        let active = self.target.is_some() && m.is_done(host) == Some(false);
        let waypoint = if active && now > self.requested {
            m.wanted_position(host).filter(|p| {
                let d = (p[0] - at[0]).hypot(p[2] - at[2]);
                (0.32..=8.).contains(&d)
            })
        } else {
            None
        };
        let heading = if moved > 0.016 && moved < 1. {
            let actual = angle(self.previous, at);
            actual + waypoint.map_or(0., |p| delta(actual, angle(at, p)).clamp(-50., 50.) * 0.42)
        } else {
            angle(at, waypoint.unwrap_or(to))
        };
        self.previous = at;
        let (body, head, turn) = steering(self.yaw, heading, running);
        self.yaw = body;
        // Don't rotate the movement vector away from a path node in mid-stride.
        if !active {
            e.set_rotation(host, body, 0.);
        }
        let _ = e.set_body_yaw(host, body);
        e.set_head_yaw(host, head);
        let gap = distance(at, to);
        let brake = if running {
            1.
        } else {
            ((gap - 0.8) / 1.8).clamp(0.38, 1.)
        };
        let target_speed = cruise * turn.min(brake);
        self.speed += (target_speed - self.speed).clamp(-0.2, if running { 0.20 } else { 0.115 });
        if !active && delta(body, heading).abs() > 58. {
            return;
        }
        if active && moved < 0.008 {
            self.stalled = self.stalled.saturating_add(1);
        } else {
            self.stalled = 0;
        }
        let blocked = self.stalled >= 18;
        let changed = self
            .target
            .is_none_or(|old| distance(old, to) > if running { 0.72 } else { 0.36 });
        let retry = now - self.requested >= if running { 5 } else { 10 };
        if self.target.is_none() || (retry && (changed || !active || blocked)) {
            self.requested = now;
            self.target = Some(to);
            if blocked {
                m.stop(host);
                self.stalled = 0;
            }
            // Both forms use two-block path nodes. Their centers lie one block
            // from the node origin, so request the closest center to our feet goal.
            let [x, y, z] = to;
            let ok = m.move_to(host, [x - 0.5, y, z - 0.5], self.speed);
            mind.path(ok && !blocked, now);
        } else if active {
            m.set_navigation_speed(host, self.speed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortest_turn_across_north() {
        let (body, head, speed) = steering(179., -179., false);
        assert!(body > 179. && body < 181. && (head - 181.).abs() < 0.001 && speed > 0.95);
    }
    #[test]
    fn slow_down_before_a_corner_and_look_into_it() {
        let (body, head, speed) = steering(0., 90., false);
        assert!(body < 15. && head > body && speed < 0.4);
        let mut yaw = body;
        for _ in 0..12 {
            yaw = steering(yaw, 90., false).0;
        }
        assert!((yaw - 90.).abs() < 1.);
    }
}
