// Shared by every stage: numbers of the world, the values our mod sends, small helpers.

const SEA_LEVEL: f32 = 63.0;
const PI: f32 = 3.14159265;

// Keep the saved option id. Only the runoff and falls use the simulation.
override experimental_water: bool = false;
override experimental_lava: bool = false;

// [[materials]] ids, the same numbers as in horizon-shaders.toml.
const M_SNOW: u32 = 1u;
const M_ICE: u32 = 2u;
const M_CRYSTAL: u32 = 3u;
const M_LAMP: u32 = 5u;
const M_GLOW_PLANT: u32 = 7u;
const M_PLANT: u32 = 8u;
const M_MOLTEN: u32 = 11u;
const M_LEAVES: u32 = 15u;
// The same looks, another way of moving: see looks_like() and vertex.wgsl.
const M_GLOW_HANGING: u32 = 16u;
const M_GLOW_STILL: u32 = 17u;
const M_PLANT_TOP: u32 = 18u;
const M_VINE_STILL: u32 = 19u;
const M_MOSS: u32 = 20u;
const M_TINTED_GLASS: u32 = 21u;
const M_CLEAR_GLASS: u32 = 22u;
const M_LANTERN: u32 = 23u;
const M_SOUL_LANTERN: u32 = 24u;
const M_SEA_LANTERN: u32 = 25u;
const M_TORCH: u32 = 26u;
const M_ABSORBER: u32 = 27u;
const M_RED_WALL: u32 = 28u;
const M_BLUE_WALL: u32 = 29u;
const M_GREEN_WALL: u32 = 30u;
const M_WHITE_WALL: u32 = 31u;
const M_WOOD: u32 = 32u;
const M_STAINED: u32 = 33u;
const M_RED_TORCH: u32 = 49u;
const M_ECHO_ICE: u32 = 50u;
const M_ICE_LAMP: u32 = 51u;
const M_CALCITE: u32 = 52u;
const M_ICICLE: u32 = 53u;
const M_ICE_CRYSTAL: u32 = 54u;
const M_FILM: u32 = 56u;
const M_AFLOAT: u32 = 57u;
const M_RIPE_MOLD: u32 = 58u;
const M_GILLS: u32 = 59u;
const M_SHAFT: u32 = 64u;
const M_SHAFT_FLASH: u32 = 65u;
const M_FULGURITE: u32 = 66u;
const M_FULGURITE_FLASH: u32 = 67u;
const M_BROOD: u32 = 68u;
const M_BROOD_SINEW: u32 = 69u;
const M_BROOD_VEIN: u32 = 70u;
const M_ACID: u32 = 71u;
const M_GLAND: u32 = 72u;
const M_BROOD_BIT: u32 = 73u;
const M_CHITIN: u32 = 74u;
const M_GEM: u32 = 75u;
const M_PRISM: u32 = 78u;
const M_TRUNK: u32 = 79u;
const M_DROP: u32 = 80u;
const M_SLIGHT: u32 = 81u;
const M_GLOWCAP: u32 = 82u;
const M_CHANTERELLE: u32 = 83u;
const M_GRASS: u32 = 84u;
const M_GRASS_TOP: u32 = 85u;
const M_WATER_FLOW: u32 = 86u;

// Use the same sprite and face in both stages, even outside the block grid.
fn block_stream(material: u32, face: u32) -> bool {
    return !experimental_water && (material == M_WATER_FLOW || face >= 2u);
}

// The native client sends the surface detail radius separately from fog.
// The sign is reserved for a lightning stroke. Keep the whole model and
// its vertex shading when the server's full chunk radius is unknown.
fn detail_blend(position: vec3<f32>) -> f32 {
    let chunks = abs(frame.mods[7].z) - 64012.0;
    if frame.dimension != 0 || chunks <= 0.0 || chunks > 128.0 { return 0.0; }
    let edge = chunks * 16.0;
    // Both the full chunks and the finest surface tiles cover a square.
    // Measure against its sides without snapping to a chunk as we walk.
    let side = max(abs(position.x), abs(position.z));
    return smoothstep(0.69 * edge, edge, side);
}

// Fraction of linear RGB transmitted by a single thickness. The block
// grid carries material IDs but no texture samples. Blocks and panes
// of one dye share an entry.
const GLASS_TINT = array<vec3<f32>, 19>(
    vec3<f32>(0.84, 0.86, 0.88), // white
    vec3<f32>(0.99, 0.31, 0.045), // orange
    vec3<f32>(0.95, 0.09, 0.69), // magenta
    vec3<f32>(0.14, 0.66, 0.99), // light blue
    vec3<f32>(0.99, 0.84, 0.065), // yellow
    vec3<f32>(0.36, 0.96, 0.055), // lime
    vec3<f32>(0.99, 0.35, 0.47), // pink
    vec3<f32>(0.25, 0.28, 0.32), // gray
    vec3<f32>(0.58, 0.61, 0.63), // light gray
    vec3<f32>(0.06, 0.68, 0.77), // cyan
    vec3<f32>(0.54, 0.075, 0.94), // purple
    vec3<f32>(0.075, 0.16, 0.99), // blue
    vec3<f32>(0.54, 0.22, 0.07), // brown
    vec3<f32>(0.15, 0.55, 0.055), // green
    vec3<f32>(0.99, 0.048, 0.035), // red
    vec3<f32>(0.115, 0.12, 0.14), // black
    // The crystals of the Crystal Caves are paler: light passes through several of them.
    vec3<f32>(0.62, 0.42, 0.96), // violet
    vec3<f32>(0.97, 0.52, 0.62), // rose
    vec3<f32>(0.98, 0.74, 0.30), // honey
);

fn gem(id: u32) -> bool {
    return id >= M_GEM && id < M_PRISM;
}

fn stained(id: u32) -> bool {
    return (id >= M_STAINED && id < M_STAINED + 16u) || gem(id);
}

fn glass_tint(id: u32) -> vec3<f32> {
    return GLASS_TINT[select(id - M_STAINED, id - M_GEM + 16u, gem(id))];
}

// A bank has a blue tint. Its green byte carries the drop to the
// supporting surface in sixteenths of a block (see snow.rs).
fn snow_bank(tint: vec3<f32>) -> bool {
    return tint.b > 0.99 && tint.r < 0.93 && tint.g > 0.88;
}

fn snow_drop(green: f32) -> f32 {
    return clamp(250.0 - round(pow(green, 1.0 / 2.2) * 255.0), 0.0, 8.0) / 16.0;
}

// The same sprites need a rooted height fade and a softer mip cutoff.
fn meadow_sprite(material: u32) -> bool {
    return material == M_GRASS || material == M_GRASS_TOP;
}

// The number whose look a surface has. Moss blocks are plain ground, they only must not be taken for leaves.
fn looks_like(material: u32) -> u32 {
    if gem(material) { return M_CRYSTAL; }
    if stained(material) { return 0u; }
    switch material {
        case M_ECHO_ICE, M_ICE_LAMP: { return M_ICE; }
        case M_ICICLE, M_ICE_CRYSTAL, M_PRISM, M_DROP: { return M_CRYSTAL; }
        case M_GLOW_HANGING, M_GLOW_STILL: { return M_GLOW_PLANT; }
        case M_PLANT_TOP, M_GRASS, M_GRASS_TOP: { return M_PLANT; }
        case M_GLOWCAP, M_CHANTERELLE: { return 0u; }
        case M_VINE_STILL: { return M_LEAVES; }
        case M_LANTERN, M_SOUL_LANTERN, M_SEA_LANTERN, M_TORCH, M_RED_TORCH: { return M_LAMP; }
        case M_MOSS, M_CLEAR_GLASS, M_ABSORBER, M_RED_WALL, M_BLUE_WALL, M_GREEN_WALL, M_WHITE_WALL, M_CALCITE, M_WOOD, M_AFLOAT, M_RIPE_MOLD, M_GILLS, M_BROOD, M_BROOD_SINEW, M_BROOD_VEIN, M_GLAND, M_BROOD_BIT, M_CHITIN, M_TRUNK, M_FULGURITE, M_FULGURITE_FLASH, M_SLIGHT: { return 0u; }
        default: { return material; }
    }
}

// Light of flames, of lamps whose colour isn't known, and of distant ones.
const WARM: vec3<f32> = vec3<f32>(1.0, 0.72, 0.42);

override exposure_scale: f32 = 1.0;
override saturation_scale: f32 = 1.0;
override fog_scale: f32 = 1.0;
override reduced_flashing: bool = false;
override colored_lamps: f32 = 1.0;
override temporal: bool = true;
override cloud_amount: f32 = 1.0;
override precipitation_quality: u32 = 2u;

// ---- What the mod sends ----

struct Heavens {
    sun: vec3<f32>,
    moon: vec3<f32>,
    // Height of the sun in degrees, and 0 at night to 1 by day.
    altitude: f32,
    daylight: f32,
    sun_disc: f32,
    moon_disc: f32,
    snow: f32,
    storm: f32,
    blizzard: f32,
    dust: f32,
    // How much of the sky the clouds hide.
    clouds: f32,
    aurora: f32,
    wind: vec2<f32>,
    gust: f32,
    wall_from: vec2<f32>,
    wall: f32,
    pillars: f32,
}


// Weatherfront v1. Without it, use the game’s own precipitation.
fn mod_is_live() -> bool { return frame.mods[7].w == 64010.0 && frame.dimension == 0; }
fn local_weather() -> vec4<f32> {
    let rain = select(0.0, frame.rain, frame.precipitation == 1u);
    let snow = select(0.0, frame.rain, frame.precipitation == 2u);
    return select(vec4<f32>(rain, snow, 0.0, 0.0), frame.mods[6], mod_is_live());
}
// Weatherfront tests precipitation at eye height (including the snow line).
// Its storm channel is already limited by rain and the local biome.
fn local_storm() -> f32 {
    return select(frame.thunder, frame.mods[7].x, mod_is_live());
}

const PREVAILING = vec2<f32>(0.8944272, 0.4472136);
const CROSSWIND = vec2<f32>(-0.4472136, 0.8944272);

// Full sky light at the eyes keeps the near weather out of rooms and tunnels.
// Horizon still handles distant columns through openings with its height map.
fn near_weather() -> f32 {
    if precipitation_quality == 0u || frame.eye_in != 0u || frame.dimension != 0 { return 0.0; }
    return smoothstep(0.94, 1.0, frame.eye_light.y) * (1.0 - engine_fog_only());
}

fn heavens() -> Heavens {
    var h: Heavens;
    let local = local_weather();
    h.sun = frame.sun_direction;
    h.moon = frame.moon_direction;
    h.snow = local.y;
    h.storm = min(local.x + local.y, local_storm());
    h.blizzard = min(local.y, h.storm);
    // Let successive fronts overtake one another. Keep the phase axes fixed
    // so a small wind shift doesn't swing a distant forest around the origin.
    let time = frame.time;
    let along = dot(frame.camera_position.xz, PREVAILING);
    let pulse = sin(along * 0.059 - time * 0.59 + 0.8 * sin(time * 0.31));
    let eddy = sin(along * 0.137 - time * 1.59 + sin(time * 0.83));
    h.gust = smoothstep(-0.88, 0.85, 0.66 * pulse + 0.34 * eddy);
    let turn = 0.31 * sin(0.38 * time) + 0.16 * eddy;
    h.wind = normalize(PREVAILING + CROSSWIND * turn * (0.32 + 0.68 * h.storm));
    h.wall_from = -h.wind;
    h.wall = h.blizzard * (0.35 + 0.65 * h.gust);
    h.altitude = degrees(asin(clamp(h.sun.y, -1.0, 1.0)));
    h.daylight = saturate((h.altitude + 9.0) / 16.0);
    h.clouds = saturate(max(local.x + local.y, local.w) * 0.85 + max(h.storm, local.w) * 0.15);
    let open = 1.0 - h.clouds;
    h.sun_disc = open * open * smoothstep(-1.0, 1.0, h.altitude);
    h.moon_disc = saturate(h.moon.y * 8.0) * (1.0 - h.daylight * 0.75) * open;
    h.aurora = -1.0;
    return h;
}

// ---- Helpers ----

fn luma(color: vec3<f32>) -> f32 {
    return dot(color, frame.luminance);
}

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1137));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x * 7.31);
}

fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3<f32>(0.1031, 0.1137, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z * 5.17);
}

fn hash33(p: vec3<f32>) -> vec3<f32> {
    var q = fract(p * vec3<f32>(0.1031, 0.1137, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx * 3.71);
}

// Interleaved gradient noise (Jimenez, 2014): spreads the error of a few samples over neighbouring pixels.
fn screen_noise(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(floor(pixel), vec2<f32>(0.06711056, 0.00583715))));
}

// The same, but different in every frame while the temporal pass is there to average it.
fn moving_noise(pixel: vec2<f32>) -> f32 {
    let turn = select(0.0, f32(frame.frame_index % 32u), temporal);
    return fract(screen_noise(pixel) + turn * 0.6180340);
}

// A gust roughens the surface without changing the course of long waves.
fn sea_steepness(h: Heavens) -> f32 {
    return 0.098 * (1.0 + (1.02 + 0.48 * h.gust) * h.storm + 0.35 * h.snow);
}

// How much long swell runs under the ripples: little on a fair day, all of it in a blizzard.
fn sea_swell(h: Heavens) -> f32 {
    return saturate(0.48 + 0.14 * h.snow + 0.52 * h.storm);
}

fn bell(x: f32, width: f32) -> f32 {
    let k = x / width;
    return exp(-k * k);
}

// The film curve of art/vibe: Narkowicz's published fit of ACES. Per channel, linear light in and out.
fn film(color: vec3<f32>) -> vec3<f32> {
    let c = max(color, vec3<f32>(0.0));
    return saturate(c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14));
}

fn saturated(color: vec3<f32>, amount: f32) -> vec3<f32> {
    return max(mix(vec3<f32>(luma(color)), color, amount), vec3<f32>(0.0));
}

// Soften the most saturated greens without shifting the hue of a
// biome or greying out flowers, bark and autumn colours.
fn daylight_foliage(color: vec3<f32>, daylight: f32) -> vec3<f32> {
    let green = (color.g - max(color.r, color.b)) / max(color.g, 0.01);
    return saturated(color, 1.0 - 0.22 * daylight * smoothstep(0.12, 0.70, green));
}

// Vanilla's directional shade, decoded, and the one of art/vibe. Slanted faces (plants) have none.
fn vanilla_shade(n: vec3<f32>) -> f32 {
    let a = abs(n);
    if max(a.x, max(a.y, a.z)) < 0.99 { return 1.0; }
    if a.y > 0.99 { return select(0.2176, 1.0, n.y > 0.0); }
    return select(0.3250, 0.6121, a.z > 0.99);
}

fn vibe_shade(n: vec3<f32>) -> f32 {
    let k = n * n;
    return k.x * 0.66 + k.y * select(0.5, 1.0, n.y > 0.0) + k.z * 0.84;
}

// Block light by distance from the lamp: each block takes 15%, and level 0 is dark. (art/vibe takes 18%, but its
// crystals start brighter than a block of light level 6 does in the game.) `dim_lamps` is 1 in the crystal caves
// and the dark ocean, where only crystals and plants shine and their weak light has to colour the rock around them.
fn lamp_falloff(level: f32, dim_lamps: f32) -> f32 {
    let steps = 15.0 * (1.0 - saturate(level));
    return pow(mix(0.845, 0.93, dim_lamps), steps) * smoothstep(0.0, 2.5, 15.0 - steps);
}

fn fog_amount(distance: f32, density: f32) -> f32 {
    return 1.0 - exp(-pow(max(distance * density * fog_scale, 0.0), 1.6));
}

// Lava, powder snow, blindness and the Darkness effect keep the game's own fog.
fn engine_fog_only() -> f32 {
    return select(saturate(max(max(frame.blindness, frame.darkness) * 4.0, frame.in_lava)), 1.0, frame.eye_in == 3u);
}

// ---- Lightning: a short cold light out of a cloud at `source` in the world ----

const FLASH: vec3<f32> = vec3<f32>(0.64, 0.72, 1.42);

// How much of it the air throws towards the camera: all of a blizzard shines, clear air only shows a glow over the horizon.
fn flash_through_air(source: vec3<f32>, direction: vec3<f32>, density: f32) -> f32 {
    let way = source - frame.camera_position;
    let distance = max(length(way), 1.0);
    let white = smoothstep(0.004, 0.07, density);
    let toward = 0.5 + 0.5 * dot(direction, way / distance);
    let low = exp(-max(direction.y, 0.0) * mix(7.0, 0.6, white));
    let near = distance / mix(900.0, 450.0, white);
    return mix(0.20 * pow(toward, 6.0), 0.22 + 0.45 * toward * toward, white) * low / (1.0 + near * near);
}

// How much of it gets to a point in the open.
fn flash_upon(source: vec3<f32>, position: vec3<f32>, sky_level: f32) -> f32 {
    let near = length(source - frame.camera_position - position) / 420.0;
    return sky_level * sky_level * 1.5 / (1.0 + near * near);
}
