// Feathers of ice and ripples of tiny clouds far above the heaps, thin enough to be flat.
fn cirrus(direction: vec3<f32>) -> vec4<f32> {
    let strength = climate[C_CLOUD_SKY].w;
    if cloud_quality == 0u || strength <= 0.0 || direction.y < 0.02 { return vec4<f32>(0.0); }
    let p = direction.xz / (direction.y + 0.24) * 0.34;
    let drift = climate[C_CLOUD_DRIFT].xy / CLOUD_TILE;
    let turned = vec2<f32>(p.x * 0.89 + p.y * 0.45, p.y * 0.89 - p.x * 0.45);
    let shear = textureSampleLevel(noise, noise_sampler, turned * 0.47 + drift, 0.0).rg - 0.5;
    let wisps = turned + shear * vec2<f32>(0.12, 0.046);
    let hair = textureSampleLevel(cloud_map, cloud_map_sampler, wisps + drift, 0.0).g;
    let flock = textureSampleLevel(cloud_map, cloud_map_sampler, wisps * 2.2 + 0.31 + drift, 0.0).b;
    // Along the hair every patch ends a little further on or earlier, or its rim would be a comb.
    let patches = textureSampleLevel(noise, noise_sampler, p * 0.31 + vec2<f32>(0.89, 0.45) * (hair - 0.4) * 0.16 + 0.4 + drift, 0.0).r;
    let uneven = textureSampleLevel(noise, noise_sampler, p * 1.3 + 0.7 + drift, 0.0).g;
    let amount = (hair * smoothstep(0.05, 0.70, hair) * (0.45 + 0.70 * uneven) * smoothstep(0.35, 0.95, patches) * 0.50 + flock * smoothstep(0.50, 0.20, patches) * 0.26)
        * strength * 0.72 * smoothstep(0.05, 0.40, direction.y);
    let cosine = dot(direction, climate[C_CLOUD_FROM].xyz);
    let light = climate[C_CLOUD_SUN].rgb * (0.70 + 0.10 * min(forward(cosine, 0.7), 6.0)) + climate[C_CLOUD_SKY].rgb * 0.35;
    return vec4<f32>(light * amount, amount);
}
