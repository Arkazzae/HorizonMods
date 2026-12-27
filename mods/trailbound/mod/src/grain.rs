//! A shared grain pattern for the sign editor and world-space chalk.
use mod_api::*;
use std::sync::{LazyLock, OnceLock};

const NAME: &str = "trailbound:chalk";
static ID: LazyLock<Identifier> = LazyLock::new(|| Identifier::parse(NAME).unwrap());
const SCALE: usize = 5;
const WIDTH: usize = 48 * SCALE;
const HEIGHT: usize = 32 * SCALE;

pub fn register(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.push(
        RenderPipeline::new(
            ID.clone(),
            ID.clone(),
            PipelineBlend::Translucent,
            WorldDepth::Tested,
        )
        .optional(),
    );
}

// Match the dry flecks and short streaks in chalk.wgsl for the
// editor, whose sprite batch cannot use world shaders.
fn dust(x: u32, y: u32) -> u32 {
    let v = x
        .wrapping_mul(1597334677)
        .wrapping_add(y.wrapping_mul(3812015801))
        .wrapping_add(17);
    let v = (v ^ (v >> 16)).wrapping_mul(2246822519);
    (v ^ (v >> 13)) & 255
}
fn coverage(x: u32, y: u32) -> u8 {
    let speck = dust(x, y);
    let streak = dust((x + y % 3) / 4 + 71, y + 13);
    if speck < 14 {
        98
    } else if speck < 40 || streak < 30 {
        185
    } else if speck < 110 || streak < 97 {
        235
    } else {
        255
    }
}

pub fn prepare_editor(h: &mut dyn ClientHost) {
    // Dynamic textures survive resource reloads. Upload on the first edit only.
    static READY: OnceLock<()> = OnceLock::new();
    if READY.get().is_some() {
        return;
    }
    let mut rgba = Vec::with_capacity(WIDTH * HEIGHT * 4);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            rgba.extend_from_slice(&[255, 255, 255, coverage(x as u32, y as u32)]);
        }
    }
    if h.create_dynamic_texture(&ID, WIDTH as u32, HEIGHT as u32, &rgba)
        .is_ok()
    {
        let _ = READY.set(());
    }
}

pub fn preview(d: &mut dyn DrawContext, u: usize, v: usize, n: usize, dst: [f32; 4], color: u32) {
    let src = [u, v, n, 1].map(|i| (i * SCALE) as f32);
    if !d.sprite(NAME, src, dst, Some(color)) {
        d.fill(dst, color);
    }
}

pub fn uv(x: usize, y: usize, w: usize, h: usize) -> [[f32; 2]; 4] {
    [[x, y], [x, y + h], [x + w, y + h], [x + w, y]].map(|pt| pt.map(|i| (i * SCALE) as f32))
}

pub fn pipeline(h: &dyn ClientHost) -> Option<RenderPipelineRef> {
    h.render_assets().render_pipeline(&ID).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grain_is_continuous_across_runs_and_never_empties_a_cell() {
        let a = uv(1, 2, 7, 1);
        let b = uv(8, 2, 5, 1);
        assert_eq!([a[3], a[2]], [b[0], b[1]]);
        assert_eq!(uv(47, 29, 1, 1)[2], [240., 150.]);
        let mut total = 0;
        for y in 0..HEIGHT as u32 {
            for x in 0..WIDTH as u32 {
                let v = coverage(x, y);
                assert!(v >= 98);
                total += u32::from(v);
            }
        }
        let avg = total as f32 / (WIDTH * HEIGHT * 255) as f32;
        assert!((0.87..0.89).contains(&avg));
    }
}
