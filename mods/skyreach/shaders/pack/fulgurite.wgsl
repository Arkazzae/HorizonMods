// How fulgurite and the shaft of light under it look. What they light is in rays/lamp_rays.wgsl.

const SHAFT_TURN: vec3<f32> = vec3<f32>(2.7, 1.9, 4.1);
const SHAFT_PALE: vec3<f32> = vec3<f32>(0.9);
const SIGNAL_LIGHT: vec4<f32> = vec4<f32>(1.0, 0.90, 0.72, 1.0);

// The model is four cards through the middle of the block. The ones that face the camera count, so the shaft is round and
// has no edge from any side. Over mirrors it goes on as a beam along any axis of the world, a little narrower. That axis
// is the one that the normal of no card has a part of.
fn light_shaft(input: MaterialInput) -> vec4<f32> {
    let p = world(input.position);
    let id = input.material;
    let beam = is_beam(id);
    let along = select(UP, vec3<f32>(abs(input.normal) < vec3<f32>(0.05)), beam);
    let across = 1.0 - along;
    // How far from the middle, squared.
    let out = (fract(p) - 0.5) * across;
    let aside = dot(out, out) * select(1.0, 1.77, beam);
    let facing = dot(input.normal, normalize(input.position * across + 1e-5));
    let body = (0.55 * exp(aside * -17.0) + 0.45 * exp(aside * -70.0)) * smoothstep(0.25, 0.16, aside) * facing * facing;
    // Dust turns in it slowly. Waves of two lengths, for the stage has no texture read to spare.
    let way = dot(p, along);
    let turn = dot(floor(p) * across, SHAFT_TURN) + frame.time * 0.11;
    let dust = 0.95 + 0.20 * sin(way * 0.83 + turn) + 0.17 * sin(way * 2.1 - turn * 1.7 + aside * 12.0);
    // What a sender throws comes from the charge in its glass. It looks the same at every hour.
    var day = SIGNAL_LIGHT;
    if id != M_BEAM_SIGNAL { day = shaft_daylight(id == M_SHAFT_FLASH || id == M_BEAM_FLASH); }
    let near = smoothstep(0.4, 3.0, length(input.position));
    // Against a dark cave a beam would look like a laser, so it is paler than the light it comes from.
    return vec4<f32>(mix(day.rgb, SHAFT_PALE, select(0.0, 0.5, beam)) * 1.15, select(0.20, 0.23, beam) * body * dust * near * mix(0.7, 1.0, day.a));
}

// The open end shines a little more than the rest of the tube. The picture has the colour of the hour already, and the crust
// stays crust.
fn lit_glass(texel: vec3<f32>, flash: bool) -> vec3<f32> {
    return texel * smoothstep(0.4, 0.9, luma(texel)) * select(0.10, 0.24, flash);
}

// A vein lies in the dark side of a wall, so it has to carry more light of its own than the end of a tube. Between two beats
// it still glimmers, and its rim is never black. The rock around it does not shine at all. Only lightning makes the glass as
// good as white, and then it blinds.
fn vein_glass(texel: vec3<f32>) -> vec3<f32> {
    let bright = luma(texel);
    return texel * (mix(0.07, 0.55, smoothstep(0.25, 0.85, bright)) + 1.4 * smoothstep(0.93, 0.98, bright));
}
