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
    if input.snow {
        let flake = mix(vec3<f32>(0.62, 0.70, 0.84), vec3<f32>(0.95, 0.97, 1.0), h.daylight);
        color = flake * lit * 1.35;
        // Nearest flakes would cover the screen, so they thin out. The game hangs them on upright sheets around you, and a
        // sheet seen from its edge squeezes them into streaks from the ground to the sky, so it fades.
        let sheet = cross(dpdx(input.position), dpdy(input.position));
        let faces = abs(dot(sheet, input.position)) / max(length(sheet) * distance, 1e-9);
        alpha *= smoothstep(0.6, 2.5, distance) * mix(0.85, 1.0, h.blizzard) * smoothstep(0.06, 0.30, faces);
    } else {
        color = input.color.rgb * lit;
        alpha *= 0.7;
    }
    let fog = fog_amount(distance, p.density);
    color = mix(color, air, fog);
    return vec4<f32>(color, alpha * (1.0 - fog * 0.6));
}
