// Special places: a few biomes whose air, sky and light are their own. All others look as the hour and the weather make
// them. climate.wgsl works this out once a frame, so sky, clouds, fog, far terrain, reflections, mobs and the hand agree.
// The keys are those of `[[biomes]]`. Jungles, Ice Caves and the caves of Deepwild are in climate.wgsl.

override biome_atmosphere: bool = true;

struct Place {
    air: vec4<f32>,   // colour that the distance fades into, how much of the usual colour it replaces
    sky: vec4<f32>,   // the same for the sky overhead
    light: vec4<f32>, // factor for the light in the shade, factor for sunlight
    body: vec4<f32>,  // where the air begins, distance at which it hides half of a surface, saturation, whether it lies low
    hot: f32,         // how much the air shimmers over lava and in the distance (post/lens.wgsl)
}

const FIRST_PLACE: u32 = 8u;
// A river inside a place keeps its air for a while.
const RIVER: u32 = 15u;
const DESERT: u32 = 14u;

// Colours are what the screen shows (at noon, under the open sky), in sRGB from 0 to 255.
// Near 255 a channel stands for several times more light than it looks, and thin air takes on its hue: keep below 235.
var<private> PLACE: array<Place, 6> = array<Place, 6>(
    // 8 Pale garden: white silence. The trunks around the camera stay clear of the white.
    Place(vec4<f32>(222.0, 225.0, 225.0, 0.97), vec4<f32>(213.0, 217.0, 218.0, 0.90), vec4<f32>(4.40, 3.85, 3.35, 0.76), vec4<f32>(11.0, 29.0, 0.60, 1.0), 0.0),
    // 9 Nether Wastes: rusty heat
    Place(vec4<f32>(138.0, 58.0, 26.0, 0.92), vec4<f32>(0.0), vec4<f32>(1.20, 0.94, 0.74, 1.0), vec4<f32>(0.0, 80.0, 1.0, 0.0), 1.0),
    // 10 Crimson Forest: deep red
    Place(vec4<f32>(114.0, 26.0, 22.0, 0.95), vec4<f32>(0.0), vec4<f32>(1.20, 0.98, 0.95, 1.0), vec4<f32>(3.0, 46.0, 0.94, 0.0), 0.65),
    // 11 Warped Forest: plum dusk, so that the turquoise of the plants stands out
    Place(vec4<f32>(40.0, 9.0, 38.0, 0.95), vec4<f32>(0.0), vec4<f32>(1.25, 1.18, 1.30, 1.0), vec4<f32>(4.0, 66.0, 1.0, 0.0), 0.2),
    // 12 Soul Sand Valley: cold, wide and empty
    Place(vec4<f32>(92.0, 118.0, 134.0, 0.95), vec4<f32>(0.0), vec4<f32>(3.60, 4.20, 4.80, 1.0), vec4<f32>(0.0, 120.0, 1.0, 0.0), 0.0),
    // 13 Basalt Deltas: ash
    Place(vec4<f32>(132.0, 128.0, 130.0, 0.95), vec4<f32>(0.0), vec4<f32>(1.15, 1.13, 1.15, 1.0), vec4<f32>(0.0, 27.0, 0.92, 0.0), 0.65));

// The desert changes with the height of the sun: high, low, and at night.
var<private> HOURS: array<Place, 3> = array<Place, 3>(
    // Dust pales the horizon, the sky above it is deep and dry, and the sand lights up the shade.
    Place(vec4<f32>(221.0, 201.0, 154.0, 0.94), vec4<f32>(18.0, 72.0, 160.0, 0.95), vec4<f32>(1.32, 1.04, 0.80, 1.0), vec4<f32>(75.0, 330.0, 1.0, 0.0), 0.5),
    Place(vec4<f32>(232.0, 192.0, 120.0, 0.94), vec4<f32>(36.0, 100.0, 172.0, 0.60), vec4<f32>(1.34, 0.98, 0.72, 1.12), vec4<f32>(65.0, 350.0, 1.0, 0.0), 0.0),
    // Dry air keeps no warmth: cold, and clear as far as the land goes.
    Place(vec4<f32>(18.0, 50.0, 90.0, 0.45), vec4<f32>(0.0), vec4<f32>(0.72, 0.94, 1.34, 1.35), vec4<f32>(90.0, 1100.0, 1.0, 0.0), 0.0));

fn mixed(a: Place, b: Place, k: f32) -> Place {
    return Place(mix(a.air, b.air, k), mix(a.sky, b.sky, k), mix(a.light, b.light, k), mix(a.body, b.body, k), mix(a.hot, b.hot, k));
}

fn desert(altitude: f32) -> Place {
    if altitude < 0.0 { return mixed(HOURS[1], HOURS[2], smoothstep(-1.0, -9.0, altitude)); }
    return mixed(HOURS[1], HOURS[0], smoothstep(20.0, 58.0, altitude));
}

// The light that ends up as this colour on the screen: the way back through film() and, on the surface, exposed().
fn from_screen(srgb: vec3<f32>, outdoors: bool) -> vec3<f32> {
    let v = pow(srgb / 255.0, vec3<f32>(2.2));
    let a = 2.51 - 2.43 * v;
    let b = 0.59 * v - 0.03;
    let c = (b + sqrt(b * b + 0.56 * a * v)) / (2.0 * a);
    if !outdoors { return c; }
    let peak = max(c.r, max(c.g, c.b));
    let pressed = max(peak - 0.42, 0.0);
    let bright = min(peak, 0.42) + pressed / (1.0 - 0.42 * pressed);
    return c * bright / max(peak, 0.001) / NOON_EXPOSURE;
}
const NOON_EXPOSURE: f32 = 0.90;
// Brightness of the usual horizon at noon. The air of a place gets darker with it towards the night.
const NOON_HORIZON: f32 = 0.26;

// How far the camera is down in air that lies low: 1 up to the treetops, 0 from about 40 blocks above them.
fn low_air(feet: f32) -> f32 {
    var sum = 0.0;
    var count = 0.0;
    if far_relief[2] == 512u {
        for (var i = 0; i < 25; i += 1) {
            let away = vec3<f32>(f32(i % 5 - 2), 0.0, f32(i / 5 - 2)) * 11.0;
            let height = terrain_height(vec2<i32>(floor(terrain_grid(away, 0u, 0.5).xy)), 0.0);
            if height > -1024.0 { sum += height; count += 1.0; }
        }
    }
    // The pack alone knows no terrain and takes it for lowland.
    let ground = select(SEA_LEVEL + 12.0, sum / max(count, 1.0), count > 0.0);
    return 1.0 - smoothstep(6.0, 40.0, feet - ground);
}

// What the place does to this frame. All zeros and ones is the usual look.
struct Atmosphere {
    air: vec4<f32>, // colour of the air times its share, its share
    sky: vec4<f32>,
    dust: vec4<f32>, // like air, but only low over the horizon
    light: vec4<f32>,
    density: vec2<f32>, // density times its share, its share
    milky: f32,
    saturation: f32,
}

// `usual` is the horizon of the hour. `here` is how much of the outdoors is around the camera: 0 in a house or a cave.
fn atmosphere(h: Heavens, usual: vec3<f32>, feet: f32, here: f32) -> Atmosphere {
    var now = Atmosphere(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(1.0), vec2<f32>(0.0), 0.0, 1.0);
    let surface = frame.dimension == 0;
    if !biome_atmosphere || !(surface || frame.dimension == -1) {
        climate[C_PLACE] = vec4<f32>(0.0);
        climate[C_DUST] = vec4<f32>(0.0);
        climate[C_PLACE_BODY] = vec4<f32>(0.0);
        return now;
    }

    // Rows start as zeros in a new world and after a teleport. The first frame takes the place as it is.
    let before = climate[C_PLACE];
    let first = before.x < 0.5;
    let on_river = frame.biome_key == RIVER;
    let key = select(frame.biome_key, u32(max(before.x - 1.0, 0.0)), on_river);
    // Nine tenths of the way take four seconds.
    let step = select(ease(1.2), 1.0, first);
    let left = select(1.0, select(climate[C_PLACE_BODY].w * exp2(-frame.delta_time / 20.0), 0.0, first), on_river);

    var air = vec4<f32>(0.0);
    var sky = vec4<f32>(0.0);
    var light = vec4<f32>(1.0);
    var body = vec3<f32>(0.0, 0.0, 1.0);
    var near = vec3<f32>(0.0);
    var dust = vec4<f32>(0.0);
    var stays = left;
    if key >= FIRST_PLACE && key <= DESERT {
        var place = desert(h.altitude);
        if key < DESERT { place = PLACE[key - FIRST_PLACE]; }
        // fog_amount() is one half where distance times density is 0.795.
        air = vec4<f32>(from_screen(place.air.rgb, surface), 1.0) * place.air.w;
        sky = vec4<f32>(from_screen(place.sky.rgb, surface), 1.0) * place.sky.w;
        light = place.light;
        var start = place.body.x;
        var density = 0.795 / (place.body.y - start);
        if surface {
            // With a short render distance the land would end in clear air.
            let reach = max(frame.fog_render.y, 32.0);
            start = min(start, 0.3 * reach);
            density = max(density, LAST_LAND / (reach - start));
            // Only the sun on the ground heats the air, and only the lowest of it.
            let low = low_air(feet);
            place.hot *= (1.0 - h.clouds) * low;
            // From high above the desert the dust is a thin layer on the ground.
            if key == DESERT { density *= mix(0.25, 1.0, low); }
            stays *= mix(1.0, low, place.body.w);
            // Overhead an overcast sky is 2.6 times as bright (palette.wgsl). In the mist the light is the same without it.
            light = vec4<f32>(light.rgb * mix(1.0, 1.0 / 2.6, place.body.w * h.clouds * h.daylight), light.w);
        }
        body = vec3<f32>(density, 1.0, place.body.z);
        near = vec3<f32>(place.hot, start, place.body.w);
        if key == DESERT {
            dust = air;
            air = vec4<f32>(0.0);
        }
    }
    air = mix(climate[C_PLACE_AIR], air * stays, step);
    sky = mix(climate[C_PLACE_SKY], sky * stays, step);
    light = mix(climate[C_PLACE_LIGHT], mix(vec4<f32>(1.0), light, stays), step);
    body = mix(climate[C_PLACE_BODY].xyz, mix(vec3<f32>(0.0, 0.0, 1.0), body, stays), step);
    near = mix(before.zyw, near * stays, step);
    climate[C_PLACE] = vec4<f32>(f32(key) + 1.0, near.yxz);
    climate[C_PLACE_AIR] = air;
    climate[C_PLACE_SKY] = sky;
    climate[C_PLACE_LIGHT] = light;
    climate[C_PLACE_BODY] = vec4<f32>(body, left);

    // A blizzard and a sandstorm look the same everywhere. The night darkens the air with the rest of the sky.
    let calm = select(1.0, 1.0 - max(h.blizzard, local_weather().w), surface);
    let dim = vec4<f32>(vec3<f32>(select(1.0, luma(usual) / NOON_HORIZON, surface)), 1.0);
    now.air = air * dim * calm;
    now.dust = mix(climate[C_DUST], dust * dim * calm * stays, step);
    climate[C_DUST] = now.dust;
    now.sky = sky * dim * calm;
    now.light = mix(vec4<f32>(1.0), light, calm);
    now.density = body.xy * calm;
    now.milky = select(0.0, 0.3 * near.z * calm * here, surface);
    now.saturation = mix(1.0, body.z, calm * here);
    return now;
}

// The palette of the hour under the open sky of the place.
fn in_place(usual: Palette, place: Atmosphere) -> Palette {
    var p = usual;
    p.horizon = p.horizon * (1.0 - place.air.w) + place.air.rgb;
    p.top = p.top * (1.0 - place.sky.w) + place.sky.rgb;
    p.light *= place.light.w;
    p.cloud_sun *= place.light.w;
    p.sky_light *= place.light.rgb;
    p.cloud_sky *= place.light.rgb;
    p.ambient *= place.light.rgb;
    let falls = p.density - p.clear;
    p.clear = p.clear * (1.0 - place.density.y) + place.density.x;
    p.density = p.clear + falls;
    return p;
}
