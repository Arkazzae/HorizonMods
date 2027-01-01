// The optical depth of distant precipitation.
const WEATHER_SPAN: f32 = 4096.0;
// Blocks from the camera where the curtains of a shower begin. What falls closer is the fog's business.
const CURTAINS_FROM: f32 = 72.0;
// Blocks above and below the foot of the clouds over which the thick air under them thins out. With a sharp lid, an eye
// just above it would see a line across the land at its own height.
const LID: f32 = 40.0;
// Cloud cover, height in blocks, precipitation, and 1 + vertical development.
fn weather_over(at: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(weather_map, noise_sampler, at / WEATHER_SPAN, 0.0);
}

fn forward(cosine: f32, g: f32) -> f32 {
    // Henyey and Greenstein (1941), 1 where light scatters evenly.
    let k = g * g;
    return (1.0 - k) / pow(1.0 + k - 2.0 * g * cosine, 1.5);
}

// How hard it snows out of this weather, 0-1.
fn falls(weather: vec4<f32>) -> f32 {
    return saturate(weather.x * 2.0) * (0.35 + 0.65 * saturate(weather.z * 2.0));
}

struct Falling {
    // How much the curtains take away, as an optical depth, and how far away they hang.
    depth: f32,
    distance: f32,
    // Blocks of the way on which it snows as it does around the camera. All of it when there is no map.
    here: f32,
}

// Along a ray from `origin` in the world to `reach` blocks away, in so many steps.
fn falling(origin: vec3<f32>, direction: vec3<f32>, reach: f32, steps: u32, dither: f32) -> Falling {
    var seen = Falling(0.0, 900.0, reach);
    if climate[C_CLOUD_FROM].w < 0.5 || reach <= CURTAINS_FROM * 0.5 { return seen; }
    let foot = climate[C_CLOUDS].x + 12.0;
    let blizzard = climate[C_WEATHER].y;
    var where_ = 0.0;

    // It snows below the clouds only. This is the stretch of the way that lies there.
    var from_ = 0.0;
    var to = reach;
    let climb = foot + LID - origin.y;
    let lid = climb / direction.y;
    if climb < 0.0 {
        from_ = select(reach, lid, direction.y < -1e-3);
    } else if direction.y > 1e-3 {
        to = min(to, lid);
    }
    seen.here = 0.0;
    if to > from_ {
        let around = max(falls(weather_over(origin.xz)), 0.05);
        let first = max(from_, CURTAINS_FROM * 0.5);
        let stretch = pow(max(to / first, 1.0), 1.0 / f32(steps));
        let lean = vec2<f32>(4.0, 2.0) * 0.11;
        seen.here = (min(first, to) - from_) * saturate(climb / (2.0 * LID));
        var start = first;
        for (var i = 0u; i < steps; i += 1u) {
            let end = start * stretch;
            let p = origin + direction * mix(start, end, dither);
            // Snow leaves the cloud together and arrives later the further the wind carried it.
            let below = foot - p.y;
            let out_of = p.xz - lean * below;
            let way = (end - start) * saturate(0.5 + below / (2.0 * LID));
            let weather = weather_over(out_of);
            seen.here += min(falls(weather) / around, 1.0) * way;
            if weather.z > 0.02 {
                let streaks = textureSampleLevel(noise, noise_sampler, (out_of + climate[C_CLOUD_DRIFT].xy) / 160.0, 0.0).r;
                let more = weather.z * (0.25 + 1.5 * streaks * streaks) * way * 0.0105 * smoothstep(CURTAINS_FROM, CURTAINS_FROM * 2.4, start);
                seen.depth += more;
                where_ += start * more;
            }
            start = end;
        }
    }
    // In a blizzard it is the same everywhere.
    seen.here = mix(seen.here, reach, blizzard);

    if seen.depth > 0.0 { seen.distance = where_ / seen.depth; }
    return seen;
}

// Fog is thick where it snows and thin elsewhere, so a way that leaves the shower around the camera gets clear again.
// The first `room` blocks lie in the air of the room around the camera.
fn thick_way(distance: f32, here: f32, room: f32) -> f32 {
    let thick = climate[C_GRID].w;
    let clear = min(climate[C_BOUNCE].w, thick);
    let rest = distance - room;
    // The air of a special place begins some way off (places.wgsl).
    return room * climate[C_FOG].w + max(rest - climate[C_PLACE].y, 0.0) * clear + min(here, rest) * (thick - clear);
}

// The light of the curtains, and what they add at a stroke of lightning.
struct Curtain { light: vec3<f32>, flash: f32 }

fn curtain(origin: vec3<f32>, direction: vec3<f32>, snow: Falling) -> Curtain {
    let distance = snow.distance;
    let cosine = dot(direction, climate[C_CLOUD_FROM].xyz);
    let light = climate[C_CLOUD_SKY].rgb * 0.80 + climate[C_CLOUD_SUN].rgb * (0.07 + 0.05 * min(forward(cosine, 0.6), 6.0));
    // Fog hides them as it hides the land, or land that is lost in it would stand out against the storm behind.
    let haze = max(1.0 - exp(-pow(distance * climate[C_CLOUD_SUN].w, 1.6)), fog_amount(thick_way(distance, snow.here, 0.0), 1.0));
    var flash = 0.0;
    if climate[C_FLASH].w > 0.0 {
        let near = length(climate[C_FLASH].xyz - origin - direction * distance) / 190.0;
        flash = 0.55 / (1.0 + near * near) * (1.0 - haze * flash_hidden()) + flash_in_air(direction) * haze;
    }
    return Curtain(mix(light, calm_gradient(direction), haze), flash);
}

// How much of a flash behind it thick haze can hide: most of it, and in a blizzard all, where only the white air shines.
fn flash_hidden() -> f32 {
    return mix(0.75, 1.0, smoothstep(0.004, 0.07, climate[C_FOG].w));
}
