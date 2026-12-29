// Daylight that comes down through fulgurite. Its colour follows the sun outside without steps, whatever hour the blocks
// are set to.

// The pack lights these by itself (rays/lamp_rays.wgsl), as one tall and wide source and not as a row of lamps.
fn is_shaft(material: u32) -> bool {
    return material >= M_SHAFT && material <= M_FULGURITE_FLASH;
}

// The colour, and how strong it is next to noon.
fn shaft_daylight(flash: bool) -> vec4<f32> {
    if flash { return vec4<f32>(0.86, 0.93, 1.0, 1.15); }
    let h = heavens();
    let dusk = mix(vec3<f32>(0.38, 0.58, 1.0), vec3<f32>(1.0, 0.60, 0.36), smoothstep(-13.0, -4.0, h.altitude));
    let clear = mix(dusk, vec3<f32>(1.0, 0.92, 0.78), smoothstep(0.0, 20.0, h.altitude));
    let hue = mix(clear, vec3<f32>(0.80, 0.90, 1.0), 0.75 * h.clouds);
    return vec4<f32>(hue, mix(0.95, 1.0, h.daylight) * (1.0 - 0.35 * h.clouds));
}
