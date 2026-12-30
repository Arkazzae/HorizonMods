//! Match the 173-pixel, ±60° span of Horizon's locator bar. When XP or a
//! mount takes its place, move the hearts up to keep the original bar readable.
use crate::{distance, hud, wire::Status};
use mod_api::{ClientHost, ContextualBar, DrawContext};
use std::collections::HashMap;

fn bearing(from: [f64; 3], to: [f64; 3], yaw: f32) -> f32 {
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    if dx.abs() + dz.abs() < 0.001 {
        return 0.;
    }
    ((-dx).atan2(dz).to_degrees() as f32 - yaw + 180.).rem_euclid(360.) - 180.
}

fn position(angle: f32) -> (f32, i32) {
    let edge = if angle < -60. {
        -1
    } else if angle > 60. {
        1
    } else {
        0
    };
    ((angle.clamp(-60., 60.) * 173. / 120.).floor(), edge)
}

struct Pin<'a> {
    id: u32,
    status: &'a Status,
    distance: f64,
    angle: f32,
}

pub fn draw(
    host: &dyn ClientHost,
    d: &mut dyn DrawContext,
    shown: &HashMap<u32, Status>,
    own: u32,
    pulse: bool,
    ticks: u32,
    color: impl Fn(&Status) -> u32,
) {
    let Some(camera) = host.camera() else { return };
    let Some(from) = host.local_player().and_then(|p| p.entity().position(host)) else {
        return;
    };
    let mut pins: Vec<_> = shown
        .iter()
        .filter_map(|(&id, s)| {
            if id == own {
                return None;
            }
            let at = host.entity(id)?.position(host)?;
            Some(Pin {
                id,
                status: s,
                distance: distance(from, at),
                angle: bearing(camera.position, at, camera.yaw),
            })
        })
        .collect();
    // Draw the closest unassisted player last so their heart stays visible on overlap.
    pins.sort_by(|a, b| {
        let rank = |p: &Pin| match p.status.by {
            Some(id) if id == own => 0,
            None => 1,
            _ => 2,
        };
        rank(b)
            .cmp(&rank(a))
            .then(b.distance.total_cmp(&a.distance))
            .then(b.id.cmp(&a.id))
    });
    if pins.is_empty() {
        return;
    }
    let [width, height] = d.size();
    let center = (width / 2.).floor();
    let y = height - marker_height(host.current_contextual_bar());
    for pin in &pins {
        let (offset, edge) = position(pin.angle);
        let helping = pin.status.by.is_some();
        let flash = !helping && hud::flash(pulse, ticks, pin.status.percent);
        hud::symbol(
            d,
            [center + offset, y],
            color(pin.status),
            helping,
            flash,
            edge,
        );
    }
}

// Use the game's locator while present. Otherwise draw only the markers,
// above the level, jump charge and health rows.
fn marker_height(bar: ContextualBar) -> f32 {
    match bar {
        ContextualBar::Locator | ContextualBar::Empty => 27.,
        _ => 74.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markers_clear_the_xp_level_and_mount_bar() {
        assert_eq!(marker_height(ContextualBar::Locator), 27.);
        for bar in [ContextualBar::Experience, ContextualBar::JumpableVehicle] {
            assert!(marker_height(bar) - 4. > 49.);
        }
    }
    #[test]
    fn aligns_with_the_locator_bar_and_wraps_at_north() {
        let here = [0.; 3];
        assert_eq!(bearing(here, [0., 0., 1.], 0.), 0.);
        assert_eq!(bearing(here, [-1., 0., 0.], 90.), 0.);
        assert_eq!(bearing(here, [1., 0., 0.], 0.), -90.);
        assert_eq!(bearing(here, [0., 0., -1.], 179.), 1.);
        assert_eq!(bearing(here, [0., 0., -1.], -179.), -1.);
        assert_eq!(bearing(here, [0., 20., 0.], 13.), 0.);
        assert_eq!(position(30.), (43., 0));
        assert_eq!(position(-30.), (-44., 0));
        assert_eq!(position(135.), (86., 1));
        assert_eq!(position(-165.), (-87., -1));
    }
}
