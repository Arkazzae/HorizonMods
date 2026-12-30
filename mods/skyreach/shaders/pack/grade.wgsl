// Exposure, and on the surface a soft hand on what is brighter than snow in the shade: the film curve alone would turn
// every sunny snowfield into flat white. The colour is pressed as a whole, so it keeps its hue.
fn exposed(color: vec3<f32>) -> vec3<f32> {
    let c = color * climate[C_AMBIENT].w * exposure_scale;
    let peak = max(c.r, max(c.g, c.b));
    let knee = 0.42;
    if peak <= knee || climate[C_SURFACE].x <= 0.0 { return c; }
    let over = peak - knee;
    let pressed = knee + over / (1.0 + over * 0.42);
    return c * mix(1.0, pressed / peak, climate[C_SURFACE].x);
}

// The same scene-linear grade feeds the hand and the world. Contrast follows
// luminance so it cannot change the hue, even close to black. The film curve
// still handles display white and HDR headroom in the final pass.
fn graded(color: vec3<f32>) -> vec3<f32> {
    let y = max(luma(color), 0.0);
    let shade = climate[C_SHADE];
    let shine = climate[C_SHINE];
    let lean = mix(shade.rgb, shine.rgb, smoothstep(0.02, 0.50, y));
    let tone = y / (y + 0.17);
    // Keep detail in shaded bark and leaves below the contrast pivot.
    let toe = 0.23 * (1.0 - smoothstep(0.0, 0.066, y));
    let contrast = 1.0 + shade.w * (0.56 * tone - 0.33 + toe) * (1.0 - smoothstep(0.45, 1.20, y));

    // Restore colour to muted midtones. Leave flowers, deep greens, bright
    // snow and the cores of specular highlights close to their original hue.
    let peak = max(color.r, max(color.g, color.b));
    let low = min(color.r, min(color.g, color.b));
    let chroma = (peak - low) / max(peak, 0.001);
    // Sunlit grass already has a strong green component. Ease its
    // chroma around the same luminance without dimming highlights.
    let green = smoothstep(0.12, 0.64, (color.g - max(color.r, color.b)) / max(peak, 0.001));
    let vivid = shine.w * (1.0 - smoothstep(0.32, 0.82, chroma)) * (4.0 * tone * (1.0 - tone))
        - 0.14 * green * climate[C_HORIZON].w;
    let tint = mix(lean, vec3<f32>(1.0), shade.w * smoothstep(0.48, 1.05, y));
    return (color + (color - vec3<f32>(y)) * vivid) * tint * contrast;
}
