// Per-frame state for the current dimension.
fn nearest_lamps() {
    let edge = lamp_distance(atomicExchange(&lamp_seen[NEAREST + LAMPS], 0u));
    for (var i = 0u; i < LAMPS; i += 1u) {
        var place = vec4<f32>(0.0);
        var color = vec4<f32>(0.0);
        let key = atomicExchange(&lamp_seen[NEAREST + i], 0u);
        if key > 0u {
            let cell = vec3<i32>((vec3<u32>(key) >> vec3<u32>(0u, 5u, 10u)) & vec3<u32>(31u));
            let texel = source_texel(cell, (key >> 15u) & 1u);
            let source = textureLoad(lamp_source_previous, texel, 0);
            let middle = textureLoad(lamp_source_previous, texel + vec2<i32>(0, 128), 0);
            place = vec4<f32>((climate[C_GRID].xyz + vec3<f32>(cell) + middle.xyz) * GRID_CELL, saturate(source.a));
            let fade = 1.0 - smoothstep(edge * 0.75, edge, lamp_distance(key));
            color = vec4<f32>(mix(FLAME, source.rgb, colored_lamps), saturate(middle.w) * fade);
        }
        climate[C_LAMPS + i * 2u] = place;
        climate[C_LAMPS + i * 2u + 1u] = color;
    }
}

// The sinews hang over the brood mother and nowhere else. Keep the first one that was found while it is the same nest,
// so that the beat doesn't jump as others come into reach.
fn nearest_nest() {
    let found = atomicLoad(&local_sources[NEST_CELL]);
    if found > 0u {
        let place = climate[C_NEST_FROM].xyz + vec3<f32>(source_cell(found - 1u)) + 0.5;
        let known = climate[C_NEST];
        if known.w < 0.5 || distance(place, known.xyz) > 48.0 { climate[C_NEST] = vec4<f32>(place, 1.0); }
    } else if frame.reset_reasons != 0u || distance(climate[C_NEST].xyz, frame.camera_position) > 160.0 {
        climate[C_NEST] = vec4<f32>(0.0);
    }
    let inside = select(0.0, 1.0, frame.dimension == 0 && frame.biome_key == 3u);
    climate[C_NEST_FROM] = vec4<f32>(local_corner(), mix(climate[C_NEST_FROM].w, inside, select(ease(0.45), 1.0, frame.reset_reasons != 0u)));
}

// Daylight out of fulgurite costs every pixel some time, so nothing asks for it far away from any.
fn nearest_fulgurite() {
    if atomicLoad(&local_sources[FULGURITE_FLAG]) != 0u {
        climate[C_FULGURITE] = vec4<f32>(frame.camera_position, 1.0);
    } else if frame.reset_reasons != 0u || distance(climate[C_FULGURITE].xyz, frame.camera_position) > 96.0 {
        climate[C_FULGURITE].w = 0.0;
    }
}

fn ease(half_life: f32) -> f32 {
    return 1.0 - exp2(-frame.delta_time / half_life);
}

// Keep a border around openings for jitter and filtered samples. The
// previous two masks protect thin gaps missed by a single sparse scan.
fn cloud_history() {
    let tiles = atomicExchange(&lamp_seen[SKY_IN_VIEW], 0u);
    let recent = vec4<u32>(climate[C_CLOUD_TILES]);
    let pair = vec2<u32>(tiles & 65535u, tiles >> 16u);
    climate[C_CLOUD_TILES] = vec4<f32>(vec4<u32>(pair, recent.xy));
    let active_tiles = pair | recent.xy | recent.zw;
    let visible = active_tiles.x | (active_tiles.y << 16u);
    let wide = visible | ((visible & 0x7f7f7f7fu) << 1u) | ((visible & 0xfefefefeu) >> 1u);
    let padded = wide | (wide << 8u) | (wide >> 8u);
    var moving = any(frame.camera_motion != vec3<f32>(0.0));
    let current = frame.projection * frame.view;
    for (var i = 0u; i < 4u; i++) {
        moving = moving || any(abs(current[i] - frame.previous_view_projection[i]) > vec4<f32>(1e-5));
    }
    let stable = !moving && frame.reset_reasons == 0u && frame.eye_in == 0u
        && frame.camera_position.y < cloud_floor()
        && frame.eye_light.y < 0.95 && frame.delta_time > 0.0 && frame.delta_time <= 0.025;
    let frames = select(0.0, min(8.0, climate[C_CLOUD_HISTORY].x + 1.0), stable);
    // A turn that puts the view centre outside the old frame leaves
    // most of the new sky with a single noisy sample.
    let forward = frame.view_inverse * vec4<f32>(0.0, 0.0, -1.0, 0.0);
    let last = frame.previous_view_projection * forward;
    let cut = frame.reset_reasons != 0u || any(abs(last.xy) > vec2<f32>(last.w));
    let samples = select(min(32.0, climate[C_CLOUD_HISTORY].w + 1.0), 1.0, cut);
    climate[C_CLOUD_HISTORY] = vec4<f32>(frames, f32(padded & 65535u), f32(padded >> 16u), samples);
}

// Keys of `[[biomes]]`.
const SWAMP: u32 = 20u;
const MANGROVES: u32 = 21u;

// The share of days on which ice crystals float in the air of cold biomes.
const FROSTY_DAYS: f32 = 0.6;

override cloud_quality: u32 = 2u;
override mist_quality: u32 = 1u;
override cloud_lighting: f32 = 1.0;

fn jungle_profile(biome: u32, previous: vec2<f32>, blend: vec2<f32>,
                  daylight: f32, exterior: f32, feet: f32, sky: f32) -> vec4<f32> {
    let forest = select(select(0.0, 0.52, biome == 7u), 1.0, biome == 6u);
    let canopy = 1.0 - smoothstep(0.54, 1.0, sky);
    let eased = mix(previous, vec2<f32>(forest, canopy), blend);
    let understory = eased.x * exterior * (1.0 - smoothstep(SEA_LEVEL + 24.0, SEA_LEVEL + 54.0, feet));
    let humid = understory * (0.32 + 0.68 * eased.y) * (0.68 + 0.32 * daylight);
    return vec4<f32>(eased, understory * daylight, humid);
}

// All shafts share the same daylight. Reuse this frame's weather so
// the material and ray stages don't each rebuild the sky for every hit.
fn shaft_sun(h: Heavens) -> vec4<f32> {
    let dusk = mix(vec3<f32>(0.38, 0.58, 1.0), vec3<f32>(1.0, 0.60, 0.36), smoothstep(-13.0, -4.0, h.altitude));
    let clear = mix(dusk, vec3<f32>(1.0, 0.92, 0.78), smoothstep(0.0, 20.0, h.altitude));
    let hue = mix(clear, vec3<f32>(0.80, 0.90, 1.0), 0.75 * h.clouds);
    return vec4<f32>(hue, mix(0.95, 1.0, h.daylight) * (1.0 - 0.35 * h.clouds));
}

// The share of light from a body of the sky that gets through falling snow and rain, which reach up to the clouds. They hide
// the land as well. Without this, a ridge that is gone in the haze would still cut the square of a low sun off.
fn past_weather(p: Palette, body: vec3<f32>) -> f32 {
    let thick = p.density - p.clear;
    if thick <= 0.0 { return 1.0; }
    return 1.0 - fog_amount(max(CLOUD_FOOT - frame.camera_position.y, 0.0) / max(body.y, 0.1), thick);
}

const CAVE_AIR: vec4<f32> = vec4<f32>(0.031, 0.0285, 0.0255, 0.011);

// The share of the ground around the camera that has no roof.
fn open_ground() -> f32 {
    let eye = frame.camera_position - cover_corner();
    var count = 0.0;
    for (var i = 0; i < 25; i += 1) {
        let column = vec2<i32>(floor(eye.xz)) + 4 * vec2<i32>(i % 5 - 2, i / 5 - 2);
        count += step(f32(atomicLoad(&local_sources[cover_index(column)])), eye.y);
    }
    return count / 25.0;
}

// A gust roughens the surface without changing the course of long waves.
fn sea_steepness(h: Heavens) -> f32 {
    return 0.098 * (1.0 + (1.02 + 0.48 * h.gust) * h.storm + 0.35 * h.snow);
}

// How much long swell runs under the ripples: little on a fair day, all of it in a blizzard.
fn sea_swell(h: Heavens) -> f32 {
    return saturate(0.48 + 0.14 * h.snow + 0.52 * h.storm);
}

// 1 up to the rear edge of the wall, then nothing. `ahead` is the distance to its front.
fn sand_rear(ahead: f32) -> f32 {
    let deep = climate[C_FRONT].w;
    return smoothstep(-deep, -deep * 0.65, ahead);
}

// What Weatherfront tells about the warm lands. Returns how much of the sun's light the wall of sand hides from the camera.
fn warm_lands(h: Heavens) -> f32 {
    let live = mod_is_live();
    for (var i = 0u; i < 8u; i += 1u) { climate[C_FRONT + i] = select(vec4<f32>(0.0), fronts[i], live); }
    let front = climate[C_FRONT];
    let edge = climate[C_FRONT_EDGE];
    let blow = climate[C_BLOW];
    // Far away it is dust that rises over the horizon. Long after it has passed it sinks back there.
    let risen = smoothstep(615.0, 430.0, edge.z) * smoothstep(-front.w - 1500.0, -front.w - 500.0, edge.z);
    climate[C_FRONT_EDGE] = vec4<f32>(edge.xy, select(0.0, risen, front.x == 1.0), edge.w);
    // Sand flies twice as fast as the front that raises it.
    let blown = climate[C_BLOWN].xy + blow.xy * 17.0 * frame.delta_time;
    climate[C_BLOWN] = vec4<f32>(select(vec2<f32>(0.0), blown, front.x == 1.0), 0.0, 0.0);
    var hidden = 0.0;
    if front.x == 1.0 {
        // The top of the wall against the height of the sun on that side.
        let sunward = select(h.moon, h.sun, h.daylight > 0.5);
        let toward = -dot(sunward.xz, front.yz);
        let reach = max(edge.z, 1.0) * max(sunward.y, 0.02) / max(toward, 0.05);
        hidden = smoothstep(150.0, 95.0, reach) * smoothstep(0.02, 0.15, toward) * smoothstep(0.3, 1.0, risen) * edge.w;
    }
    climate[C_SAND] = vec4<f32>(mix(vec3<f32>(0.80, 0.545, 0.285), vec3<f32>(0.70, 0.315, 0.135), blow.w), hidden);
    return hidden;
}

fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    atomicStore(&showers[0], 0u);
    nearest_nest();
    nearest_fulgurite();
    var h = heavens();
    // Flat crystals of ice, too small to see, put a halo around the sun and the moon (sky.wgsl). Clouds take it away.
    let frosty = biome_atmosphere && frame.dimension == 0 && frame.precipitation == 2u
        && hash21(vec2<f32>(f32(frame.day_count % 4096u), 11.0)) < FROSTY_DAYS;
    h.dust = mix(climate[C_SHAFTS].z, select(0.0, (1.0 - h.clouds) * (1.0 - h.clouds), frosty), ease(6.0));
    var p = palette(h);
    let behind_sand = warm_lands(h);
    climate[C_SHAFT_DAY] = shaft_sun(h);

    // Row 7 carries the custom skybox, ambient light and hidden sky bodies.
    // A standalone pack only has Horizon's skylight and ceiling flags.
    let extra = frame.dimension == 2;
    let settings = frame.mods[7];
    let custom = extra && settings.w == 64011.0;
    let end_sky = frame.dimension == 1 || (custom && settings.x == 2.0);
    let sky = frame.dimension == 0 || (extra && (!custom || settings.x == 1.0)
        && frame.has_skylight != 0u && frame.has_ceiling == 0u);
    let mask = u32(select(0.0, settings.z, custom));
    let depth = SEA_LEVEL - frame.camera_position.y;
    let local = local_weather();
    let old = climate[C_EASED];
    // A dive drags the estimated ground below the shore. Restart the
    // air layer on exit so it does not rise through the view for seconds.
    let surfaced = frame.eye_in == 0u && climate[C_CEILING].w > 0.5;
    let fresh = old.x < 0.5 || surfaced;

    // ---- How much of the sky belongs here ----
    let eye_sky = max(frame.eye_light.y, frame.eye_light_smooth.y);
    let deep = smoothstep(24.0, 70.0, depth);
    // At the bottom of an open pit it is day, however deep it goes. Under a narrow shaft the cave stays a cave.
    let pit = smoothstep(0.55, 0.95, eye_sky) * smoothstep(0.10, 0.35, open_ground());
    let below = max(deep * (1.0 - pit), smoothstep(2.0, 14.0, depth) * (1.0 - smoothstep(0.0, 0.3, eye_sky)));
    // A custom surface may lie below the Overworld's sea level.
    var hidden = select(select(1.0, 0.0, sky), below, frame.dimension == 0);
    hidden = mix(old.y, hidden, select(ease(0.4), 1.0, fresh));
    let open = 1.0 - hidden;
    // A mine is a cave up to its exit, but the sky outside is the real one. Only deep down, where no daylight comes, holes
    // in land that hasn't loaded yet must not shine.
    let in_sight = select(open, 1.0 - deep * (1.0 - smoothstep(0.0, 0.12, eye_sky)), frame.dimension == 0 && frame.eye_in == 0u);
    let sight = mix(climate[C_TOP].w, in_sight, select(ease(0.4), 1.0, fresh));

    // The ground under the camera, for the mist: falls quickly and rises slowly, so a jump doesn't lift the mist.
    let feet = frame.camera_position.y - 1.6;
    let ground = select(mix(old.z, feet, ease(select(3.0, 0.5, feet < old.z))), feet, fresh);
    // The camera can see daylight through a window while standing in shade.
    // Keep the sky pass independent of the light available to the nearby water and air.
    // Stop scattering sky colour as soon as the last shaft closes, which is when the light goes out around a camera that
    // stands still. On the way into a hall the whole picture would change its colour at once, so take longer there.
    let daylight = smoothstep(0.0, 0.40, frame.eye_light.y);
    let daylight_before = climate[C_DAYLIGHT].x;
    let still = all(frame.camera_motion == vec3<f32>(0.0));
    let closing = daylight < old.w - 0.01 && ((still && daylight < daylight_before - 0.01) || climate[C_DAYLIGHT].y > 0.5);
    climate[C_DAYLIGHT] = vec4<f32>(daylight, select(0.0, 1.0, closing), 0.0, 0.0);
    let response = ease(select(select(0.5, 0.24, daylight > old.w), 0.045, closing));
    let daylight_access = mix(old.w, daylight, select(response, 1.0, fresh));
    climate[C_EASED] = vec4<f32>(1.0, hidden, ground, daylight_access);

    // Keep the cave palette and lamp-lit interiors independent of the hour.
    // Compute the outdoor grade once, before the hand and world are shaded.
    let exterior = select(0.0, open * daylight_access * (1.0 - engine_fog_only()), frame.dimension == 0 && frame.eye_in == 0u);
    let sunlit = h.daylight * (1.0 - h.clouds);
    let golden = sunlit * (1.0 - smoothstep(10.0, 38.0, h.altitude));
    let shade = mix(vec3<f32>(0.93, 0.98, 1.0), vec3<f32>(1.0), open);
    let shine = mix(vec3<f32>(1.0, 0.97, 0.90), vec3<f32>(1.0), open);
    let cool = mix(vec3<f32>(0.99, 1.015, 1.0), vec3<f32>(0.935, 1.006, 1.048), sunlit);
    let warm = mix(vec3<f32>(1.0), vec3<f32>(1.068, 1.006, 0.902), 0.30 * sunlit + 0.70 * golden);
    climate[C_SHADE] = vec4<f32>(mix(shade, cool, exterior), exterior * (0.32 + (0.68 - 0.40 * h.clouds) * h.daylight));
    climate[C_SHINE] = vec4<f32>(mix(shine, warm, exterior), exterior * (0.04 + 0.11 * sunlit));
    let place = atmosphere(h, p.horizon, feet, select(exterior, 1.0, frame.dimension == -1));
    if frame.dimension == 0 { p = in_place(p, place); }
    let heat = climate[C_HEAT];
    // Hot air is full of fine dust: the blue bleaches out, most of all low over the land.
    let bleached = heat.x * h.daylight;
    p.top = mix(p.top, vec3<f32>(0.232, 0.290, 0.322), 0.66 * bleached);
    p.horizon = mix(p.horizon, vec3<f32>(0.690, 0.570, 0.372), 0.86 * bleached);
    p.density += 0.0007 * bleached;
    p.clear += 0.0007 * bleached;
    // ---- Indoors on the surface: a warm room, or a dark cave in a mountain ----
    let indoors = open * (1.0 - daylight_access);
    let lit = smoothstep(0.15, 0.45, frame.eye_light_smooth.x);
    var ambient = mix(vec3<f32>(0.085, 0.083, 0.080), p.ambient, open);
    var exposure = mix(1.2, p.exposure, open);
    var fog = mix(CAVE_AIR, vec4<f32>(p.horizon, p.density), open);
    ambient = mix(ambient, vec3<f32>(0.042, 0.048, 0.063), indoors);
    ambient = mix(ambient, vec3<f32>(0.068, 0.049, 0.037), indoors * lit);
    exposure = mix(exposure, mix(1.2, 1.10, lit), indoors);
    let room = mix(vec4<f32>(0.015, 0.026, 0.045, 0.0112), vec4<f32>(0.048, 0.036, 0.025, 0.006), lit);
    // A dark room can open onto a bright horizon in a single frame.
    let outside = mix(CAVE_AIR.rgb, p.horizon, sight);
    fog = mix(fog, room, indoors);

    let haze = open * smoothstep(0.22, 0.78, eye_sky);
    // Morning mist gathers near the ground. Above the tree line it leaves a
    // clear foreground with the haze still visible between distant ridges.
    let dawn_mist = local.z * mix(1.0, 0.47, smoothstep(SEA_LEVEL + 6.0, SEA_LEVEL + 64.0, feet));
    // mist.wgsl draws the sand itself. Only without it the plain fog has to be as thick.
    let volumes = mist_quality > 0u;
    let hanging = dawn_mist * select(0.0042, 0.0016, volumes && heat.z > 0.0) + local.w * select(0.034, 0.005, volumes)
        + local.x * 0.0015 + heat.y * select(0.006, 0.0015, volumes) + 0.007 * select(0.0, local.x * local.x, climate[C_FRONT].x >= 2.0);
    fog.w += haze * hanging;
    let dust = climate[C_SAND].rgb * mix(vec3<f32>(0.018, 0.023, 0.032), vec3<f32>(0.265, 0.262, 0.240), h.daylight);
    fog = vec4<f32>(mix(fog.rgb, dust, haze * local.w), fog.w);
    let horizon = mix(outside, dust, haze * local.w);

    // Let the eye adapt at biome boundaries. Daylight at a cave mouth
    // restores the usual surface palette even inside the ice biome.
    let glacier = frame.dimension == 0 && frame.biome_key == 1u;
    let enclosed = hidden * (1.0 - daylight_access);
    let adapted = select(ease(0.45), 1.0, fresh);
    let ice_cave = mix(climate[C_SURFACE].z, select(0.0, enclosed, glacier), adapted);
    // Cool the shadows without changing the exposure or lamp power of
    // the whole view when the camera crosses an Ice Caves boundary.
    ambient = mix(ambient, vec3<f32>(0.054, 0.067, 0.094), ice_cave);
    fog = mix(fog, vec4<f32>(0.016, 0.025, 0.043, 0.0115), ice_cave);
    // Mushroom Halls are dusky: small pools of light, and a blue-green haze between the giants that keeps their outlines.
    let halls = mix(climate[C_HALLS].x, select(0.0, enclosed, frame.dimension == 0 && frame.biome_key == 2u), adapted);
    let heavy = mix(climate[C_HALLS].y, select(0.0, enclosed, frame.dimension == 0 && frame.biome_key == 30u), adapted);
    let sea = mix(climate[C_HALLS].z, select(0.0, enclosed, frame.dimension == 0 && frame.biome_key == 31u), adapted);
    let flooded = mix(climate[C_HALLS].w, select(0.0, enclosed, frame.dimension == 0 && frame.biome_key == 32u), adapted);
    climate[C_HALLS] = vec4<f32>(halls, heavy, sea, flooded);
    ambient = mix(ambient, vec3<f32>(0.068, 0.082, 0.086), halls);
    exposure = mix(exposure, 1.05, halls);
    fog = mix(fog, vec4<f32>(0.010, 0.017, 0.020, 0.015), halls);
    // The rock of the Gravity Caves is almost black. Clear air and a cold, even light keep the Ring in sight across the hall.
    ambient = mix(ambient, vec3<f32>(0.30, 0.31, 0.36), heavy);
    fog = mix(fog, vec4<f32>(0.019, 0.021, 0.031, 0.009), heavy);
    // No daylight reaches the water below the ground. Close rock stays in sight there, and far down everything else is black.
    ambient = mix(ambient, vec3<f32>(0.185, 0.215, 0.222), max(sea, flooded));
    // The Crystal Caves are wide. A dim haze shows how far their walls are. It has no colour, because each cave has its own.
    let crystals = mix(climate[C_CRYSTALS].x, select(0.0, enclosed, frame.dimension == 0 && frame.biome_key == 4u), adapted);
    climate[C_CRYSTALS] = vec4<f32>(crystals, 0.0, 0.0, 0.0);
    ambient = mix(ambient, vec3<f32>(0.165, 0.158, 0.175), crystals);
    exposure = mix(exposure, 0.82, crystals);
    fog = mix(fog, vec4<f32>(0.038, 0.034, 0.043, 0.011), crystals);

    // A clearing stays sunlit. Beneath the canopy, the gaps in the
    // leaves admit warm shafts against a cooler diffuse sky. Ease both
    // transitions so a river edge or a passing branch cannot flash.
    let jungle = jungle_profile(frame.biome_key, climate[C_JUNGLE].xy,
        vec2<f32>(select(ease(1.35), 1.0, fresh), adapted),
        h.daylight, exterior, feet, frame.eye_light_smooth.y);
    // Milky air scatters the shafts of a low sun sideways, as the humid air of a jungle does.
    climate[C_JUNGLE] = vec4<f32>(jungle.xyz, max(jungle.w, place.milky));
    let filtered = jungle.z;
    let humid = jungle.w;
    let vapour = mix(vec3<f32>(0.018, 0.039, 0.052), vec3<f32>(0.19, 0.32, 0.30), h.daylight);
    fog = vec4<f32>(mix(fog.rgb, vapour, humid * 0.50), fog.a + humid * (0.0035 + 0.002 * h.storm));
    // Reflected light in the understory keeps bark readable in cloud shadow.
    ambient += vec3<f32>(0.029, 0.047, 0.050) * filtered * (0.32 + 0.68 * jungle.y);

    // ---- Under water ----
    // The eased immersion value lingers in air. Match the sky and terrain
    // to the current camera medium on the first frame above the surface.
    let wet = select(0.0, 1.0, frame.eye_in == 1u);
    // Swamps have peat in their water, see peat_in() in water.wgsl. Inside it everything is brown-green, and it ends sooner.
    let swamp = select(select(0.0, 0.6, frame.biome_key == MANGROVES), 1.0, frame.biome_key == SWAMP);
    let peat = mix(climate[C_WATER_TINT].w, select(0.0, swamp, frame.dimension == 0), adapted);
    let sunlit_water = mix(vec3<f32>(0.012, 0.062, 0.093), vec3<f32>(0.036, 0.041, 0.014), peat)
        * (mix(0.18, 0.34, peat) + h.daylight) * exp(-mix(0.038, 0.12, peat) * max(depth, 0.0));
    let dark_water = mix(vec3<f32>(0.006, 0.015, 0.020), vec3<f32>(0.010, 0.012, 0.005), peat) * (1.0 + lit);
    let black_water = dark_water * mix(1.0, mix(0.16, 0.80, smoothstep(-34.0, 26.0, feet)), max(sea, flooded * 0.5));
    let lake = vec4<f32>(mix(black_water, sunlit_water, open * daylight_access), 0.045);
    fog = mix(fog, lake, wet);
    var top = mix(vec3<f32>(0.021, 0.019, 0.017), p.top, sight);
    top = mix(top, lake.rgb, wet);

    if frame.dimension != 0 {
        let density = 1.2 / max(frame.fog_environment.y, 16.0);
        let air = frame.eye_in == 0u && engine_fog_only() == 0.0;
        fog = vec4<f32>(frame.fog_color, select(density, max(fog.w, density), sky && air));
        // Custom dimensions can switch fog palettes in one frame. Filter
        // the air before it also tints every wall. Keep medium changes instant.
        if extra {
            let previous = climate[C_DIMENSION_FOG];
            if air && previous.w > 0.0 {
                fog = mix(previous, fog, ease(0.35));
            }
            climate[C_DIMENSION_FOG] = select(vec4<f32>(0.0), fog, air);
        }
        if air { fog = vec4<f32>(fog.rgb * (1.0 - place.air.w) + place.air.rgb, fog.w * (1.0 - place.density.y) + place.density.x); }
        if sky && air {
            ambient += fog.rgb * (0.08 * daylight_access);
        } else {
            top = fog.rgb * 0.8;
            ambient = (fog.rgb * 0.25 + vec3<f32>(0.10, 0.09, 0.10)) * place.light.rgb;
            exposure = 1.0;
        }
        if custom { ambient = max(ambient, vec3<f32>(saturate(settings.y))); }
    }

    // Inside the sand all light has gone through it.
    let wall_at = climate[C_FRONT_EDGE];
    let to_wall = dot(frame.camera_position.xz - wall_at.xy, climate[C_FRONT].yz);
    let yellow = select(0.0, 0.85 * smoothstep(130.0, 0.0, to_wall) * sand_rear(to_wall) * wall_at.z * wall_at.w, climate[C_FRONT].x == 1.0);
    let sanded = mix(vec3<f32>(1.0), vec3<f32>(1.34, 0.93, 0.54), haze * max(local.w, yellow) * (1.0 - 0.25 * climate[C_BLOW].w));
    ambient *= sanded;
    // Under that much sand the ground lies in the shade of it, and is no brighter than the air.
    let buried = 1.0 - 0.46 * haze * local.w;
    ambient *= buried;
    exposure *= 1.0 - 0.16 * haze * local.w;

    ambient *= mix(0.75, 1.25, frame.brightness);
    ambient += vec3<f32>(0.30, 0.36, 0.40) * frame.night_vision;
    ambient *= 1.0 - 0.7 * frame.darkness;

    // ---- Mist near the ground: the layer's, or snow the wind drags along ----
    let drift = mix(0.036 - 0.021 * h.daylight, 0.12 + 0.17 * h.gust, h.blizzard) + 0.07 * h.snow + 0.27 * dawn_mist + 0.25 * local.w;
    let twilight = 1.0 - smoothstep(0.0, 12.0, abs(h.altitude));
    let ground_air = p.horizon + p.glow * (0.16 * twilight);
    let base_mist = mix(vec4<f32>(0.05, 0.048, 0.044, 0.06), vec4<f32>(ground_air, drift), open);
    let low = vec4<f32>(mix(base_mist.rgb, vapour, humid),
        base_mist.w + humid * (0.15 + 0.08 * twilight + 0.06 * h.storm));
    let low_height = mix(5.0, mix(4.0 + 2.0 * twilight, 3.0, h.blizzard), open) + humid * 12.0;

    let sky_visible = sight * (1.0 - wet);
    // The shadow map turns from the moon to the sun right at the horizon. If either shone at that moment, all the beams would
    // be there at once, and gone at once in the evening.
    let risen = smoothstep(0.0, 2.0, h.altitude);
    let steady = select(smoothstep(0.0, 0.12, 0.5 - h.daylight), risen, h.daylight > 0.5);
    let theirs = frame.light_direction;
    let same_way = dot(normalize(p.light_from.xz + vec2<f32>(1e-5, 0.0)), normalize(theirs.xz + vec2<f32>(1e-5, 0.0)));
    let agree = smoothstep(0.86, 0.96, same_way) * (1.0 - smoothstep(0.55, 0.75, abs(p.light_from.y - theirs.y))) * f32(frame.has_shadow);

    nearest_lamps();
    let corner = grid_corner(frame.camera_position);
    let before = select(climate[C_GRID].xyz, corner, fresh);
    let land = frame.dimension == 0 && frame.eye_in == 0u && engine_fog_only() == 0.0;
    let beyond = select(fog.w, mix(p.density + hanging, fog.w, daylight_access), land);
    climate[C_GRID] = vec4<f32>(corner, beyond);

    climate[C_FOG] = fog;
    // Clear air above the terrain and airborne snow have
    // different scattering densities. Preserve the weather front.
    let clear_day = sunlit * (1.0 - max(h.snow, h.storm));
    let clear_air = exterior * clear_day;
    let apart = 1.0 - place.air.w;
    climate[C_GRID_BEFORE] = vec4<f32>(before, select(0.0, clear_day * apart, land));
    climate[C_HORIZON] = vec4<f32>(select(fog.rgb, mix(horizon, lake.rgb, wet), land), clear_air * apart);
    climate[C_TOP] = vec4<f32>(top, sight);
    climate[C_AMBIENT] = vec4<f32>(ambient, exposure);
    // End stone receives diffuse skylight. There is no solar disc or moving
    // shadow to follow, even when the light engine reports full sky.
    let diffuse = select(vec3<f32>(0.0), vec3<f32>(0.38, 0.33, 0.49), end_sky);
    let skylight = p.sky_light * mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.92, 1.04), filtered) * sanded * buried;
    climate[C_SKY_LIGHT] = vec4<f32>(select(diffuse, skylight, sky), place.saturation);
    let through_gaps = p.light * mix(vec3<f32>(1.0), vec3<f32>(1.18, 1.01, 0.76), filtered);
    climate[C_LIGHT] = select(vec4<f32>(0.0), vec4<f32>(through_gaps * steady, agree), sky);
    climate[C_LIGHT_FROM] = vec4<f32>(p.light_from, h.altitude);
    let glow = select(sky_visible, 0.0, (mask & 4u) != 0u);
    let in_front = 1.0 - behind_sand;
    climate[C_GLOW] = vec4<f32>(p.glow * glow * in_front, select(h.sun_disc * sky_visible * past_weather(p, h.sun) * in_front, 0.0, (mask & 1u) != 0u));
    climate[C_BELT] = vec4<f32>(p.belt * glow, select(h.moon_disc * sky_visible * past_weather(p, h.moon), 0.0, (mask & 2u) != 0u));
    climate[C_SUN] = vec4<f32>(select(vec3<f32>(0.0, 1.0, 0.0), h.sun, sky), p.stars * sky_visible);
    // The biome precipitation class includes cold biomes on clear nights.
    // Fade in on entry. Leaving the snow line or reaching dawn cuts the light.
    let polar = frame.dimension == 0 && frame.precipitation == 2u && h.altitude < -6.0;
    let night = smoothstep(6.0, 15.0, -h.altitude);
    let ribbons = min(p.aurora * sky_visible * night, max(0.0, climate[C_MOON].w) + 0.75 * frame.delta_time);
    climate[C_MOON] = vec4<f32>(h.moon, select(0.0, ribbons, polar));
    climate[C_SUN_COLOR] = select(vec4<f32>(0.0), vec4<f32>(p.sun_color, h.daylight), sky);
    // Ground mist must not add warm air colour to a submerged view.
    climate[C_LOW] = vec4<f32>(low.rgb, low.w * (1.0 - wet) * (1.0 - indoors));
    let glow_strength = mix(0.15 - 0.052 * sunlit - 0.028 * golden, 0.24, h.blizzard);
    climate[C_LOW_SHAPE] = vec4<f32>(ground, low_height, 0.50, mix(0.16, glow_strength, open));
    climate[C_WATER] = mix(vec4<f32>(0.03, 0.06, 0.068, 0.16), vec4<f32>(0.010, 0.056, 0.080, 0.10) * vec4<f32>(vec3<f32>(0.3 + 0.7 * h.daylight), 1.0), open);
    climate[C_WATER_TINT] = vec4<f32>(mix(vec3<f32>(0.62, 0.84, 0.88), vec3<f32>(0.58, 0.87, 0.90), open), peat);
    climate[C_SHAFTS] = vec4<f32>(select(0.0, open * clear_day, land), 0.0, h.dust, h.dust * open);
    climate[C_CEILING] = vec4<f32>(vec3<f32>(0.0), wet);
    climate[C_WEATHER] = vec4<f32>(h.snow, h.blizzard, h.gust, 0.0);
    let wall_from = select(vec2<f32>(-1.0, 0.0), normalize(h.wall_from + vec2<f32>(1e-5, 0.0)), dot(h.wall_from, h.wall_from) > 0.1);
    climate[C_WALL] = vec4<f32>(wall_from, h.wall * sky_visible, open * smoothstep(0.3, 0.9, eye_sky));
    let sand_front = climate[C_FRONT];
    if sand_front.x == 1.0 && !volumes {
        // The plain wall of a blizzard in the colour of sand. It hides the land from its edge on.
        let edge = climate[C_FRONT_EDGE];
        let ahead = dot(frame.camera_position.xz - edge.xy, sand_front.yz);
        let seen = saturate((1900.0 - ahead) / 1740.0) * edge.z * edge.w * smoothstep(-sand_front.w, -sand_front.w * 0.7, ahead);
        climate[C_WALL] = vec4<f32>(-sand_front.yz, seen * sky_visible, climate[C_WALL].w);
    }
    climate[C_WALL_COLOR] = vec4<f32>(select(mix(vec3<f32>(0.10, 0.125, 0.19), vec3<f32>(0.42, 0.45, 0.52), h.daylight), dust, sand_front.x == 1.0), 0.0);
    let mapped = mod_is_live() && frame.mods[0].x > 0.5;
    transport(h, local, mapped);
    let blown = climate[C_WIND].zw + mix(h.wind * 2.0, climate[C_SQUALL].xy, h.storm) * frame.delta_time;
    climate[C_WIND] = vec4<f32>(h.wind, blown - floor(blown / 1024.0) * 1024.0);

    // ---- Clouds: every day has its own weather, and a snowfall closes the sky ----
    let today = hash21(vec2<f32>(f32(frame.day_count), 3.0));
    let tomorrow = hash21(vec2<f32>(f32(frame.day_count + 1u), 3.0));
    let calendar = mix(0.26, 0.46, mix(today, tomorrow, smoothstep(0.55, 1.0, frame.day_time)));
    // A night in bed and `time set` move the calendar at once. The clouds take their minute to follow, or all would swell.
    let was = climate[C_FAIR];
    let usual = mix(was.x, calendar, select(ease(24.0), 1.0, was.z <= 0.0));
    // Two minutes from the last drop to a dry sky. A storm is gone long before.
    let rained = max(saturate((local.x + local.y) * 5.0), was.y - frame.delta_time / 120.0);
    // The mod is a few frames late in a new world. Don't let the sky of the calendar melt into the dry one before the eyes.
    let late = was.z < 3.0 && mapped != (climate[C_CLOUD_FROM].w > 0.5);
    climate[C_FAIR] = vec4<f32>(usual, max(rained, 0.0), min(was.z + max(frame.delta_time, 0.001), 60.0), select(0.0, 1.0, late));
    let fair = select(usual, DRY_COVER, mapped);
    let cover = mix(fair * cloud_amount, 1.36, smoothstep(0.0, 0.8, h.clouds));
    if mapped {
        let first = u32(frame.mods[0].x) - 1u;
        // A visible stroke borrows the last row for one upload.
        let end = select(24u, 20u, replaced_strike());
        for (var i = 1u; i < end; i += 1u) {
            let cell = (first + i - 1u) % 4096u;
            climate[C_CELLS + cell / 4u][cell % 4u] = frame.mods[i / 4u][i % 4u] + 1.0;
        }
    }
    climate[C_CLOUDS] = vec4<f32>(CLOUD_FOOT, 344.0, max(cover, select(0.0, 0.01, mapped)), mix(1.0, 0.8, h.clouds));
    // A downpour hides the white clouds that stand beyond it.
    let pouring = select(0.0, local.x, climate[C_FRONT].x >= 2.0);
    let cloud_range = mix(mix(mix(3300.0, 1260.0, h.snow), mix(940.0, 435.0, h.gust), h.blizzard), 520.0, pouring);
    climate[C_CLOUD_SUN] = vec4<f32>(p.cloud_sun, max(1.0 / cloud_range, 0.35 * place.density.x));
    climate[C_CLOUD_FROM] = vec4<f32>(p.cloud_from, select(0.0, 1.0, mapped));
    cloud_history();
    climate[C_CLOUD_SKY] = vec4<f32>(mix(p.top * 0.55 + p.horizon * 0.60, p.cloud_sky, 0.35) * mix(vec3<f32>(1.22, 1.02, 1.16), vec3<f32>(0.92, 0.96, 1.04), h.clouds), mix(0.45, 0.9, h.daylight) * (1.0 - h.clouds) * min(cloud_amount, 1.0) * (1.0 - place.sky.w));
    // Whole tiles in a turn of the game's clock, see clouds.wgsl. Billows rise by one tile a day.
    let carried = -frame.game_time * vec2<f32>(2.0, 1.0) * 2400.0;
    // The palette already dims the light in rain. Keep the local contrast
    // of breaks and storm cores even when the whole horizon is overcast.
    let active_clouds = cloud_quality > 0u && (cloud_amount > 0.0 || cover > 0.0);
    let shade_strength = select(0.0, open * cloud_lighting, active_clouds);
    climate[C_CLOUD_DRIFT] = vec4<f32>(carried, shade_strength, frame.game_time);

    lightning(h, CLOUD_FOOT);
    // ---- Water ----
    climate[C_WAVES] = vec4<f32>(open, open * sea_swell(h), mix(0.036, sea_steepness(h), open), open * smoothstep(0.1, 0.8, h.storm));
    // At dusk the sun still reaches the water while the light source
    // changes to the moon. Work out the two disc strengths once per frame.
    let day = climate[C_SUN_COLOR].w > 0.5;
    let disc = select(climate[C_BELT].w, climate[C_GLOW].w, day);
    let clear_loss = -log(clamp(climate[C_WATER_TINT].rgb, vec3<f32>(0.02), vec3<f32>(0.995))) * 0.5;
    // The water below the ground is still, and clearer than that of a lake.
    let still_loss = clear_loss * mix(1.0, 0.55, max(climate[C_HALLS].z, climate[C_HALLS].w) * wet);
    let loss = mix(still_loss, vec3<f32>(0.26, 0.23, 0.50), climate[C_WATER_TINT].w * wet);
    climate[C_WATER_LOSS] = vec4<f32>(loss, open * saturate(0.03 + disc));
    let sun = climate[C_SUN].xyz;
    let last = climate[C_GLOW].w * open * smoothstep(-0.05, 0.02, sun.y) * (1.0 - risen);
    climate[C_WATER_DUSK] = vec4<f32>(normalize(vec3<f32>(sun.x, max(sun.y, 0.02), sun.z)), last);

    // Keep an emitter's power independent of the light at the viewer.
    // The daylight on each receiving surface controls its contrast.
    let lamps = 1.78;
    climate[C_MATTER] = vec4<f32>(0.0, 0.0, mix(0.16, 0.1 + 0.7 * h.snow, open), 0.0);
    climate[C_DAMP] = vec4<f32>(0.0, 0.0, local.x * open, 0.0);
    climate[C_SURFACE] = vec4<f32>(open, 0.0, ice_cave, mix(mix(mix(1.5, lamps, open), 0.95, halls), 1.35, crystals));
    climate[C_BOUNCE] = vec4<f32>(climate[C_LIGHT].rgb * max(p.light_from.y, 0.0) * mix(0.65, 0.38, clear_air), select(fog.w, p.clear, sky));
}
