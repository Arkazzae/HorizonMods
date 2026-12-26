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
        let _ = event.draw.pipeline_screen(sky);
    }
}
