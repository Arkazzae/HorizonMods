// The whole weather and the light in the sky, for the passes that work them out once a frame.
fn heavens() -> Heavens {
    var h = gales();
    let local = local_weather();
    h.sun = frame.sun_direction;
    h.moon = frame.moon_direction;
    h.blizzard = min(local.y, h.storm);
    h.wall_from = -h.wind;
    h.wall = h.blizzard * (0.35 + 0.65 * h.gust);
    h.altitude = degrees(asin(clamp(h.sun.y, -1.0, 1.0)));
    h.daylight = saturate((h.altitude + 9.0) / 16.0);
    h.clouds = saturate(max(local.x + local.y, local.w) * 0.85 + max(h.storm, local.w) * 0.15);
    let open = 1.0 - h.clouds;
    h.sun_disc = open * open * smoothstep(-1.0, 1.0, h.altitude);
    h.moon_disc = saturate(h.moon.y * 8.0) * (1.0 - h.daylight * 0.75) * open;
    h.aurora = -1.0;
    return h;
}

// Height of the foot of the clouds.
const CLOUD_FOOT: f32 = 192.0;

// How thick the clouds of a plain rainy day are, in blocks.
const RAIN_CLOUD: f32 = 98.0;

// How much of the rain or snow is left at a height, under clouds so many blocks thick. It thins out towards their tops, and
// above them the air is dry. Only a blizzard is the same everywhere.
fn falls_at(height: f32, thick: f32, h: Heavens) -> f32 {
    let top = CLOUD_FOOT + thick;
    return max(1.0 - smoothstep(top - 40.0, top + 5.0, height), h.blizzard);
}
