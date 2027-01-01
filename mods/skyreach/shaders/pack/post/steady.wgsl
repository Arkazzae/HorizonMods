// Temporal smoothing: the world moves by a part of a pixel every frame, and this adds the frames up. Edges get smooth,
// and the grain of shadows, mist and water turns into soft light. Temporal antialiasing as in Karis's talk (2014), with
// the history held inside the spread of colours around the pixel (Salvi, 2016).
//
// The fourth number remembers two things: how far away the pixel was, so that a place a mob has just walked away from
// doesn't keep the mob's colours, and for how many frames it has been gathering, so that a new place settles quickly.
// Both fit into the whole numbers a half float holds exactly: 512 steps of distance, 8 of age.

override cloud_quality: u32 = 2u;

const SKY_AWAY: f32 = 30000.0;
const OLDEST: f32 = 7.0;

fn away(uv: vec2<f32>, depth: f32) -> f32 {
    if depth <= 0.0 { return SKY_AWAY; }
    let eye = frame.projection_inverse * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, depth, 1.0);
    return min(length(eye.xyz / eye.w), SKY_AWAY);
}

fn kept_as(distance: f32, age: f32) -> f32 {
    return clamp(floor(log2(1.0 + distance) * 34.0), 0.0, 511.0) * 8.0 + clamp(floor(age + 0.5), 0.0, OLDEST) - 2048.0;
}
fn kept_away(kept: vec4<f32>) -> vec4<f32> { return exp2((floor((kept + 2048.0) / 8.0) + 0.5) / 34.0) - 1.0; }
fn kept_age(kept: vec4<f32>) -> vec4<f32> { let k = kept + 2048.0; return k - floor(k / 8.0) * 8.0; }

fn squeezed(c: vec3<f32>) -> vec3<f32> { return c / (1.0 + max(c.r, max(c.g, c.b))); }
fn stretched(c: vec3<f32>) -> vec3<f32> { return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.004); }

// The old picture through a Catmull-Rom curve, which keeps it sharp. Nine reads fold into five.
fn remembered(uv: vec2<f32>) -> vec3<f32> {
    let size = frame.resolution;
    let at = uv * size;
    let center = floor(at - 0.5) + 0.5;
    let f = at - center;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let p0 = (center - 1.0) / size;
    let p12 = (center + w2 / w12) / size;
    let p3 = (center + 2.0) / size;
    var sum = textureSampleLevel(steady_previous, linear_sampler, p12, 0.0).rgb * w12.x * w12.y;
    sum += textureSampleLevel(steady_previous, linear_sampler, vec2<f32>(p12.x, p0.y), 0.0).rgb * w12.x * w0.y;
    sum += textureSampleLevel(steady_previous, linear_sampler, vec2<f32>(p0.x, p12.y), 0.0).rgb * w0.x * w12.y;
    sum += textureSampleLevel(steady_previous, linear_sampler, vec2<f32>(p3.x, p12.y), 0.0).rgb * w3.x * w12.y;
    sum += textureSampleLevel(steady_previous, linear_sampler, vec2<f32>(p12.x, p3.y), 0.0).rgb * w12.x * w3.y;
    let weight = w12.x * w12.y + w12.x * w0.y + w0.x * w12.y + w3.x * w12.y + w12.x * w3.y;
    return max(sum / weight, vec3<f32>(0.0));
}

// Clouds leave no depth, yet whoever flies below them sees them slide past. The nearest one around a place in the sky.
fn cloud_near(uv: vec2<f32>) -> f32 {
    let last = vec2<i32>(textureDimensions(cloud_away)) - 1;
    let corner = vec2<i32>(floor(uv * vec2<f32>(last + 1) - 0.5));
    var near = SKY_AWAY;
    for (var i = 0; i < 4; i += 1) {
        let away = textureLoad(cloud_away, clamp(corner + vec2<i32>(i & 1, i >> 1u), vec2<i32>(0), last), 0).r;
        if away > 0.0 { near = min(near, away); }
    }
    return near;
}

fn post(input: PostInput) -> vec4<f32> {
    let now = squeezed(input.color.rgb);
    let distance_now = away(input.uv, textureLoad(scene_depth, vec2<i32>(input.pixel), 0));
    let reset = frame.reset_reasons != 0u || frame.delta_time <= 0.0;
    if reset && !traced_shadows() { return vec4<f32>(input.color.rgb, kept_as(distance_now, 0.0)); }

    // Colours around, and the nearest thing among them: an edge belongs to what stands in front.
    let texel = vec2<i32>(input.pixel);
    let last = vec2<i32>(frame.resolution) - 1;
    var sum = vec3<f32>(0.0);
    var squares = vec3<f32>(0.0);
    var soft = vec3<f32>(0.0);
    var dx = vec3<f32>(0.0);
    var dy = vec3<f32>(0.0);
    var nearest = 0.0;
    var farthest = 1.0;
    var at = vec2<i32>(0);
    for (var i = 0; i < 9; i += 1) {
        let o = vec2<i32>(i % 3 - 1, i / 3 - 1);
        let q = clamp(texel + o, vec2<i32>(0), last);
        let c = squeezed(textureLoad(previous, q, 0).rgb);
        sum += c;
        squares += c * c;
        soft += c * f32((2 - abs(o.x)) * (2 - abs(o.y))) / 16.0;
        dx += f32(o.x) * c;
        dy += f32(o.y) * c;
        let depth = textureLoad(scene_depth, q, 0);
        if depth > nearest { nearest = depth; at = o; }
        farthest = min(farthest, depth);
    }
    let mean = sum / 9.0;
    let spread = sqrt(max(squares / 9.0 - mean * mean, vec3<f32>(0.0)));

    // Where that thing was a frame ago.
    let uv = input.uv + vec2<f32>(at) / frame.resolution;
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - frame.jitter;
    let eye = frame.projection_inverse * vec4<f32>(ndc, max(nearest, 1e-6), 1.0);
    var position = (frame.view_inverse * vec4<f32>(eye.xyz / eye.w, 0.0)).xyz;
    var motion = frame.camera_motion;
    if nearest <= 0.0 {
        let cloud = cloud_near(uv);
        position = normalize(position) * cloud;
        if cloud >= SKY_AWAY { motion = vec3<f32>(0.0); }
    }
    // Reject texture edges too. In a 3 by 3 patch the sum of squared
    // offsets is six per axis. A straight step explains 75% of the
    // local variance, a single bright sample at most 37.5%.
    let variance = dot(spread, spread);
    let trend = (dot(dx, dx) + dot(dy, dy)) / max(54.0 * variance, 1e-8);
    let flatness = smoothstep(0.96, 0.995, farthest / max(nearest, 1e-7)) * (1.0 - smoothstep(0.40, 0.70, trend));
    let before = frame.previous_view_projection * vec4<f32>(position + motion, 1.0);
    let here = frame.projection * frame.view * vec4<f32>(position, 1.0);
    let moved = (before.xy / before.w - here.xy / here.w) * vec2<f32>(0.5, -0.5);
    let old_uv = input.uv + moved;
    if reset || before.w <= 0.0 || any(old_uv <= vec2<f32>(0.0)) || any(old_uv >= vec2<f32>(1.0)) {
        if !traced_shadows() { return vec4<f32>(input.color.rgb, kept_as(distance_now, 0.0)); }
        let first = shadow_sample(now, mean, position, flatness, 0.0);
        return vec4<f32>(stretched(first), kept_as(distance_now, 0.0));
    }

    // The distances around this place now and a frame ago. When they have nothing in common, something else stood here:
    // the old colours go, and the first new picture is softened a little instead.
    let step_in = length(position + motion) - length(position);
    let near_now = away(uv, nearest) + step_in;
    let far_now = away(input.uv, farthest) + step_in;
    var near_then = SKY_AWAY;
    var far_then = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let corner = vec2<f32>(f32(i % 2) * 2.0 - 1.0, f32(i / 2) * 2.0 - 1.0) / frame.resolution;
        let four = kept_away(textureGather(3, steady_previous, linear_sampler, old_uv + corner));
        near_then = min(near_then, min(min(four.x, four.y), min(four.z, four.w)));
        far_then = max(far_then, max(max(four.x, four.y), max(four.z, four.w)));
    }
    if far_then < near_now * 0.95 - 0.15 || near_then > far_now * 1.05 + 0.15 {
        return vec4<f32>(stretched(mix(now, mean, 0.5)), kept_as(distance_now, 0.0));
    }

    var old = squeezed(remembered(old_uv));
    // Whoever climbs into a cloud sees the fog in front of the land thicken, and all of it gets lighter at once. The old
    // colours would be held at the rim of the spread and draw dark lines around every shape: they get lighter as well.
    let fog = 1.0 - textureSampleLevel(veil, linear_sampler, input.uv, 0.0).a;
    if cloud_quality > 0u && fog > 0.0 {
        var around = vec3<f32>(0.0);
        for (var i = 0; i < 4; i += 1) {
            let corner = vec2<f32>(f32(i % 2) - 0.5, f32(i / 2) - 0.5) / frame.resolution;
            around += squeezed(textureSampleLevel(steady_previous, linear_sampler, old_uv + corner, 0.0).rgb) * 0.25;
        }
        let lighter = soft - around;
        old += lighter * smoothstep(0.5, 1.0, length(lighter) / (length(spread) + 0.03)) * saturate(fog * 60.0);
    }
    let speed = length(moved * frame.resolution);
    // When a coarse cell resolves into individual blocks, a uniform patch
    // can change tint all at once. Allow a short transition on the same
    // surface only. One stored log-depth bin spans roughly two percent.
    let drift = max(abs(near_now - near_then), abs(far_now - far_then)) / max(near_now, 1.0);
    let stable = flatness * (1.0 - smoothstep(0.012, 0.035, drift))
        * (1.0 - smoothstep(1.0, 7.0, speed));
    // Small render distances put the actual mesh handoff much closer
    // than 135 blocks. Keep disocclusions and silhouettes rejected above.
    let seam = detail_blend(position) * smoothstep(30.0, 60.0, distance_now);
    let distant = max(seam, smoothstep(60.0, 135.0, distance_now)) * (1.0 - smoothstep(2200.0, 2700.0, distance_now));
    // A blizzard hides such cells, and each gust makes the whole of the land lighter or darker. With any slack, slopes would
    // lag behind their own edges and ridges stand out as bright lines. Lightning does the same within a single frame.
    let flash = abs(climate[C_FLASH].w - climate[C_BOLT].w);
    let calm = (1.0 - min(local_weather().y, local_storm())) * (1.0 - smoothstep(0.0, 0.01, flash));
    let slack = 0.045 * distant * stable * calm * (1.0 - smoothstep(0.075, 0.16, length(old - mean)));
    let window = spread * 1.25 + vec3<f32>(slack);
    let held = clamp(old, mean - window, mean + window);
    let ages = kept_age(textureGather(3, steady_previous, linear_sampler, old_uv));
    var age = min(min(ages.x, ages.y), min(ages.z, ages.w));
    // Old colours that don't fit any more make the place young again.
    let misfit = abs(old - held);
    age = min(age, mix(OLDEST, 1.0, smoothstep(0.04, 0.16, max(misfit.r, max(misfit.g, misfit.b)))));
    // The faster the picture moves, the less of the old one is worth keeping.
    var fresh = max(mix(0.07, 0.16, saturate(speed / 24.0)), select(1.0 / (age + 2.0), 0.0, age > OLDEST - 0.5));
    // The sea moves by itself, and nothing tells how far. A long memory would smooth its ripples away.
    if frame.min_y < -1000 && abs(position.y + frame.camera_position.y - SEA_LEVEL + 0.1) < 0.6 { fresh = max(fresh, 0.22); }
    let current = shadow_sample(now, mean, position, flatness, age + 1.0);
    return vec4<f32>(stretched(mix(held, current, fresh)), kept_as(distance_now, age + 1.0));
}
