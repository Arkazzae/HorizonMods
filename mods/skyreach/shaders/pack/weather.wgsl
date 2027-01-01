// Horizon knows the precipitation type and roof height of every outdoor
// column. Keep those columns across biome boundaries and through windows.
fn weather(input: WeatherInput) -> vec4<f32> {
    let h = heavens();
    let p = palette(h);
    let distance = length(input.position);
    let lamp = lamp_falloff(input.light.x, 0.0) * WARM * 1.3;
    let light = p.cloud_sky * 1.5 * input.light.y + p.ambient + p.light * 0.35 * smoothstep(0.6, 1.0, input.light.y) + lamp;
    let sheet = cross(dpdx(input.position), dpdy(input.position));
    let faces = abs(dot(sheet, input.position)) / max(length(sheet) * distance, 1e-9);
    let local = local_weather();
    let same = select(local.x, local.y, input.snow);
    let close = near_weather() * smoothstep(0.0, 0.18, same);
    let range = select(5.5, 10.0, precipitation_quality > 1u);
    let distant = smoothstep(0.64 * range, range, distance);
    let fallback = smoothstep(0.65, 2.2, distance);
    let fade = mix(fallback, distant * select(0.0, 0.32, input.snow), close);
    let fog = fog_amount(distance, p.density);
    let tint = select(vec3<f32>(0.62, 0.76, 0.88), vec3<f32>(0.92, 0.96, 1.0), input.snow);
    let color = mix(light * tint, p.horizon, 0.2 + 0.8 * fog);
    let alpha = input.color.a * fade * smoothstep(0.16, 0.48, faces) * select(0.32, 0.85, input.snow) * falls_at(frame.camera_position.y + input.position.y, RAIN_CLOUD, h);
    return vec4<f32>(color, alpha * (1.0 - fog * 0.6));
}
