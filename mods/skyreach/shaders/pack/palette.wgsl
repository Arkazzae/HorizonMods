// Colours of the sky by the height of the sun: the table BARWY and the mixing of art/vibe/pogoda.js.

struct Palette {
    top: vec3<f32>,
    horizon: vec3<f32>,
    // Light of the whole sky, and light that reaches everywhere.
    sky_light: vec3<f32>,
    ambient: vec3<f32>,
    // Light of the body that casts shadows, and where it stands.
    light: vec3<f32>,
    light_from: vec3<f32>,
    glow: vec3<f32>,
    belt: vec3<f32>,
    sun_color: vec3<f32>,
    // Light on the clouds, which stand in the sun longer than the ground does, and where it comes from.
    cloud_sun: vec3<f32>,
    cloud_from: vec3<f32>,
    stars: f32,
    aurora: f32,
    exposure: f32,
    density: f32,
    // The same without the snow that falls here.
    clear: f32,
}

// Distance times density at the end of the drawn land, see `fog_amount`: a third of its colour is gone there.
const LAST_LAND: f32 = 0.55;

const STOPS: u32 = 7u;
var<private> HEIGHT: array<f32, 7> = array<f32, 7>(-14.0, -7.0, -2.5, 1.0, 6.0, 14.0, 45.0);
var<private> TOP: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: stars
    vec4<f32>(0.004, 0.010, 0.035, 1.0), vec4<f32>(0.012, 0.034, 0.11, 0.6), vec4<f32>(0.022, 0.065, 0.22, 0.15),
    vec4<f32>(0.035, 0.11, 0.32, 0.03), vec4<f32>(0.045, 0.145, 0.40, 0.0), vec4<f32>(0.05, 0.17, 0.47, 0.0),
    vec4<f32>(0.05, 0.18, 0.54, 0.0));
var<private> HORIZON: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: aurora
    vec4<f32>(0.055, 0.098, 0.19, 1.1), vec4<f32>(0.10, 0.15, 0.32, 0.6), vec4<f32>(0.13, 0.155, 0.33, 0.15),
    vec4<f32>(0.18, 0.20, 0.36, 0.03), vec4<f32>(0.21, 0.265, 0.42, 0.0), vec4<f32>(0.23, 0.33, 0.52, 0.0),
    vec4<f32>(0.24, 0.39, 0.62, 0.0));
var<private> SKY_LIGHT: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: exposure
    vec4<f32>(0.036, 0.068, 0.150, 1.12), vec4<f32>(0.070, 0.108, 0.230, 1.08), vec4<f32>(0.115, 0.150, 0.300, 1.02),
    vec4<f32>(0.125, 0.165, 0.310, 0.98), vec4<f32>(0.130, 0.185, 0.330, 0.95), vec4<f32>(0.140, 0.205, 0.345, 0.92),
    vec4<f32>(0.150, 0.215, 0.340, 0.90));
var<private> AMBIENT: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: density of the fog, as in mod/src/sky/src/palette.rs
    vec4<f32>(0.022, 0.036, 0.072, 0.0042), vec4<f32>(0.036, 0.052, 0.102, 0.0040), vec4<f32>(0.054, 0.070, 0.128, 0.0036),
    vec4<f32>(0.056, 0.070, 0.122, 0.0022), vec4<f32>(0.058, 0.073, 0.120, 0.0016), vec4<f32>(0.060, 0.076, 0.118, 0.0013),
    vec4<f32>(0.062, 0.076, 0.110, 0.0012));
var<private> SUN: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(1.70, 0.60, 0.19), vec3<f32>(2.15, 1.02, 0.36),
    vec3<f32>(2.10, 1.28, 0.58), vec3<f32>(1.45, 1.28, 1.02));
var<private> GLOW: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.34, 0.12, 0.20), vec3<f32>(0.62, 0.20, 0.17), vec3<f32>(0.85, 0.30, 0.09),
    vec3<f32>(0.62, 0.29, 0.11), vec3<f32>(0.30, 0.19, 0.10), vec3<f32>(0.0));
var<private> BELT: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.05, 0.03, 0.10), vec3<f32>(0.17, 0.07, 0.14), vec3<f32>(0.20, 0.09, 0.15),
    vec3<f32>(0.13, 0.065, 0.10), vec3<f32>(0.04, 0.02, 0.03), vec3<f32>(0.0));

var<private> CLOUD_SUN: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.03, 0.012, 0.03), vec3<f32>(0.62, 0.20, 0.19), vec3<f32>(1.02, 0.42, 0.21),
    vec3<f32>(0.98, 0.60, 0.36), vec3<f32>(0.86, 0.66, 0.49), vec3<f32>(0.80, 0.75, 0.67));

fn palette(h: Heavens) -> Palette {
    var i = 0u;
    while i < STOPS - 2u && h.altitude > HEIGHT[i + 1u] { i += 1u; }
    let j = i + 1u;
    let k = saturate((h.altitude - HEIGHT[i]) / (HEIGHT[j] - HEIGHT[i]));

    let top = mix(TOP[i], TOP[j], k);
    let horizon = mix(HORIZON[i], HORIZON[j], k);
    let sky_light = mix(SKY_LIGHT[i], SKY_LIGHT[j], k);
    let ambient = mix(AMBIENT[i], AMBIENT[j], k);
    let sun = mix(SUN[i], SUN[j], k);

    let open = 1.0 - h.clouds;
    let clear_day = smoothstep(6.0, 38.0, h.altitude) * open;
    let grey = mix(vec3<f32>(0.075, 0.10, 0.16), vec3<f32>(0.30, 0.325, 0.385), h.daylight);
    let cloud_light = mix(vec3<f32>(0.065, 0.092, 0.165), vec3<f32>(0.215, 0.250, 0.325), h.daylight);

    var p: Palette;
    p.top = mix(top.rgb, grey * 0.85, h.clouds);
    p.horizon = mix(horizon.rgb, grey, h.clouds);
    p.sky_light = mix(sky_light.rgb, cloud_light, h.clouds) * (1.0 - 0.10 * clear_day);
    p.ambient = ambient.rgb * (1.0 - 0.05 * h.clouds - 0.12 * clear_day);
    p.glow = mix(GLOW[i], GLOW[j], k) * open;
    p.belt = mix(BELT[i], BELT[j], k) * open;
    p.stars = top.w * open;
    p.aurora = select(h.aurora, horizon.w * open, h.aurora < 0.0);
    p.exposure = sky_light.w;
    // The air of a clear day is so thin that the land would end in a hard line where the game stops drawing it. The less
    // it draws, the thicker the air.
    p.clear = max(ambient.w, LAST_LAND / max(frame.fog_render.y, 32.0)) * (1.0 - 0.20 * clear_day);
    p.density = mix(mix(p.clear, 0.005, h.snow), 0.012 + 0.006 * h.gust, h.blizzard);

    // One rose band around the whole horizon for the finale, stronger where the sun hides.
    let finale = 0.0 * open;
    p.glow += vec3<f32>(0.34, 0.07, 0.15) * finale;
    p.belt += vec3<f32>(0.26, 0.07, 0.15) * finale;
    p.horizon += vec3<f32>(0.075, 0.016, 0.040) * finale;

    if h.daylight > 0.5 {
        p.light_from = h.sun;
        p.light = sun * (1.0 - h.clouds * 0.9 + 0.07 * clear_day);
    } else {
        p.light_from = h.moon;
        p.light = vec3<f32>(0.120, 0.180, 0.310) * saturate(h.moon.y * 8.0) * (1.0 - h.daylight * 0.75) * (1.0 - h.clouds * 0.7);
    }
    // Between the last pink of the sun and the first silver of the moon the clouds are dark, so nobody sees the change.
    if h.altitude > -7.0 {
        p.cloud_from = normalize(vec3<f32>(h.sun.x, max(h.sun.y, 0.02), h.sun.z));
        p.cloud_sun = mix(CLOUD_SUN[i], CLOUD_SUN[j], k);
    } else {
        p.cloud_from = normalize(vec3<f32>(h.moon.x, max(h.moon.y, 0.05), h.moon.z));
        p.cloud_sun = vec3<f32>(0.115, 0.15, 0.235) * saturate(h.moon.y * 6.0) * smoothstep(-7.0, -10.0, h.altitude);
    }
    p.cloud_sun *= mix(1.0, 0.42, h.clouds);
    p.sun_color = mix(vec3<f32>(1.1, 0.52, 0.24), vec3<f32>(1.1, 0.86, 0.60), saturate(h.altitude / 14.0));
    if h.altitude > 20.0 { p.sun_color = vec3<f32>(1.0, 0.97, 0.90); }
    return p;
}
