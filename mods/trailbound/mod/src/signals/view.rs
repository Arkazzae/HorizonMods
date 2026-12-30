//! Render the same 3D casing players hold. The server sends every flight
//! position and renews resting flares once a second for newly arrived players.
use super::{
    HUES,
    flare::{FADE, LIGHT},
};
use crate::lock;
use mod_api::*;
use std::sync::{LazyLock, Mutex, OnceLock};

static GLOW: LazyLock<Identifier> =
    LazyLock::new(|| Identifier::parse("trailbound:flare").unwrap());
static MODELS: LazyLock<[Identifier; HUES.len()]> = LazyLock::new(|| {
    HUES.map(|(color, _)| {
        Identifier::parse(&format!("trailbound:item/{color}_flare_model")).unwrap()
    })
});
static BAKED: Mutex<[Option<ModelRef>; HUES.len()]> = Mutex::new([None; HUES.len()]);
static VISIBLE: Mutex<Vec<Visible>> = Mutex::new(Vec::new());
static LIT: Mutex<Option<(Hand, i64)>> = Mutex::new(None);
static DOWN: OnceLock<ToClient<Visual>> = OnceLock::new();

#[derive(PayloadCodec)]
enum Visual {
    Ignite {
        offhand: bool,
    },
    Position {
        id: i32,
        hue: u8,
        x: f64,
        y: f64,
        z: f64,
        landed: bool,
        left: i32,
    },
}
struct Visible {
    id: i32,
    hue: usize,
    previous: [f64; 3],
    at: [f64; 3],
    landed: bool,
    updated: i64,
    left: i64,
    floor: Vec<PipelineQuad>,
}
pub(super) fn register(r: &mut dyn Registrar) {
    let mut handlers = r.payload_handlers();
    let mut view = handlers.registrar("1");
    let _ = DOWN.set(view.play_to_client_typed::<Visual>(
        PayloadId("trailbound:flare".into()),
        |msg, cx| {
            let h = cx.client_host().map_err(|e| format!("{e:?}"))?;
            let Some(level) = h.client_session().client_level() else {
                return Ok(());
            };
            let Some(now) = level.game_time(h) else {
                return Ok(());
            };
            match msg {
                Visual::Ignite { offhand } => {
                    *lock(&LIT) = Some((if offhand { Hand::Off } else { Hand::Main }, now));
                }
                Visual::Position {
                    id,
                    hue,
                    x,
                    y,
                    z,
                    landed,
                    left,
                } => {
                    let hue = usize::from(hue);
                    let at = [x, y, z];
                    if hue >= HUES.len() || !at.iter().all(|v| v.is_finite()) {
                        return Ok(());
                    }
                    let mut visible = lock(&VISIBLE);
                    let previous = visible
                        .iter()
                        .position(|v| v.id == id)
                        .map_or(at, |i| visible.swap_remove(i).at);
                    let floor = if landed {
                        pool(h, level, at)
                    } else {
                        Vec::new()
                    };
                    visible.push(Visible {
                        id,
                        hue,
                        previous,
                        at,
                        landed,
                        updated: now,
                        left: i64::from(left),
                        floor,
                    });
                }
            }
            Ok(())
        },
    ));
}
pub(super) fn ignite(h: &mut dyn ServerHost, p: PlayerRef, hand: Hand) {
    if let Some(down) = DOWN.get() {
        let _ = down.send(
            h,
            p,
            &Visual::Ignite {
                offhand: hand == Hand::Off,
            },
        );
    }
}
pub(super) fn sync(
    h: &mut dyn ServerHost,
    l: LevelRef,
    id: i32,
    hue: usize,
    [x, y, z]: [f64; 3],
    landed: bool,
    left: i64,
) {
    if let Some(down) = DOWN.get() {
        let _ = down.send_near(
            h,
            l,
            [x, y, z],
            128.,
            None,
            &Visual::Position {
                id,
                hue: hue as u8,
                x,
                y,
                z,
                landed,
                left: left as i32,
            },
        );
    }
}
pub fn reset() {
    lock(&VISIBLE).clear();
    *lock(&LIT) = None;
}
pub fn models(e: &mut StandaloneModelsEvent<'_>) {
    e.models.extend(MODELS.iter().map(ToString::to_string));
}
pub fn baked(h: &dyn ClientHost) {
    *lock(&BAKED) = MODELS.each_ref().map(|id| h.render_assets().model(id).ok());
}
pub fn pipeline(e: &mut RegisterRenderPipelinesEvent<'_>) {
    e.pipelines.push(
        RenderPipeline::new(
            GLOW.clone(),
            GLOW.clone(),
            PipelineBlend::Additive,
            WorldDepth::Tested,
        )
        .optional(),
    );
}
pub fn hand(h: &dyn ClientHost, render: &mut HandRender<'_>) {
    let mut lit = lock(&LIT);
    let Some((hand, start)) = *lit else { return };
    let Some(now) = h
        .client_session()
        .client_level()
        .and_then(|l| l.game_time(h))
    else {
        return;
    };
    let age = now - start;
    if age >= LIGHT {
        *lit = None;
        return;
    }
    if render.hand == hand
        && render
            .stack
            .and_then(|s| crate::ours(h, s))
            .is_some_and(|s| s.ends_with("_flare"))
    {
        let t = (age as f32 + render.partial) / LIGHT as f32;
        render.rotation[0] += 18. * t;
        render.translation[1] += 0.1 * t;
        render.translation[2] += 0.12 * t;
    }
}

// Tint only supported ground. Never leave a light block behind or paint a
// hovering disc across a ledge when the flare rests on the edge of a cliff.
fn pool(h: &dyn Host, l: LevelRef, [x, y, z]: [f64; 3]) -> Vec<PipelineQuad> {
    let mut out = Vec::new();
    let floor = (y - 0.02).floor() as i32;
    for dx in -2..=2 {
        for dz in -2..=2 {
            let a = x.floor() + dx as f64;
            let b = z.floor() + dz as f64;
            if (dx != 0 || dz != 0)
                && ((y - f64::from(floor + 1)).abs() > 0.02
                    || l.block_face_sturdy(
                        h,
                        [a as i32, floor, b as i32],
                        BlockFace::Up,
                        SupportType::Full,
                    ) != Some(true))
            {
                continue;
            }
            let corners = [
                [a, y, b],
                [a, y, b + 1.],
                [a + 1., y, b + 1.],
                [a + 1., y, b],
            ];
            let uv = corners.map(|[u, _, v]| [((u - x) / 2.3) as f32, ((v - z) / 2.3) as f32]);
            out.push(PipelineQuad::new(corners, uv, 0));
        }
    }
    out
}

fn pose(at: [f64; 3], angle: f32, landed: bool) -> (ModelInstance, [f64; 3]) {
    // All four models have their base at (8,0,8) and the tip at (8,9,8).
    let (s, c) = angle.sin_cos();
    let pivot = if landed { 0. } else { 4.5 / 16. };
    let mut model = ModelInstance::at(at, 0xffffffff);
    model.transform = [
        c,
        -s,
        0.,
        -0.5 * c + pivot * s,
        s,
        c,
        0.,
        -0.5 * s - pivot * c,
        0.,
        0.,
        1.,
        -0.5,
    ];
    let r = f64::from(9. / 16. - pivot);
    let wick = [at[0] - f64::from(s) * r, at[1] + f64::from(c) * r, at[2]];
    (model, wick)
}

fn halo([x, y, z]: [f64; 3], camera: [f64; 3], size: f64, color: u32) -> PipelineQuad {
    let (dx, dz) = (camera[0] - x, camera[2] - z);
    let yaw = dx.atan2(dz);
    let pitch = (camera[1] - y).atan2(dx.hypot(dz));
    let (s, c) = yaw.sin_cos();
    let (up, flat) = pitch.sin_cos();
    let uv = [[-1., 1.], [-1., -1.], [1., -1.], [1., 1.]];
    let corners = uv.map(|[u, v]| {
        let a = f64::from(u) * size;
        let b = f64::from(v) * size;
        [x + a * c - b * up * s, y + flat * b, z - a * s - b * up * c]
    });
    PipelineQuad::new(corners, uv, color)
}

pub fn draw(h: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
    let mut visible = lock(&VISIBLE);
    if visible.is_empty() {
        return;
    }
    let mut models = [const { Vec::new() }; HUES.len()];
    let mut glow = Vec::new();
    visible.retain(|v| {
        let elapsed = e.view.game_time - v.updated;
        let remaining = v.left - elapsed;
        if elapsed > if v.landed { 25 } else { 4 } || remaining <= 0 {
            return false;
        }
        let t = (elapsed as f64 + f64::from(e.view.partial_tick)).clamp(0., 1.);
        let at = std::array::from_fn(|i| v.previous[i] + t * (v.at[i] - v.previous[i]));
        let time = (e.view.game_time % 20) as f32 + e.view.partial_tick;
        let angle = if v.landed {
            0.
        } else {
            time * std::f32::consts::TAU / 10.
        };
        let fade = (remaining as f32 / FADE as f32).clamp(0., 1.);
        let (model, wick) = pose(at, angle, v.landed);
        let alpha = (255. * fade) as u32;
        models[v.hue].push(model.with_color(alpha << 24 | 0xffffff));
        let rgb = HUES[v.hue].1;
        let pulse = 0.94 + 0.06 * (time * std::f32::consts::TAU * 0.25).sin();
        glow.extend(v.floor.iter().copied().map(|mut quad| {
            quad.color = ((alpha as f32 * pulse * 0.48) as u32) << 24 | rgb;
            quad
        }));
        glow.push(halo(
            wick,
            e.view.camera,
            f64::from(0.82 * pulse),
            alpha << 24 | rgb,
        ));
        glow.push(halo(wick, e.view.camera, 0.15, alpha << 24 | 0xfff8dc));
        true
    });
    drop(visible);
    let baked = *lock(&BAKED);
    for (model, instances) in baked.into_iter().zip(models) {
        if !instances.is_empty()
            && let Some(model) = model
        {
            let _ = e.draw.draw_model_instances(model, &instances);
        }
    }
    if let Ok(pipeline) = h.render_assets().render_pipeline(&GLOW) {
        let _ = e.draw.pipeline_quads(pipeline, &glow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resting_model_touches_ground_and_sparks_follow_the_spinning_tip() {
        for (angle, grounded) in [(0., true), (1.1, false), (-2.4, false)] {
            let at = [-155.5, 65.0, 0.5];
            let (model, wick) = pose(at, angle, grounded);
            for (i, row) in model.transform.chunks_exact(4).enumerate() {
                let base = 0.5 * (row[0] + row[2]) + row[3];
                if grounded {
                    assert_eq!(base, 0.);
                }
                let tip = at[i] + f64::from(base + 9. / 16. * row[1]);
                assert!((tip - wick[i]).abs() < 0.0001);
            }
        }
    }
}
