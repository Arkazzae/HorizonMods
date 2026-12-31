// The first startup save fills missing keys with Horizon defaults.
// Check the player's original file while a missing key still differs from Off.
fn dynamic_light(settings: &mut Settings) {
    if settings.extras.dynamic_lights {
        return;
    }
    let path = Game::options_path().with_file_name("horizon-extras.txt");
    let saved = match std::fs::read_to_string(path) {
        Ok(text) => text.lines().any(|line| {
            line.split_once(':').is_some_and(|(key, value)| {
                key.trim() == "dynamicLights" && matches!(value.trim(), "true" | "false")
            })
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => return,
    };
    if !saved {
        settings.extras.dynamic_lights = true;
    }
}
