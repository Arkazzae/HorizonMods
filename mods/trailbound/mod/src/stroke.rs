//! Shared stroke styles for the sign editor and world-space chalk.
use crate::chalk::{POST, POST_LEFT};
use mod_api::*;
use std::sync::{LazyLock, OnceLock};

pub const WOOD: &str = "minecraft:block/stripped_spruce_log";

// Turn the grain along the board. The post is 12 × 7.5 and the wall arrow is 12 × 10.
pub fn board_uv(kind: u8) -> [[f32; 2]; 4] {
    let edge = if matches!(kind, POST | POST_LEFT) {
        10. / 16.
    } else {
        13. / 16.
    };
    [[0., 1.], [edge, 1.], [edge, 0.], [0., 0.]]
}

const NAME: &str = "trailbound:chalk";
static ID: LazyLock<Identifier> = LazyLock::new(|| Identifier::parse(NAME).unwrap());
const SCALE: usize = 5;
const WIDTH: usize = 48 * SCALE;
const GRAIN_HEIGHT: usize = 32 * SCALE;
// Each 8 x 8 tile encodes the exposed edges of one cell. Leave two
// pixels after each tile so rounding at an endpoint cannot change its ID.
const TILE: usize = 8;
const STRIDE: usize = TILE + 2;
const TILES_Y: usize = GRAIN_HEIGHT + 1;
const HEIGHT: usize = TILES_Y + TILE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Soft,
    Smooth,
    Grain,
}

impl Style {
    pub fn read(h: &dyn ClientHost) -> Self {
        match h.setting_choice("stroke") {
            Some(1) => Self::Smooth,
            Some(2) => Self::Grain,
            _ => Self::Soft,
        }
    }

    pub fn source(self, x: usize, y: usize, len: usize, edges: u8) -> [usize; 4] {
        match self {
            Self::Soft => [usize::from(edges) * STRIDE, TILES_Y, TILE, TILE],
            Self::Smooth => [0, TILES_Y, TILE, TILE],
            Self::Grain => [x * SCALE, y * SCALE, len * SCALE, SCALE],
        }
    }
}

fn edge_alpha(mask: usize, x: usize, y: usize) -> u8 {
    // Match the two steps at the outline in chalk.wgsl.
    let nearest = [x, TILE - 1 - x, y, TILE - 1 - y]
        .into_iter()
        .enumerate()
        .filter_map(|(bit, d)| (mask & (1 << bit) != 0).then_some(d))
        .min();
    match nearest {
        Some(0) => 105,
        Some(1) => 195,
        _ => 255,
    }
}

pub fn register(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.push(
        RenderPipeline::new(
            ID.clone(),
            ID.clone(),
            PipelineBlend::Translucent,
            WorldDepth::Tested,
        )
        .textured(PipelineTexture::Sprite(Identifier::parse(WOOD).unwrap()))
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
            let alpha = if y < TILES_Y {
                coverage(x as u32, y as u32)
            } else {
                edge_alpha(x / STRIDE, (x % STRIDE).min(TILE - 1), y - TILES_Y)
            };
            rgba.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }
    if h.create_dynamic_texture(&ID, WIDTH as u32, HEIGHT as u32, &rgba)
        .is_ok()
    {
        let _ = READY.set(());
    }
}

pub fn preview(d: &mut dyn DrawContext, src: [usize; 4], dst: [f32; 4], color: u32) {
    let src = src.map(|i| i as f32);
    if !d.sprite(NAME, src, dst, Some(color)) {
        d.fill(dst, color);
    }
}

pub fn uv([x, y, w, h]: [usize; 4]) -> [[f32; 2]; 4] {
    [[x, y], [x, y + h], [x + w, y + h], [x + w, y]].map(|pt| pt.map(|i| i as f32))
}

pub fn pipeline(h: &dyn ClientHost) -> Option<RenderPipelineRef> {
    h.render_assets().render_pipeline(&ID).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_exposed_sides_fade() {
        for mask in 0..16 {
            let [x, y, w, h] = Style::Soft.source(47, 29, 1, mask as u8);
            assert!(x + w <= WIDTH && y + h <= HEIGHT);
            assert_eq!(edge_alpha(mask, 3, 3), 255);
            for (i, (a, b)) in [(0, 3), (7, 3), (3, 0), (3, 7)].into_iter().enumerate() {
                assert_eq!(edge_alpha(mask, a, b) < 255, mask & (1 << i) != 0);
            }
        }
    }
    #[test]
    fn grain_is_continuous_across_runs_and_never_empties_a_cell() {
        let uv = |x, y, n| uv(Style::Grain.source(x, y, n, 0));
        let a = uv(1, 2, 7);
        let b = uv(8, 2, 5);
        assert_eq!([a[3], a[2]], [b[0], b[1]]);
        assert_eq!(uv(47, 29, 1)[2], [240., 150.]);
        let mut total = 0;
        for y in 0..GRAIN_HEIGHT as u32 {
            for x in 0..WIDTH as u32 {
                let v = coverage(x, y);
                assert!(v >= 98);
                total += u32::from(v);
            }
        }
        let avg = total as f32 / (WIDTH * GRAIN_HEIGHT * 255) as f32;
        assert!((0.87..0.89).contains(&avg));
    }
}
