// The climate: everything about the air around the camera, worked out once a frame by climate.wgsl and read by the
// sky, terrain, entities and post passes. Each row is one vec4.

// How far billows hang below the foot of the clouds at most.
const HANGS: f32 = 24.0;

const C_FOG: u32 = 0u;         // local fog colour, density
const C_TOP: u32 = 1u;         // colour of the sky overhead, how open the sky is (0 deep underground)
const C_AMBIENT: u32 = 2u;     // light that reaches everywhere, exposure
const C_SKY_LIGHT: u32 = 3u;   // light of the whole sky, saturation
const C_LIGHT: u32 = 4u;       // light of the sun or moon, how well the shadow map agrees with it
const C_LIGHT_FROM: u32 = 5u;  // direction, height of the sun in degrees
const C_GLOW: u32 = 6u;        // glow around the sun at the horizon, disc of the sun
const C_BELT: u32 = 7u;        // belt of Venus, disc of the moon
const C_SUN: u32 = 8u;         // direction, stars
const C_MOON: u32 = 9u;        // direction, aurora
const C_SUN_COLOR: u32 = 10u;  // colour of the disc, daylight
const C_LOW: u32 = 11u;        // colour of the mist near the ground, how much of the view it takes
const C_LOW_SHAPE: u32 = 12u;  // height of the ground (world y), height of the mist, glow of lamps, strength of bloom
const C_WATER: u32 = 13u;      // colour water has in its depth, how much it reflects straight on
const C_WATER_TINT: u32 = 14u; // what a block of water lets through, free
const C_SHAFTS: u32 = 15u;     // colour of the beams of light, dust in the air (diamond dust)
const C_CEILING: u32 = 16u;    // light from the lamps in the ceiling of the Inner Earth, underwater 0-1
const C_WEATHER: u32 = 17u;    // snow, blizzard, gust, light pillars
const C_WALL: u32 = 18u;       // direction x and z of the blizzard's wall, its strength, exposure to the open sky
const C_WALL_COLOR: u32 = 19u; // colour of the wall, corruption in the air
const C_WIND: u32 = 20u;       // direction x and z the wind blows to, distance it has blown (x, z)
const C_SURFACE: u32 = 21u;    // how much this is the island (1) and not a cave, weak lamps reach far (1) or not, enclosed ice caves, strength of lamps
const C_GRID: u32 = 22u;       // corner cell of the lamp grid (lamp_grid.wgsl), free
const C_GRID_BEFORE: u32 = 23u; // the same a frame ago, free
const C_CLOUDS: u32 = 24u;     // foot of the clouds (world y), room for their tops, how much sky they take, how dense they are
const C_CLOUD_SUN: u32 = 25u;  // light of the sun or moon up there, haze a block
const C_CLOUD_FROM: u32 = 26u; // where that light comes from, whether the mod sends a map of the weather
const C_CLOUD_SKY: u32 = 27u;  // light of the sky up there, feathers of ice
const C_CLOUD_DRIFT: u32 = 28u; // how far the wind has carried them (x, z), how dark their shadows are, how far billows rose
const C_WAVES: u32 = 29u;      // how open the sea is, how much long swell runs on it, how steep the waves are, foam on their crests
const C_WATER_LOSS: u32 = 30u; // what a block of water takes away from light, free
const C_BOUNCE: u32 = 31u;      // light that sunlit snow throws back up, density of the air where it doesn't snow
const C_EASED: u32 = 32u;      // initialized, underground blend, ground height, local sky access
const C_DIMENSION_FOG: u32 = 33u; // last atmospheric fog in a custom dimension, zero density resets the blend
const C_CLOUD_HISTORY: u32 = 34u; // stable frames, tile mask in halves, samples since a camera cut
const C_HORIZON: u32 = 35u;    // outside air seen through a window, clear daylight weight
const C_CLOUD_TILES: u32 = 36u;   // last two visibility masks, two halves each
const C_HALLS: u32 = 37u;      // how much this is Mushroom Halls, eased; free
const C_SQUALL: u32 = 38u;     // horizontal velocity in blocks/s, local shower strength, thunder
const C_FINE: u32 = 39u;       // travel of the fine particles in blocks, flutter phase
const C_COARSE: u32 = 40u;     // travel of the large particles in blocks, flutter phase
const C_SPRAY: u32 = 41u;      // motion of the finest windblown droplets
const C_DROP_WIND: u32 = 42u;  // horizontal speeds after drag, small drops then heavy ones
const C_JUNGLE: u32 = 43u;     // eased biome strength, canopy shelter, daylight through leaves, humid air
const C_FLASH: u32 = 44u;      // lightning: the middle of its light in the world, how bright it is now (0 most of the time)
const C_BOLT: u32 = 45u;       // world y of what it strikes (0: it stays among the clouds), seed, how much of a bolt it shows, brightness of the light a frame ago
const C_SHADE: u32 = 46u;      // shadow tint, outdoor contrast
const C_SHINE: u32 = 47u;      // highlight tint, midtone chroma gain
const C_MATTER: u32 = 48u;     // how well the air of the cave shows the light of lamps (eased), how much the lamps breathe, how well the air shows it now, free
const C_DAMP: u32 = 49u;       // running water next to the camera: world y of its surface, how much it lights up the rock, how wet the rock is, free
const C_NEST: u32 = 50u;       // the middle of the sinews over a brood mother in the world, whether one is known
const C_NEST_FROM: u32 = 51u;  // corner of the last search for them, how much the camera is in the Brood Warrens
const C_CRYSTALS: u32 = 52u;   // how much this is the Crystal Caves, eased; free
const C_PRISM: u32 = 53u;      // the nearest sun prism, seen from the camera, how much of a rainbow it throws (0 most of the day)
const C_PRISM_MAP: u32 = 54u;  // which prism prism_map.wgsl shows (0 none), whether all of it has to be drawn now, free
const C_FULGURITE: u32 = 56u;  // where the camera last had fulgurite around it, whether that is still close enough to see any
const C_CELLS: u32 = 64u;       // the weather the client simulated: 64 x 64 cells, four in a row, packed as they came plus one (0 is "nothing yet")
const C_LAMPS: u32 = 1088u;     // the lamps nearest to the camera, two rows each, nearest first: place in the world, light level 0-1 (0 ends the list) | colour, how much of it is there: a lamp far away or just found is less
const LAMPS: u32 = 24u;

// The client removed just this strike from the vanilla mesh list. A
// standalone pack still lights vanilla bolts without drawing a second one.
fn replaced_strike() -> bool {
    return frame.dimension == 0 && frame.mods[7].z <= -64012.0 && frame.mods[7].z >= -64140.0;
}

// Both mapped weather and a thunderhead can hang below the base.
fn cloud_floor() -> f32 {
    return climate[C_CLOUDS].x - mix(6.0, HANGS, max(climate[C_CLOUD_FROM].w, climate[C_SQUALL].w));
}

// One bit per tile, rows running from top to bottom.
fn sky_tile(uv: vec2<f32>) -> u32 {
    let tile = min(vec2<u32>(uv * vec2<f32>(8.0, 4.0)), vec2<u32>(7u, 3u));
    return 1u << (tile.y * 8u + tile.x);
}
