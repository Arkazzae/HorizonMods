// A dye that takes nothing.
const WHITE: vec3<f32> = vec3<f32>(1.0);

// How many blocks deep the shadow map is.
fn shadow_blocks() -> f32 {
    let rows = frame.shadow_view_proj;
    return 1.0 / max(length(vec3<f32>(rows[0].z, rows[1].z, rows[2].z)), 1e-6);
}

fn shadow_texel(p: vec3<f32>) -> vec2<i32> {
    return vec2<i32>(clamp(p.xy * frame.shadow_resolution, vec2<f32>(0.0), vec2<f32>(frame.shadow_resolution - 1.0)));
}

const OPEN_AIR: vec4<f32> = vec4<f32>(1.0, 1.0, 1.0, 0.0);

// The colour that the light still has after the glass between it and a point of the shadow map, and how many blocks behind
// the glass the point lies: 0 where the way is open, less where something solid stands in it. The engine draws the texture
// of the pane into its map, so a patch of light has the shape of the window and the lattice of its blocks.
fn through_glass(p: vec3<f32>, blocks: f32) -> vec4<f32> {
    let texel = shadow_texel(p);
    let gap = (p.z - textureLoad(shadow_map_translucent, texel, 0)) * blocks;
    if gap < 0.15 { return OPEN_AIR; }
    let pane = textureLoad(shadow_color, texel, 0);
    // Solid things leave no colour there, and water has its own light (water.wgsl).
    if pane.a > 0.995 { return vec4<f32>(-1.0); }
    // Sunlight is far stronger than the dye: part of it comes through white, and only the darkest glass dims it much.
    let peak = max(pane.r, max(pane.g, pane.b));
    let dye = mix(WHITE, pane.rgb / max(peak, 0.001), mix(0.50, 0.64, smoothstep(0.42, 0.62, pane.a)));
    return vec4<f32>(mix(WHITE, dye * min(pow(peak * 1.7, 0.35), 1.0), colored_lamps), gap);
}

// The dye that light loses on its way to `position` besides the sheet nearest to the light, which is `gap` blocks away.
// See glass_stack.wgsl, where ANY_STACK says whether it is worth asking. `dice` picks one of the four texels around the
// place, and the frames add up to a smooth edge.
fn other_sheets(position: vec3<f32>, toward: vec3<f32>, right: vec3<f32>, gap: f32, dice: f32) -> vec3<f32> {
    let shift = vec2<f32>(dice, fract(dice * 57.0)) - 0.5;
    let word = local_sources[stack_index(vec2<i32>(floor(stack_spot(position, right, cross(right, toward)) + shift)))];
    let above = 64.0 - f32((word >> 22u) & 511u) * 0.25 - dot(position, toward);
    // Below this sheet, and it isn't the one that the shadow map has seen. The flags in the corner have no depth.
    let counts = step(4194304.0, f32(word)) * smoothstep(0.0, 0.4, above) * smoothstep(0.6, 1.2, gap - above);
    let dye = vec3<f32>((vec3<u32>(word) >> DYE_BITS) & vec3<u32>(DYE_STEPS)) / DYE_STEPS;
    return mix(WHITE, dye, counts);
}
