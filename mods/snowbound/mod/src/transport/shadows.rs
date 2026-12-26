//! Contact shadows for the models drawn in the driver's layer. The corresponding
//! server entities trail the player and are invisible only for the duration of a ride.
use super::{client::client, feel, ground::Ground, team};
use crate::physics::Vehicle;
use mod_api::{ClientHost, SubmitCustomGeometryEvent, WorldDepth, WorldQuad};

pub(super) fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let t = event.view.partial_tick;
    let rides: Vec<_> = {
        let c = client();
        c.drivers
            .iter()
            .filter_map(|(&id, driving)| Some((id, driving.vehicle(), c.seen.get(&id)?.at(t))))
            .collect()
    };
    if rides.is_empty() {
        return;
    }
    let Some(level) = host.local_player().and_then(|p| p.entity().level(host)) else {
        return;
    };
    let eye = event.view.camera;
    let ground = Ground::new(host, level, eye);
    let mut quads = Vec::new();
    for (id, vehicle, seen) in rides {
        let Some(driver) = host.entity(id) else {
            continue;
        };
        let Some(now) = driver.position(host) else {
            continue;
        };
        let old = driver.previous_position(host).unwrap_or(now);
        let mut at = [0, 1, 2].map(|i| old[i] + (now[i] - old[i]) * f64::from(t));
        at[1] += feel::lift(id, t);
        let distance = (at[0] - eye[0]).hypot(at[2] - eye[2]);
        let fade = ((32. - distance) / 12.).clamp(0., 1.);
        if fade == 0. {
            continue;
        }
        let mut shadow = |point: [f64; 3], radius| {
            project(&mut quads, point, radius, fade, |x, z| {
                ground.visible_top(x, point[1], z).map(|(y, _)| y)
            });
        };
        shadow(at, if vehicle.astride() { 0.65 } else { 0.75 });
        let heading = f64::from(seen.heading);
        let [x, y, z] = team::middle(vehicle, at, heading);
        let (sin, cos) = heading.sin_cos();
        for &[left, front] in team::places(vehicle) {
            let foot = [
                x + (sin * front + cos * left) / 16.,
                y,
                z + (cos * front - sin * left) / 16.,
            ];
            shadow(
                foot,
                if vehicle == Vehicle::DogSled {
                    0.36
                } else {
                    0.65
                },
            );
        }
    }
    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
}

// Clip each disk to the blocks under it, so it can straddle steps without
// floating above the lower block or cutting through the higher one.
fn project(
    out: &mut Vec<WorldQuad>,
    [x, y, z]: [f64; 3],
    radius: f64,
    fade: f64,
    height: impl Fn(i32, i32) -> Option<f64>,
) {
    for bx in (x - radius).floor() as i32..=(x + radius).floor() as i32 {
        for bz in (z - radius).floor() as i32..=(z + radius).floor() as i32 {
            let Some(top) = height(bx, bz) else {
                continue;
            };
            let strength = fade * (1. - (y - top).max(0.) / 1.65).max(0.);
            if strength <= 0. || top > y + 0.65 {
                continue;
            }
            let (left, front) = (f64::from(bx), f64::from(bz));
            let h = top + 0.004;
            for (r, alpha) in [(radius, 33.), (radius * 0.87, 43.)] {
                let tint = ((alpha * strength) as u32) << 24;
                for i in -6..6 {
                    let edge = |j| (z + r * f64::from(j) / 6.).clamp(front, front + 1.);
                    let (a, b) = (edge(i), edge(i + 1));
                    if a >= b {
                        continue;
                    }
                    let span = |v: f64| {
                        let dx = (r * r - (v - z).powi(2)).max(0.).sqrt();
                        [x - dx, x + dx].map(|u| [u.clamp(left, left + 1.), h, v])
                    };
                    let [p, q] = span(a);
                    let [s, t] = span(b);
                    if p != q || s != t {
                        out.push(WorldQuad::new([p, q, t, s], tint, WorldDepth::Tested));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadows_follow_the_runners_across_steps() {
        for frame in 0..=20 {
            let at = [-0.5 + f64::from(frame) * 0.05, 2., 0.1];
            let mut quads = Vec::new();
            project(&mut quads, at, 0.75, 1., |x, _| {
                Some(if x < 0 { 1.5 } else { 2. })
            });
            let mut bounds = [f64::INFINITY, f64::NEG_INFINITY];
            for q in quads {
                for [x, y, _] in q.corners {
                    assert!(if y < 2. { x <= 0. } else { x >= 0. });
                    bounds = [bounds[0].min(x), bounds[1].max(x)];
                }
            }
            assert!(((bounds[0] + bounds[1]) * 0.5 - at[0]).abs() < 1e-8);
        }
    }

    #[test]
    fn shadows_fade_below_a_jump_and_stop_at_a_cliff() {
        let opacity = |top| {
            let mut quads = Vec::new();
            project(&mut quads, [0., 2., 0.], 0.65, 1., |_, _| top);
            quads.iter().map(|q| q.color >> 24).max().unwrap_or(0)
        };
        assert!(opacity(Some(2.)) > opacity(Some(1.)));
        assert_eq!(opacity(Some(0.)), 0);
        assert_eq!(opacity(None), 0);
    }
}
