//! The weather of warm lands in the game without a shader pack. One pass over the view draws walls of sand and rain, the
//! haze of a heat wave and the fog of a jungle. A pack draws all of that itself, so with one nothing happens here.
use crate::{view, warm::{self, Moment, front::Kind, smooth}};
use mod_api::{
    ClientHost, Heightmap, Identifier, PipelineBlend, RegisterRenderPipelinesEvent, RenderLevelStage, RenderLevelStageEvent,
    RenderPipeline, RenderPipelineRef, WorldDepth,
};
use std::f32::consts::TAU;
use std::sync::{Mutex, PoisonError};

const ROWS: usize = 8;
const SEA: f64 = 63.;
/// The place in the world comes as the rest of this many blocks, so that the noise stays fine far from the spawn.
const TILE: f64 = 4096.;
/// Columns on each side of the player, and blocks between them, that tell where the ground of a jungle lies.
const AROUND: i32 = 3;
const STEP: i32 = 14;

static PIPELINE: Mutex<Option<RenderPipelineRef>> = Mutex::new(None);

fn id() -> Identifier {
    Identifier::parse("weatherfront:warm_air").unwrap()
}

fn pipeline() -> Option<RenderPipelineRef> {
    *PIPELINE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.push(
        RenderPipeline::new(id(), id(), PipelineBlend::Translucent, WorldDepth::Tested)
            .reads_scene_depth()
            .writes_depth()
            .reads_buffer("air", (ROWS * 16) as u32)
            .optional(),
    );
}

/// Once after each load of the resources.
pub fn resolve(host: &dyn ClientHost) {
    *PIPELINE.lock().unwrap_or_else(PoisonError::into_inner) = host.render_assets().render_pipeline(&id()).ok();
}

pub fn draws(host: &dyn ClientHost) -> bool {
    !host.shader_pack_active() && pipeline().is_some()
}

/// What the pass needs to know besides the weather.
#[derive(Clone, Copy, Default)]
pub struct Seen {
    /// Colour of the game's own fog, and where it swallows the land.
    pub horizon: [f32; 3],
    pub reach: f32,
    /// The eye is in the air, not in water or lava.
    pub clear: bool,
    /// Blocks of ground over the eye, and the height of the ground around it. Both follow slowly.
    pub buried: f32,
    pub ground: f32,
    known: bool,
}

impl Seen {
    /// How much of the weather comes through the ground over the eye: all under a roof, nothing deep in a cave.
    pub fn open(&self) -> f32 {
        1. - smooth(9., 22., self.buried)
    }

    pub fn tick(&mut self, host: &dyn ClientHost, eye: [f64; 3], tropic: f32) {
        let [x, z] = [eye[0], eye[2]].map(|v| v.floor() as i32);
        let heights = |columns: &[(i32, i32)]| host.client_surface_heights(columns, Heightmap::MotionBlockingNoLeaves).unwrap_or_default();
        let Some(Some(top)) = heights(&[(x, z)]).first().copied() else { return };
        let over = (top as f32 - eye[1] as f32).max(0.);
        let pace = if self.known { 0.1 } else { 1. };
        self.buried += (over - self.buried) * pace;
        if tropic > 0. {
            let columns: Vec<_> = (-AROUND..=AROUND).flat_map(|a| (-AROUND..=AROUND).map(move |b| (x + a * STEP, z + b * STEP))).collect();
            let mut found: Vec<i32> = heights(&columns).into_iter().flatten().collect();
            found.sort_unstable();
            // Trunks and hills stand higher than most of the ground.
            if let Some(&low) = found.get(found.len() * 2 / 5) {
                self.ground += (low as f32 - self.ground) * if self.known { 0.03 } else { 1. };
            }
        }
        self.known = true;
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    // Before the creatures: one that stands in front of the wall must not vanish in it. Behind it the depth hides them.
    if event.stage != RenderLevelStage::AfterOpaqueBlocks || host.shader_pack_active() {
        return;
    }
    let Some(pipeline) = pipeline() else { return };
    let Some(rows) = rows(host, event.view.camera, f64::from(event.view.partial_tick)) else { return };
    let bytes = rows.as_flattened().iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    if event.draw.write_pipeline_buffer(pipeline, 0, 0, &bytes).is_ok() {
        let _ = event.draw.pipeline_screen(pipeline);
    }
}

/// The values as `warm_air.wgsl` names them, or nothing when the air is clear.
fn rows(host: &dyn ClientHost, camera: [f64; 3], partial: f64) -> Option<[[f32; 4]; ROWS]> {
    let state = view();
    state.weather?;
    let seen = state.seen;
    let clock = host.clock()?;
    let now = Moment { game: clock.game_time as f64 + partial, sun: clock.day_time };
    let sky = state.outdoors.sky();
    let warm = sky.at([camera[0], camera[2]], now, state.rain);
    let share = seen.open();
    if !seen.clear || share <= 0. {
        return None;
    }
    let mut rows = [[0.; 4]; ROWS];
    if let Some(front) = sky.front {
        let [x, z] = front.middle(now.game);
        let (kind, land) = match front.kind {
            Kind::Sand => (1., warm.dry),
            Kind::Downpour => (2., smooth(0., 0.35, sky.lands.tropic)),
            Kind::Cyclone => (3., smooth(0., 0.35, sky.lands.tropic)),
        };
        rows[0] = [kind, front.way.cos(), front.way.sin(), front.kind.speed() as f32 * front.lasts];
        rows[1] = [(x - camera[0]) as f32, (z - camera[2]) as f32, front.risen(warm.ahead), land * share];
        rows[3][0] = warm::seconds(now.game - front.start as f64) as f32;
    }
    rows[7][0] = warm.rain;
    rows[2] = [warm.wave * share, warm.steam * share, warm.canopy * share, 13. * (1. - state.outdoors.open())];
    rows[3][1..].copy_from_slice(&[warm.sand, state.outdoors.red, seen.reach]);
    let front = rows[1][2] * rows[1][3];
    if front <= 0.001 && warm.wave.max(warm.steam).max(warm.canopy) * share <= 0.005 {
        return None;
    }
    let high = TAU * (clock.day_time as f64 + partial).rem_euclid(warm::DAY as f64) as f32 / warm::DAY as f32;
    // At night the moon stands where the sun was twelve hours before.
    let [east, up] = if high.sin() < 0. { [-high.cos(), -high.sin()] } else { [high.cos(), high.sin()] };
    let day = 0.12 + 0.88 * warm::sun(clock.day_time).sqrt();
    let size = (east * east + up * up + 0.04).sqrt();
    rows[4] = [east / size, up / size, 0.2 / size, day];
    rows[5] = [seen.horizon[0], seen.horizon[1], seen.horizon[2], seen.ground - camera[1] as f32];
    let tile = |v: f64| v.rem_euclid(TILE) as f32;
    rows[6] = [(SEA - camera[1]) as f32, tile(camera[0]), tile(camera[2]), warm::seconds(now.game.rem_euclid(TILE * 20.)) as f32];
    Some(rows)
}
