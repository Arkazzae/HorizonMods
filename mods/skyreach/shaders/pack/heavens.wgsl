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
