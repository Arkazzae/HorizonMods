// The climate: everything about the air around the camera, worked out once a frame by climate.wgsl and read by the
// sky, terrain, entities and post passes. Each row is one vec4.

// How far billows hang below the foot of the clouds at most.
const HANGS: f32 = 24.0;
// The sky that Weatherfront's air comes to rest in when it doesn't rain: cover, and how high clouds grow.
const DRY_COVER: f32 = 0.14;
const DRY_TOPS: f32 = 63.0;

const C_FOG: u32 = 0u;         // local fog colour, density
const C_TOP: u32 = 1u;         // colour of the sky overhead, whether the sky can be seen (0 deep underground)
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
const C_WATER_TINT: u32 = 14u; // what a block of water lets through, peat in the water around the camera (eased)
const C_SHAFTS: u32 = 15u;     // clear daylight outside, wherever the camera is; free; ice crystals in the air of this biome, and how many the camera sees
const C_CEILING: u32 = 16u;    // light from the lamps in the ceiling of the Inner Earth, underwater 0-1
const C_WEATHER: u32 = 17u;    // snow, blizzard, gust, free
const C_WALL: u32 = 18u;       // direction x and z of the blizzard's wall, its strength, exposure to the open sky
const C_WALL_COLOR: u32 = 19u; // colour of the wall, corruption in the air
const C_WIND: u32 = 20u;       // direction x and z the wind blows to, distance it has blown (x, z)
const C_SURFACE: u32 = 21u;    // how much this is the island (1) and not a cave, weak lamps reach far (1) or not, enclosed ice caves, strength of lamps
const C_GRID: u32 = 22u;       // corner cell of the lamp grid (lamp_grid.wgsl), density of the air outside the room
const C_GRID_BEFORE: u32 = 23u; // the same a frame ago, how clear the day is outside the room
const C_CLOUDS: u32 = 24u;     // foot of the clouds (world y), room for their tops, how much sky they take, how dense they are
const C_CLOUD_SUN: u32 = 25u;  // light of the sun or moon up there, haze a block
const C_CLOUD_FROM: u32 = 26u; // where that light comes from, whether the mod sends a map of the weather
const C_CLOUD_SKY: u32 = 27u;  // light of the sky up there, feathers of ice
const C_CLOUD_DRIFT: u32 = 28u; // how far the wind has carried them (x, z), how dark their shadows are, how far billows rose
const C_WAVES: u32 = 29u;      // how open the sea is, how much long swell runs on it, how steep the waves are, foam on their crests
const C_WATER_LOSS: u32 = 30u; // what a block of water takes away from light, sun or moon disc strength
const C_BOUNCE: u32 = 31u;      // light that sunlit snow throws back up, density of the air where it doesn't snow
const C_EASED: u32 = 32u;      // initialized, underground blend, ground height, local sky access
const C_DIMENSION_FOG: u32 = 33u; // last atmospheric fog in a custom dimension, zero density resets the blend
const C_CLOUD_HISTORY: u32 = 34u; // stable frames, tile mask in halves, samples since a camera cut
const C_HORIZON: u32 = 35u;    // outside air seen through a window, clear daylight weight
const C_CLOUD_TILES: u32 = 36u;   // last two visibility masks, two halves each
const C_HALLS: u32 = 37u;      // how much this is Mushroom Halls, the Gravity Caves, the Underground Ocean and its flooded caves, eased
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
const C_FAIR: u32 = 55u;       // cover on a dry day (follows the calendar slowly), how lately it rained (1 to 0), seconds since the sky was new, whether it starts again now
const C_FULGURITE: u32 = 56u;  // where the camera last had fulgurite around it, whether that is still close enough to see any
const C_SHAFT_DAY: u32 = 57u;  // colour and strength of daylight through fulgurite
const C_WATER_DUSK: u32 = 58u; // direction and strength of the last glint on water
const C_DAYLIGHT: u32 = 59u;    // daylight at the camera in this frame, whether it is going out around it (1) or the camera leaves it (0)
const C_PLACE: u32 = 54u;       // the special place around the camera (places.wgsl): key of its biome plus one, distance at which its air begins, how much its air shimmers, how much it lies low
const C_PLACE_AIR: u32 = 60u;   // eased: colour of its air times its share, its share
const C_PLACE_SKY: u32 = 61u;   // the same for the sky overhead
const C_PLACE_LIGHT: u32 = 62u; // factor for the light in the shade, factor for sunlight
const C_PLACE_BODY: u32 = 63u;  // density of its air times its share, its share, saturation, how much of it is left on a river
const C_CELLS: u32 = 64u;       // the weather the client simulated: 64 x 64 cells, four in a row, packed as they came plus one (0 is "nothing yet")
const C_LAMPS: u32 = 1088u;     // the lamps nearest to the camera, two rows each, nearest first: place in the world, light level 0-1 (0 ends the list) | colour, how much of it is there: a lamp far away or just found is less
const LAMPS: u32 = 24u;
const C_DUST: u32 = 1136u;     // dust low over a desert: its colour, how much of the horizon it takes

// Eight rows about the weather of warm lands as the native part of Weatherfront writes them in every frame
// (mods/weatherfront/mod/src/fronts.rs). They have to stay in this place. All zero without that mod.
const C_FRONTS: u32 = 1152u;
// What climate.wgsl makes of them.
const C_FRONT: u32 = 1140u;     // kind (1 sand, 2 downpour, 3 cyclone), the way it goes (x, z), how deep it is in blocks
const C_FRONT_EDGE: u32 = 1141u; // its edge or middle (world x, z), how far it has risen over the horizon, how much of the land is made for it
const C_HEAT: u32 = 1142u;      // heat wave, steam, morning fog in a jungle, eye of a cyclone
const C_BLOW: u32 = 1143u;      // wind of the front (x, z), sand in the air here, how red it is
const C_WHIRLS: u32 = 1144u;    // four dust devils: foot in the world, height
const C_SAND: u32 = 1148u;      // colour of the sand in the air, how much of the sun the wall hides
const C_BLOWN: u32 = 1149u;     // how far that wind has carried the sand (x, z), how far the clouds of a downpour or a cyclone have gathered
