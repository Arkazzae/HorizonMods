//! Match the 173-pixel, ±60° span of Horizon's locator bar. When XP or a
//! mount takes its place, move the hearts up to keep the original bar readable.
use crate::{distance, wire::Status};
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
    let locator = matches!(host.current_contextual_bar(), ContextualBar::Locator);
    let y = height - if locator { 27. } else { 74. };
    if !locator {
        d.fill([center - 91., y - 1., 182., 3.], 0xac15171c);
        for tick in -2..=2 {
            let x = center + (tick as f32 * 43.25).floor();
            d.fill(
                [x, y - 2., 1., 5.],
                if tick == 0 { 0xfff0f3f5 } else { 0xff888c95 },
            );
        }
    }
    for pin in &pins {
        let (offset, edge) = position(pin.angle);
        let x = center + offset;
        let rgb = 0xff000000 | color(pin.status);
        let period = if pin.status.percent <= 25 { 10 } else { 20 };
        let flash = pulse && pin.status.by.is_none() && ticks % period < 4;
        heart(d, x, y, rgb, flash);
        if edge != 0 {
            for i in -2i32..=2 {
                let x = x + edge as f32 * (8. - i.abs() as f32);
                d.fill([x - 1., y + i as f32, 3., 1.], 0xff14131b);
                d.fill([x, y + i as f32, 1., 1.], rgb);
            }
        }
    }
}

fn heart(d: &mut dyn DrawContext, x: f32, y: f32, rgb: u32, flash: bool) {
    let outline = if flash { 0xfffcece5 } else { 0xff211820 };
    for (row, width) in [9., 9., 9., 7., 5., 3., 1.].into_iter().enumerate() {
        let left = x - (width - 1.) / 2.;
        d.fill([left, y - 2. + row as f32, width, 1.], outline);
        if width > 2. {
            d.fill([left + 1., y - 2. + row as f32, width - 2., 1.], rgb);
        }
    }
    for side in [-3., 1.] {
        d.fill([x + side, y - 3., 3., 1.], outline);
        d.fill([x + side + 1., y - 2., 1., 1.], rgb);
    }
    d.fill([x, y - 2., 1., 1.], outline);
    d.fill([x - 2., y - 1., 1., 1.], 0xffffffff);
}

#[cfg(test)]
mod tests {
    use super::*;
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
