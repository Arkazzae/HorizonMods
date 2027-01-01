// Linear light at seven solar elevations, from deep night to a clear high sun.
// The low sun also depends on which side of the sky it occupies.

struct Palette {
    top: vec3<f32>,
    horizon: vec3<f32>,
    // Light of the whole sky, and light that reaches everywhere.
    sky_light: vec3<f32>,
    ambient: vec3<f32>,
    // Light of the sky on the clouds themselves.
    cloud_sky: vec3<f32>,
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
    vec4<f32>(0.003, 0.008, 0.021, 1.0), vec4<f32>(0.009, 0.024, 0.070, 0.6), vec4<f32>(0.018, 0.047, 0.134, 0.15),
    vec4<f32>(0.026, 0.079, 0.196, 0.03), vec4<f32>(0.032, 0.110, 0.255, 0.0), vec4<f32>(0.036, 0.136, 0.318, 0.0),
    vec4<f32>(0.021, 0.105, 0.315, 0.0));
var<private> HORIZON: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: aurora
    vec4<f32>(0.032, 0.056, 0.098, 1.1), vec4<f32>(0.072, 0.094, 0.173, 0.6), vec4<f32>(0.135, 0.126, 0.216, 0.15),
    vec4<f32>(0.178, 0.169, 0.238, 0.03), vec4<f32>(0.196, 0.222, 0.289, 0.0), vec4<f32>(0.195, 0.284, 0.392, 0.0),
    vec4<f32>(0.149, 0.273, 0.453, 0.0));
var<private> SKY_LIGHT: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: exposure
    vec4<f32>(0.039, 0.062, 0.104, 1.16), vec4<f32>(0.062, 0.095, 0.173, 1.12), vec4<f32>(0.096, 0.128, 0.209, 1.06),
    vec4<f32>(0.112, 0.152, 0.225, 1.00), vec4<f32>(0.121, 0.170, 0.254, 0.96), vec4<f32>(0.133, 0.195, 0.276, 0.93),
    vec4<f32>(0.149, 0.210, 0.305, 0.90));
var<private> AMBIENT: array<vec4<f32>, 7> = array<vec4<f32>, 7>( // w: density of the fog, as in mod/src/sky/src/palette.rs
    vec4<f32>(0.023, 0.034, 0.050, 0.0033), vec4<f32>(0.034, 0.046, 0.078, 0.0032), vec4<f32>(0.045, 0.057, 0.093, 0.0029),
    vec4<f32>(0.045, 0.059, 0.087, 0.0019), vec4<f32>(0.046, 0.061, 0.086, 0.0014), vec4<f32>(0.049, 0.065, 0.088, 0.0011),
    vec4<f32>(0.051, 0.067, 0.085, 0.0010));
var<private> SUN: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(1.54, 0.49, 0.18), vec3<f32>(2.05, 0.96, 0.37),
    vec3<f32>(2.04, 1.32, 0.67), vec3<f32>(1.49, 1.32, 1.10));
var<private> GLOW: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.14, 0.042, 0.050), vec3<f32>(0.61, 0.163, 0.067), vec3<f32>(1.04, 0.335, 0.053),
    vec3<f32>(0.84, 0.350, 0.066), vec3<f32>(0.44, 0.224, 0.061), vec3<f32>(0.0));
var<private> BELT: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.05, 0.03, 0.10), vec3<f32>(0.17, 0.07, 0.14), vec3<f32>(0.20, 0.09, 0.15),
    vec3<f32>(0.13, 0.065, 0.10), vec3<f32>(0.04, 0.02, 0.03), vec3<f32>(0.0));

var<private> CLOUD_SUN: array<vec3<f32>, 7> = array<vec3<f32>, 7>(
    vec3<f32>(0.0), vec3<f32>(0.025, 0.012, 0.020), vec3<f32>(0.63, 0.198, 0.113), vec3<f32>(1.09, 0.443, 0.163),
    vec3<f32>(1.04, 0.612, 0.289), vec3<f32>(0.96, 0.718, 0.444), vec3<f32>(0.84, 0.804, 0.736));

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

    // The sun rises in the east (+X). Take the colour from its direction
    // so the morning stays continuous when the game clock wraps.
    let low = smoothstep(-12.0, -2.0, h.altitude) * (1.0 - smoothstep(10.0, 40.0, h.altitude));
    let evening = low * smoothstep(0.0, 0.65, -h.sun.x);
    let morning = low * smoothstep(0.0, 0.65, h.sun.x);
    let warmth = vec3<f32>(1.0) + vec3<f32>(0.12, -0.07, -0.27) * evening
        + vec3<f32>(-0.045, 0.035, 0.16) * morning;
    let open = 1.0 - h.clouds;
    let clear_day = smoothstep(6.0, 38.0, h.altitude) * open;
    let squall = (h.storm - h.blizzard) * (0.74 + 0.26 * h.gust);
    let grey = mix(vec3<f32>(0.043, 0.066, 0.093), vec3<f32>(0.232, 0.274, 0.308), h.daylight)
        * mix(vec3<f32>(1.0), vec3<f32>(0.46, 0.58, 0.66), squall);
    let veil = mix(vec3<f32>(0.055, 0.079, 0.106), vec3<f32>(0.196, 0.234, 0.268), h.daylight)
        * (1.0 - 0.53 * squall);
    // The grey above is what stands at the horizon. Overhead an overcast sky is about three times as bright (CIE), and
    // that is where the ground gets its light from. Falling snow evens the sky out.
    let overhead = mix(1.0, mix(2.6, 1.7, h.snow), h.daylight);

    var p: Palette;
    p.top = mix(top.rgb, grey * 0.85, h.clouds);
    let lit_air = horizon.rgb + vec3<f32>(0.038, 0.009, -0.033) * evening
        + vec3<f32>(0.016, 0.014, 0.023) * morning;
    p.horizon = mix(lit_air, grey, h.clouds);
    p.cloud_sky = mix(sky_light.rgb, veil, h.clouds) * (1.0 - 0.20 * clear_day);
    p.sky_light = mix(sky_light.rgb, veil * overhead, h.clouds) * (1.0 - 0.20 * clear_day);
    p.ambient = ambient.rgb * (1.0 - 0.05 * h.clouds - 0.27 * clear_day);
    p.glow = mix(GLOW[i], GLOW[j], k) * warmth * open;
    p.belt = mix(BELT[i], BELT[j], k) * open;
    p.stars = top.w * open;
    p.aurora = select(h.aurora, horizon.w * open, h.aurora < 0.0);
    // The eye opens up when rain takes the sun away. A thunderstorm stays dark.
    p.exposure = sky_light.w * (1.0 + 0.32 * h.clouds * h.daylight * (1.0 - h.storm));
    // The air of a clear day is so thin that the land would end in a hard line where the game stops drawing it. The less
    // it draws, the thicker the air.
    p.clear = max(ambient.w, LAST_LAND / max(frame.fog_render.y, 32.0)) * (1.0 - 0.26 * clear_day - 0.13 * evening * open);
    p.density = max(p.clear, mix(0.005 * h.snow, 0.010 + 0.029 * h.gust * h.gust, h.blizzard));
    p.density += squall * (0.004 + 0.005 * h.gust);

    if h.daylight > 0.5 {
        p.light_from = h.sun;
        let daylight = mix(vec3<f32>(1.0), vec3<f32>(1.04, 0.96, 0.82), clear_day);
        p.light = sun * warmth * daylight * (1.0 - h.clouds * 0.9 + 0.07 * clear_day);
    } else {
        p.light_from = h.moon;
        p.light = vec3<f32>(0.125, 0.174, 0.236) * saturate(h.moon.y * 8.0) * (1.0 - h.daylight * 0.75) * (1.0 - h.clouds * 0.7);
    }
    // Between the last pink of the sun and the first silver of the moon the clouds are dark, so nobody sees the change.
    if h.altitude > -7.0 {
        p.cloud_from = normalize(vec3<f32>(h.sun.x, max(h.sun.y, 0.02), h.sun.z));
        p.cloud_sun = mix(CLOUD_SUN[i], CLOUD_SUN[j], k) * warmth;
    } else {
        p.cloud_from = normalize(vec3<f32>(h.moon.x, max(h.moon.y, 0.05), h.moon.z));
        p.cloud_sun = vec3<f32>(0.115, 0.15, 0.235) * saturate(h.moon.y * 6.0) * smoothstep(-7.0, -10.0, h.altitude);
    }
    p.cloud_sun *= mix(1.0, 0.42, h.clouds);
    let gold = mix(vec3<f32>(1.14, 0.48, 0.18), vec3<f32>(1.08, 0.84, 0.55), saturate(h.altitude / 14.0));
    p.sun_color = mix(gold * warmth, vec3<f32>(1.0, 0.97, 0.90), smoothstep(14.0, 32.0, h.altitude));
    return p;
}
