// Adapted from Horizon a397cae, Game::render_frame, LGPL-3.0-or-later.
fn probe(game: &mut Game<'_>) -> Result<bool> {
    // Christmas holds its LOD outside present_chunks and hands it back
    // afterwards. Read it here, after the far terrain planner has run.
    let lod = game.lod.as_ref().map(|lod| lod.stats());
    let waiting = game.pending_uploads.len();
    let island = game.dim.id() == "merrychristmascraft:island";
    game.render_with(|renderer, frame| {
        let refined = crate::game::pulse_hiz::sync(
            &renderer.device,
            [
                renderer
                    .cull
                    .as_mut()
                    .and_then(|c| c.compute_pipeline.as_mut()),
                renderer
                    .gpu_culling
                    .as_mut()
                    .and_then(|c| c.test.as_mut())
                    .and_then(|t| t.hiz.as_mut())
                    .map(|h| &mut h.test),
            ],
            pulse::terrain::HIZ.load(std::sync::atomic::Ordering::Relaxed),
        );
        let pack = pulse::integration::Pack::active(renderer.native_pack_name());
        let profile = pack.is_some()
            && !frame.title
            && !frame.gui_only
            && pulse::integration::GPU_TIMES.load(std::sync::atomic::Ordering::Relaxed);
        let start = profile && !renderer.pass_timing;
        // The game has already chosen the overlay's sampling interval.
        // Leave an existing F3 or capture timer exactly as we found it.
        if start {
            renderer.set_pass_timing(true);
        }
        // Leave the device, pass eligibility and draw-count checks to Horizon.
        let enabled =
            renderer.cull_on && !frame.gui_only && !frame.title && frame.world_warp.is_none();
        let force = renderer.cull.as_mut().is_some_and(|cull| {
            let eligible = enabled && !cull.always && cull.hidden.1 < 0.1;
            let force = pulse::rendering::extra_test(
                frame.camera.to_array(),
                [frame.yaw, frame.pitch],
                eligible,
            );
            if force {
                cull.always = true;
            }
            force
        });
        // In a397cae, draw_frame clears this counter after landing the previous
        // frame. Block uploads may already have waited before render() starts.
        // Read the accumulated duration without waiting or touching last_wait.
        let wait = (profile && renderer.queue.threaded()).then(|| renderer.queue.take_waited());
        let result = horizon_client::spans::time("renderer", || renderer.render(frame));
        if start {
            renderer.set_pass_timing(false);
        }
        if matches!(result, Ok(true))
            && !frame.title
            && !frame.gui_only
            && let Some(sample) = pulse::integration::sample(pack, wait)
        {
            let pass = if profile {
                pulse::integration::slowest(renderer.shader_pass_times())
            } else {
                None
            };
            pulse::integration::record(pulse::integration::Reading {
                weatherfront: frame.pack.mod_params[7][3] == 64010.0,
                refined,
                island,
                waiting,
                lod,
                uploading: renderer.lod_pending.is_some(),
                pass,
                ..sample
            });
        }
        if force && let Some(cull) = &mut renderer.cull {
            cull.always = false;
        }
        result
    })
}
