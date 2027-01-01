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
const BILLOWS: f32 = 37.0;
const PUFFS: f32 = 13.0;
// Whoever stands in a cloud still sees some forty blocks: close to the eye it is this much thinner, and all there from so
// many blocks on.
const CLOUD_NEAR: vec2<f32> = vec2<f32>(0.25, 70.0);
// Whoever stands in a cloud sees no shapes close to the eye, only how bright it is. For so many blocks one look toward the
// light is enough there, and fewer the further away, down to every stride where the cloud has its full density.
const CLOUD_EVEN: f32 = 40.0;
// The share of the map between the edge of a heap and its full height.
const HEAP: f32 = 0.49;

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
    // The local condensation level rises in gaps between updrafts.
    base: f32,
    // What a block of height is worth in distance: little where its side is steep.
    slant: f32,
    // 1 in the middle of a thunderstorm: tall, dense and snowing.
    storm: f32,
    // Blocks to the rim of the anvil, the flat top that spreads out over a storm. Above 0 inside.
    anvil: f32,
    // Small-scale relief and half thickness of the upper lens.
    relief: f32,
    cap: f32,
}

// The middle of the anvil over the foot of the clouds, and half its thickness.
const ANVIL: f32 = 254.0;
const ANVIL_THICK: f32 = 38.0;

override experimental_clouds: bool = false;
override cloud_form: u32 = 0u;

// The original single cloud map, with a flat base and gradual growth
// into a storm. A saved experimental shape cannot affect this path.
fn classic_heap(map: vec4<f32>, weather: vec4<f32>) -> Heap {
    let inside = (map.r - 1.0 + weather.x) / HEAP;
    let k = 1.0 - saturate(inside);
    let closed = smoothstep(0.7, 1.2, weather.x);
    let dense = smoothstep(0.8, 1.2, weather.x) * smoothstep(0.05, 0.5, weather.z);
    let storm = max(climate[C_SQUALL].w, smoothstep(120.0, 152.0, weather.y) * dense);
    let spread = smoothstep(96.0, 140.0, weather.y) * smoothstep(0.7, 1.1, weather.x);
    let tall = weather.y * (mix(mix(0.60, 1.0, closed), 1.35, map.a) + closed * 0.6 * (map.r - 0.45) + 0.25 * storm);
    let steep = tall * 2.0 * k * 0.004 / HEAP;
    let height = tall * select(1.0 - k * k, max(inside * 2.0, -1.6), inside < 0.0);
    let anvil = select(-1e3, (spread - 0.30) * 260.0 + (map.r - 0.5) * 130.0, spread > 0.02);
    return Heap(height, -12.0 * storm, inverseSqrt(1.0 + steep * steep), storm, anvil, 1.0, -160.0);
}

// Use the same weights in the view, reflections and both shadow passes.
// Blend shapes, never the numerical IDs of cloud types.
struct Form {
    sheet: f32,
    streets: f32,
    flock: f32,
    lens: f32,
    thunder: f32,
}

fn formation(weather: vec4<f32>, bank: f32) -> Form {
    if cloud_form != 0u {
        // Cumulus (3) is the default volume with all five weights zero.
        return Form(f32(cloud_form == 1u), f32(cloud_form == 2u), f32(cloud_form == 4u),
            f32(cloud_form == 5u), f32(cloud_form == 6u));
    }
    let growth = saturate(weather.w - 1.0);
    let shower = smoothstep(0.08, 0.85, weather.z);
    let thunder = max(climate[C_SQUALL].w, shower * smoothstep(0.73, 1.0, growth));
    let stable = (1.0 - smoothstep(0.27, 0.49, growth)) * (1.0 - thunder);
    let high = (1.0 - smoothstep(0.28, 0.74, weather.x)) * smoothstep(0.30, 0.66, bank);
    let waves = smoothstep(0.62, 0.83, bank) * (1.0 - smoothstep(0.09, 0.27, growth));
    let low = stable * (1.0 - high);
    let layer = low * (1.0 - smoothstep(0.075, 0.25, growth));
    return Form(layer, low - layer, stable * high * (1.0 - waves), stable * high * waves, thunder);
}

fn heap_over(at: vec2<f32>, weather: vec4<f32>) -> Heap {
    if cloud_amount <= 0.0 && weather.x <= 0.0 {
        return Heap(-300.0, 0.0, 1.0, 0.0, -1000.0, 0.0, -300.0);
    }
    let p = (at + climate[C_CLOUD_DRIFT].xy) / CLOUD_TILE;
    var cells = vec2<f32>(0.5);
    if experimental_clouds {
        cells = textureSampleLevel(cloud_map, cloud_map_sampler, p * 3.0 + 0.37, 0.0).ra;
    }
    let map = textureSampleLevel(cloud_map, cloud_map_sampler, p + 0.034 * (cells - 0.5), 0.0);
    if !experimental_clouds { return classic_heap(map, weather); }
    let form = formation(weather, map.a);
    let wind = vec2<f32>(2.0 * p.x + p.y, 2.0 * p.y - p.x);
    var ridges = map.r + (cells.x - 0.5) * 0.17;
    // Long broken streets follow the wind. The higher flock has much
    // smaller, nearly round cells separated by clear air.
    if form.streets + form.flock > 0.0 {
        // Distort the rows with both scales of the bank instead of adding
        // texture fetches to each lighting and reflection ray.
        let rows = wind * vec2<f32>(16.0, 13.0) + map.ar * 1.35 + cells * 0.73;
        let bands = cos(rows * (2.0 * PI));
        let roll = cos((wind.y * 10.0 + map.a + 0.22 * cells.y) * (2.0 * PI));
        let streets = 0.46 + 0.35 * roll + 0.34 * (cells.x - 0.5);
        let flock = 0.49 + 0.22 * (bands.x + bands.y) + 0.39 * (cells.x - 0.5);
        ridges += (streets - ridges) * form.streets * 0.84 + (flock - ridges) * form.flock * 0.90;
    }
    let fair = smoothstep(0.0, 0.25, weather.x) * (1.0 - smoothstep(0.30, 0.81, weather.x));
    let cover = weather.x + 0.15 * fair;
    let deck = form.sheet * 0.53 + form.streets * 0.26 + form.flock * 0.19;
    let inside = (ridges - 1.0 + cover + deck * saturate(cloud_amount)) / HEAP;
    let k = 1.0 - saturate(inside);
    let closed = smoothstep(0.7, 1.2, weather.x);
    let updraft = smoothstep(0.27, 0.79, map.a * 0.60 + cells.x * 0.40);
    let storm = form.thunder * (0.48 + 0.52 * updraft);
    let growth = select(saturate(weather.w - 1.0), 0.5, cloud_form != 0u);
    let rise = weather.y * (0.62 + 0.50 * growth + updraft * 1.08 + closed * 0.55 * map.r) + 193.0 * storm;
    let tall = min(rise, 212.0) + 92.0 * (1.0 - exp(-max(rise - 212.0, 0.0) / 92.0));
    let foot = (1.0 - cells.x) * (9.0 + 25.0 * closed) + 4.0 - storm * (9.0 + 7.0 * map.r);
    let low = form.sheet + form.streets;
    var base = foot * (1.0 - low - form.flock) + (5.0 + 9.0 * map.r) * low + (116.0 + 18.0 * map.a) * form.flock;
    let thickness = (tall - foot) * (1.0 - low - form.flock) + (32.0 + 12.0 * map.a) * form.sheet
        + (49.0 + 24.0 * cells.x) * form.streets + (33.0 + 19.0 * map.r) * form.flock;
    let steep = thickness * 2.0 * k * (0.0056 + 0.011 * form.streets + 0.015 * form.flock) / HEAP;
    var slant = inverseSqrt(1.0 + steep * steep);
    var height = base + thickness * select(1.0 - k * k, max(inside * 2.0, -1.6), inside < 0.0);
    // A lens is a smooth cap over a standing wave. The smaller second
    // deck dies out before the edge of the first, leaving a clear gap.
    var cap = -160.0;
    if form.lens > 0.0 {
        let bend = sin(wind.yx * (2.0 * PI) + vec2<f32>(0.6, 2.1));
        let wave = wind * vec2<f32>(2.0, 1.0) + 0.12 * bend + 0.04 * (map.ar - 0.5);
        let q = (fract(wave) - 0.5) * vec2<f32>(3.0, 2.65);
        let crown = 26.0 * (1.0 - dot(q, q)) + 12.0 * (cloud_amount - 1.0) + 17.0 * (map.a - 0.5);
        let altitude = 125.0 + 13.0 * bend.x + 19.0 * (map.a - 0.5);
        base = mix(base, altitude - crown, form.lens);
        height = mix(height, altitude + crown, form.lens);
        slant = mix(slant, 1.0, form.lens);
        cap = mix(-42.0, crown - 11.0 + 14.0 * (map.a - 0.5), form.lens);
    }
    let relief = 1.0 - 0.71 * form.sheet - 0.32 * form.streets - 0.55 * form.flock - 0.93 * form.lens;
    let anvil = (ridges + 0.28 * cover + 0.25 * map.a - 0.80) * 248.0 - (1.0 - form.thunder) * 660.0;
    return Heap(height, base, slant, storm, anvil, relief, cap);
}

// Blocks between a point and the surface of the heap without its billows: above 0 inside. `y` is the height over the foot.
fn heap_inside(heap: Heap, y: f32) -> f32 {
    // Taper the underside of an updraft into the flat condensation layer.
    let shoulder = (1.0 - heap.slant) * (1.0 - smoothstep(heap.base, heap.base + 47.0, y));
    let side = (heap.height - y) * heap.slant - select(0.0, 18.0 * shoulder, experimental_clouds);
    let body = min(side, (y - heap.base) * 1.6 + BILLOWS * 0.25);
    // The anvil is thickest over the tower, and towards its rim it thins out from below.
    let full = saturate(heap.anvil / 150.0);
    let thick = ANVIL_THICK * mix(0.30, 1.0, full);
    let top = min(heap.anvil * 0.55, thick - abs(y - ANVIL - ANVIL_THICK + thick));
    let cap = heap.cap - abs(y - 0.5 * (heap.base + heap.height) - 64.0);
    return max(max(body, top), cap) - BILLOWS * 0.25 * heap.relief;
}

// Share the fine detail sampler between the two profiles. The ray-traced
// material stage has a fixed limit on the number of texture instructions.
fn puff_detail(at: vec2<f32>, y: f32, drift: f32, warp: vec3<f32>, rising: f32) -> f32 {
    let uv = (vec3<f32>(at.x, y - drift * 288.0, at.y) + warp) / 96.0;
    let small = textureSampleLevel(cloud, cloud_sampler, uv, 0.0).gb;
    return mix(small.y, small.x, rising);
}

// The same with billows, and how far the billow here sticks out (0 in a crease, 1 on top).
fn cloud_inside(p: vec3<f32>, y: f32, rough: f32, heap: Heap, detailed: bool) -> vec2<f32> {
    let storm = heap.storm;
    let drift = climate[C_CLOUD_DRIFT];
    let shear = select(0.0, max(0.0, y) * (0.34 + 0.28 * storm), experimental_clouds);
    let at = p.xz + drift.xy - vec2<f32>(1.0, 0.5) * shear;
    // Turned by the angle of a 3-4-5 triangle: no row of billows runs along the axes, and the tile still fits.
    let q = vec3<f32>(at.x * 0.8 + at.y * 0.6, y - drift.w * 240.0, at.y * 0.8 - at.x * 0.6);
    let rolls = textureSampleLevel(cloud, cloud_sampler, q / 240.0, 0.0).rgb;
    if !experimental_clouds {
        let rising = smoothstep(-6.0, 30.0, y);
        var inside = rough + (rolls.r - 0.52) * 60.0 * mix(0.30 + 0.55 * storm, 1.0, rising);
        if detailed && inside > -11.0 && inside < 40.0 {
            inside += (puff_detail(at, y, drift.w, vec3<f32>(0.0), rising) - 0.62) * 22.0;
        }
        return vec2<f32>(inside, rolls.r);
    }
    // Ragged low clouds under the storm grade into softer, rounder towers.
    let rising = smoothstep(0.0, 56.0, y);
    let billows = mix(rolls.b, rolls.r, 0.52 + rising * 0.48);
    let relief = mix(0.54 + 0.38 * storm, 1.0, rising);
    var inside = rough + (billows - 0.58) * 2.0 * BILLOWS * relief * heap.relief;
    if detailed && inside > -PUFFS && inside < 40.0 {
        let warp = (rolls.gbr - 0.6) * 14.0;
        let curl = puff_detail(at, y, drift.w, warp, rising);
        inside += (curl - 0.60) * 2.0 * PUFFS * heap.relief;
        if cloud_quality > 1u && abs(inside) < 14.0 {
            let fringe = textureSampleLevel(cloud, cloud_sampler, (q + warp) / 48.0, 0.0).g;
            inside += (fringe - 0.64) * (7.0 + 3.0 * storm) * heap.relief;
        }
        return vec2<f32>(inside, mix(0.62, mix(billows, curl, 0.26), heap.relief));
    }
    return vec2<f32>(inside, mix(0.62, billows, heap.relief));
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
        if rough > -BILLOWS { depth += cloud_body(cloud_inside(q, y, rough, heap, i == 0u).x, y) * length_here; }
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
        if rough > -BILLOWS { depth += cloud_body(cloud_inside(q, y, rough, heap, i == 0u).x, y) * part; }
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
    let a = (cloud_floor() - origin.y) / up;
    let b = (layer.x + layer.y - origin.y) / up;
    let near = max(min(a, b), 0.0);
    let far = min(max(a, b), min(reach, CLOUD_REACH));
    if far <= near { return seen; }
    seen.distance = near + 60.0;

    let light_from = climate[C_CLOUD_FROM].xyz;
    let sun_light = climate[C_CLOUD_SUN].rgb;
    let sky_light = climate[C_CLOUD_SKY].rgb;
    let cosine = dot(direction, light_from);
    let rim = pow(saturate(cosine), 16.0);
    let bounce = mix(vec3<f32>(0.62, 0.75, 1.0), vec3<f32>(1.0), smoothstep(0.0, 0.65, light_from.y));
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
        let place = cloud_inside(p, y, rough, heap, true);
        let inside = place.x;
        if inside <= 0.0 {
            t += max(-inside * 0.6, fine * 0.6) * uneven;
            continue;
        }
        let stride = min(fine * select(1.6, 1.0, seen.through > 0.6) * uneven, far - t);
        let body = cloud_body(inside, y);
        if t >= next_look {
            depth = toward_light(p, light_from, light_steps, mix(0.25, turn, saturate(t / CLOUD_NEAR.y)));
            if t < CLOUD_EVEN {
                // This one look lights all of the fog around the eye. A place left to chance would show as grain, so take the
                // mean of two fixed ones.
                let other = toward_light(p, light_from, light_steps, mix(0.75, turn, saturate(t / CLOUD_NEAR.y)));
                depth = -log(0.5 * (exp(-depth) + exp(-other)));
            }
            next_look = t + CLOUD_EVEN * (1.0 - saturate(t / CLOUD_NEAR.y));
        }
        let direct = dot(vec3<f32>(0.62 * exp(-depth), 0.30 * exp(-depth * 0.36), 0.14 * exp(-depth * 0.11)), phase);
        // Thin, sunward rims scatter forward. The lower lobes catch cool
        // skylight from the sides even when the tower hides the sun.
        let h = saturate((y - heap.base) / max(heap.height - heap.base, 40.0));
        let shell = exp(-inside * 0.067);
        let silver = rim * shell * exp(-depth * 0.48);
        let overhead = smoothstep(24.0, 216.0, heap.height - y);
        let relief = smoothstep(0.29, 0.91, place.y);
        let exposed_side = mix(0.46, 1.34, relief) * (0.66 + 0.50 * shell);
        let ambient = sky_light * mix(bounce, vec3<f32>(1.0), h) * exposed_side
            * mix(0.61, 1.12, h) * (1.0 - 0.39 * overhead);
        let belly = 1.0 - 0.48 * heap.storm * overhead;
        let light = (sun_light * (direct + 1.35 * silver + 0.038) + ambient) * mix(1.0, 0.72, weather.z) * belly;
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
    // A blizzard buries the lowest of them, as it does the land below. Whoever is up in them has it under his feet.
    let buried_in_snow = climate[C_WEATHER].y * (1.0 - up_in_clouds()) * (1.0 - smoothstep(0.02, 0.15 + 0.15 * climate[C_WEATHER].z, abs(direction.y)));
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
