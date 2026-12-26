// Clouds with a volume: rays walk through a layer of heaps and collect the light they scatter. A map says where heaps
// stand and how high they grow, noise in three dimensions covers them with billows, finer noise with smaller ones (the
// idea of Schneider's and Vos's talk on the clouds of Horizon Zero Dawn, 2015). Everything is measured in blocks, so the
// distance to a cloud is roughly known and rays cross clear air in long steps. Needs `climate` and `weather_map` in `reads`.
//
// Every length here divides CLOUD_TILE, and in one turn of `frame.game_time` the wind carries the clouds by whole tiles, so
// all players see the same clouds in the same places and nothing jumps.

override cloud_quality: u32 = 2u;

const CLOUD_TILE: f32 = 2400.0;
const CLOUD_REACH: f32 = 5200.0;
// How much light a block of cloud takes away.
const CLOUD_THICK: f32 = 0.13;
// How far billows stick out of a heap, and the small ones out of them.
const BILLOWS: f32 = 30.0;
const PUFFS: f32 = 11.0;
// Whoever stands in a cloud still sees some forty blocks: close to the eye it is this much thinner, and all there from so
// many blocks on.
const CLOUD_NEAR: vec2<f32> = vec2<f32>(0.25, 70.0);
// Whoever stands in a cloud sees no shapes close to the eye, only how bright it is. For so many blocks one look toward the
// light is enough there, and fewer the further away, down to every stride where the cloud has its full density.
const CLOUD_EVEN: f32 = 40.0;
// The share of the map between the edge of a heap and its full height.
const HEAP: f32 = 0.42;

struct Clouds {
    // Light they send here, and the share of what lies behind them that gets through.
    light: vec3<f32>,
    through: f32,
    // Where most of that light comes from, or where the ray came closest to a cloud.
    distance: f32,
    // What lightning adds at its brightest where clouds hide all that lies behind them. Apart from the rest, because it comes
    // and goes at once.
    flash: f32,
}

fn with_flash(seen: Clouds) -> vec3<f32> {
    return seen.light + FLASH * climate[C_FLASH].w * seen.flash * (1.0 - seen.through);
}

struct Heap {
    // How high it stands over the foot of the clouds, in blocks. Below 0 there is none.
    height: f32,
    // What a block of height is worth in distance: little where its side is steep.
    slant: f32,
    // 1 in the middle of a thunderstorm: tall, dense and snowing.
    storm: f32,
    // Blocks to the rim of the anvil, the flat top that spreads out over a storm. Above 0 inside.
    anvil: f32,
}

// The middle of the anvil over the foot of the clouds, and half its thickness.
const ANVIL: f32 = 222.0;
const ANVIL_THICK: f32 = 34.0;

fn heap_over(at: vec2<f32>, weather: vec4<f32>) -> Heap {
    let p = (at + climate[C_CLOUD_DRIFT].xy) / CLOUD_TILE;
    let map = textureSampleLevel(cloud_map, cloud_map_sampler, p, 0.0);
    let inside = (map.r - 1.0 + weather.x) / HEAP;
    let k = 1.0 - saturate(inside);
    // A fair sky has small heaps and towers, a closed one is a layer without holes, and its heaps swell on top.
    let closed = smoothstep(0.7, 1.2, weather.x);
    let dense = smoothstep(0.8, 1.2, weather.x) * smoothstep(0.05, 0.5, weather.z);
    let storm = smoothstep(120.0, 152.0, weather.y) * dense;
    let spread = smoothstep(96.0, 140.0, weather.y) * smoothstep(0.7, 1.1, weather.x);
    let tall = weather.y * (mix(mix(0.60, 1.0, closed), 1.35, map.a) + closed * 0.6 * (map.r - 0.45) + 0.25 * storm);
    // The sides of a heap rise by about 0.004 of the map in a block.
    let steep = tall * 2.0 * k * 0.004 / HEAP;
    return Heap(tall * select(1.0 - k * k, max(inside * 2.0, -1.6), inside < 0.0), inverseSqrt(1.0 + steep * steep),
        storm, select(-1e3, (spread - 0.30) * 260.0 + (map.r - 0.5) * 130.0, spread > 0.02));
}

// Blocks between a point and the surface of the heap without its billows: above 0 inside. `y` is the height over the foot.
fn heap_inside(heap: Heap, y: f32) -> f32 {
    let body = min((heap.height - y) * heap.slant, (y + 12.0 * heap.storm) * 1.6 + BILLOWS * 0.25);
    // The anvil is thickest over the tower, and towards its rim it thins out from below.
    let full = saturate(heap.anvil / 150.0);
    let thick = ANVIL_THICK * mix(0.30, 1.0, full);
    let top = min(heap.anvil * 0.55, thick - abs(y - ANVIL - ANVIL_THICK + thick));
    return max(body, top) - BILLOWS * 0.25;
}

// The same with billows, and how far the billow here sticks out (0 in a crease, 1 on top).
fn cloud_inside(p: vec3<f32>, y: f32, rough: f32, storm: f32, detailed: bool) -> vec2<f32> {
    let drift = climate[C_CLOUD_DRIFT];
    let at = p.xz + drift.xy;
    // Turned by the angle of a 3-4-5 triangle: no row of billows runs along the axes, and the tile still fits.
    let q = vec3<f32>(at.x * 0.8 + at.y * 0.6, y - drift.w * 240.0, at.y * 0.8 - at.x * 0.6);
    let billows = textureSampleLevel(cloud, cloud_sampler, q / 240.0, 0.0).r;
    // Flat below: billows bulge little there, except where a storm hangs down in pouches.
    let rising = smoothstep(-6.0, 30.0, y);
    var inside = rough + (billows - 0.52) * 2.0 * BILLOWS * mix(0.30 + 0.55 * storm, 1.0, rising);
    if detailed && inside > -PUFFS && inside < 40.0 {
        let small = textureSampleLevel(cloud, cloud_sampler, vec3<f32>(at.x, y - drift.w * 288.0, at.y) / 96.0, 0.0).rgb;
        inside += (mix(small.b, small.g, rising) - 0.62) * 2.0 * PUFFS;
    }
    return vec2<f32>(inside, billows);
}

// The share of full density. The surface is soft, softer at the foot, where the cloud frays.
fn cloud_body(inside: f32, y: f32) -> f32 {
    return smoothstep(0.0, mix(18.0, 8.0, saturate(y / 50.0)), inside);
}

// How much cloud lies between a point and the light, in units of optical depth. Low suns shine through the layer
// sideways, so the steps grow fast.
fn toward_light(p: vec3<f32>, light_from: vec3<f32>, steps: u32, dither: f32) -> f32 {
    var depth = 0.0;
    var length_here = 9.0;
    var t = 1.0;
    for (var i = 0u; i < steps; i += 1u) {
        let q = p + light_from * (t + length_here * fract(dither + f32(i) * 0.6180340));
        let y = q.y - climate[C_CLOUDS].x;
        let heap = heap_over(q.xz, weather_over(q.xz));
        let rough = heap_inside(heap, y);
        if rough > -BILLOWS { depth += cloud_body(cloud_inside(q, y, rough, heap.storm, i == 0u).x, y) * length_here; }
        t += length_here;
        length_here *= 2.0;
    }
    return depth * CLOUD_THICK;
}

// Half the length of the channel inside the cloud.
const INSIDE: f32 = 45.0;

// Light of a strike at a point of the cloud. It scatters so often that it comes through a hundred blocks of cloud, but
// billows that stand in its way still show, dark in front of bright ones.
fn from_strike(p: vec3<f32>) -> f32 {
    // The channel goes on upwards inside the cloud and shines all along.
    var way = climate[C_FLASH].xyz - p;
    way.y -= clamp(way.y, -INSIDE, INSIDE);
    let distance = max(length(way), 1.0);
    var depth = 0.0;
    var t = 1.0;
    var length_here = 10.0;
    for (var i = 0u; i < 4u; i += 1u) {
        let part = min(length_here, distance - t);
        if part <= 0.0 { break; }
        let q = p + way / distance * (t + part * 0.5);
        let y = q.y - climate[C_CLOUDS].x;
        let heap = heap_over(q.xz, weather_over(q.xz));
        let rough = heap_inside(heap, y);
        if rough > -BILLOWS { depth += cloud_body(cloud_inside(q, y, rough, heap.storm, i == 0u).x, y) * part; }
        t += part;
        length_here *= 2.3;
    }
    depth *= CLOUD_THICK;
    let near = distance / 115.0;
    let light = (2.0 * exp(-depth * 0.42) + 3.4 * exp(-depth * 0.05)) / (1.0 + near * near);
    // Close to the channel it would burn out and hide every shape.
    return light / (1.0 + light * 0.17);
}

// `origin` in the world, `reach` where the view ends, `steps` at most.
fn clouds(origin: vec3<f32>, direction: vec3<f32>, reach: f32, steps: u32, dither: f32) -> Clouds {
    var seen = Clouds(vec3<f32>(0.0), 1.0, 900.0, 0.0);
    let layer = climate[C_CLOUDS];
    if layer.z <= 0.0 { return seen; }
    let up = select(direction.y, 1e-4, abs(direction.y) < 1e-4);
    let a = (layer.x - mix(6.0, 24.0, climate[C_CLOUD_FROM].w) - origin.y) / up;
    let b = (layer.x + layer.y - origin.y) / up;
    let near = max(min(a, b), 0.0);
    let far = min(max(a, b), min(reach, CLOUD_REACH));
    if far <= near { return seen; }
    seen.distance = near + 60.0;

    let light_from = climate[C_CLOUD_FROM].xyz;
    let sun_light = climate[C_CLOUD_SUN].rgb;
    let sky_light = climate[C_CLOUD_SKY].rgb;
    let cosine = dot(direction, light_from);
    // Light that scattered many times goes deeper and forgets where it came from (Wrenninge, 2013: octaves).
    let phase = vec3<f32>(
        0.55 * forward(cosine, -0.12) + 0.45 * min(forward(cosine, 0.72), 6.0),
        0.60 * forward(cosine, -0.08) + 0.40 * forward(cosine, 0.40),
        0.80 + 0.20 * forward(cosine, 0.20));
    let light_steps = select(4u, 5u, cloud_quality > 2u);
    let least = mix(8.0, 3.0, saturate(f32(steps) / 52.0));
    // Every ray has a stride of its own, or neighbours would find the same surface in stripes.
    let uneven = 0.65 + 0.70 * fract(dither * 61.0);
    var t = near;
    var closest = -1e3;
    var weight = 0.0;
    var where_ = 0.0;
    var first = dither;
    var depth = 0.0;
    var next_look = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        let turn = fract(dither + f32(i) * 0.7548777);
        // Far clouds are small on the screen and need less detail. Rays that graze a cloud for long get longer steps, or they
        // would end in clear air in front of the next one.
        let fine = clamp(t * 0.0085, least, 32.0) * (1.0 + 1.8 * f32(i) / f32(steps));
        if first > 0.0 {
            t += fine * first * 1.5;
            first = 0.0;
        }
        if t >= far { break; }
        let p = origin + direction * t;
        let y = p.y - layer.x;
        let weather = weather_over(p.xz);
        let heap = heap_over(p.xz, weather);
        let rough = heap_inside(heap, y);
        if rough > closest {
            closest = rough;
            seen.distance = t;
        }
        if rough < -BILLOWS {
            t += max(-(rough + BILLOWS) * 0.8, fine) + fine * uneven;
            continue;
        }
        let place = cloud_inside(p, y, rough, heap.storm, true);
        let inside = place.x;
        if inside <= 0.0 {
            t += max(-inside * 0.6, fine * 0.6) * uneven;
            continue;
        }
        let stride = min(fine * select(1.6, 1.0, seen.through > 0.6) * uneven, far - t);
        let body = cloud_body(inside, y);
        if t >= next_look {
            depth = toward_light(p, light_from, light_steps, turn);
            next_look = t + CLOUD_EVEN * (1.0 - saturate(t / CLOUD_NEAR.y));
        }
        let direct = dot(vec3<f32>(0.62 * exp(-depth), 0.30 * exp(-depth * 0.36), 0.14 * exp(-depth * 0.11)), phase);
        // Deep in the heap little of the sky is left, near its foot only what the snow below throws back.
        let h = saturate(y / max(heap.height, 40.0));
        let buried = exp(-max(inside, 0.0) * 0.035);
        let ambient = sky_light * mix(0.55, 1.0, h) * mix(0.62, 1.0, buried) * mix(0.62, 1.20, place.y) + sun_light * 0.07 * (1.0 - h);
        let belly = 1.0 - 0.55 * heap.storm * (1.0 - smoothstep(-10.0, 130.0, y));
        let light = (sun_light * direct + ambient) * mix(1.0, 0.62, weather.z) * belly;
        let kept = exp(-body * CLOUD_THICK * layer.w * stride * mix(CLOUD_NEAR.x, 1.0, saturate(t / CLOUD_NEAR.y)));
        let given = seen.through * (1.0 - kept);
        seen.light += light * given;
        if climate[C_FLASH].w > 0.0 { seen.flash += from_strike(p) * mix(1.6, 0.35, smoothstep(0.2, 0.85, place.y)) * given; }
        where_ += t * given;
        weight += given;
        seen.through *= kept;
        if seen.through < 0.02 {
            seen.through = 0.0;
            break;
        }
        t += stride;
    }
    if weight > 0.0 { seen.distance = where_ / weight; }
    // Clouds sink into the haze like everything far away.
    let haze = 1.0 - exp(-pow(seen.distance * climate[C_CLOUD_SUN].w, 1.6));
    let level = 1.0 - smoothstep(0.0, 0.085, abs(direction.y));
    let edge = max(max(haze, smoothstep(CLOUD_REACH * 0.30, CLOUD_REACH * 0.88, seen.distance)), level * smoothstep(400.0, 1600.0, seen.distance));
    // The feet of all far clouds come to lie in one line over the horizon. Haze takes them little by little from further up.
    let feet = (1.0 - smoothstep(0.0, 0.15, abs(direction.y))) * smoothstep(600.0, 2400.0, seen.distance);
    // A blizzard buries the lowest of them, as it does the land below.
    let buried_in_snow = climate[C_WEATHER].y * (1.0 - smoothstep(0.02, 0.40, abs(direction.y)));
    seen.light = mix(seen.light, calm_gradient(direction) * (1.0 - seen.through), max(max(edge, feet), buried_in_snow));
    if climate[C_FLASH].w > 0.0 {
        // A ray that found little of a thin cloud asks at the place where it came closest, or the grain of the rays would show.
        let cover = 1.0 - seen.through;
        var own = seen.flash / max(cover, 0.001);
        if cover < 0.3 { own = mix(from_strike(origin + direction * seen.distance), own, cover / 0.3); }
        // Haze shines too, but it can't hide lightning altogether, except at the horizon, where the land fades into it.
        seen.flash = own * (1.0 - edge * mix(flash_hidden(), 1.0, level)) + flash_in_air(direction) * edge;
    }
    return seen;
}

// Snow that falls out of the clouds somewhere else and at the edge of the map: grey curtains under them. `reach` is where the
// view ends.
fn curtains(origin: vec3<f32>, direction: vec3<f32>, reach: f32, dither: f32) -> Clouds {
    var far = min(reach, 3600.0);
    // Down to the sea: where the land isn't drawn, the snow still ends somewhere.
    if direction.y < -1e-3 { far = min(far, min(SEA_LEVEL - 20.0 - origin.y, -1.0) / direction.y); }
    let snow = falling(origin, direction, far, 10u, dither);
    if snow.depth <= 0.0 { return Clouds(vec3<f32>(0.0), 1.0, 900.0, 0.0); }
    let through = exp(-snow.depth);
    let hangs = curtain(origin, direction, snow);
    return Clouds(hangs.light * (1.0 - through), through, snow.distance, hangs.flash);
}
