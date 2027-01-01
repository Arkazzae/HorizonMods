// Weather of warm lands for the game without a shader pack: walls of sand and rain, a heat wave, the fog of a jungle.
// Places are blocks relative to the camera, colours are linear. `plain.rs` fills the rows of `air`:
// 0: kind of the front (1 sand, 2 downpour, 3 cyclone), its way, how deep it is
// 1: its edge, or the middle of a cyclone; how far it has risen; how much of it this land gets
// 2: heat wave, steam, morning fog, blocks before the eye that a roof keeps free
// 3: seconds since it set out, sand around the player, how red it is, where the land ends in the game's fog
// 4: where the light comes from, how bright the day is
// 5: colour of the horizon, height of the ground
// 6: height of the sea, place of the camera in the world, seconds
// 7: how hard it rains on the player

const SAND_TOP: f32 = 250.0;
const RAIN_TOP: f32 = 330.0;
const CLOUD_BASE: f32 = 118.0;
const CYCLONE: f32 = 760.0;
const EYE: f32 = 108.0;
// The share of what is behind it at which a wall counts as solid.
const SOLID: f32 = 0.07;

fn hashed(c: vec3<i32>) -> f32 {
    let v = bitcast<vec3<u32>>(c) * vec3<u32>(1597334677u, 3812015801u, 2798796415u);
    let h = (v.x ^ v.y ^ v.z) * 1597334677u;
    return f32((h ^ (h >> 15u)) & 65535u) / 65535.0;
}

fn lattice(p: vec3<f32>) -> f32 {
    let base = floor(p);
    let c = vec3<i32>(base);
    let f = p - base;
    let u = f * f * (3.0 - 2.0 * f);
    let low = mix(
        mix(hashed(c), hashed(c + vec3<i32>(1, 0, 0)), u.x),
        mix(hashed(c + vec3<i32>(0, 1, 0)), hashed(c + vec3<i32>(1, 1, 0)), u.x), u.y);
    let high = mix(
        mix(hashed(c + vec3<i32>(0, 0, 1)), hashed(c + vec3<i32>(1, 0, 1)), u.x),
        mix(hashed(c + vec3<i32>(0, 1, 1)), hashed(c + vec3<i32>(1, 1, 1)), u.x), u.y);
    return mix(low, high, u.z);
}

// Round lobes with sharp creases between them, from -0.36 to 0.64.
fn lobes(p: vec3<f32>) -> f32 {
    return abs(lattice(p) * 2.0 - 1.0) - 0.36;
}

// Blocks along the way of the front (negative behind its edge), beside it, and over the sea.
fn place(p: vec3<f32>) -> vec3<f32> {
    let way = air[0].yz;
    let q = p.xz - air[1].xy;
    let y = p.y - air[6].x;
    if air[0].x > 2.5 {
        // A ring around the eye.
        let away = length(q);
        return vec3<f32>(max(away - CYCLONE, EYE - away), atan2(q.y, q.x) * 240.0, y);
    }
    return vec3<f32>(dot(q, way), dot(q, vec2<f32>(-way.y, way.x)), y);
}

// How deep a place lies in the wall of sand, negative outside.
fn sand_depth(p: vec3<f32>, fine: bool) -> f32 {
    let at = place(p);
    let s = at.x;
    let side = at.y;
    let y = at.z;
    let t = air[3].x;
    // Far behind the face and well below the roof no lobe matters.
    let sure = min(-s - 42.0, 60.0 - y) - 42.0;
    if sure > 16.0 { return sure; }
    let lobe = vec3<f32>(side + 0.37 * y, y - 0.31 * s, s + 0.43 * side);
    var bulge = lobes((lobe - vec3<f32>(0.0, 5.0, 2.0) * t) / 74.0) * 78.0
        + lobes((lobe.zxy - vec3<f32>(1.5, 0.0, 7.5) * t) / 29.0) * 27.0;
    if fine { bulge += lobes((lobe.yzx - vec3<f32>(9.0, 2.0, 0.0) * t) / 10.0) * 9.0; }
    let free = mix(0.22, 1.0, smoothstep(0.0, 64.0, y));
    let rise = clamp(y / 120.0, 0.0, 1.0);
    let lean = 26.0 * sin(rise * 3.14159) - 30.0 * rise * rise;
    let face = lean - 6.0 - s + bulge * free;
    let height = (104.0 + 46.0 * sin(side * 0.0049 + 1.3) * sin(side * 0.0021)) * mix(0.3, 1.0, air[1].z) + min(-s, 260.0) * 0.12;
    let roof = height - y + bulge * 0.85;
    return min(face, roof) - 9.0 * exp(-abs(face - roof) / 22.0);
}

// Small billows, which one sees only from near: light on their backs, dark in the creases between them.
fn billows(p: vec3<f32>, at: f32) -> f32 {
    let here = place(p);
    let t = air[3].x;
    let q = vec3<f32>(here.y + 0.37 * here.z, here.z - 0.31 * here.x, here.x + 0.43 * here.y);
    var small = lobes((q.yzx - vec3<f32>(9.0, 2.0, 0.0) * t) / 10.0);
    if at < 130.0 { small += lobes((q.zxy - vec3<f32>(3.0, 1.0, 9.0) * t) / 4.3) * 0.6 * smoothstep(130.0, 60.0, at); }
    return small * smoothstep(420.0, 170.0, at);
}

// Towers of cloud (x, negative outside) and the rain below them (y, how thick it falls).
fn rain_depth(p: vec3<f32>) -> vec2<f32> {
    let at = place(p);
    let s = at.x;
    let y = at.z;
    let t = air[3].x;
    let rear = s + air[0].w;
    var base = CLOUD_BASE;
    var tall = 92.0 * mix(0.35, 1.0, air[1].z);
    if air[0].x > 2.5 {
        // Around the eye the cloud itself stands down to the ground.
        base = mix(6.0, CLOUD_BASE, smoothstep(EYE + 15.0, EYE + 130.0, length(p.xz - air[1].xy)));
        tall = 120.0;
    }
    let lobe = vec3<f32>(at.y + 0.37 * y, y * 1.15 - 0.2 * s, s + 0.43 * at.y);
    var bulge = 0.0;
    // Deep in the rain and well below the cloud no lobe matters.
    if s > -45.0 || y > base - 45.0 || rear < 90.0 {
        bulge = lobes((lobe - vec3<f32>(3.0, 3.0, 0.0) * t) / 92.0) * 84.0 + lobes((lobe.zxy + vec3<f32>(0.0, 2.0, 3.0) * t) / 33.0) * 30.0;
    }
    // The cloud hangs over the land before the rain.
    let face = 30.0 - s + bulge;
    var deep = min(face, min(y - base + bulge * 0.3, base + tall - y + bulge));
    var wet = smoothstep(4.0, -22.0, s + bulge * 0.2) * smoothstep(base + 12.0, base - 14.0, y);
    if air[0].x < 2.5 {
        deep = min(deep, rear + 40.0 + bulge);
        wet *= smoothstep(0.0, air[0].w * 0.12 + 20.0, rear);
    }
    if wet > 0.0 {
        let fall = vec3<f32>(at.y / 8.0 + y * 0.03, y / 46.0 + t * 1.1, s / 13.0);
        wet *= 0.35 + 1.3 * lattice(fall) * lattice(vec3<f32>(at.y / 41.0, t * 0.11, s / 52.0)) * 1.6;
    }
    return vec2<f32>(deep, wet);
}

// The part of a ray in which there can be something of the front. Nothing when x is not below y.
fn front_span(direction: vec3<f32>, far: f32) -> vec2<f32> {
    let sand = air[0].x < 1.5;
    let ray = select(direction, vec3<f32>(1e-5), abs(direction) < vec3<f32>(1e-5));
    let over = (select(RAIN_TOP, SAND_TOP, sand) + air[6].x) / ray.y;
    var near = 0.0;
    var stop = far;
    if air[0].x < 2.5 {
        let way = air[0].yz;
        let s = -dot(air[1].xy, way);
        var along = dot(ray.xz, way);
        if abs(along) < 1e-5 { along = 1e-5; }
        let a = (select(110.0, 74.0, sand) - s) / along;
        let b = (-air[0].w - select(90.0, 0.0, sand) - s) / along;
        near = max(0.0, min(a, b));
        stop = min(far, max(a, b));
    }
    if ray.y > 0.0 { stop = min(stop, over); } else { near = max(near, over); }
    return vec2<f32>(near, stop);
}

struct Veil {
    // Light that it sends here, and the share of what lies behind it that comes through.
    light: vec3<f32>,
    through: f32,
    // Where it becomes solid, or nothing below 0.
    solid: f32,
}

fn over(front: vec4<f32>, behind: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(front.rgb + front.a * behind.rgb, front.a * behind.a);
}

fn grain() -> vec3<f32> {
    return mix(vec3<f32>(0.612, 0.401, 0.156), vec3<f32>(0.515, 0.218, 0.076), air[3].z) * air[4].w * air[4].w;
}

fn front_veil(direction: vec3<f32>, far: f32, dice: f32, ground: bool) -> Veil {
    var veil = Veil(vec3<f32>(0.0), 1.0, -1.0);
    let there = smoothstep(0.0, 0.35, air[1].z) * air[1].w;
    if air[0].x < 0.5 || there <= 0.0 { return veil; }
    let span = front_span(direction, min(far, 1400.0));
    if span.x >= span.y { return veil; }
    let sand = air[0].x < 1.5;
    let light = air[4].xyz;
    let sun = grain();
    let grey = dot(air[5].rgb, vec3<f32>(0.25, 0.6, 0.15));
    let inside = air[3].y;
    let rains = air[7].x;
    // In the rain the game's own fog already covers the land, and water or glass gets nothing but that.
    let much = select(2.4, 0.3, ground);
    // In the middle of it nobody sees small shapes.
    let coarse = 1.0 + 1.6 * max(rains, inside);
    var middle = 0.0;
    var t = span.x;
    for (var i = 0; i < 64; i += 1) {
        if t >= span.y || veil.through < 0.02 { break; }
        let stride = (select(2.0, 1.2, span.x == 0.0) + (t - span.x) * 0.045 + span.x * 0.007) * coarse;
        let begin = t;
        let at = min(t + stride * dice, span.y);
        let p = direction * at;
        var thick = 0.0;
        var color = vec3<f32>(0.0);
        if sand {
            let depth = sand_depth(p, at < 500.0 && inside < 0.9);
            if depth < -10.0 { t += max(stride, -depth * 0.55); continue; }
            if depth > 0.0 {
                let y = p.y - air[6].x;
                let tail = smoothstep(-air[0].w, -air[0].w * 0.65, dot(p.xz - air[1].xy, air[0].yz));
                thick = smoothstep(0.0, 13.0, depth) * mix(0.066, 0.036, clamp(y / 150.0, 0.0, 1.0)) * tail;
                // Lobes throw shadows on each other, and little light gets down to the foot.
                var way = 0.0;
                if inside < 0.98 { way = smoothstep(-6.0, 16.0, sand_depth(p + light * 17.0, false)); }
                let sky = mix(0.45, 1.0, clamp(y / 120.0, 0.0, 1.0)) * (0.45 + 0.55 * exp(-depth * 0.05));
                var lit = 0.36 * sky + 0.80 * exp(-way * 2.1);
                if at < 420.0 && depth < 45.0 && inside < 0.9 { lit *= 1.0 + 0.95 * billows(p, at); }
                color = sun * mix(vec3<f32>(0.96, 0.94, 0.98), vec3<f32>(1.0), lit) * mix(lit, 1.0, inside);
                if inside > 0.0 && at < 160.0 {
                    // Squalls run past, darker and lighter.
                    let here = place(p);
                    let squall = lattice(vec3<f32>((here.x - air[3].x * 11.0) / 34.0, y / 15.0, here.y / 21.0)) * 0.7
                        + lattice(vec3<f32>((here.x - air[3].x * 15.0) / 11.0, y / 6.0, here.y / 8.0)) * 0.3;
                    color *= mix(1.0, 0.62 + 0.68 * squall, inside);
                    thick *= mix(1.0, 0.45 + 1.1 * squall, inside);
                }
            }
        } else {
            let both = rain_depth(p);
            if both.x < -20.0 && both.y <= 0.0 { t += max(stride, -both.x * 0.4); continue; }
            let y = p.y - air[6].x;
            let cloud = smoothstep(0.0, 16.0, both.x) * 0.06;
            let rain = both.y * 0.0135 * mix(1.0, much, rains);
            thick = cloud + rain;
            if thick > 0.0 {
                var way = 1.0;
                if cloud > 0.0005 && rains < 0.98 { way = smoothstep(-8.0, 20.0, rain_depth(p + light * 22.0).x); }
                let high = clamp((y - CLOUD_BASE) / 110.0, 0.0, 1.0);
                let towers = mix(vec3<f32>(0.30, 0.33, 0.39), vec3<f32>(1.06, 1.04, 1.0), high * (0.35 + 0.65 * exp(-way * 2.0))) * grey;
                // From afar the curtain is darker than the sky. In it there is only the grey of the air.
                let curtain = mix(vec3<f32>(0.40, 0.46, 0.52) * grey, air[5].rgb, rains);
                color = mix(curtain, mix(towers, air[5].rgb * 0.9, rains), cloud / thick);
            }
        }
        t += stride;
        if thick <= 0.0 { continue; }
        // A roof keeps it away from the eye.
        thick *= there * smoothstep(air[2].w * 0.6, air[2].w + 0.01, at);
        // Its far end is lost in the haze.
        thick *= smoothstep(1400.0, 800.0, at);
        let share = veil.through * (1.0 - exp(-thick * min(stride, span.y - at + stride)));
        veil.light += share * color;
        middle += share * at;
        veil.through -= share;
        if veil.through < SOLID && veil.solid < 0.0 {
            // Somewhere in this step. A whole step would cut the clouds of the game into stairs.
            veil.solid = begin + stride * clamp((veil.through + share - SOLID) / share, 0.0, 1.0);
        }
    }
    veil.through = max(veil.through - 0.03, 0.0) / 0.97;
    let hidden = 1.0 - veil.through;
    if hidden > 0.001 {
        // The air before it pales it like the land.
        let pale = min(1.0 - exp(-pow(middle / hidden / 1100.0, 1.5)), 0.27);
        let air_there = mix(air[5].rgb, sun, select(0.0, 0.55, sand));
        veil.light = mix(veil.light, air_there * hidden, pale);
    }
    return veil;
}

// How much fog lies below a height, where it is even up to its surface and thins out over it.
fn below(y: f32) -> f32 {
    return select(4.0 * (1.0 - exp(-max(y, 0.0) / 4.0)), y, y < 0.0);
}

// Morning fog between the trunks, and steam after a downpour, which lies lower.
fn jungle_fog(direction: vec3<f32>, far: f32) -> vec4<f32> {
    let fog = air[2].z;
    let steam = air[2].y;
    if fog + steam <= 0.005 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let way = min(far, 420.0);
    let world = vec3<f32>(air[6].y, 0.0, air[6].z);
    let drift = vec3<f32>(air[6].w * 0.5, 0.0, air[6].w * 0.2);
    let high = mix(7.0, 15.0, fog / (fog + steam));
    var through = 1.0;
    var start = 0.0;
    // A few steps, each with the surface as it heaves there.
    for (var i = 1; i <= 7; i += 1) {
        let k = f32(i) / 7.0;
        let end = way * k * k;
        let p = direction * (0.5 * (start + end));
        let q = p + world - drift;
        let wide = lattice(vec3<f32>(q.x / 34.0, air[6].w * 0.02, q.z / 34.0));
        let surface = air[5].w + high * (0.55 + 0.75 * wide);
        let from_height = direction.y * start - surface;
        let to_height = direction.y * end - surface;
        let rise = to_height - from_height;
        var mean = select(0.0, 1.0, from_height < 0.0);
        if abs(rise) > 0.01 { mean = (below(to_height) - below(from_height)) / rise; }
        else if from_height > 0.0 { mean = exp(-from_height / 4.0); }
        through *= exp(-mean * (end - start) * (fog * 0.019 + steam * 0.020 * (0.4 + 1.2 * wide)));
        start = end;
    }
    let toward = max(dot(direction, air[4].xyz), 0.0);
    let white = vec3<f32>(dot(air[5].rgb, vec3<f32>(0.3, 0.55, 0.15)));
    let color = mix(air[5].rgb, white, 0.45) * (1.02 + 0.35 * pow(toward, 6.0)) + vec3<f32>(0.03, 0.03, 0.025) * air[4].w;
    return vec4<f32>(color * (1.0 - through), through);
}

// Hot air is pale, and over level ground it mirrors the sky.
// How steep the land rises between this pixel and one a little lower in the picture.
fn slope_below(input: PipelineInput, scene: vec3<f32>, pixels: f32) -> f32 {
    var other = input;
    other.pixel.y += pixels;
    other.screen.y -= 2.0 * pixels / frame.viewport.y;
    let way = pipeline_scene_position(other) - scene;
    return abs(way.y) / max(length(way.xz), 0.05);
}

fn heat(direction: vec3<f32>, far: f32, ground: bool, level: f32) -> vec4<f32> {
    let wave = air[2].x;
    if wave <= 0.005 { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    let up = max(direction.y, 0.0);
    var hidden = wave * (0.44 + 0.48 * exp(-up * 3.5));
    var color = mix(air[5].rgb, vec3<f32>(0.80, 0.76, 0.66) * air[4].w, 0.45);
    if ground {
        hidden = wave * 0.34 * (1.0 - exp(-far / 130.0));
        let p = direction * far;
        let low = smoothstep(-0.16, -0.075, direction.y) * smoothstep(-0.0015, -0.006, direction.y);
        let away = smoothstep(16.0, 38.0, length(p.xz));
        let q = vec3<f32>(p.x + air[6].y, 0.0, p.z + air[6].z);
        let pools = lattice(q / 47.0) * 0.65 + lattice(q / 17.0) * 0.35;
        // The air moves, so the rim of a pool is never still.
        let stir = lattice(vec3<f32>(atan2(direction.z, direction.x) * 60.0, direction.y * 900.0 - air[6].w * 0.9, air[6].w * 0.5)) - 0.5;
        let pool = wave * level * low * away * smoothstep(0.43, 0.55, pools + 0.16 * stir);
        let sky = mix(vec3<f32>(0.19, 0.38, 0.80), vec3<f32>(0.52, 0.66, 0.86), 0.34 + 0.6 * stir) * air[4].w;
        color = mix(color, sky, pool);
        hidden = mix(hidden, 0.86, pool);
    }
    return vec4<f32>(color * hidden, 1.0 - hidden);
}

fn is_finite(v: vec3<f32>) -> bool {
    return all((bitcast<vec3<u32>>(v) & vec3<u32>(0x7f800000u)) != vec3<u32>(0x7f800000u));
}

fn pipeline_fragment(input: PipelineInput) -> PipelineSurface {
    let scene = pipeline_scene_position(input);
    let direction = normalize(input.position - frame.eye);
    let ground = pipeline_scene_depth(input) > 0.0;
    var far = 1e5;
    if ground { far = distance(scene, frame.eye); }
    let dice = fract(52.9829189 * fract(dot(input.pixel, vec2<f32>(0.06711056, 0.00583715))));

    // The land fades into the sky where the game stops drawing it, and the wall behind it comes out of the same fade.
    let ends = smoothstep(air[3].w * 0.8, air[3].w, far);
    let veil = front_veil(direction, far + 1400.0 * ends, dice, ground && ends < 0.5);
    var level = 0.0;
    if air[2].x > 0.005 && ground && direction.y < 0.0 {
        // Cliffs and steps would look like snow with the sky on them.
        let slope = max(slope_below(input, scene, 2.0), slope_below(input, scene, 6.0));
        level = smoothstep(0.20, 0.06, slope);
    }
    var seen = over(vec4<f32>(veil.light, veil.through), heat(direction, far, ground && ends < 1.0, level));
    seen = over(jungle_fog(direction, far), seen);

    let hidden = 1.0 - seen.a;
    if hidden < 0.002 { discard; }
    // What comes later, clouds and creatures, stays behind a solid wall. Anywhere else it goes on top of this.
    var solid = direction * min(far, 1e5) * 0.9998;
    if !ground {
        solid = direction * 20000.0;
        if is_finite(scene) && dot(scene, scene) < 4e8 { solid = scene * 0.95; }
    }
    if veil.solid > 0.0 && veil.solid < far { solid = direction * veil.solid; }
    return PipelineSurface(vec4<f32>(seen.rgb / hidden, hidden), solid + frame.eye);
}
