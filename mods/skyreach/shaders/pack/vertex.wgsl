// Things that move in the wind: water, leaves, grass. Corners at the same place always move the same way, so nothing
// tears apart.

override waving: bool = true;

// At a corner the number is whole. Two blocks with different colours must read the same there, or the surface would tear.
fn sea_open_corner(tint: vec3<f32>) -> f32 {
    return sea_bits(round(pow(tint, vec3<f32>(1.0 / 2.2)) * 255.0));
}

// How far the swell lifts still water at a place. Only Hydroflow knows the shores, so without it the sea stays low.
fn water_rise(at: vec2<f32>, sea_level: bool) -> f32 {
    let open = select(0.0, 0.25 + 0.25 * sea_state(), sea_level);
    let high = swell(at, open).height * wave_height;
    // Roll under the bank at the crest and limit the trough in shallow pools.
    let limit = select(0.20, 0.55, sea_level);
    let rise = tanh(high / limit) * limit;
    let gap = rise - 0.09;
    return rise - 0.5 * (gap + sqrt(gap * gap + 0.001));
}

// Horizon insets the sides by 0.001 and lowers exposed tops by the same
// amount. Weld them before applying any swell, even across sections.
fn fluid_corner(position: vec3<f32>) -> vec3<f32> {
    let offset = fract(frame.camera_position);
    let p = position + offset;
    let corner = round(p);
    return select(position, corner - offset, abs(p - corner) < vec3<f32>(0.002));
}

fn vertex(input: VertexInput) -> vec3<f32> {
    // Section meshes cannot place a vertex below their lowest plane.
    // Lower the thin fringe here, also when the path spans two sections.
    if input.material == M_SNOW && snow_bank(input.shaded_tint.rgb) {
        let y = fract(input.position.y + frame.camera_position.y + 0.001);
        let fall = snow_drop(input.shaded_tint.g) * (1.0 - smoothstep(0.002, 0.12, y));
        return input.position - vec3<f32>(0.0, fall, 0.0);
    }
    var position = input.position;
    // Let the last row finish loading while the plants are still below
    // the ground. Both halves meet at the same height, even in shadows.
    let grass = meadow_sprite(input.material);
    let top = input.material == M_PLANT_TOP || input.material == M_GRASS_TOP;
    let height = 1.0 - saturate(input.uv.y) + select(0.0, 1.0, top);
    var growth = 1.0;
    if grass {
        let blend = detail_blend(input.position);
        growth = 1.0 - smoothstep(0.0, 0.78, blend);
        let buried = 0.08 * smoothstep(0.56, 0.82, blend);
        position.y -= height * (1.0 - growth) + buried;
    }
    // Keep the original insets and heights of the moving mesh.
    // Still tops retain the same positions and swell in both modes.
    if input.fluid == 1u && block_stream(input.material, input.face) { return input.position; }
    if input.fluid == 2u && !experimental_lava { return position; }
    if input.fluid != 0u { position = fluid_corner(position); }
    if !waving { return position; }
    let p = position + frame.camera_position;
    if input.fluid == 2u {
        // Keep the bottom and all full-block joints pinned. Shared corners only depend on
        // their world position, so the top and the walls remain joined on flowing edges.
        let level = fract(p.y);
        let free = smoothstep(0.03, 0.20, level) * (1.0 - smoothstep(0.90, 0.995, level));
        let near = 1.0 - smoothstep(32.0, 65.0, length(position));
        if free * near == 0.0 { return position; }
        let t = frame.time;
        let fold = sin(p.x * 1.27 + p.z * 0.83 - 0.56 * t + 0.6 * sin(p.z + t * 0.23));
        let roll = sin(p.z * 1.89 - p.x * 0.54 + 0.42 * t);
        let rise = clamp(fold * 0.068 + roll * 0.041 - 0.016, -level * 0.48, (1.0 - level) * 0.82);
        // A thin tongue cools against the rock. Settle its outer ring
        // close to the floor before trimming the contact line, otherwise
        // the cut leaves a ledge floating above the ground.
        let film = 1.0 - smoothstep(0.18, 0.53, level);
        let height = mix(level + rise * free, min(level, 0.012), film);
        return position + vec3<f32>(0.0, (height - level) * near, 0.0);
    }
    let h = gales();
    if input.fluid == 1u {
        // Still water sits a ninth below its block top at any altitude.
        // Only use position so shared vertices agree across section borders.
        let away = length(position);
        let free = 1.0 - smoothstep(0.008, 0.042, abs(fract(p.y) - 0.889));
        // Flatten the toes of running water onto the bed. The level
        // belongs to the welded corner, including on the vertical face.
        let level = fract(p.y);
        if experimental_water && level > 0.005 && level < 0.80 && away < 32.0 {
            let shallow = 1.0 - smoothstep(0.07, 0.42, level);
            let hurry = sin(4.2 * p.y + frame.time * 2.7 + 0.36 * sin(p.x + p.z));
            let motion = 0.035 * hurry * wave_height * smoothstep(0.07, 0.38, level);
            let weight = (1.0 - smoothstep(23.0, 32.0, away)) * (1.0 - smoothstep(0.67, 0.80, level));
            return position + vec3<f32>(0.0, (motion - 0.48 * level * shallow) * weight, 0.0);
        }
        let sea_level = abs(p.y - SEA_LEVEL) < 0.25;
        if sea_known() && sea_level && free > 0.0 {
            // The full waves of Hydroflow. They settle before the distant land begins, which has no corners to move.
            let edge = frame.render_distance;
            let side = max(abs(position.x), abs(position.z));
            let kept = 1.0 - smoothstep(0.62 * edge, 0.94 * edge, side);
            return position + vec3<f32>(0.0, swell(p.xz, sea_open_corner(input.shaded_tint.rgb)).height * free * kept, 0.0);
        }
        if free == 0.0 || away > 120.0 || wave_height == 0.0 { return position; }
        let rise = water_rise(p.xz, sea_level);
        return position + vec3<f32>(0.0, rise * free * smoothstep(120.0, 70.0, away), 0.0);
    }
    let id = input.material;
    if id == M_AFLOAT {
        // What lies on the water rides it, or the crests would wash over it. A blossom reaches into the next block.
        let away = length(input.position);
        if away > 120.0 || wave_height == 0.0 { return input.position; }
        let rise = water_rise(p.xz, abs(p.y - SEA_LEVEL - 0.3) < 0.48 && !sea_known());
        return input.position + vec3<f32>(0.0, rise * smoothstep(120.0, 70.0, away), 0.0);
    }
    let rooted = grass || id == M_PLANT || id == M_PLANT_TOP || id == M_GLOW_PLANT;
    let whole = id == M_LEAVES || id == M_GLOW_HANGING;
    let away = length(input.position);
    if (!rooted && !whole) || away > 132.0 { return position; }

    let outside = smoothstep(0.4, 1.0, input.light.y);
    // How much of the wind gets here. A plant has one light for all its corners. Faces of leaves that share a corner may
    // have different ones, so leaves and hanging vines ask only how high they are, or they would come apart.
    let open_air = select(outside, smoothstep(SEA_LEVEL - 28.0, SEA_LEVEL, p.y), whole);
    let storm = saturate(max(h.storm, frame.thunder) * (0.45 + 0.55 * h.gust) + frame.rain * 0.20);
    let force = mix(0.58 + 0.22 * h.gust, select(1.0, 1.35, rooted), storm) * mix(0.07, 1.0, open_air);
    let wind = normalize(h.wind + vec2<f32>(1e-4, 0.0));
    let t = frame.time;
    // Gusts run over the land, every plant answers with its own trembling. In a storm plants stay bent with the wind.
    let gust = 0.5 + 0.5 * sin(dot(p.xz, PREVAILING) * 0.22 - t * 1.7 + 1.3 * sin(dot(p.xz, CROSSWIND) * 0.17));
    let flutter = sin(t * 6.3 + p.x * 2.7 - p.z * 2.3 + p.y * 0.9) * storm * open_air;
    let tremble = vec3<f32>(sin(t * 3.1 + p.x * 1.9 + p.y * 1.3), 0.5 * sin(t * 2.6 + p.z * 2.1 + p.x), sin(t * 2.8 + p.z * 1.7 - p.y * 1.1));
    let bent = mix(gust, 0.45 + 0.55 * gust, storm);
    let push = vec3<f32>(wind.x, -0.15, wind.y) * (bent * 0.13 + flutter * 0.022) + tremble * 0.030;
    // A plant is rooted: the lower edge of its picture stays put, and the upper half of a tall one goes on from where the
    // lower one ends. Leaves and hanging vines move whole, but little.
    let share = select(height * growth, 0.68, whole);
    return position + push * force * share * (1.0 - smoothstep(78.0, 132.0, away));
}
