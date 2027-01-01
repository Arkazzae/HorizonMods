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

// How hot the air is here. A heat wave is twice as hot as an ordinary noon, and it reaches savannas too.
fn heated() -> f32 {
    let wave = select(0.0, climate[C_HEAT].x * climate[C_EASED].w * climate[C_SUN_COLOR].w, frame.dimension == 0);
    return max(climate[C_PLACE].z, wave);
}

// How much of the bend the air between the camera and a surface gives: none for the first blocks, all of it behind a lake.
// `slope` is how steeply the view climbs.
fn shimmer(uv: vec2<f32>, distance: f32, slope: f32) -> f32 {
    if frame.dimension == 0 {
        // The air is hot just above the sand, so a view that climbs leaves it.
        return heated() * smoothstep(40.0, 220.0, distance) * exp(-max(slope, 0.0) * min(distance, 300.0) / 30.0);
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
    let usual = !biome_atmosphere && climate[C_HEAT].x <= 0.0;
    if usual || heated() <= 0.01 || frame.eye_in != 0u { return here; }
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

// ---- A heat wave, see `C_HEAT` ----

// How steeply the land falls from a point to what the picture shows some pixels lower.
fn slope_below(uv: vec2<f32>, point: vec3<f32>, pixels: f32) -> f32 {
    let at = uv + vec2<f32>(0.0, pixels / frame.resolution.y);
    let below = view_position(at, max(depth_at(at), 1e-7));
    return abs(below.y - point.y) / max(length(below.xz - point.xz), 0.05);
}

// Over scorching sand light from the sky turns back up before it meets the ground. From afar that is a pool which mirrors
// whatever stands behind it, and it is gone for whoever comes closer, because the angle has to stay flat.
fn mirage(color: vec3<f32>, uv: vec2<f32>, ray: vec3<f32>, point: vec3<f32>) -> vec3<f32> {
    let heat = climate[C_HEAT].x * climate[C_EASED].w * climate[C_SUN_COLOR].w;
    let away = length(point.xz);
    if heat <= 0.02 || ray.y >= -0.002 || away < 18.0 { return color; }
    // Land is seldom as flat as a salt lake, so far away a steeper look at it will do.
    let steep = mix(0.085, 0.21, smoothstep(26.0, 90.0, away));
    let flat_enough = smoothstep(-steep, -steep * 0.55, ray.y) * smoothstep(-0.0015, -0.005, ray.y) * smoothstep(18.0, 44.0, away) * smoothstep(420.0, 240.0, away);
    if flat_enough <= 0.0 { return color; }
    // Only level ground. A little lower in the picture it is much nearer, while a cliff stands as far away as before.
    let level = smoothstep(0.34, 0.16, max(slope_below(uv, point, 2.0), slope_below(uv, point, 7.0)));
    let world = point.xz + frame.camera_position.xz;
    let pools = textureSampleLevel(noise, noise_sampler, world / 190.0, 0.0).r * 0.7 + textureSampleLevel(noise, noise_sampler, world / 61.0, 0.0).g * 0.3;
    let share = heat * flat_enough * level * smoothstep(0.49, 0.62, pools);
    if share <= 0.01 { return color; }
    // The mirrored ray, broken by the moving air. It takes the blue of the sky from above the pale haze, or a pool would
    // have the colour of the sand around it.
    let wave = textureSampleLevel(noise, noise_sampler, vec2<f32>(atan2(ray.z, ray.x) * 0.8, ray.y * 3.2 - frame.time * 0.06), 0.0).g - 0.5;
    let up = normalize(vec3<f32>(ray.x, 0.07 - ray.y * 1.3 + 0.09 * wave, ray.z));
    let clip = frame.projection * frame.view * vec4<f32>(up, 0.0);
    if clip.w <= 0.0 { return color; }
    let there = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
    let seen = picture(vec2<f32>(there.x, max(there.y, 0.01)));
    return mix(color, seen * vec3<f32>(0.88, 0.96, 1.05), share * 0.88 * smoothstep(-0.35, 0.0, there.y));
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

    var seen = picture(uv);
    if climate[C_HEAT].x > 0.0 && frame.eye_in == 0u && frame.dimension == 0 && input.depth > 0.0 {
        seen = mirage(seen, input.uv, horizon_view_direction(uv), view_position(input.uv, input.depth));
    }

    // Fast drops would leave ghosts in the temporal history.
    var color = precipitation(input, seen);
    // Weak on purpose: the game draws a vignette of its own in dark places.
    color *= 1.0 - r2 * 0.045 * vignette;
    return vec4<f32>(max(color, vec3<f32>(0.0)), 1.0);
}
