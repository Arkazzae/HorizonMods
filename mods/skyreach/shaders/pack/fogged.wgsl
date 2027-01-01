// Air between the camera and a surface. Clouds in front of the land use the final depth in post/veil.wgsl.
override cloud_quality: u32 = 2u;

// How far the air of a room reaches when the eye looks out of it. Behind a door it is as clear as the weather.
const ROOM_AIR: f32 = 16.0;
// How much of the last surface the air hides.
var<private> hidden_by_air: f32;
// Skylight on the surface itself.
var<private> sky_there: f32 = 1.0;

fn fogged(lit: vec3<f32>, position: vec3<f32>) -> vec3<f32> {
    return fogged_lamp(lit, BLACK, position);
}

const TO_SCREEN: vec2<f32> = vec2<f32>(0.5, -0.5);
const SCATTERED: vec3<f32> = vec3<f32>(0.50, 0.57, 0.62);

// Whether some of the way to `position` lies under the open sky, 0 in a closed hall. Through a door the haze in front of
// the land counts, not the air of the room before it, so the last of four places is enough by itself. It comes first.
fn open_way(position: vec3<f32>, dice: f32) -> f32 {
    let eye = frame.camera_position - cover_corner();
    var open = 0.0;
    for (var i = 3.0; i >= 0.0 && open < 1.0; i -= 1.0) {
        let at = eye + position * ((i + dice) * 0.25);
        let roof = f32(local_sources[cover_index(vec2<i32>(floor(at.xz)))]);
        open += step(roof, max(at.y, 0.0) + 1.0) * select(0.75, 1.0, i == 3.0);
    }
    return min(open, 1.0);
}

// The same for a surface that shines with light of its own.
fn fogged_lamp(lit: vec3<f32>, own: vec3<f32>, position: vec3<f32>) -> vec3<f32> {
    let distance = length(position);
    let direction = position / max(distance, 1e-3);
    var color = lit;
    let medium = frame.eye_in;
    let open = climate[C_TOP].w;
    let access = climate[C_EASED].w;
    let inside = climate[C_FOG].rgb;
    let theirs = frame.fog_color;
    if mist_quality == 0u {
        let shape = mist_layer(position, climate[C_LOW_SHAPE], climate[C_HORIZON].w);
        color = mix(color, climate[C_LOW].rgb, low_mist(position, shape));
    }
    // Terrain ends at the render distance, so the fog closes there whatever the density is.
    let reach = max(length(position.xz), abs(position.y));
    let edge = smoothstep(frame.fog_render.x * 0.9, frame.fog_render.y, reach) * step(1.0, frame.fog_render.y);
    if medium == 1u && frame.dimension == 0 {
        // Use the lake's absorption spectrum for the return path as well.
        // Diffuse light travels farther than the direct beam through the surface.
        let way = distance * fog_scale * (1.0 - 0.45 * frame.night_vision);
        let loss = climate[C_WATER_LOSS].rgb * 0.36 + 0.018;
        let clear = exp(-loss * way);
        // More light reaches a ray looking towards the surface. Keep the
        // far clipping plane the exact colour of the underwater sky pass.
        let up = smoothstep(-0.75, 0.95, direction.y);
        let scatter = inside * (1.0 + (up - 0.48) * 0.86 * access * open);
        let water = mix(scatter, lit, clear) + own * exp(-loss * way * 0.62);
        let engine = engine_fog_only();
        return mix(mix(water, inside, edge), theirs, vanilla_fog(position) * engine);
    }
    let clip = frame.projection * frame.view * vec4<f32>(position, 1.0);
    let pixel = (clip.xy / clip.w * 0.5 + 0.5) * frame.resolution;
    var snow = Falling(0.0, 900.0, distance);
    // Even a dry ray can cross different fog densities. Only a uniform
    // thick_way() makes the distance in the local shower irrelevant.
    let need_path = showers[0] != 0u || climate[C_GRID].w > climate[C_BOUNCE].w;
    if need_path && distance > CURTAINS_FROM * 0.5 && open > 0.0 && medium == 0u {
        snow = falling(frame.camera_position, direction, distance, 8u, moving_noise(pixel));
    }
    var room = 0.0;
    var way_out = open;
    var day_there = 1.0;
    if access < 1.0 {
        // The ceiling of a great cave lies above the map of roofs. Its far walls have no skylight, the land outside does.
        day_there = mix(1.0, smoothstep(0.0, 0.2, sky_there), climate[C_EASED].y * open);
        way_out *= day_there;
        if open > 0.0 && distance > ROOM_AIR { way_out *= open_way(position, moving_noise(pixel)); }
        room = (distance - max(distance - ROOM_AIR, 0.0) * way_out) * fade_out(0.9, 1.0, access);
    }
    let way = thick_way(distance, snow.here, room);
    var amount = max(fog_amount(way, 1.0), edge);
    let wall = climate[C_WALL];
    if wall.z > 0.0 {
        // A blizzard on its way swallows the land on the side that it comes from, further and closer.
        let ahead = dot(position.xz, wall.xy) - mix(1900.0, 160.0, wall.z);
        amount = max(amount, 1.0 - exp(-max(ahead, 0.0) * 0.012));
    }
    // Nearby walls scatter room light. Further away the haze is that of the sky, but not under a roof.
    // Keep the sky gradient at the far clip plane.
    let haze = smoothstep(32.0, 96.0, distance) * (1.0 - open + way_out);
    let outside = max(access, max(edge, haze) * day_there);
    var horizon = mix(inside, sky_gradient(direction), outside);
    if medium == 1u {
        horizon = inside;
    } else if cloud_quality > 0u && open > 0.01 && amount > 0.35 && clip.w > 0.0 {
        // Use the same sky behind the silhouette as the sky pass. At short range
        // only clouds between the camera and the surface belong on the terrain.
        let uv = clip.xy / clip.w * TO_SCREEN + 0.5;
        let sky = textureSampleLevel(cloud_view, noise_sampler, clamp(uv, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0);
        let weight = smoothstep(0.35, 1.0, amount) * smoothstep(40.0, 140.0, distance) * day_there;
        horizon = mix(horizon, horizon * sky.a + sky.rgb, weight);
        // Distant snowfall is in there as well. In a blizzard it would lie over the mountains twice and bring them out of
        // the white as pale shapes.
        snow.depth *= 1.0 - weight * sqrt(climate[C_WEATHER].y);
    }
    // The full horizon radiance belongs at the far clip. Short paths
    // scatter less sky light, especially looking down over the canopy.
    let clear = mix(climate[C_HORIZON].w, climate[C_GRID_BEFORE].w, way_out) * fade_out(0.05, 0.85, amount);
    let scatter = mix(WHITE, SCATTERED, clear);
    color = mix(color, horizon * scatter, amount);
    hidden_by_air = amount;
    if snow.depth > 0.0 {
        let falls_there = curtain(frame.camera_position, direction, snow);
        color = mix(falls_there.light + FLASH * climate[C_FLASH].w * falls_there.flash, color, exp(-snow.depth));
    }

    let engine = engine_fog_only();
    if engine > 0.0 {
        color = mix(color, theirs, vanilla_fog(position) * engine);
    }
    // A lantern shines further through fog than a lit wall. Both fade
    // at the same render distance and share the engine's fog transition.
    let lamp_fog = max(fog_amount(way * 0.62, 1.0), edge);
    // Lava lights up the smoke above it. In the plain grey of a special place it would turn pink on its way to the eye.
    let power = max(max(own.r, own.g), max(own.b, 0.001));
    let lights = climate[C_PLACE_BODY].y * min(power * 4.0, 1.0) * smoothstep(1.0, 0.3, lamp_fog);
    color *= mix(vec3<f32>(1.0), own / power, 0.75 * lights);
    return color + own * (1.0 - lamp_fog) * (1.0 - engine);
}
