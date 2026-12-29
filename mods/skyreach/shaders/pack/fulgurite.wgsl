// How fulgurite and the shaft of light under it look. What they light is in rays/lamp_rays.wgsl.

// The model is four upright cards through the middle of the block. The ones that face the camera count, so the shaft is
// round and has no edge from any side.
fn light_shaft(input: MaterialInput) -> vec4<f32> {
    let p = world(input.position);
    let distance = length(input.position);
    let view = -input.position / max(distance, 1e-3);
    let aside = length(fract(p.xz) - 0.5);
    let level = normalize(vec2<f32>(view.x, view.z) + 1e-5);
    let facing = dot(normalize(input.normal.xz + 1e-5), level);
    let body = 0.55 * exp(-aside * aside * 17.0) + 0.45 * exp(-aside * aside * 70.0);
    let edge = smoothstep(0.5, 0.40, aside);
    // Dust turns in it slowly. Waves of three lengths, for the stage has no texture read to spare.
    let turn = dot(floor(p.xz), vec2<f32>(2.7, 4.1)) + frame.time * 0.11;
    let dust = 0.95 + 0.20 * sin(p.y * 0.83 + turn) + 0.14 * sin(p.y * 2.1 - turn * 1.7 + aside * 6.0) + 0.09 * sin(p.y * 5.3 + turn * 2.3 - aside * 11.0);
    let day = shaft_daylight(input.material == M_SHAFT_FLASH);
    let near = smoothstep(0.4, 3.0, distance);
    let alpha = 0.20 * body * edge * facing * facing * dust * near * mix(0.7, 1.0, day.a);
    return vec4<f32>(day.rgb * 1.15, saturate(alpha));
}

// The open end shines a little more than the rest of the tube. The picture has the colour of the hour already, and the crust
// stays crust.
fn lit_glass(texel: vec3<f32>, flash: bool) -> vec3<f32> {
    return texel * smoothstep(0.4, 0.9, luma(texel)) * select(0.10, 0.24, flash);
}
