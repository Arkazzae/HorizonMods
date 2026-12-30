// The map of the sky that water and ice mirror: everything above the horizon folded into a square (an octahedron, seen from
// above). It holds clouds and the aurora; the gradient behind them is cheap enough to work out on the spot.

const DOME: f32 = 256.0;

fn dome_uv(direction: vec3<f32>) -> vec2<f32> {
    let p = direction.xz / (abs(direction.x) + abs(direction.z) + max(direction.y, 0.0) + 1e-5);
    let uv = vec2<f32>(p.x + p.y, p.x - p.y) * 0.5 + 0.5;
    return clamp(uv, vec2<f32>(0.5 / DOME), vec2<f32>(1.0 - 0.5 / DOME));
}
