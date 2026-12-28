// Adapted from Horizon a397cae, Game::weather_geometry, LGPL-3.0-or-later.
fn streaks(
    game: &mut Game<'_>,
    camera: glam::DVec3,
    alpha: f64,
) -> Vec<horizon_client::weather::Vertex> {
    use horizon_client::weather;
    let (intensity, _) = game.view_weather(alpha as f32);
    if intensity <= 0.0 {
        return Vec::new();
    }
    let atlas = &game.gui.atlas;
    let (Some(rain_tex), Some(snow_tex)) = (
        atlas.sprites.get("environment/rain").copied(),
        atlas.sprites.get("environment/snow").copied(),
    ) else {
        return Vec::new();
    };
    let [cx, cy, cz] = camera.to_array().map(|v| v.floor() as i32);
    // The 32x32 direction table supports at most a 15-block radius.
    let radius = game.settings.weather_radius.clamp(0, 15);
    let eye = camera.to_array();
    let view = game
        .view_frustum
        .as_ref()
        .filter(|_| game.pack_ids.is_none() && game.native_shaders.picked.is_empty());
    let mut rain = Vec::new();
    let mut flakes = Vec::new();
    // Saturation keeps extreme camera coordinates from overflowing the loop.
    for z in cz.saturating_sub(radius)..=cz.saturating_add(radius) {
        for x in cx.saturating_sub(radius)..=cx.saturating_add(radius) {
            let top = game.rain_height(x, z);
            let y0 = cy.saturating_sub(radius).max(top);
            let y1 = cy.saturating_add(radius).max(top);
            if y1 == y0 {
                continue;
            }
            if let Some(view) = view {
                let (lo, hi) = weather::column_bounds(x, y0, y1, z, eye);
                if !view.intersects(glam::Vec3::from_array(lo), glam::Vec3::from_array(hi)) {
                    continue;
                }
            }
            let Some(chunk) = game.world.chunks.get(&(x >> 4, z >> 4)) else {
                continue;
            };
            let biome = game.res.biomes().get(chunk.biome(x, cy, z));
            // Dry biomes never use a previous wet result. The current
            // height map, biome and light are sampled on every frame.
            if !biome.precipitation {
                continue;
            }
            let Some(snow) =
                pulse::snowline::at([x, cy, z], biome.temperature, biome.frozen, || {
                    biome.snows_at(x, cy, z)
                })
            else {
                continue;
            };
            let light = chunk.light(x & 15, top.max(cy), z & 15);
            let coords = i32::from(light & 15) << 4 | i32::from(light >> 4) << 20;
            // Snow brightens both light channels before packing.
            let lc = if snow {
                let (block, sky) = (coords >> 4 & 15, coords >> 20 & 15);
                ((block * 3 + 15) / 4) << 4 | ((sky * 3 + 15) / 4) << 20
            } else {
                coords
            };
            let batch = if snow { &mut flakes } else { &mut rain };
            if batch.is_empty() {
                batch.reserve_exact((2 * radius + 1).pow(2) as usize);
            }
            batch.push(weather::Column {
                x,
                z,
                bottom_y: y0,
                top_y: y1,
                u_offset: 0.0,
                v_offset: 0.0,
                light_coords: lc,
            });
        }
    }

    // Keep rain before snow without growing or copying a second vertex array.
    let mut out = Vec::with_capacity(4 * (rain.len() + flakes.len()));
    for (columns, snow, r) in [(rain, false, rain_tex), (flakes, true, snow_tex)] {
        let rect = [r.u0, r.v0, r.u1 - r.u0, r.v1 - r.v0];
        for column in columns {
            let parameters = game.weather_parameters.get(column.x, column.z);
            out.extend(weather::vertices(
                &column, parameters, snow, eye, radius, intensity, rect,
            ));
        }
    }
    out
}
