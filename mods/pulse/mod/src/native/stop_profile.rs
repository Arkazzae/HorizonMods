fn stop_profile(value: (), game: &mut Game<'_>) {
    if mod_api::content::crash::current_native_call().is_none()
        && let Some(id) = pulse::take_profile_stop()
    {
        game.profiler_stop(mod_api::ProfileHandle::new(id));
    }
    value
}
