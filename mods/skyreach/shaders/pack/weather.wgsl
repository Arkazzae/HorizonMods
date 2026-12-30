// Falling snow (and rain, if a biome has any). This stage can't read `climate`, so it asks the palette itself.

fn weather(input: WeatherInput) -> vec4<f32> {
    let h = heavens();
    let p = palette(h);
    let distance = length(input.position);
    let lamp = lamp_falloff(input.light.x, 0.0) * WARM * 1.3;
    let light = p.sky_light * 1.5 * input.light.y + p.ambient + p.light * 0.35 * smoothstep(0.6, 1.0, input.light.y) + lamp;

    let lit = light;
    let air = p.horizon;
    var color: vec3<f32>;
    var alpha = input.color.a;
    let sheet = cross(dpdx(input.position), dpdy(input.position));
    let faces = abs(dot(sheet, input.position)) / max(length(sheet) * distance, 1e-9);
    alpha *= smoothstep(0.65, 2.2, distance) * smoothstep(0.13, 0.42, faces);
    if input.snow {
        let flake = mix(vec3<f32>(0.62, 0.70, 0.84), vec3<f32>(0.95, 0.97, 1.0), h.daylight);
        let gust = 0.5 + 0.5 * sin(dot(input.position.xz + frame.camera_position.xz, h.wind) * 0.8 - frame.time * 2.7);
        color = flake * mix(lit, air, 0.20) * (1.05 + 0.15 * gust);
        alpha *= mix(0.65, 1.0, gust);
        // Nearest flakes would cover the screen, so they thin out. The game hangs them on upright sheets around you, and a
        // sheet seen from its edge squeezes them into streaks from the ground to the sky, so it fades.
        alpha *= mix(0.85, 1.0, h.blizzard);
    } else {
        // Blend into the individual drops drawn in the composition pass.
        let local = near_weather() * select(0.0, 1.0, frame.precipitation == 1u);
        color = mix(lit, air, 0.35) * vec3<f32>(0.62, 0.76, 0.88);
        alpha *= mix(0.32, 0.32 * smoothstep(3.0, 6.0, distance), local);
    }
    let fog = fog_amount(distance, p.density);
    color = mix(color, air, fog);
    return vec4<f32>(color, alpha * (1.0 - fog * 0.6));
}
