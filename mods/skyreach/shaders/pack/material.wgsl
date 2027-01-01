// Terrain: warm lamps against cold ambient light, soft snow, ice, crystals, plants, string lights and syrup. Water is in
// water.wgsl.

override nooks: bool = true;

fn world(position: vec3<f32>) -> vec3<f32> {
    return position + frame.camera_position;
}

const ALONG_X: vec2<f32> = vec2<f32>(1.0, 0.0);
const ALONG_Z: vec2<f32> = vec2<f32>(0.0, 1.0);
const DRY_MEADOW: vec3<f32> = vec3<f32>(0.28, -0.025, -0.19);
const MIXED_EARTH: vec3<f32> = vec3<f32>(0.32, 0.27, 0.19);
const HALF_CELL: vec3<f32> = vec3<f32>(0.5, 0.002, 0.5);
const HAIR_UP: vec3<f32> = vec3<f32>(0.0, 0.002, 0.0);
const HAIR_DOWN: vec3<f32> = vec3<f32>(0.0, -0.002, 0.0);
const ROPE_PLATE: vec2<f32> = vec2<f32>(0.26, 0.13);
const PARALLAX: vec2<f32> = vec2<f32>(0.35, 1.0);
const LAMP_ABOVE: vec3<f32> = vec3<f32>(0.3, 1.0, 0.2);
const CLIFF_LEAN: vec2<f32> = vec2<f32>(0.38, -0.51);
const CRUST_DRIFT: vec2<f32> = vec2<f32>(0.037, -0.052);
const RIDGE_DX: vec2<f32> = vec2<f32>(0.024, 0.0);
const RIDGE_DY: vec2<f32> = vec2<f32>(0.0, 0.024);
const TWO_PHASES: vec2<f32> = vec2<f32>(0.0, 0.5);
const PULSE_STEPS: vec3<f32> = vec3<f32>(0.9, 1.7, 1.3);

// Far tiles keep the block sprite and biome dye, but many pixels cover
// several blocks of one mip colour. Restore variation on scales the eye
// can still resolve. Use the same coordinates on both sides of a tile join.
fn landscape(input: MaterialInput, id: u32, distance: f32, albedo: vec3<f32>) -> vec3<f32> {
    let leaves = id == M_LEAVES;
    let meadow = (input.tags & 16u) != 0u;
    let earth = (input.tags & 32u) != 0u;
    let snow = id == M_SNOW;
    if !(leaves || meadow || earth || snow || id == M_SAND) || input.emission > 0.0 { return albedo; }
    let sunlit = smoothstep(0.28, 0.94, input.light.y) * climate[C_TOP].w;
    let weight = smoothstep(32.0, 130.0, distance) * sunlit;
    if weight <= 0.0 { return albedo; }
    let p = world(input.position);
    // Sample a region across multiple ridges, then follow individual
    // crowns and ledges. Fade the smaller pattern before it aliases.
    let region = snow_noise(p.xz / 768.0).rg - 0.5;
    let patch_at = vec2<f32>(0.8 * p.x + 0.6 * p.z, 0.8 * p.z - 0.6 * p.x)
        + CLIFF_LEAN * p.y;
    let detail = snow_noise(patch_at / 164.0).gb - 0.5;
    let pixel = 2.0 * distance / (frame.resolution.y * abs(frame.projection[1].y));
    // The local grain fills in as a block starts to span several pixels.
    // It dies away before the coarser stands of trees and soil patches.
    let fine = (detail.x + 0.55 * detail.y) * fade_out(0.68, 2.1, pixel);
    var grain = 0.0;
    if pixel < 0.46 {
        let small = snow_noise(patch_at / 54.0).rb - 0.5;
        grain = (small.x + 0.45 * small.y) * fade_out(0.12, 0.46, pixel);
    }
    let variation = 0.27 * region.x + 0.19 * region.y + 0.35 * fine + 0.22 * grain;
    var paint = vec3<f32>(1.0 + 0.55 * variation);
    if leaves || meadow {
        // Drier grass catches a warmer light. Crowns have denser shade
        // along their flanks, where far tiles lack vertex occlusion.
        let dry = region.y + 0.48 * fine;
        paint = (1.0 + variation) * (WHITE + DRY_MEADOW * dry);
        if leaves {
            let top = saturate(input.normal.y);
            paint *= mix(0.74, 1.0, top) * (0.92 + 0.23 * fine);
        } else if id == 0u && input.normal.y > 0.9 {
            // Replace the small shadows lost with the blades. Use the same
            // ground pattern before and after the full section arrives.
            let tuft = smoothstep(0.06, 0.44, grain + 0.22 * fine);
            paint *= 1.0 - detail_blend(input.position) * (0.055 + 0.32 * tuft);
        }
    } else if snow {
        paint = WHITE + MIXED_EARTH * variation;
    }
    return albedo * mix(WHITE, paint, weight);
}

// Which texels of a glowing block shine, 0-1. A map in the resources says it exactly, otherwise bright texels do.
fn glow_mask(input: MaterialInput, floor_level: f32) -> f32 {
    if block_pbr_maps() {
        let map = block_specular_map(input.uv);
        if any(map != vec4<f32>(0.0)) { return select(map.a, 0.0, map.a > 0.998); }
    }
    let c = input.albedo.rgb;
    let brightness = 0.5 * (luma(c) + max(c.r, max(c.g, c.b)));
    return smoothstep(floor_level, floor_level + 0.22, brightness);
}

// The share of `lit` that keeps a shining surface under the top of the film curve: a soft shoulder on how many times
// brighter than its own texture it is, so that the darker texels of the pattern stay darker.
fn held_back(lit: vec3<f32>, albedo: vec3<f32>) -> f32 {
    let peak = max(lit.r, max(lit.g, lit.b));
    let own = max(max(albedo.r, max(albedo.g, albedo.b)), 0.08);
    let times = peak / own;
    let top = 1.15 / (climate[C_AMBIENT].w * exposure_scale);
    let knee = top * 0.55;
    if times <= knee { return 1.0; }
    let room = top - knee;
    return (knee + room * (1.0 - exp(-(times - knee) / room))) / times;
}

// `air` is what a smooth surface mirrors where nothing stands. With rays the things that do stand there come in, as much of
// them as is `worth` it.
fn with_things(input: MaterialInput, polished: vec3<f32>, view: vec3<f32>, rough: f32, share: f32, worth: f32, air: vec3<f32>) -> vec3<f32> {
    let there = worth * smoothstep(60.0, 45.0, length(input.position));
    if !rays_mirror() || water_quality < 2u || there <= 0.0 { return air; }
    let grain = moving_noise(input.screen * frame.resolution);
    let blur = (vec3<f32>(grain, fract(grain * 7.13 + 0.31), fract(grain * 3.71 + 0.67)) - 0.5) * rough;
    var way = normalize(reflect(-view, polished) + blur);
    // A texel that leans must not look into its own block.
    way = normalize(way + input.normal * max(0.03 - dot(way, input.normal), 0.0));
    let seen = ray_mirror(input.position + input.normal * 0.02, way, input.screen, share * there);
    return mix(air, seen.color, seen.share * there);
}

// The mesh splits sloping tops into triangles. Sample the cell-centred
// grades from lamps_collect on both sides of each split and block edge.
// The 72-cell map follows the camera in 8-block steps. Fade before the
// nearest possible boundary and keep a level surface beyond it.
fn fluid_slope(p: vec3<f32>, fluid: u32, distance: f32) -> vec2<f32> {
    if distance >= 30.0 { return vec2<f32>(0.0); }
    let origin = floor(p - HALF_CELL);
    let f = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p.xz - origin.xz - 0.5);
    var grade = vec2<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let next = vec2<u32>(i & 1u, i >> 1u);
        let sample = surface_data(origin + vec3<f32>(f32(next.x), 0.0, f32(next.y))) >> 20u;
        if sample >> 10u != fluid { continue; }
        let weight = select(1.0 - f, f, next != vec2<u32>(0u));
        let delta = vec2<f32>(f32(sample & 31u), f32((sample >> 5u) & 31u)) - 9.0;
        grade += delta * (weight.x * weight.y);
    }
    return grade * (fade_out(23.0, 30.0, distance) / 18.0);
}

// Lava folds over itself much more slowly than water. Keep two independent fields for the
// direction of the folds and the thickness of the skin, without sampling the animated atlas.
fn lava_noise(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash33(vec3<f32>(i, 7.0)).xy;
    let b = hash33(vec3<f32>(i + ALONG_X, 7.0)).xy;
    let c = hash33(vec3<f32>(i + ALONG_Z, 7.0)).xy;
    let d = hash33(vec3<f32>(i + 1.0, 7.0)).xy;
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

// A viscous ridge has a broad crest and narrow grooves. Stretch it down a fall, and
// let its centre travel faster than the edges without shearing the texture apart.
fn lava_ridge(q: vec2<f32>, falling: bool, t: f32) -> f32 {
    if !falling {
        // On a pool the crust breaks up into cells. A plane wave here
        // would draw long parallel stripes through the drifting skin.
        let cells = lava_noise(q * 1.25 + CRUST_DRIFT * t) - 0.5;
        return 0.21 * cells.x + 0.094 * cells.y - 0.12 * cells.x * cells.x;
    }
    let v = q.y + 0.48 * t;
    let wave = q.x * 4.2 + 0.87 * sin(1.63 * v + q.x * 1.07) + 0.38 * sin(q.x * 2.8 - t * 0.55);
    let roll = sin(wave + 0.12 * v);
    let band = sin(q.x * 7.3 + 0.82 * sin(v * 2.29) - v * 0.41);
    return (0.12 * roll - 0.032 * roll * roll + 0.029 * band) * (0.85 + 0.15 * sin(2.4 * v + wave));
}

struct Lava {
    color: vec3<f32>,
    normal: vec3<f32>,
}

const EAST: vec3<f32> = vec3<f32>(1.0, 0.0, 0.0);
const SOUTH: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

// The colours of lava, from its molten core to the crust on it. They are constants because each part of a vector written
// inside a function counts towards the 24,000 expressions that a stage may hold.
const LAVA_FAR_DIM: vec3<f32> = vec3<f32>(0.25, 0.014, 0.001);
const LAVA_FAR_HOT: vec3<f32> = vec3<f32>(0.81, 0.128, 0.011);
const LAVA_DIM: vec3<f32> = vec3<f32>(0.56, 0.016, 0.001);
const LAVA_CORE: vec3<f32> = vec3<f32>(1.65, 0.32, 0.008);
const LAVA_SEAM: vec3<f32> = vec3<f32>(0.35, 0.29, 0.041);
const LAVA_COOLED: vec3<f32> = vec3<f32>(0.009, 0.0055, 0.005);
const LAVA_CRUST: vec3<f32> = vec3<f32>(0.18, 0.005, 0.001);
const LAVA_EMBER: vec3<f32> = vec3<f32>(0.162, 0.006, 0.001);
const LAVA_SHINE: vec3<f32> = vec3<f32>(0.19, 0.025, 0.002);
const LAVA_SKY_SHINE: vec3<f32> = vec3<f32>(0.10, 0.085, 0.078);
const LAVA_RIM: vec3<f32> = vec3<f32>(0.37, 0.18, 0.13);
const LAVA_LANDING: vec3<f32> = vec3<f32>(0.195, 0.014, 0.001);
const LAVA_SPILL: vec3<f32> = vec3<f32>(0.42, 0.046, 0.001);

// Fracture depth, grain and the two slopes of the cooling plate.
// Read a single periodic field so the glowing seams move with the ridges.
fn lava_plate(q: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(basalt, noise_sampler, q, 0.0);
}

fn lava_skin(p: vec3<f32>, normal: vec3<f32>, view: vec3<f32>, distance: f32, sky: f32, falling: bool) -> Lava {
    let t = frame.time;
    let near = fade_out(25.0, 68.0, distance);
    var distant = BLACK;
    if near < 1.0 {
        // From afar only the broad streams of hot and cooling lava can be told apart. They fade into one colour where
        // they get narrower than a few pixels. Count along the wall, or the streams would break at every step in it.
        let down = 0.21 * (p.y + 0.48 * t);
        let along = select(p.x, p.z, abs(normal.x) > abs(normal.z));
        let q = select(p.xz * 0.37 + 0.02 * t, vec2<f32>(along + 0.19 * sin(3.1 * down + 0.8 * along), down) * 0.93, falling);
        let bands = 0.64 * lava_noise(q) + 0.36 * lava_noise(q * 2.7);
        let width = distance / (frame.resolution.y * frame.projection[1].y * max(0.08, abs(dot(view, normal))));
        distant = mix(LAVA_FAR_DIM, LAVA_FAR_HOT, mix(smoothstep(0.26, 0.74, bands.x), 0.5, smoothstep(0.10, 0.55, width)));
    }
    if near <= 0.0 { return Lava(distant, normal); }

    let u = select(EAST, vec3<f32>(abs(normal.z), 0.0, abs(normal.x)), falling);
    let v = select(SOUTH, UP, falling);
    var at = select(p.xz, vec2<f32>(p.x + p.z, p.y), falling);
    let raised = lava_ridge(at, falling, t);
    let shift = vec2<f32>(dot(view, u), dot(view, v)) / max(0.60, dot(view, normal));
    at += shift * raised * (0.57 * near);
    let height = lava_ridge(at, falling, t);
    let slope = vec2<f32>(lava_ridge(at + RIDGE_DX, falling, t) - height,
                          lava_ridge(at + RIDGE_DY, falling, t) - height) / 0.024;
    var skin: vec2<f32>;
    var plate: vec4<f32>;
    if falling {
        // Stretch the plates into ropes. Warping the travel coordinate
        // keeps the small tears in the same piece of crust as it falls.
        let y = at.y + 0.48 * t + 0.37 * sin(at.x * 3.8 + t * 0.24) + 1.9 * height;
        at = vec2<f32>(at.x, y * 0.49);
        at += (lava_noise(at * 0.93 - vec2<f32>(0.0, t * 0.018)) - 0.5) * 0.55;
        skin = lava_noise(at * 1.68);
        plate = lava_plate(at * ROPE_PLATE);
    } else {
        // Drift with the local grade. Each phase resets while the
        // other carries the full pattern, including its fine cracks.
        let roll = lava_noise(at * 0.42 + vec2<f32>(t * 0.026, -t * 0.036)) - 0.5;
        let current = roll * 0.88 + normal.xz / max(0.24, length(normal.xz));
        let phase = fract(TWO_PHASES + t * 0.13);
        at += roll * 0.74 + PARALLAX * height;
        let a = at - current * (phase.x - 0.5);
        let b = at - current * (phase.y - 0.5);
        let weight = smoothstep(0.0, 1.0, abs(2.0 * phase.x - 1.0));
        skin = mix(lava_noise(a * 1.05), lava_noise(b * 1.05), weight);
        plate = mix(lava_plate(a * 0.128), lava_plate(b * 0.128), weight);
    }
    let fine = lava_noise(at * 4.0 + skin * 1.25);
    let grit = lava_noise(at * 10.0 + fine * 1.28);
    let detail = fade_out(10.0, 42.0, distance);
    let rock = mix(0.5, plate.w, detail);
    let seam = mix(0.14, plate.z, 0.38 + 0.62 * detail) * select(1.0, 0.48, falling);
    let heat = 0.47 * skin.x + 0.22 * skin.y + 0.21 * fine.x + 0.10 * grit.y + 0.85 * height;
    let age = 1.0 - heat + 0.38 * (rock - 0.5) - select(0.39, 0.125, falling) * seam;
    let rind = smoothstep(0.32, 0.53, age + select(0.092, -0.195, falling));
    let core = smoothstep(0.43, 0.93, heat + 0.28 * seam);
    let hot = mix(LAVA_DIM, LAVA_CORE, core)
        + LAVA_SEAM * seam * (0.18 + 0.82 * core);
    let cooled = LAVA_COOLED * (0.30 + rock + 0.58 * grit.x);
    let crust = mix(cooled, LAVA_CRUST, saturate(0.63 - age + 0.42 * seam));
    let bent = slope + (plate.xy - 0.5) * (0.80 * detail) + (fine - 0.5) * 0.15;
    let n = normalize(normal - (u * bent.x + v * bent.y) * near);
    let away = reflect(-view, n);
    let warmth = saturate(0.50 + height * 2.3 - slope.x * 0.49 - slope.y * 0.33);
    // Even a dark fold on a moving stream has a molten core. Only
    // the stable plates on a pool can cool all the way to black.
    let ember = select(BLACK, LAVA_EMBER, falling);
    let body = mix(hot, crust, rind) * (0.42 + 0.87 * warmth) + ember * rind;
    let facing = select(away.y, dot(away, u * 0.90 + normal * 0.42), falling);
    let shine = mix(LAVA_SHINE, LAVA_SKY_SHINE, sky)
        * smoothstep(0.74, 0.99, facing) * (1.0 - 0.65 * rind);
    return Lava(mix(distant, body + shine, near), n);
}

// A thin tongue on solid ground can recede along its exposed sides.
// Use a rounded box so the two ends of a narrow flow also stay curved.
fn lava_edge(q: vec2<f32>, shape: u32, radius: f32) -> f32 {
    let plus = select(vec2<f32>(-1.0), q, (vec2<u32>(shape) & vec2<u32>(16u, 64u)) != vec2<u32>(0u));
    let minus = select(vec2<f32>(-1.0), -q, (vec2<u32>(shape) & vec2<u32>(32u, 128u)) != vec2<u32>(0u));
    let edge = max(plus, minus);
    let d = edge - (0.5 - radius);
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - radius;
}

// Sample the whole staircase in one set of surface coordinates. The
// height plus the horizontal run is constant even across a block seam.
fn cascade(p: vec3<f32>, n: vec3<f32>, fluid: u32, distance: f32, view: vec3<f32>) -> vec3<f32> {
    if distance >= 30.0 { return BLACK; }
    let wall = abs(n.y) < 0.35;
    let offset = select(HAIR_UP, n * 0.012, wall);
    let tag = (fluid << 30u) | 0x800u;
    let mask = 0xc0000800u;
    var cell = floor(p - offset);
    var data = surface_data(cell);
    if wall && (data & mask) != tag {
        cell = floor(p + offset);
        data = surface_data(cell);
        if (data & mask) != tag {
            cell = floor(p - offset) + UP;
            data = surface_data(cell);
        }
    }
    if (data & mask) != tag { return BLACK; }
    let along_z = (data & 0x8000u) != 0u;
    let grade = (data >> select(20u, 25u, along_z)) & 31u;
    let axis = select(ALONG_X, ALONG_Z, along_z);
    let down = select(axis, -axis, grade < 9u);
    let cosine = dot(view.xz, down) + view.y;
    let delta = cell.y + 0.50 + dot(cell.xz + 0.5 - p.xz, down) - p.y;
    let t = clamp(delta / max(0.14, cosine), -1.6, 1.6) * smoothstep(0.04, 0.28, cosine);
    let hit = p + t * view;
    // Fade into the pool only at either end of the run. The same
    // distance along a tread also applies to the face at its tip.
    let stride = vec3<f32>(down.x, -1.0, down.y);
    let along = dot(p.xz - cell.xz - 0.5, down);
    var amount = fade_out(23.0, 30.0, distance);
    if (surface_data(cell - stride) & mask) != tag { amount *= smoothstep(-0.5, 0.48, along); }
    if (surface_data(cell + stride) & mask) != tag { amount *= fade_out(-0.5, 0.50, along); }
    return vec3<f32>(amount, dot(hit.xz, axis.yx),
                     (hit.y - dot(hit.xz, down)) * 0.707107);
}

fn lava_shape(cell: vec3<f32>) -> u32 {
    let entry = surface_data(cell);
    return select(0u, entry & 0xf77ffu, (entry >> 30u) == 2u);
}

// Carry one surface sample from the exposed pool up the vertical wall.
struct LavaContact {
    cell: vec3<f32>,
    shape: u32,
}

fn lava_contact(p: vec3<f32>, n: vec3<f32>) -> LavaContact {
    let wall = abs(n.y) < 0.35;
    let shift = select(HAIR_DOWN, -n * 0.02, wall);
    var cell = floor(p + shift);
    var shape = lava_shape(cell);
    if wall && shape == 0u {
        // A wall has two windings. The outward one and its reverse must
        // agree on how far a thin film recedes over the ground.
        let other = floor(p - shift);
        cell = other;
        shape = lava_shape(other);
        // Share the pool's coordinates for the lower part of the drop.
        // Look one layer lower over a pool than over a slope on land.
        for (var i = 1; i <= 2 && shape < 256u; i++) {
            let below = other - vec3<f32>(0.0, f32(i), 0.0);
            let at = lava_shape(below);
            if at >= 256u {
                cell = below;
                shape = at;
            }
        }
    }
    return LavaContact(cell, shape);
}

fn lava_pool(p: vec3<f32>, contact: LavaContact, view: vec3<f32>, distance: f32, sky: f32, surface: Lava) -> Lava {
    let shape = contact.shape;
    let cell = contact.cell;
    let q = p.xz - cell.xz - 0.5;
    let near = fade_out(18.0, 29.0, distance);
    var result = surface;
    let on_ground = (shape & 240u) != 0u && p.y < cell.y + 0.98;
    let source = vec2<f32>(f32((shape >> 8u) & 15u), f32((shape >> 12u) & 15u)) - 4.0;
    let joins = vec2<u32>(shape >> 16u);
    let hi = select(vec2<f32>(0.0), vec2<f32>(0.5), (joins & vec2<u32>(1u, 4u)) != vec2<u32>(0u));
    let lo = select(vec2<f32>(0.0), vec2<f32>(-0.5), (joins & vec2<u32>(2u, 8u)) != vec2<u32>(0u));
    let delta = q - source;
    let radial = delta - clamp(delta, lo, hi);
    let radius = max(0.001, length(radial));
    let outflow = radial / radius;
    if on_ground {
        let pulse = lava_noise(p.xz * 1.57 + frame.time * 0.082).x;
        let inset = (0.03 + 0.045 * pulse) * near;
        var rim = lava_edge(q, shape, 0.46 * near);
        if shape >= 256u && all(joins == vec2<u32>(0u)) {
            // A single column feeds a diamond. Pass through the concave
            // corners and let the thicker tongues bulge between them.
            let d = abs(radial);
            let diagonal = min(d.x, d.y);
            let lobe = sin(1.570796 * (d.x - d.y));
            let extent = 2.98 + (0.37 + 0.11 * pulse) * lobe * lobe;
            let fan = d.x + d.y - extent;
            let tip = length(vec2<f32>(max(max(d.x, d.y) - 1.98, 0.0), diagonal)) - 0.707107;
            rim = mix(rim, select(fan, tip, diagonal < 0.5), near);
        } else {
            // Fade the inset where this cell meets the rest of the sheet.
            let free = vec2<bool>((shape & select(32u, 16u, q.x > 0.0)) != 0u,
                                  (shape & select(128u, 64u, q.y > 0.0)) != 0u);
            let edge = select(abs(q), vec2<f32>(0.0), free);
            rim += inset * fade_out(0.32, 0.50, max(edge.x, edge.y));
        }
        if rim > 0.0005 && near > 0.01 { discard; }
        let crust = smoothstep(-0.15, 0.0, rim) * near;
        result.color *= mix(WHITE, LAVA_RIM, crust);
    }
    if shape < 256u { return result; }
    let lift = max(0.0, p.y - cell.y - 0.93);
    let landing = near * fade_out(0.15, 1.04, lift);
    // Keep the red underglow continuous over the last cell boundary.
    if all(joins == vec2<u32>(0u)) {
        result.color += LAVA_LANDING * landing * fade_out(2.40, 2.76, radius);
    }
    let run = max(0.0, radius - 0.50);
    let t = frame.time;
    let eddy = lava_noise(p.xz * 0.91 - outflow * 0.25 + vec2<f32>(t * 0.057, -t * 0.067));
    let reach = 1.45 + eddy.x * 1.12;
    let hot = fade_out(0.68, reach, run) * landing;
    if hot <= 0.0 { return result; }
    // Carry the falling folds out over the pool. Compress them as they
    // cool so each successive ridge travels a little less far.
    let travel = run * (1.0 + 0.52 * run);
    let foot = p.xz - outflow * run * (1.0 - 0.40 * smoothstep(0.0, 1.6, run));
    let phase = 7.8 * (travel - t * 0.48) + eddy.y * 3.4;
    let swell = sin(phase) * smoothstep(0.02, 0.58, run);
    let incline = fade_out(0.0, 0.70, run) + swell * 0.44 + 2.0 * lift;
    let bent = normalize(vec3<f32>(outflow.x * incline, 1.0, outflow.y * incline));
    let at = vec3<f32>(foot.x, p.y - travel + 0.095 * swell, foot.y);
    let ribbon = lava_skin(at, bent, view, distance, sky, true);
    let skin = ribbon.color * (1.0 + 0.24 * swell)
        + LAVA_SPILL * fade_out(0.64, 1.68, run);
    result.color = mix(result.color, skin, hot);
    result.normal = normalize(mix(result.normal, ribbon.normal, hot));
    return result;
}

// The opaque surface data is an f32. Six bits per channel and four
// for emission fit exactly. Post must never learn a hue from lit fog.
fn lamp_data(input: MaterialInput, albedo: vec3<f32>) -> f32 {
    var hue = albedo / max(max(albedo.r, albedo.g), max(albedo.b, 0.001));
    if (input.tags & 1u) != 0u { hue = FLAME; }
    if (input.tags & 2u) != 0u { hue = SOUL_FLAME; }
    if (input.tags & 4u) != 0u { hue = RED_FLAME; }
    if small_emitter(input.material) { hue = horizon_decode(local_tint(input.material)); }
    if input.material == M_BROOD_VEIN || input.material == M_BROOD_BIT || input.material == M_GLAND || input.material == M_ACID { hue = NEST_LIGHT; }
    let rgb = vec3<u32>(round(saturate(hue) * 63.0));
    let level = u32(round(input.emission * 15.0));
    return f32((rgb.r << 16u) | (rgb.g << 10u) | (rgb.b << 4u) | level);
}

// A pane shows more than its texture (`face`, in the light of the near side): the daylight that falls into it from behind
// and a faint reflection that grows towards grazing angles. What stands behind it is filtered at the end of `material`.
fn stained_glass(input: MaterialInput, view: vec3<f32>, normal: vec3<f32>, light: Lit, face: vec3<f32>, cover: f32) -> vec4<f32> {
    let sunward = frame.light_direction;
    // Sunlight in the glass shows only to someone who looks towards the sun.
    var sun = pow(saturate(dot(-view, sunward)), 4.0) - 0.02;
    if sun > 0.0 { sun *= sun_reaches(input.position + sunward * 1.3, input.light.y) * light.clouds.sun; }
    // More of the sky shows from below. The texture alone is far more colourful than light in glass.
    let within = light.clouds.sky * (input.light.y * input.light.y * (0.85 - 0.45 * view.y)) + light.total * 0.15
        + climate[C_LIGHT].rgb * max(sun, 0.0) * 0.12;
    let body = face * 0.45 + glass_tint(input.material) * within;
    let mirror = fresnel(saturate(dot(view, normal)), 0.045) * 0.8;
    let air = mirrored_air(reflect(-view, normal), input.light, light.lamps);
    let seen = with_things(input, normal, view, 0.02, mirror, smoothstep(0.045, 0.10, mirror), air);
    let alpha = mix(cover, 1.0, mirror);
    return vec4<f32>(mix(body, seen, mirror / alpha), alpha);
}

const SNOW_SHADE: vec3<f32> = vec3<f32>(0.79, 0.89, 1.0);
const SNOW_HOLLOW: vec3<f32> = vec3<f32>(0.45, 0.37, 0.23);
const SNOW_WITHIN: vec3<f32> = vec3<f32>(0.10, 0.16, 0.28);
const FLOE_UNLIT: vec3<f32> = vec3<f32>(0.12, 0.32, 0.40);
const FLOE_TAKES: vec3<f32> = vec3<f32>(0.84, 0.72, 0.62);
const FLOE_CRACK: vec3<f32> = vec3<f32>(0.20, 0.32, 0.42);
const LEAF_THROUGH: vec3<f32> = vec3<f32>(0.85, 0.78, 0.48);
const SAND_KEEPS: vec3<f32> = vec3<f32>(1.0, 0.92, 0.78);
const SAND_THROWS: vec3<f32> = vec3<f32>(0.60, 0.37, 0.15);
const FILM_WAVES: vec3<f32> = vec3<f32>(0.045, 0.06, 0.03);
const FILM_HUES: vec3<f32> = vec3<f32>(0.0, 0.33, 0.67);
const SOUL_FLAME: vec3<f32> = vec3<f32>(0.11, 0.73, 1.0);
const RED_FLAME: vec3<f32> = vec3<f32>(1.0, 0.04, 0.02);

fn material(raw: MaterialInput) -> Surface {
    sky_there = raw.light.y;
    let id = looks_like(raw.material);
    let medium = frame.eye_in;
    let shining_from = climate[C_LIGHT_FROM].xyz;
    let sun_color = climate[C_LIGHT].rgb;
    let ambient = climate[C_AMBIENT].rgb;
    let sand = id == M_SAND;
    let bank = (id == M_SNOW && snow_bank(raw.shaded_tint.rgb))
        || (sand && snow_bank(raw.shaded_tint.bgr));
    var normal = raw.normal;
    var texel = raw.albedo;
    if bank {
        // Banks encode their smooth normal in the UVs. Recover the top face's
        // sprite coordinates so the same texture continues across the foot of the slope.
        normal = bank_normal(raw);
        texel = block_texture(fract(world(raw.position).xz));
    }
    // Keep the normal texture cutouts when the pack shapes a falling jet.
    let under_ice = medium == 1u && raw.material == M_ICE && normal.y < -0.5;
    // Keep fine blades covered when mip filtering starts to average
    // them with the transparent texels around them.
    let blade = meadow_sprite(raw.material);
    let cutoff = select(0.5, 0.5 - 0.12 * smoothstep(18.0, 48.0, length(raw.position)), blade);
    if !under_ice && texel.a < select(cutoff, 0.01, raw.translucent) { discard; }
    let filtered = filter_moving(raw.position, normal, raw.light.x, raw.colored_light);
    var lit = raw;
    lit.light.x = filtered.a;
    lit.colored_light = filtered.rgb;
    // A value costs the shader compiler less than a variable that every line below reads again.
    let input = lit;
    if input.material >= M_BROOD && input.material <= M_CHITIN { of_the_nest = 1.0; }
    if input.material == M_ACID { return Surface(acid(input)); }
    if input.fluid == 1u { return Surface(water(input)); }
    if input.material == M_FILM { return Surface(water_film(input)); }
    if input.material == M_SHAFT || input.material == M_SHAFT_FLASH { return Surface(light_shaft(input)); }

    // Keep biome dye separate from corner shade. Dividing by the
    // strongest dyed channel made every sunlit leaf equally bright.
    // Bank vertices use the colour bytes for geometry and light.
    let tint = select(input.tint.rgb, WHITE, bank);
    // Full sections and the first surface tiles share corner AO. Hand
    // it over to the depth-based shade where column summaries begin.
    let terrain = id == M_SNOW || id == M_LEAVES || sand || (input.tags & 48u) != 0u;
    let open = smoothstep(0.35, 0.9, input.light.y);
    let transition = select(0.0, detail_blend(input.position) * open, terrain && nooks);
    let occlusion = select(mix(input.ao, 1.0, transition), 1.0, bank);
    var albedo = texel.rgb * tint;
    if id == M_LEAVES || id == M_PLANT || (id == 0u && tint.g > max(tint.r, tint.b)) {
        // Foliage kept its strongest greens at midnight. Let the dye lose
        // colour in moonlight, but retain it where a lamp illuminates it.
        let day = climate[C_SUN_COLOR].w;
        let moonlit = (1.0 - day) * climate[C_TOP].w * fade_out(0.10, 0.70, input.light.x);
        albedo = daylight_foliage(albedo, input.light.y * (day + 2.85 * moonlit) + 1.05 * climate[C_JUNGLE].z);
    }

    let distance = length(input.position);
    albedo = landscape(input, id, distance, albedo);
    let view = -input.position / max(distance, 1e-3);
    var alpha = texel.a;
    // Camera exposure changes as the player walks indoors. Snow belongs to the surface.
    let ice_sky = smoothstep(0.56, 0.95, input.light.y);
    let sheet = id == M_ICE && normal.y > 0.5;
    var ice = Ice(albedo, alpha, 0.0, vec2<f32>(0.0));
    if sheet {
        ice = ice_sheet(input, view, normal, ice_sky);
        albedo = ice.color;
        alpha = select(1.0, mix(0.84, 1.0, ice.alpha), input.translucent);
    }

    // Snowy grass shares its sprite with dirt. On ice, follow the drift mask down to the cracks.
    let cover = select(ice.snow, smoothstep(0.45, 0.75, luma(texel.rgb)), id == M_SNOW);
    var soft = 0.45 * cover;
    if id == M_PLANT || id == M_LEAVES || id == M_GLOW_PLANT { soft = 0.7; }
    var leaning = normal;
    var ridge = 0.5;
    var levels = input.light;
    if bank {
        let channel = select(input.shaded_tint.r, input.shaded_tint.b, sand);
        let encoded = round(pow(channel, 1.0 / 2.2) * 255.0);
        levels.x = saturate(levels.x + clamp(encoded - 224.0, 0.0, 15.0) / 240.0);
    }
    if sand && (normal.y > 0.99 || bank) && distance < 40.0 {
        let grains = sand_surface(input, normal, view, distance, bank);
        leaning = normalize(normal + grains.xyz);
        albedo *= grains.w;
    }
    if id == M_SNOW && (normal.y > 0.99 || bank) {
        let drift = drifted(input.position);
        leaning = drift.xyz;
        ridge = drift.w;
        if bank {
            leaning = normalize(normal + drift.xyz - UP);
            if input.translucent {
                let p = world(input.position);
                let fringe = snow_noise(p.xz * 0.64).g;
                let depth = fract(p.y + snow_drop(input.shaded_tint.g) + 0.001);
                alpha = smoothstep(0.0, 0.05 + 0.09 * fringe, depth);
            }
        }
    }
    if cover > 0.0 && snow_relief > 0.0 {
        let powder = snow_surface(input, normal, view, distance, cover);
        if id == M_SNOW {
            let hollow = min(0.52, 1.0 - saturate(leaning.y));
            albedo *= mix(WHITE, SNOW_SHADE - hollow * SNOW_HOLLOW, cover * min(snow_relief, 1.0));
        }
        leaning = normalize(leaning + powder.tilt);
        albedo *= powder.tint;
    }
    let block_face = (id == 0u || (sand && !bank)) && !input.translucent
        && any(abs(normal) > vec3<f32>(0.999));
    let light = lit_relief(input.position, normal, leaning, levels, occlusion, soft, input.screen, 0.0, block_face);
    var total = light.total * (0.78 + 0.44 * ridge) + input.colored_light * 1.2;
    if (input.tags & 64u) != 0u {
        // Sand and sandstone are as pale as snow in their textures. In full sunlight all their grains would end up at the
        // top of the film curve, so less of the sun comes back. In return the sand around throws warm light on the sides.
        let day = climate[C_SUN_COLOR].w;
        let side = (0.5 - 0.5 * normal.y) * levels.y * occlusion * light.clouds.sun;
        let kept = SAND_KEEPS / (1.0 + 0.75 * luma(light.direct));
        total += day * (climate[C_BOUNCE].rgb * SAND_THROWS * side - light.direct * (1.0 - kept));
    }
    if id == M_ICE && !sheet {
        if under_ice {
            albedo = submerged_ice(input, view, distance, ice_sky);
            total += light.clouds.sky * ice_sky * 0.55;
        } else if normal.y < -0.5 {
            albedo = mix(FLOE_UNLIT, floe_below(input), ice_sky);
        } else {
            albedo = floe_side(input, ice_sky);
        }
        // The underside already accounts for transmitted light. Blending
        // the other face over it would draw a second moving sky.
        alpha = select(1.0, 0.92, input.translucent && !under_ice);
        // Most of the low sun goes into the ice and comes out blue somewhere else, so no side of a floe is a white stripe.
        total = max(total - light.direct * FLOE_TAKES, light.total * 0.1);
    }

    var core = 0.0;
    var wave = BLACK;
    if input.material == M_ICICLE || input.material == M_ICE_CRYSTAL {
        albedo = ice_point(input.material, input.position, normal, input.tangent,
                           luma(input.albedo.rgb), floe_side(input, ice_sky));
    }
    if input.material == M_ECHO_ICE {
        let echo = echo_ice(input, albedo, view, ice.snow, distance);
        albedo = echo.color;
        wave = echo.glow;
    }
    if input.material == M_ICE_LAMP ||
       (input.material == M_CALCITE && distance < 28.0 && levels.y < 0.5) {
        let mineral = mineral_ice(input, albedo, ice.snow, distance);
        albedo = mineral.rgb;
        core = mineral.a;
    }

    if id == M_LEAVES || id == M_PLANT || id == M_GLOW_PLANT {
        // Backlit leaves transmit a little warm daylight.
        let against = saturate(dot(-view, shining_from));
        total += sun_color * light.reach * LEAF_THROUGH * (0.12 + 0.75 * against * against * against);
        total += (light.clouds.sky * input.light.y + ambient) * 0.36 * occlusion;
    }
    if id == M_SNOW {
        // Light spreads inside snow, so its shadows are never black, only blue.
        total += light.clouds.sky * SNOW_WITHIN * input.light.y;
    }
    if medium == 1u && normal.y > -0.5 && climate[C_WAVES].z > 0.0 {
        let depth = 15.0 * (1.0 - input.light.y) + 1.0;
        let pattern = caustics(world(input.position), depth, shining_from, Sea(climate[C_WAVES].z * wave_height, climate[C_WAVES].y));
        let contrast = (pattern - 1.0) / (1.0 + 0.55 * abs(pattern - 1.0));
        let rays = light.direct + light.clouds.sky * input.light.y * 0.45 * light.clouds.sun;
        total += rays * contrast * saturate(normal.y * 0.6 + 0.4);
        // Red light is absorbed on the way down, before it hits the lake bed.
        let tint = exp(-climate[C_WATER_LOSS].rgb * min(depth, 12.0) * 0.52);
        let diffuse = max(total - light.lamps - input.colored_light * 1.2, BLACK);
        total -= (1.0 - tint) * diffuse * smoothstep(0.0, 0.65, input.light.y);
        total = max(total, BLACK);
    }
    var beat = 0.0;
    if input.material >= M_BROOD && input.material <= M_BROOD_BIT && distance < 90.0 { beat = heartbeat(world(input.position)); }
    var wet = 0.0;
    var slanted = normal;
    if water_quality > 0u && climate[C_DAMP].y + climate[C_DAMP].z > 0.01 && id == 0u && !input.translucent && input.emission <= 0.0 && medium == 0u {
        let at = world(input.position);
        wet = wetness(input.position, levels.y, normal.y, distance);
        total += (total * 1.1 + ambient * 0.5) * climate[C_WATER_TINT].rgb * shimmer(at, normal, distance);
        // Water fills the pores: less light comes back, and its colour is deeper.
        albedo = mix(albedo, pow(albedo, vec3<f32>(1.30)) * 0.80, wet);
    }
    if input.material == M_BROOD || input.material == M_BROOD_SINEW || input.material == M_BROOD_VEIN {
        // Living flesh is always wet, and what the beat lifts catches more light.
        wet = max(wet, 0.42);
        total *= 1.0 + beat * (0.22 + 0.48 * smoothstep(0.04, 0.16, luma(texel.rgb)));
    }
    if water_quality > 0u && medium == 0u && input.fluid == 0u && climate[C_FULGURITE].w > 0.5 {
        total += pool_light(input.position, normal, input.light.x, input.screen) * occlusion;
    }
    if input.material == M_ICE_CRYSTAL { total = crystal_light(total); }
    total += rainbow_light(input.position, normal) * 1.2;
    // The lamps are the crystals themselves. Most of that light passes through them instead of lighting their faces.
    if gem(input.material) || input.material == M_DROP { total *= 0.55; }
    var color = albedo * total;
    if wet > 0.01 {
        // Every texel of a rock leans its own way. Water that stands in a hollow is nearly flat.
        let grain = hash33(floor((world(input.position) - normal * 0.01) * 16.0)) - 0.5;
        let still = smoothstep(0.7, 1.0, wet) * step(0.9, normal.y);
        var rings = BLACK;
        if still > 0.0 { rings = rain_ripples(input.position, levels.y, distance) * still; }
        let polished = normalize(normal + grain * mix(0.34, 0.05, still) * smoothstep(40.0, 6.0, distance)
            - vec3<f32>(rings.x, 0.0, rings.y));
        color += rings.z * light.clouds.sky * 0.5;
        slanted = polished;
        let facing = saturate(dot(view, polished));
        let share = fresnel(facing, 0.04) * wet;
        let air = mirrored_air(reflect(-view, polished), input.light, lamp_light(input.position, input.light.x));
        // Seen from above a wet rock mirrors next to nothing, and the lamps it does mirror are in `lamp_glare`.
        color = mix(color, with_things(input, polished, view, 0.10 * (1.0 - wet), share, smoothstep(0.045, 0.10, share), air), share * select(0.8, 1.0, rays_mirror()));
        color += lamp_glare(input.position, polished, view, input.light.x, mix(0.30, 0.13, still)) * wet;
    }

    if cover > 0.0 && snow_sparkle {
        let crystal_face = select(normal, UP, bank);
        let bright = (sun_color * smoothstep(0.3, 0.9, input.light.y) * 0.10 * light.clouds.sun + light.direct * 0.8) * cover;
        color += cover * glints(input.position, crystal_face, shining_from) * (bright * 2.4 + light.clouds.sky * input.light.y * 0.7);
        if levels.x > 0.3 {
            // Lamps close by make the snow glitter too, from above.
            color += glints(input.position, crystal_face, normalize(LAMP_ABOVE)) * lamp_light(input.position, levels.x) * 0.5 * cover;
        }
    }

    if (id == M_ICE && !under_ice) || id == M_CRYSTAL {
        let lean = vec3<f32>(ice.slope.x, 0.0, ice.slope.y);
        let polished = normalize(normal - lean);
        let facing = saturate(dot(view, polished));
        let share = fresnel(facing, 0.05) * select(0.75, 0.5, id == M_CRYSTAL) * (1.0 - ice.snow);
        let near = lamp_light(input.position, input.light.x);
        let away = reflect(-view, polished);
        var reflected: vec3<f32>;
        if sheet && ice_sky > 0.01 {
            // Wind and frost have left the ice a little dull, so clouds in it have no edges and the sun is a broad shine.
            reflected = mirrored_rough(away, 0.055, facing, moving_noise(input.screen * frame.resolution), input.light, near)
                + sun_color * light.reach * min(glitter(polished, view, shining_from, 0.0056), 24.0) / max(share, 0.02) * climate[C_GLOW].w * (1.0 - ice.snow) * ice_sky;
        } else {
            reflected = mirrored(input.position, away, input.light, near);
        }
        var known = Seen(BLACK, 0.0);
        if water_quality > 1u && input.translucent && normal.y > 0.5 && share > 0.01 {
            known = on_screen(input.position, away, moving_noise(input.screen * frame.resolution));
        }
        if known.share < 0.98 { reflected = with_things(input, polished, view, select(0.03, 0.08, sheet), share, smoothstep(0.015, 0.03, share), reflected); }
        reflected = mix(reflected, known.color, known.share);
        color = mix(color, reflected, share);
        if id == M_ICE && !sheet {
            // Pale cracks a little below the surface: they move against the face as you walk past.
            let inward = refract(-view, normal, 0.76);
            let p = world(input.position) + inward * (0.35 / max(-dot(inward, normal), 0.2));
            let plane = select(select(p.xy, p.zy, abs(normal.x) > 0.5), p.xz, abs(normal.y) > 0.5);
            let crack = textureSampleLevel(noise, noise_sampler, floor(plane * 16.0) / 16.0 / 11.0, 0.0).b;
            color += total * FLOE_CRACK * smoothstep(0.86, 1.0, crack) * 0.5;
        }
        if id == M_ICE { alpha = mix(alpha, 1.0, share); }
    }

    // ---- Things that shine by themselves ----
    var glow = BLACK;
    let strength = 6.0 * climate[C_LOW_SHAPE].z;
    if input.material == M_ICE_LAMP {
        let facets = smoothstep(0.40, 1.0, luma(input.albedo.rgb));
        let vein = mix(core, max(core, facets), climate[C_SURFACE].z);
        glow = albedo * vein * strength * input.emission * 0.42;
    } else if input.material == M_ICE_CRYSTAL {
        glow = crystal_glint(albedo, input.emission);
    } else if gem(input.material) {
        // Whole walls and crowns are made of these crystals. A weak light of their own keeps the facets and what is behind.
        let edge = pow(1.0 - saturate(dot(view, normal)), 2.0);
        glow = albedo * (0.35 + 0.65 * glow_mask(input, 0.45)) * (0.7 + 0.6 * edge) * strength * input.emission * 0.10;
        // The sun in the prism makes the tree around it shimmer from within.
        let sunlit = in_rainbow(input.position);
        if sunlit > 0.0 {
            let film = 0.5 + 0.5 * cos(6.2831853 * (dot(world(input.position), FILM_WAVES) - frame.time * 0.07 + FILM_HUES));
            glow += film * film * sunlit * 0.10;
        }
    } else if id == M_CRYSTAL {
        let mask = 0.22 + 0.78 * glow_mask(input, 0.35);
        // Deep facets look darker and richer than edges.
        let rim = pow(1.0 - saturate(dot(view, normal)), 2.0);
        var own = albedo * (0.75 + 0.9 * rim);
        // Thousands of drops hang in the Crystal Caves, so each of them shines less than amethyst.
        glow = own * mask * strength * input.emission * select(0.50, 0.13, input.material == M_DROP);
    } else if id == M_GLOW_PLANT {
        var pulse = 1.0;
        if input.material != M_GLOW_STILL && !reduced_flashing {
            pulse = 0.85 + 0.15 * sin(frame.time * 0.9 + dot(floor(world(input.position)), PULSE_STEPS));
        }
        glow = albedo * glow_mask(input, 0.34) * strength * input.emission * 0.50 * pulse;
    } else if id == M_MOLTEN || input.fluid == 2u {
        // The molten sprite group also contains fire, campfires and solid magma.
        if experimental_lava && input.fluid == 2u {
            let pos = world(input.position);
            let sky = input.light.y * climate[C_TOP].w;
            let turn = liquid_turn(pos, input.normal, distance, true);
            if turn.cut { discard; }
            let radial = vec3<f32>(turn.radial.x, 0.0, turn.radial.y);
            let rounded = normalize(mix(normal, radial, turn.roundness));
            let wall = abs(normal.y) < 0.35;
            var contact = LavaContact();
            if distance < 29.0 && normal.y > -0.35 {
                contact = lava_contact(pos, normal);
            }
            var grade = rounded;
            if !wall {
                let slope = fluid_slope(pos, input.fluid, distance);
                grade = normalize(vec3<f32>(slope.x, 1.0, slope.y)) * sign(normal.y);
            }
            let drop = cascade(pos, input.normal, input.fluid, distance, view);
            let steps = drop.x;
            let over = vec3<f32>(drop.yz, 0.0);
            let front = SOUTH;
            let lava = lava_skin(select(pos, over, steps == 1.0), select(grade, front, steps == 1.0),
                view, distance, sky, wall || steps == 1.0);
            slanted = lava.normal;
            albedo = lava.color;
            if steps > 0.0 && steps < 1.0 {
                let sheet = lava_skin(over, front, view, distance, sky, true);
                albedo = mix(albedo, sheet.color, steps);
            }
            if turn.share > 0.0 && steps < 1.0 {
                let strand = lava_skin(turn.position, turn.normal, view, distance, sky, true);
                slanted = normalize(mix(slanted, strand.normal, turn.share));
                albedo = mix(albedo, strand.color, turn.share * (1.0 - steps));
            }
            if contact.shape >= 16u && steps < 1.0 {
                let pool = lava_pool(pos, contact, view, distance, sky, Lava(albedo, slanted));
                slanted = pool.normal;
                albedo = mix(pool.color, albedo, steps);
            }
        }
        color = BLACK;
        glow = albedo * strength * 1.1;
    } else if input.material == M_BROOD_VEIN || input.material == M_BROOD_BIT || input.material == M_GLAND {
        // Only the acid in it shines, brighter as the beat goes by.
        glow = albedo * acid_in(albedo) * strength * input.emission * (0.55 + 3.0 * beat);
    } else if id == M_ICE {
        // The ice around the light of a lamp only lets a little of it through.
        glow = albedo * strength * input.emission * 0.05 + wave * strength * 0.10;
    } else if input.material == M_GILLS {
        // Only a few blocks below a giant glowcap are lamps, but all of its gills shine alike.
        glow = albedo * glow_mask(input, 0.42) * strength * 0.12;
    } else if is_shaft(input.material) {
        if input.emission > 0.0 { glow = lit_glass(texel.rgb, input.material == M_FULGURITE_FLASH) * strength; }
    } else if input.emission > 0.0 {
        // Lamps of the game and of ours: the brightest texels are the flame.
        let floor_level = select(0.42, 0.28, id == M_LAMP);
        glow = albedo * glow_mask(input, floor_level) * strength * input.emission;
        // The frost plants of Deepwild have pale petals. Only the parts that their models light up shine, and those bring
        // light of the sky into the darkest cave.
        if input.material == M_VINE_STILL { glow *= smoothstep(0.2, 0.9, input.light.y); }
    } else if input.material == M_RIPE_MOLD {
        glow = mold_glow(input, albedo) * strength * 0.06;
    }

    // A block that gives a lot of light would burn out to flat white and lose its pattern. Its brightness is held below
    // that in proportion to its own colour; the bloom still draws the halo around it.
    if input.emission > 0.0 || any(glow > BLACK) {
        let held = held_back(color + glow, albedo);
        color *= held;
        glow *= held;
    }

    // For the passes that come after: what glows is a lamp for lamp_seen.wgsl, and what shines mirrors the picture in
    // compose.wgsl.
    // A zero emission nibble leaves the high bits free for block light.
    var shining = round(saturate(levels.x) * 255.0) * 16.0;
    if input.emission > 0.0 && !is_shaft(input.material) && max(glow.r, max(glow.g, glow.b)) >= 0.02 {
        shining = lamp_data(input, albedo);
    }
    var smooth_as = wet;
    if id == M_ICE && !under_ice { smooth_as = 0.8; }
    if id == M_CRYSTAL { smooth_as = 0.5; }
    // Reserve a low smoothness value below the mirror threshold for a lava wall.
    if experimental_lava && input.fluid == 2u && abs(input.normal.y) < 0.35 {
        set_surface(input.normal, 0.063, shining);
    } else {
        set_surface(slanted, smooth_as, shining);
    }

    let pane = input.translucent && stained(input.material);
    if pane && !gem(input.material) {
        let glass = stained_glass(input, view, normal, light, color, alpha);
        color = glass.rgb;
        alpha = glass.a;
    }
    var surface = fogged_lamp(color, glow, input.position);
    if pane {
        // Alpha blending alone adds the dye colour over bright scenery.
        // Filter part of the background and leave room for other translucent layers.
        // The haze in front of a pane has no dye in it, or far windows would hang in the air after their walls have faded.
        let transmitted = behind_at(input.screen).color * mix(glass_tint(input.material), WHITE, hidden_by_air);
        let share = (1.0 - alpha) * 0.72;
        surface = (surface * alpha + transmitted * share) / (alpha + share);
        alpha += share;
    }
    return Surface(vec4<f32>(surface, alpha));
}
