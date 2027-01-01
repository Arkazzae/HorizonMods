// The film curve of helpers.wgsl. Exposure and saturation are already in the picture.

fn tonemap(input: TonemapInput) -> vec3<f32> {
    var color = film(input.color);
    if frame.headroom > 1.0 {
        // On an HDR display the picture stays as it is up to white, and only light above it uses the headroom.
        let over = max(input.color - vec3<f32>(1.2), vec3<f32>(0.0));
        let room = frame.headroom - 1.0;
        color += room * (1.0 - exp(-over * 0.22 / room));
    }
    // Half a step of an 8-bit display, so that slow gradients of the sky don't show bands.
    let grain = (hash21(input.pixel + fract(frame.time) * 61.0) - 0.5) / 255.0;
    let shown = pow(color, vec3<f32>(1.0 / 2.2)) + grain;
    return pow(max(shown, vec3<f32>(0.0)), vec3<f32>(2.2));
}
