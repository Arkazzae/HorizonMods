// Bloom by halving the picture again and again and adding it back on the way up (a mip chain with tent filters, as
// in Jimenez's 2014 talk and Bjorge's 2015 "dual filter"). Each step has its own small file next to this one.

fn halved(image: texture_2d<f32>, uv: vec2<f32>) -> vec3<f32> {
    let px = 1.0 / vec2<f32>(textureDimensions(image));
    var sum = textureSampleLevel(image, linear_sampler, uv + vec2<f32>(-px.x, -px.y), 0.0).rgb;
    sum += textureSampleLevel(image, linear_sampler, uv + vec2<f32>(px.x, -px.y), 0.0).rgb;
    sum += textureSampleLevel(image, linear_sampler, uv + vec2<f32>(-px.x, px.y), 0.0).rgb;
    sum += textureSampleLevel(image, linear_sampler, uv + vec2<f32>(px.x, px.y), 0.0).rgb;
    return sum * 0.25;
}

fn doubled(image: texture_2d<f32>, uv: vec2<f32>) -> vec3<f32> {
    let px = 1.0 / vec2<f32>(textureDimensions(image));
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 9; i += 1) {
        let o = vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1));
        let weight = (2.0 - abs(o.x)) * (2.0 - abs(o.y)) / 16.0;
        sum += textureSampleLevel(image, linear_sampler, uv + o * px, 0.0).rgb * weight;
    }
    return sum;
}
