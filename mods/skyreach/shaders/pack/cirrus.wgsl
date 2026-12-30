// Thin patches of ice above the cloud banks.
fn cirrus(direction: vec3<f32>) -> vec4<f32> {
    let strength = climate[C_CLOUD_SKY].w;
    if cloud_quality == 0u || strength <= 0.0 || direction.y < 0.05 { return vec4<f32>(0.0); }
    // Stereographic coordinates preserve local angles. Projecting onto a
    // flat ceiling compressed the wisps into a fan at low elevations.
    let p = direction.xz * (0.72 / (1.0 + direction.y));
    let drift = climate[C_CLOUD_DRIFT].xy / CLOUD_TILE;
    let turned = vec2<f32>(p.x * 0.89 + p.y * 0.45, p.y * 0.89 - p.x * 0.45);
    let shear = textureSampleLevel(noise, noise_sampler, turned * 0.87 + drift, 0.0).rg - 0.5;
    let wisps = turned + shear * vec2<f32>(0.056, 0.026);
    let cloud = textureSampleLevel(cloud_map, cloud_map_sampler, wisps * 2.4 + drift, 0.0);
    // Let the wind pull small tufts out of the patches. Streaks spanning
    // the whole sky otherwise resemble a second set of light shafts.
    let tuft = textureSampleLevel(noise, noise_sampler, wisps * 3.2 + drift, 0.0).rg;
    let cover = smoothstep(0.39, 0.77, 0.42 * cloud.a + 0.38 * tuft.r + 0.20 * tuft.g);
    let amount = (0.095 * cover * (0.35 + 0.65 * cloud.g) + 0.048 * cloud.b)
        * strength * smoothstep(0.05, 0.40, direction.y);
    let cosine = dot(direction, climate[C_CLOUD_FROM].xyz);
    let light = climate[C_CLOUD_SUN].rgb * (0.70 + 0.10 * min(forward(cosine, 0.7), 6.0)) + climate[C_CLOUD_SKY].rgb * 0.35;
    return vec4<f32>(light * amount, amount);
}
