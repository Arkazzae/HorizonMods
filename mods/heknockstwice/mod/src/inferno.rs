//! A camera-centred sky for the open valley only. Leave the indoor sack and the island alone.
use mod_api::{
    ClientHost, Identifier, PipelineBlend, RegisterRenderPipelinesEvent, RenderLevelStage,
    RenderLevelStageEvent, RenderPipeline, WorldDepth,
};

fn id() -> Identifier {
    Identifier::parse("heknockstwice:inferno").unwrap()
}

pub fn register(event: &mut RegisterRenderPipelinesEvent<'_>) {
    event.pipelines.push(
        RenderPipeline::new(id(), id(), PipelineBlend::Translucent, WorldDepth::Tested)
            .reads_scene_depth()
            .reads_buffer("valley_origin", 32)
            .optional(),
    );
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterOpaqueBlocks {
        return;
    }
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let cell = event.view.camera.map(|v| v.floor() as i32);
    if level.client_biome(host, cell).as_deref() != Some("heknockstwice:krampus_realm") {
        return;
    }
    if let Ok(sky) = host.render_assets().render_pipeline(&id()) {
        // The shader receives camera-relative positions. Keep the distant
        // layers anchored to the terrain even across render-origin changes.
        let [x, y, z] =
            [0, 1, 2].map(|i| (event.view.camera[i] - crate::realm::VALLEY[i] as f64) as f32);
        let seed = host
            .local_player()
            .map_or(0., |p| (p.uuid() % 4093) as f32 / 4093.);
        let [progress, giant, _, _] = host
            .camera()
            .as_ref()
            .map(crate::suspended::sky_uniforms)
            .unwrap_or_default();
        let bytes = [x - 0.5, y, z - 0.5, seed, progress, giant, 0., 0.].map(f32::to_le_bytes);
        if event
            .draw
            .write_pipeline_buffer(sky, 0, 0, bytes.as_flattened())
            .is_ok()
        {
            let _ = event.draw.pipeline_screen(sky);
        }
    }
}
