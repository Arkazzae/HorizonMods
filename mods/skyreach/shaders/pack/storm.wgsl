// The particle grids travel with the air. Integrate velocity instead
// of multiplying the current gust by the age of the world. The hash repeats
// after 256 blocks so neither the clock nor a long flight loses precision.
fn travel(old: vec4<f32>, velocity: vec3<f32>, turn: f32) -> vec4<f32> {
    let period = vec4<f32>(256.0, 256.0, 256.0, 2.0 * PI);
    return fract((old + frame.delta_time * vec4<f32>(velocity, turn)) / period) * period;
}

fn transport(h: Heavens, local: vec4<f32>, mapped: bool) {
    let cell = textureSampleLevel(weather_map_previous, noise_sampler, frame.camera_position.xz / 4096.0, 0.0);
    // This is the filtered shower field that also draws the rain shafts.
    // Leave a floor under rainfall while the first map rows arrive.
    let shower = select(1.0, 0.54 + 0.46 * cell.z, mapped);
    let snow = local.y > local.x;
    let breeze = select(0.65, 0.26, snow) + h.gust * 0.72;
    let gale = (1.7 + 4.7 * h.gust) * select(1.0, 1.45, snow);
    let around = h.wind * (breeze + gale * h.storm) * mix(0.75, 1.0, shower);
    // A downpour and a cyclone bring their own wind, in rain that is all but level at its worst.
    let blow = climate[C_BLOW].xy;
    let theirs = select(0.0, saturate(length(blow) * 2.5), climate[C_FRONT].x >= 2.0);
    let wind = mix(around, blow * (7.0 + 3.5 * h.gust), theirs);
    let strength = saturate((local.x + local.y) * shower * (0.74 + 0.26 * h.gust) + 0.30 * h.storm)
        * falls_at(frame.camera_position.y, max(cell.y, RAIN_CLOUD) * (1.0 + 0.25 * h.storm), h);
    climate[C_SQUALL] = vec4<f32>(wind, strength, h.storm);
    // Fine mist follows a gust immediately. A heavy drop takes longer
    // to change direction, even after the gust has passed.
    let response = 1.0 - exp(-frame.delta_time * vec4<f32>(5.8, 5.8, 1.8, 1.8));
    let target_wind = vec4<f32>(wind * 0.88, wind * 0.74);
    climate[C_DROP_WIND] = select(mix(climate[C_DROP_WIND], target_wind, response), target_wind, frame.reset_reasons != 0u);
    climate[C_FINE] = travel(climate[C_FINE], precipitation_velocity(DROPS, snow), select(7.1, tumble_rate(DROPS), snow));
    climate[C_COARSE] = travel(climate[C_COARSE], precipitation_velocity(HEAVY, snow), select(4.9, tumble_rate(HEAVY), snow));
    climate[C_SPRAY] = travel(climate[C_SPRAY], precipitation_velocity(SPRAY, snow), select(10.3, tumble_rate(SPRAY), snow));
}

// Positive path IDs mark the peak. The same negative ID marks the
// cooling channel on the next tick. Keep the whole cloud lit a bit longer.
// The game strikes up to four times down one path within a second. Only the
// first stroke lights everything, the rest stir its fading light: at full
// strength each time the whole picture would blink.
fn lightning(h: Heavens, foot: f32) {
    let old = climate[C_FLASH];
    let last = climate[C_BOLT];
    climate[C_FLASH] = vec4<f32>(0.0);
    climate[C_BOLT] = vec4<f32>(0.0);
    if frame.dimension != 0 { return; }
    var light = 0.0;
    var source = old.xyz;
    var ground = last.x;
    var seed = last.y;
    var visible = 0.0;
    let fading = old.w * exp2(-frame.delta_time / select(0.16, 0.32, reduced_flashing));
    let striking = replaced_strike() || frame.lightning.w > 0.0;
    if striking {
        let stroke = frame.mods[5];
        let strike = select(frame.camera_position + frame.lightning.xyz, stroke.xyz, replaced_strike());
        ground = select(strike.y, 0.0001, strike.y == 0.0);
        source = vec3<f32>(strike.x, max(foot + 12.0, ground + 64.0), strike.z);
        seed = floor(hash21(floor(strike.xz + 0.01)) * 65535.0) + select(0.0, abs(stroke.w), replaced_strike());
        let peak = !replaced_strike() || stroke.w > 0.0;
        let first = last.x == 0.0 || last.y != seed || old.w <= 0.005 || old.w > 0.8;
        light = select(max(fading, select(0.2, 0.36, peak)), 0.86, peak && first);
        visible = select(0.48, 1.0, peak);
    } else if last.x != 0.0 && old.w > 0.005 {
        // Leave the cloud lit briefly between the bolt's return strokes.
        light = fading;
    } else if h.storm > h.blizzard && !reduced_flashing {
        // One possible discharge per eight seconds of game time. Keep
        // its source fixed during both strokes, even when the viewer moves.
        let clock = frame.game_time * 150.0;
        let key = floor(clock) + 150.0 * f32(frame.day_count % 1024u);
        let chance = hash33(vec3<f32>(key, 13.0, 53.0));
        let age = (fract(clock) - (0.07 + 0.78 * chance.x)) * 8.0;
        if age >= 0.0 && age < 0.78 && chance.y < 0.82 {
            let angle = chance.z * 2.0 * PI;
            let at = frame.camera_position.xz + vec2<f32>(cos(angle), sin(angle)) * (190.0 + 300.0 * chance.y);
            seed = key + 1.0;
            if last.y != seed || last.x != 0.0 || old.w <= 0.0 { source = vec3<f32>(at.x, foot + 16.0, at.y); }
            ground = 0.0;
            let return_stroke = max(0.0, 1.0 - abs(age - 0.17) / 0.065);
            light = h.storm * (0.55 * exp(-age * 8.5) + 0.34 * return_stroke);
            visible = 0.70 * (1.0 - smoothstep(0.2, 0.42, age));
        }
    }
    if reduced_flashing {
        visible = 0.0;
        if striking { light = mix(old.w, 0.075, ease(0.12)); }
    }
    climate[C_FLASH] = vec4<f32>(source, light);
    climate[C_BOLT] = vec4<f32>(ground, seed, visible, old.w);
}
