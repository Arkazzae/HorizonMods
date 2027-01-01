// Underwater distortion, hot air and vignette.
override underwater_waves: f32 = 1.0;
override vignette: f32 = 1.0;
override biome_atmosphere: bool = true;

fn picture(uv: vec2<f32>) -> vec3<f32> {
    // Mirrored at the edges, so a shifted picture never smears its last row.
    let inside = 1.0 - abs(1.0 - abs(uv));
    return textureSampleLevel(previous, linear_sampler, inside, 0.0).rgb;
}

// ---- Hot air over lava (hot_air.wgsl) and over the noon sand of a desert. It bends light that comes from behind it, so the
// far side of a lava lake wavers. ----

// How much of the bend the air between the camera and a surface gives: none for the first blocks, all of it behind a lake.
// `slope` is how steeply the view climbs.
fn shimmer(uv: vec2<f32>, distance: f32, slope: f32) -> f32 {
    if frame.dimension == 0 {
        // The air is hot just above the sand, so a view that climbs leaves it.
        return climate[C_PLACE].z * smoothstep(40.0, 220.0, distance) * exp(-max(slope, 0.0) * min(distance, 300.0) / 30.0);
    }
    let crossed = textureSampleLevel(hot_air, linear_sampler, uv, 0.0);
    var lava = mix(crossed.z, crossed.w, saturate((distance - 60.0) / 70.0));
    if distance < 12.0 {
        lava = crossed.x * distance / 12.0;
    } else if distance < 28.0 {
        lava = mix(crossed.x, crossed.y, (distance - 12.0) / 16.0);
    } else if distance < 60.0 {
        lava = mix(crossed.y, crossed.z, (distance - 28.0) / 32.0);
    }
    let amount = 0.30 * smoothstep(12.0, 110.0, distance) + 1.0 - exp(-lava / 16.0);
    return climate[C_PLACE].z * smoothstep(5.0, 18.0, distance) * min(amount, 1.0);
}

// The nearest surface around a place in the picture, so that not even the smoothed edge of a near block gets dragged along.
fn nearest_at(uv: vec2<f32>) -> f32 {
    let px = 1.5 / frame.resolution;
    let side = vec2<f32>(px.x, -px.y);
    let depth = max(max(depth_at(uv + px), depth_at(uv - px)), max(depth_at(uv + side), depth_at(uv - side)));
    return length(view_position(uv, max(depth, 1e-5)));
}

fn strand(at: vec2<f32>, lift: f32, grain: f32) -> vec2<f32> {
    // Two sizes that rise at speeds of their own, so no shape comes back. Only the smooth part of the noise: finer grain would
    // fray the edges behind the air instead of bending them.
    let place = vec2<f32>(at.x, at.y - lift);
    let across = textureSampleLevel(noise, noise_sampler, place * 2.5, 0.0).r;
    let along = textureSampleLevel(noise, noise_sampler, place * 2.5 + vec2<f32>(0.37, 0.61), 0.0).r;
    let fine = textureSampleLevel(noise, noise_sampler, vec2<f32>(at.x * 4.0 + 0.31 + 0.12 * across, at.y * 4.0 - lift * 6.0), 0.0).r;
    return vec2<f32>(across, along) - 0.5 + grain * vec2<f32>(fine - 0.5, 0.5 - fine);
}

// Strands hang like curtains `away` blocks from the camera. Each of them is drawn out along the axis that the camera looks
// along, so they stay in place in the world when it turns and pass by slowly when it walks.
fn curtains(direction: vec3<f32>, away: f32, wide: f32, tall: f32, rise: f32, grain: f32) -> vec2<f32> {
    // All sizes divide 840 blocks, which keeps the numbers small far from the middle of the world.
    let home = vec3<f32>(((frame.camera_block % 840) + 840) % 840) + frame.camera_fraction;
    let p = home + direction * away;
    let share = direction * direction;
    let lift = 2.0 * fract(0.5 * frame.time * rise / tall); // Two rounds, because strand() repeats after two fifths of one.
    var sum = vec2<f32>(0.0);
    for (var axis = 0; axis < 3; axis += 1) {
        if share[axis] < 0.02 { continue; }
        let at = select(vec2<f32>(select(p.z / wide + 0.37, p.x / wide, axis == 2), p.y / tall), p.xz / wide, axis == 1);
        sum += share[axis] * strand(at, lift, grain);
    }
    return sum / length(share);
}

// The widest bend, as a share of the distance to what lies behind.
const HOT_BEND: f32 = 0.0125;

// Where the light of this pixel comes from.
fn through_hot_air(here: vec2<f32>, depth: f32) -> vec2<f32> {
    if !biome_atmosphere || climate[C_PLACE].z <= 0.01 || frame.eye_in != 0u { return here; }
    let offset = view_position(here, max(depth, 1e-5));
    let distance = length(offset);
    let slope = offset.y / distance;
    let amount = shimmer(here, distance, slope);
    if amount <= 0.01 { return here; }
    let direction = offset / distance;
    let near = curtains(direction, 16.0, 4.0, 10.0, 0.55, 0.35);
    let far = curtains(direction, 52.0, 14.0, 30.0, 1.6, 0.10);
    let bend = mix(near, far, 0.75 * smoothstep(26.0, 80.0, distance)) * HOT_BEND * amount
        * 0.5 * vec2<f32>(frame.projection[0][0], frame.projection[1][1]);
    // A nearer block bends less or not at all. It keeps its place and is not dragged over what lies behind it.
    let met = min(nearest_at(here + bend), distance);
    let there = here + bend * saturate(shimmer(here + bend, met, slope) / amount);
    return select(there, here, nearest_at(there) < 0.6 * met);
}

fn post(input: PostInput) -> vec4<f32> {
    let aspect = frame.resolution.x / frame.resolution.y;
    let from_center = input.uv * 2.0 - 1.0;
    let r2 = dot(from_center, from_center);
    let t = frame.time;
    var uv = input.uv;

    let wet = climate[C_CEILING].w * underwater_waves;
    if wet > 0.0 {
        // Keep nearby edges still. Surface waves already refract the sky.
        let far = select(1.0, smoothstep(1.0, 14.0, length(view_position(uv, max(input.depth, 1e-6)))), input.depth > 0.0);
        let drift = vec2<f32>(sin(uv.y * 8.0 + t * 0.74), cos(uv.x * 6.0 + t * 0.58));
        uv += drift * vec2<f32>(1.0 / aspect, 1.0) * (0.00058 * wet * far);
    }
    uv = through_hot_air(uv, input.depth);

    // Fast drops would leave ghosts in the temporal history.
    var color = precipitation(input, picture(uv));
    // Weak on purpose: the game draws a vignette of its own in dark places.
    color *= 1.0 - r2 * 0.045 * vignette;
    return vec4<f32>(max(color, vec3<f32>(0.0)), 1.0);
}
