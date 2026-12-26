// Terrain: warm lamps against cold ambient light, soft snow, ice, crystals, plants, string lights and syrup. Water is in
// water.wgsl.

override snow_sparkle: bool = true;

fn world(position: vec3<f32>) -> vec3<f32> {
    return position + frame.camera_position;
}

// Which texels of a glowing block shine, 0-1. A map in the resources says it exactly, otherwise bright texels do.
fn glow_mask(input: MaterialInput, floor_level: f32) -> f32 {
    // Our `*_glow` sprites hold nothing but the glowing texels.
    if (input.tags & 1u) != 0u { return 1.0; }
    if block_pbr_maps() {
        let map = block_specular_map(input.uv);
        if any(map != vec4<f32>(0.0)) { return select(map.a, 0.0, map.a > 0.998); }
    }
    let c = input.albedo.rgb;
    let brightness = 0.5 * (luma(c) + max(c.r, max(c.g, c.b)));
    return smoothstep(floor_level, floor_level + 0.22, brightness);
}

// Bulbs go on and off on their own, at most about once a second each.
fn blink(position: vec3<f32>, normal: vec3<f32>) -> f32 {
    let bulb = floor((world(position) - normal * 0.02) * 2.0);
    let phase = hash31(bulb) * 20.0;
    if reduced_flashing { return 0.75 + 0.25 * sin(frame.time * 0.8 + phase); }
    let step_now = floor(frame.time * 1.6 + phase);
    return 0.06 + 0.94 * step(0.35, hash21(vec2<f32>(step_now, phase)));
}

// Glints of single crystals: every sixteenth of a block has its own tilt and flashes when it mirrors the light at you.
fn glints(position: vec3<f32>, normal: vec3<f32>, light_from: vec3<f32>) -> f32 {
    let distance = length(position);
    if !snow_sparkle || distance > 26.0 { return 0.0; }
    let cell = floor((world(position) - normal * 0.01) * 16.0);
    let tilt = hash33(cell) * 2.0 - 1.0;
    let mirror = normalize(normal + tilt * 0.85);
    let halfway = normalize(light_from - position / max(distance, 1e-3));
    // Up close a sixteenth of a block is a big square, and a crystal should stay a point.
    let inside = abs(fract((world(position) - normal * 0.01) * 16.0) - 0.5) * (1.0 - abs(normal));
    let point = step(max(inside.x, max(inside.y, inside.z)), clamp(distance * 0.035, 0.09, 0.5));
    return point * smoothstep(0.993, 0.9995, dot(mirror, halfway)) * (1.0 - smoothstep(14.0, 26.0, distance));
}

// Wind lays snow in long low ridges. Tilts the top of the snow by them, a sixteenth of a block at a time; `w` is how high
// the place lies between 0 and 1.
fn drifted(position: vec3<f32>) -> vec4<f32> {
    let near = smoothstep(56.0, 16.0, length(position));
    if near <= 0.0 { return vec4<f32>(0.0, 1.0, 0.0, 0.5); }
    let p = (floor(world(position).xz * 16.0) + 0.5) / 16.0;
    // Along and across the usual wind.
    let at = vec2<f32>(dot(p, vec2<f32>(0.943, 0.333)) / 46.0, dot(p, vec2<f32>(-0.333, 0.943)) / 17.0);
    let e = 0.012;
    let here = textureSampleLevel(noise, noise_sampler, at, 0.0).rg;
    let along = textureSampleLevel(noise, noise_sampler, at + vec2<f32>(e, 0.0), 0.0).rg;
    let across = textureSampleLevel(noise, noise_sampler, at + vec2<f32>(0.0, e), 0.0).rg;
    let mixed = vec2<f32>(0.6, 0.4);
    let slope = vec2<f32>(dot(along - here, mixed), dot(across - here, mixed)) * near * vec2<f32>(2.2, 4.0);
    let tilt = vec2<f32>(slope.x * 0.943 - slope.y * 0.333, slope.x * 0.333 + slope.y * 0.943);
    return vec4<f32>(normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y)), mix(0.5, dot(here, mixed), near));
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

// How thick syrup is where it falls: a slow and heavy cousin of `veil` in water.wgsl.
fn runs(side: f32, height: f32) -> f32 {
    let t = frame.time;
    let sway = textureSampleLevel(noise, noise_sampler, vec2<f32>(side * 0.09, height * 0.016 + t * 0.012), 0.0).r - 0.5;
    let s = side + sway * 0.5;
    let ropes = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 0.13, height * 0.008 + t * 0.014), 1.0).r;
    let strands = textureSampleLevel(noise, noise_sampler, vec2<f32>(s * 0.40 + 0.3, height * 0.020 + t * 0.034), 2.0).g;
    return ropes * 0.82 + strands * 0.18;
}

fn material(input: MaterialInput) -> Surface {
    let id = looks_like(input.material);
    // Still syrup is the water of its grotto. Where it falls it has no foam and nothing shows through.
    if input.fluid == 1u && (id != M_SYRUP || abs(input.normal.y) > 0.35) { return Surface(water(input)); }

    let normal = input.normal;
    // The tint with ambient occlusion, without the shade of the face.
    let tint = min(input.shaded_tint.rgb / vanilla_shade(normal), vec3<f32>(1.0));
    let occlusion = max(tint.r, max(tint.g, tint.b));
    var albedo = input.albedo.rgb * tint / max(occlusion, 1e-3);

    var soft = 0.0;
    if id == M_SNOW { soft = 0.45; }
    if id == M_PLANT || id == M_LEAVES || id == M_GLOW_PLANT { soft = 0.7; }
    var leaning = normal;
    var ridge = 0.5;
    if id == M_SNOW && normal.y > 0.99 {
        let drift = drifted(input.position);
        leaning = drift.xyz;
        ridge = drift.w;
    }
    let light = lit_relief(input.position, normal, leaning, input.light, occlusion, soft, input.screen);
    var total = light.total * (0.78 + 0.44 * ridge) + input.colored_light * 1.2;
    let distance = length(input.position);
    let view = -input.position / max(distance, 1e-3);
    var alpha = input.albedo.a;
    // Sheets of ice under the open sky have a look of their own, see ice.wgsl.
    let sheet = id == M_ICE && input.translucent && normal.y > 0.5 && climate[C_TOP].w > 0.0 && input.light.y > 0.3;
    var ice = Ice(albedo, alpha, 0.0, vec2<f32>(0.0));
    if sheet {
        ice = open_ice(input, view, normal);
        albedo = ice.color;
        alpha = ice.alpha;
    } else if id == M_ICE && input.translucent && climate[C_TOP].w > 0.0 && input.light.y > 0.3 {
        if normal.y < -0.5 { albedo = floe_below(input); } else { albedo = floe_side(input); }
        alpha = 0.92;
        // Most of the low sun goes into the ice and comes out blue somewhere else, so no side of a floe is a white stripe.
        total = max(total - light.direct * vec3<f32>(0.84, 0.72, 0.62), light.total * 0.1);
    }

    // The mod draws the strings itself: a grey glass sprite, which carries the twinkle, coloured by the vertex.
    let strung = id == M_STRUNG || id == M_TORN;
    var glass = input.albedo.rgb;
    if strung {
        // The broken ones of the trench stutter in their texture. Less flashing holds them at a steady half light.
        if id == M_TORN && reduced_flashing { glass = vec3<f32>(0.3); }
        albedo = glass * input.tint.rgb;
    }

    if id == M_LEAVES || id == M_PLANT || id == M_GLOW_PLANT {
        // Against the sun leaves glow from within, a little more yellow than they are.
        let against = saturate(dot(-view, climate[C_LIGHT_FROM].xyz));
        total += climate[C_LIGHT].rgb * light.reach * vec3<f32>(0.75, 0.85, 0.30) * (0.12 + 0.9 * against * against * against);
        total += (climate[C_SKY_LIGHT].rgb * input.light.y + climate[C_AMBIENT].rgb) * 0.45 * occlusion;
    }
    if id == M_SNOW {
        // Light spreads inside snow, so its shadows are never black, only blue.
        total += climate[C_SKY_LIGHT].rgb * vec3<f32>(0.10, 0.16, 0.28) * input.light.y;
    }
    if frame.eye_in == 1u && climate[C_WAVES].z > 0.0 {
        // Under water the light of the sky takes a step off with every block, which tells how deep a surface lies. No such
        // light reaches the Inner Earth, so its lakes get the pattern of a few blocks.
        let depth = select(15.0 * (1.0 - input.light.y) + 1.0, 4.0, climate[C_CEILING].r > 0.0);
        let shining_from = select(climate[C_LIGHT_FROM].xyz, vec3<f32>(0.520, 0.720, 0.460), climate[C_CEILING].r > 0.0);
        let pattern = caustics(world(input.position), depth, shining_from, Sea(climate[C_WAVES].z, 0.0));
        total += (light.direct * 1.2 + climate[C_SKY_LIGHT].rgb * input.light.y * 0.7) * (pattern - 1.0) * saturate(normal.y * 0.6 + 0.4);
        total = max(total, vec3<f32>(0.0));
    }
    var wet = 0.0;
    var slanted = normal;
    if water_quality > 0u && climate[C_DAMP].y + climate[C_DAMP].z > 0.01 && id == 0u && !input.translucent && input.emission <= 0.0 && frame.eye_in == 0u {
        let at = world(input.position);
        wet = wetness(at, normal, distance);
        total += (total * 1.1 + climate[C_AMBIENT].rgb * 0.5) * climate[C_WATER_TINT].rgb * shimmer(at, normal, distance);
        // Water fills the pores: less light comes back, and its colour is deeper.
        albedo = mix(albedo, pow(albedo, vec3<f32>(1.30)) * 0.80, wet);
    }
    // Falling syrup runs down in thick ropes, honey where it is thin. The texture would show as a grid on a tall fall.
    let running = id == M_SYRUP && abs(normal.y) < 0.35;
    if running {
        let at = world(input.position);
        let side = select(at.x, at.z, abs(normal.x) > 0.5);
        let rope = runs(side, at.y);
        let bump = vec2<f32>(runs(side + 0.08, at.y), runs(side, at.y + 0.3)) - rope;
        ice.slope = bump * vec2<f32>(3.2, 0.8) / (1.0 + distance * 0.03);
        albedo = mix(vec3<f32>(1.00, 0.50, 0.110), vec3<f32>(0.52, 0.150, 0.018), smoothstep(0.36, 0.66, rope));
        total *= 1.0 + clamp(bump.x * 2.2 + bump.y * 1.2, -0.30, 0.30);
    }
    var color = albedo * total;
    if wet > 0.01 {
        // Every texel of a rock leans its own way. Water that stands in a hollow is nearly flat.
        let grain = hash33(floor((world(input.position) - normal * 0.01) * 16.0)) - 0.5;
        let still = smoothstep(0.7, 1.0, wet) * step(0.9, normal.y);
        let polished = normalize(normal + grain * mix(0.34, 0.05, still) * smoothstep(40.0, 6.0, distance));
        slanted = polished;
        let facing = saturate(dot(view, polished));
        let share = fresnel(facing, 0.04) * wet;
        let air = mirrored_air(reflect(-view, polished), input.light, lamp_light(input.position, input.light.x));
        // Seen from above a wet rock mirrors next to nothing, and the lamps it does mirror are in `lamp_glare`.
        color = mix(color, with_things(input, polished, view, 0.10 * (1.0 - wet), share, smoothstep(0.045, 0.10, share), air), share * select(0.8, 1.0, rays_mirror()));
        color += lamp_glare(input.position, polished, view, input.light.x, mix(0.30, 0.13, still)) * wet;
    }

    if id == M_SNOW {
        // Snowy grass has dirt on the same texture, so only white texels sparkle.
        let white = smoothstep(0.45, 0.75, luma(input.albedo.rgb));
        let bright = (climate[C_LIGHT].rgb * smoothstep(0.3, 0.9, input.light.y) * 0.10 + light.direct * 0.8) * white;
        color += white * glints(input.position, normal, climate[C_LIGHT_FROM].xyz) * (bright * 2.4 + climate[C_SKY_LIGHT].rgb * input.light.y * 0.7);
        if input.light.x > 0.3 {
            // Lamps close by make the snow glitter too, from above.
            color += glints(input.position, normal, normalize(vec3<f32>(0.3, 1.0, 0.2))) * lamp_light(input.position, input.light.x) * 0.5 * white;
        }
    }

    if id == M_ICE || id == M_CRYSTAL || id == M_PRISM || id == M_SYRUP {
        let lean = select(vec3<f32>(ice.slope.x, 0.0, ice.slope.y), vec3<f32>(ice.slope.x * abs(normal.z), ice.slope.y, ice.slope.x * abs(normal.x)), running);
        let polished = normalize(normal - lean);
        let facing = saturate(dot(view, polished));
        let share = fresnel(facing, 0.05) * select(0.75, 0.5, id == M_CRYSTAL || id == M_PRISM) * (1.0 - ice.snow);
        let near = lamp_light(input.position, input.light.x);
        let away = reflect(-view, polished);
        var reflected: vec3<f32>;
        if sheet {
            // Wind and frost have left the ice a little dull, so clouds in it have no edges and the sun is a broad shine.
            reflected = mirrored_rough(away, 0.055, facing, moving_noise(input.screen * frame.resolution), input.light, near)
                + climate[C_LIGHT].rgb * light.reach * min(glitter(polished, view, climate[C_LIGHT_FROM].xyz, 0.004), 24.0) / max(share, 0.02) * climate[C_GLOW].w * (1.0 - ice.snow);
        } else {
            reflected = mirrored(input.position, away, input.light, near);
        }
        var known = Seen(vec3<f32>(0.0), 0.0);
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
            color += total * vec3<f32>(0.20, 0.32, 0.42) * smoothstep(0.86, 1.0, crack) * 0.5;
        }
        if id == M_ICE { alpha = mix(alpha, 1.0, share); }
        if id == M_SYRUP { alpha = max(alpha, select(0.88, 0.97, running)); }
    }

    // ---- Things that shine by themselves ----
    var glow = vec3<f32>(0.0);
    let strength = 6.0 * climate[C_LOW_SHAPE].z;
    if id == M_CRYSTAL || id == M_PRISM {
        let mask = 0.22 + 0.78 * glow_mask(input, 0.35);
        // Deep facets look darker and richer than edges.
        let rim = pow(1.0 - saturate(dot(view, normal)), 2.0);
        var own = albedo * (0.75 + 0.9 * rim);
        if id == M_PRISM {
            let phase = dot(world(input.position), vec3<f32>(0.35, 0.5, 0.41)) + dot(view, normal) * 1.8;
            own *= 0.55 + 0.65 * (0.5 + 0.5 * cos(2.0 * PI * (phase * 0.5 + vec3<f32>(0.0, 0.33, 0.67))));
        }
        glow = own * mask * strength * max(input.emission, 0.35) * 0.62;
    } else if id == M_STRUNG {
        glow = albedo * strength * 1.3;
    } else if id == M_TORN {
        // Dim, and all but out between the flickers, so the little light there is looks wrong.
        glow = albedo * luma(glass) * strength * 1.2;
    } else if id == M_BULBS {
        glow = albedo * glow_mask(input, 0.30) * strength * 1.25 * blink(input.position, normal);
    } else if id == M_GLOW_PLANT {
        let pulse = 0.85 + 0.15 * sin(frame.time * 0.9 + dot(floor(world(input.position)), vec3<f32>(0.9, 1.7, 1.3)));
        glow = albedo * glow_mask(input, 0.34) * strength * 0.8 * pulse;
    } else if id == M_CORRUPTED {
        // Only the red texels shine, in slow waves that run through the rock.
        let red = smoothstep(0.02, 0.16, input.albedo.r - max(input.albedo.g, input.albedo.b) * 1.2);
        let p = world(input.position);
        let wave = 0.5 + 0.5 * sin(frame.time * 1.3 + p.y * 0.7 + p.x * 0.31 - p.z * 0.23);
        glow = vec3<f32>(1.0, 0.035, 0.06) * red * (0.35 + 0.9 * wave) * strength * 0.55;
    } else if id == M_MOLTEN {
        color = vec3<f32>(0.0);
        glow = albedo * strength * 1.1;
    } else if input.emission > 0.0 {
        // Lamps of the game and of ours: the brightest texels are the flame.
        let floor_level = select(0.42, 0.28, id == M_LAMP);
        glow = albedo * glow_mask(input, floor_level) * strength * mix(0.35, 1.0, input.emission);
        // A window or a paper wall fills the view, and its own block light falls on it too: less of both.
        if (input.tags & 2u) != 0u && input.emission > 0.0 {
            color *= 0.45;
            glow *= 0.3;
        }
    }
    if id == M_CANDY {
        let gloss = fresnel(saturate(dot(view, normal)), 0.03) * 0.35;
        let air = mirrored(input.position, reflect(-view, normal), input.light, vec3<f32>(0.0));
        color = mix(color, with_things(input, normal, view, 0.05, gloss, smoothstep(0.008, 0.02, gloss), air), gloss);
    }

    // A block that gives a lot of light would burn out to flat white and lose its pattern. Its brightness is held below
    // that in proportion to its own colour; the bloom still draws the halo around it.
    if (id == M_LAMP && input.emission > 0.0) || (input.emission > 0.5 && (id == 0u || id == M_CANDY || id == M_ICE)) {
        let held = held_back(color + glow, albedo);
        color *= held;
        glow *= held;
    }

    // For the passes that come after: what glows is a lamp for lamp_seen.wgsl, and what shines mirrors the picture in
    // compose.wgsl.
    var shining = max(input.emission, select(0.0, 0.6, strung)) * step(0.02, max(glow.r, max(glow.g, glow.b)));
    var smooth_as = wet;
    if id == M_ICE || id == M_SYRUP { smooth_as = 0.8; }
    if id == M_CRYSTAL || id == M_PRISM || id == M_CANDY { smooth_as = 0.5; }
    set_surface(slanted, smooth_as, shining);

    return Surface(vec4<f32>(fogged_lamp(color, glow, input.position), alpha));
}
