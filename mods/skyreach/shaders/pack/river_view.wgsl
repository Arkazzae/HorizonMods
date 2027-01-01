// `river_map` covers this many blocks around the camera. It moves by 16 whole texels, so what it shows stands still.
const RIVER_VIEW = 256.0;
const RIVER_TEXELS: u32 = 1024u;
const RIVER_TEXEL = RIVER_VIEW / f32(RIVER_TEXELS);

fn river_corner(camera: vec3<f32>) -> vec2<f32> {
    return floor(camera.xz / 4.0) * 4.0 - 0.5 * RIVER_VIEW;
}
