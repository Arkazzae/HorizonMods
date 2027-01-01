// What smooth surfaces mirror: the sky with its clouds, the air of a cave, and what is on the screen.

override water_quality: u32 = 2u;

const NIGHT_MIRROR: vec3<f32> = vec3<f32>(0.86, 1.0, 1.16);

// Water and reflections share the opaque buffer. Keep its jitter even
// during the fine search so a thin post stays in the same pixel.
fn screen_uv(clip: vec4<f32>) -> vec2<f32> {
    return (clip.xy / max(clip.w, 0.01) + frame.jitter) * TO_SCREEN + 0.5;
}

// The pixel there. A place beside the screen gets the last column: a shore mostly goes on as it ends there.
fn pixel_at(uv: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(vec2<f32>(clamp(uv.x, 0.0, 0.9999), uv.y) * frame.resolution);
}

// Compare clip w on both sides, including the camera translation from view bob.
fn scene_depth(uv: vec2<f32>) -> f32 {
    let depth = textureLoad(opaque_depth, pixel_at(uv), 0);
    return 1.0 / (frame.projection_inverse[2].w * max(depth, 1e-6) + frame.projection_inverse[3].w);
}

fn fresnel(view_up: f32, straight_on: f32) -> f32 {
    return mix(straight_on, 1.0, pow(1.0 - saturate(view_up), 5.0));
}

// The sky along a mirrored ray, without the sun: whoever mirrors it knows how sharp its picture should be.
fn mirrored_sky(direction: vec3<f32>) -> vec3<f32> {
    let up = normalize(vec3<f32>(direction.x, max(abs(direction.y), 0.004), direction.z));
    let high = textureSampleLevel(sky_dome, noise_sampler, dome_uv(up), 0.0);
    return sky_gradient(up) * high.a + high.rgb;
}

// How much of the sky reaches a surface.
fn open_air(levels: vec2<f32>) -> f32 {
    return climate[C_TOP].w * smoothstep(0.1, 0.9, levels.y);
}

// What a surface mirrors where the screen has no answer: the sky, dimmed where it doesn't reach, or the air of the cave.
fn mirrored_air(direction: vec3<f32>, levels: vec2<f32>, near: vec3<f32>) -> vec3<f32> {
    let open = open_air(levels);
    var color = climate[C_FOG].rgb * 0.6 + climate[C_AMBIENT].rgb * 0.25;
    if open > 0.0 { color = mix(color, mirrored_sky(direction), open); }
    return color + near * 0.10;
}

// The same in a surface whose facets lean by `tilt` (root mean square along one axis). They smear the picture by twice their
// tilt up and down, but sideways only as far as the ray is steep. `grain` is noise the temporal pass averages.
fn mirrored_rough(way: vec3<f32>, tilt: f32, steep: f32, grain: f32, levels: vec2<f32>, near: vec3<f32>) -> vec3<f32> {
    let aside = normalize(vec3<f32>(-way.z, 0.0, way.x + 1e-5)) * tilt * 2.0 * max(steep, 0.12);
    var sum = BLACK;
    for (var i = 0u; i < 4u; i += 1u) {
        let u = (f32(i) + grain) * 0.25;
        let v = fract(u * 2.618034 + 0.37) * 2.0 - 1.0;
        // Even steps through a bell curve.
        let up = 0.62 * log(clamp(u, 0.02, 0.98) / (1.0 - clamp(u, 0.02, 0.98)));
        sum += 0.25 * mirrored_air(normalize(vec3<f32>(way.x, max(abs(way.y + tilt * 2.0 * up), 0.004), way.z) + aside * v), levels, near);
    }
    // A bright cloud looks white in the sky, because film can't hold its tint. Mirrored by dark water it is dim enough for
    // the tint to show, as brown stains, and so does the grey of its base. So what is bright or warm up there loses its
    // tint here too, but not the glow of an evening.
    let mean = sum;
    let peak = max(mean.r, max(mean.g, mean.b)) * climate[C_AMBIENT].w;
    let evening = saturate(luma(climate[C_GLOW].rgb) * 4.0);
    let warm = smoothstep(-0.30, 0.0, (mean.r - mean.b) / max(max(mean.r, mean.b), 1e-4)) * open_air(levels);
    return mix(mean, luma(mean) * NIGHT_MIRROR, max(smoothstep(0.15, 0.55, peak), warm) * mix(0.85, 0.25, evening));
}

fn mirrored(position: vec3<f32>, direction: vec3<f32>, levels: vec2<f32>, near: vec3<f32>) -> vec3<f32> {
    let open = open_air(levels);
    let body = saturate(dot(direction, climate[C_LIGHT_FROM].xyz));
    return mirrored_air(direction, levels, near) + climate[C_LIGHT].rgb * smoothstep(0.9975, 0.9992, body) * 5.0 * open * cloud_shade(position);
}

struct Seen { color: vec3<f32>, share: f32 }

// How far on_screen follows a ray, in blocks.
var<private> sight: f32 = 150.0;
// A long ray of on_screen went out of sight behind something on its way.
var<private> out_of_sight: bool = false;
// How far it was last seen, in blocks.
var<private> in_view: f32 = 0.0;

// Follows a mirrored ray over the picture until it passes behind something. Cheap, but it only knows what is on the
// screen, so the result fades out towards the edges. Screen-space reflections, as in every engine since about 2011.
// At the sides the sky would shine through that fade as a bright bar on dark water. Unless the mirror or the rays know
// what stands there, a ray goes on a little beside the screen and fades out only there.
fn on_screen(position: vec3<f32>, direction: vec3<f32>, dither: f32) -> Seen {
    let project = frame.projection * frame.view;
    let origin = project * vec4<f32>(position, 1.0);
    let ray = project * vec4<f32>(direction, 0.0);
    let reach = sight;
    let beyond = reach > 150.0;
    let beside = select(select(0.10, 0.10 * smoothstep(70.0, 100.0, length(position)), rays_mirror()), 0.0, beyond);
    var steps = select(20u, 34u, water_quality > 2u);
    // What longer strides miss, a ray of ray_mirror.wgsl finds.
    if rays_mirror() { steps = select(14u, 24u, beyond); }
    var near = 0.0;
    var hit = -1.0;
    var at = vec2<f32>(0.0);
    var ahead = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        let k = (f32(i) + 0.4 + dither * 0.6) / f32(steps);
        var t = 0.12 + k + k * k * (9.0 + reach * k * k);
        // A long stride can pass over the top of a post that it was heading for. Stop where the ray comes as far as what it
        // saw ahead, if that still stands in the way there.
        let meets = (ahead - origin.w) / ray.w;
        if meets > near && meets < t {
            let there = scene_depth(screen_uv(origin + ray * meets));
            if abs(there - ahead) < 1.0 { t = clamp((there - origin.w) / ray.w + 0.05, near, t); }
        }
        let point = origin + ray * t;
        let uv = screen_uv(point);
        if point.w <= 0.05 || any(abs(uv - 0.5) >= vec2<f32>(0.5 + beside, 0.5)) { break; }
        ahead = scene_depth(uv);
        let behind = point.w - ahead;
        // Things have some thickness, but not without end: a ray may pass behind a post and go on.
        if behind > 0.0 && behind < 0.6 + (t - near) * 1.4 {
            hit = t;
            for (var j = 0u; j < 6u; j += 1u) {
                let middle = (near + hit) * 0.5;
                let point = origin + ray * middle;
                if point.w > scene_depth(screen_uv(point)) { hit = middle; } else { near = middle; }
            }
            let end = origin + ray * hit;
            at = screen_uv(end);
            let slipped = end.w - scene_depth(at) > 0.1 + 2.0 * (hit - near);
            if !slipped || !beyond {
                in_view = hit;
                break;
            }
            // A long ray that slipped behind a post may still meet the land further back. Close by it may just as well have
            // met the underside of something, and without rays only the mirror knows that.
            out_of_sight = true;
            hit = -1.0;
            if t < 64.0 && !rays_mirror() { break; }
        }
        if behind <= 0.0 { in_view = t; }
        near = t;
    }
    if hit < 0.0 { return Seen(BLACK, 0.0); }
    let margin = min(at, 1.0 - at);
    let color = textureLoad(opaque_color, pixel_at(at), 0).rgb;
    return Seen(color, smoothstep(0.0, 0.10, min((margin.x + beside) * 1.6, margin.y)));
}
