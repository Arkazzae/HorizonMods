// How the short waves are divided: eight bands, each an octave long, from 4.5 centimetres to 11 blocks. Every band is a
// square tile of its own size, turned its own way, so together they never repeat. All tiles lie in one texture,
// `wave_map`, four in a row, with two texels of their opposite side around them for smooth reads across the seam.

const BANDS: u32 = 8u;
const TILE: u32 = 128u;
const TILE_CELL: u32 = 132u;
// The waves of a band fit into its tile between these many times.
const TILE_FEWEST: f32 = 11.0;
const TILE_MOST: f32 = 22.0;

fn band_size(band: u32) -> f32 {
    return 0.99 * exp2(f32(band)) * (1.0 + 0.09 * sin(f32(band) * 2.3 + 1.0));
}

// Turns a direction in the tile into one in the world.
fn band_turn(band: u32) -> mat2x2<f32> {
    let angle = f32(band) * 2.4;
    return mat2x2<f32>(cos(angle), sin(angle), -sin(angle), cos(angle));
}
