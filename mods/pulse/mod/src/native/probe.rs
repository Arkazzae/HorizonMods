// Adapted from Horizon 0342a42, Game::render_frame, LGPL-3.0-or-later.
fn probe(game: &mut Game<'_>) -> Result<bool> {
    game.render_with(|renderer, frame| {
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
        let result = horizon_client::spans::time("renderer", || renderer.render(frame));
        if force && let Some(cull) = &mut renderer.cull {
            cull.always = false;
        }
        result
    })
}
