use crate::{
    catalog::{FLOATS, POLES},
    line,
    wire::{BITE, LAUNCH, STRIKE},
};
use mod_api::*;

pub type Piece = ([f64; 3], [f64; 3], u32);

fn brightness(block: i32, sky: i32, darken: i32) -> f64 {
    let light = block.max(sky - darken).clamp(0, 15);
    0.18 + 0.82 * f64::from(light) / 15.
}

#[derive(Default)]
pub struct Light {
    last: Option<(f64, f64)>,
}

impl Light {
    pub fn sample(&mut self, h: &dyn ClientHost, at: [f64; 3], tick: f64) -> f64 {
        let target = h.client_session().client_level().and_then(|level| {
            let cell = at.map(|v| v.floor() as i32);
            Some(brightness(
                level.brightness(h, LightLayer::Block, cell)?,
                level.brightness(h, LightLayer::Sky, cell)?,
                level.get_sky_darken(h)?,
            ))
        });
        self.update(tick, target)
    }

    fn update(&mut self, tick: f64, target: Option<f64>) -> f64 {
        let Some(target) = target else {
            return self.last.map_or(0.65, |(_, light)| light);
        };
        let light = match self.last {
            Some((time, previous)) if tick >= time => {
                target + (previous - target) * (-(tick - time) / 2.).exp()
            }
            _ => target,
        };
        self.last = Some((tick, light));
        light
    }
}

fn shade(color: u32, brightness: f64) -> u32 {
    let channel = |shift: u32| {
        (f64::from((color >> shift) & 255) * brightness)
            .round()
            .min(255.) as u32
    };
    0xff000000 | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

// Draw only the three faces that point at the camera. The world overlay
// depth-tests against terrain but doesn't write depth, so sort back to front.
fn mesh(pole: usize, at: [f64; 3], camera: [f64; 3], flash: bool, light: f64) -> Vec<WorldQuad> {
    let mut faces = Vec::with_capacity(FLOATS[pole].len() * 3);
    let (s, c) = 0.42f64.sin_cos();
    let point = |[x, y, z]: [f64; 3]| {
        [
            at[0] + 0.0875 * (x * c - z * s),
            at[1] + 0.0875 * y,
            at[2] + 0.0875 * (x * s + z * c),
        ]
    };
    let eye = [
        (camera[0] - at[0]) * c + (camera[2] - at[2]) * s,
        camera[1] - at[1],
        (camera[2] - at[2]) * c - (camera[0] - at[0]) * s,
    ];
    for &(a, b, color) in FLOATS[pole] {
        for axis in 0..3 {
            let high = eye[axis] > 0.;
            let normal = if high { b[axis] } else { a[axis] };
            let u = (axis + if high { 1 } else { 2 }) % 3;
            let v = 3 - axis - u;
            let corners =
                [(false, false), (true, false), (true, true), (false, true)].map(|(i, j)| {
                    let mut p = a;
                    p[axis] = normal;
                    if i {
                        p[u] = b[u]
                    }
                    if j {
                        p[v] = b[v]
                    }
                    point(p)
                });
            let factor = match axis {
                0 => 0.73,
                1 if high => 1.15,
                1 => 0.55,
                _ => 0.98,
            };
            let tint = if flash && a[1] >= 1. {
                0xfffff8ba
            } else {
                shade(color, factor * light)
            };
            faces.push((
                // The stem and upper shell meet at the same height. A sort
                // by individual face normals can hide the stem behind the lid.
                (
                    (a[1] + b[1]) * eye[1],
                    (a[0] + b[0]) * eye[0] + (a[2] + b[2]) * eye[2],
                ),
                WorldQuad::new(corners, tint, WorldDepth::Tested),
            ));
        }
    }
    faces.sort_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    faces.into_iter().map(|(_, quad)| quad).collect()
}

pub fn draw(
    e: &mut RenderLevelStageEvent<'_>,
    pole: usize,
    mut at: [f64; 3],
    stage: u8,
    start: Option<[f64; 3]>,
    light: f64,
) {
    let scene = POLES[pole].scene;
    let tick = e.view.game_time as f64 + f64::from(e.view.partial_tick);
    let bite = stage == BITE;
    if stage != LAUNCH {
        at[1] += match scene {
            1 => 0.135,
            2 => 0.19,
            _ => 0.105,
        };
        at[1] += if bite {
            -0.10 + 0.055 * (tick * 1.6).sin()
        } else if stage == STRIKE {
            0.03 * (tick * 0.9).sin()
        } else {
            0.025 * (tick * 0.16).sin()
        };
    }
    if let Some(start) = start {
        let lines = std::array::from_fn::<_, 18, _>(|i| {
            let end = [at[0], at[1] + 3. * 0.0875, at[2]];
            let pos = |n: usize| line::curve(start, end, n as f64 / 18.);
            WorldLine::new(
                pos(i),
                pos(i + 1),
                if scene == 2 { 0xff655478 } else { 0xff16131a },
                1.8,
                WorldDepth::Tested,
            )
        });
        let _ = e.draw.lines(&lines);
    }
    let _ = e.draw.quads(&mesh(
        pole,
        at,
        e.view.camera,
        bite && (tick * 1.1).sin() > 0.,
        light,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shade_and_night_dim_the_float_and_a_lamp_lights_it_again() {
        let noon = brightness(0, 15, 0);
        let night = brightness(0, 15, 11);
        let shade = brightness(0, 6, 0);
        let lamp = brightness(13, 6, 11);
        assert!(night < shade && shade < lamp && lamp < noon);
        let mut light = Light::default();
        assert_eq!(light.update(0., Some(noon)), noon);
        let moving = light.update(1., Some(night));
        assert!(night < moving && moving < noon);
        assert_eq!(light.update(2., None), moving);
        assert!(light.update(3., Some(night)) < moving);
    }

    #[test]
    fn every_rod_has_a_visible_stem_on_the_end_of_the_line() {
        assert_eq!(FLOATS.len(), POLES.len());
        for (i, pieces) in FLOATS.iter().enumerate() {
            let (a, b, _) = pieces[0];
            assert!(a[0] < 0. && a[2] < 0. && b[0] > 0. && b[2] > 0.);
            assert_eq!(b[1], 3.);
            let camera = [1., 2., -6.];
            let still = mesh(i, [0.; 3], camera, false, 1.);
            let dark = mesh(i, [0.; 3], camera, false, 0.3);
            let bite = mesh(i, [0.; 3], camera, true, 0.3);
            let flash = mesh(i, [0.; 3], camera, true, 1.);
            assert_ne!(still.last().unwrap().color, dark.last().unwrap().color);
            assert_eq!(bite.last().unwrap().color, flash.last().unwrap().color);
            assert_eq!(still.len(), pieces.len() * 3);
            assert_ne!(still.last().unwrap().color, bite.last().unwrap().color);
            assert!(
                still
                    .iter()
                    .all(|face| face.corners.iter().flatten().all(|v| v.is_finite()))
            );
        }
    }
}
