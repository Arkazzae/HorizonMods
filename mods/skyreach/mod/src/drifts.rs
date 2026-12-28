// Heights are eighths of a block. 0 is a non-snow floor, -1 an
// obstruction, DROP an open edge and SNOW the top of a full snow block.
pub const SNOW: i8 = -2;
// Empty space on the outside of a descending run.
pub const DROP: i8 = -4;
// An upright fitting with at least a quarter block of clearance on each side.
pub const POST: i8 = -3;
pub type Patch = [[i8; 3]; 3];
pub type Vertex = ([f32; 3], [f32; 2]);
const N: usize = 8;
// Limit the visual skirt to four blocks above its supporting floor.
pub const HEIGHT: i32 = 4;
pub const MAX_FACES: u32 = 2 * (N * N + 4 * N) as u32;

pub fn needs_bank(tiles: &Patch) -> bool {
    let own = tiles[1][1];
    tiles.iter().flatten().any(|&h| {
        h > own.max(0) || (h != own && (own > 0 || own == SNOW && matches!(h, -1 | DROP)))
    })
}

fn smooth(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

// Limit the initial tangent on tall flanks so the crest turns gradually.
fn falloff(distance: f32, width: f32, height: f32) -> (f32, f32) {
    let t = (distance / width).min(1.);
    let k = 2. - 0.5 / height.max(1.);
    (
        (1. - t).powi(2) * (1. + k * t),
        (1. - t) * (2. - k + 3. * k * t) / width,
    )
}

// A stair run has to touch the high side at each block boundary.
// Interpolate its shared corner heights instead of piling a new dome
// on every tread. Keep the existing rounded profile at the outer foot.
fn terrace(tiles: &Patch, x: f32, z: f32, width: f32) -> Option<Vertex> {
    let own = tiles[1][1];
    let edge_x = x == 0. || x == 1.;
    let edge_z = z == 0. || z == 1.;
    let corner = |i: usize, j: usize| {
        let h = tiles[j][i]
            .max(tiles[j][i + 1])
            .max(tiles[j + 1][i])
            .max(tiles[j + 1][i + 1]);
        f32::from(h.max(0)) / 8.
    };
    let [a, b, c, d] = [corner(0, 0), corner(1, 0), corner(0, 1), corner(1, 1)];
    let lo = a.min(b).min(c).min(d);
    let hi = a.max(b).max(c).max(d);
    // A snow layer above a solid riser is higher than this whole cell.
    // Even a notch surrounded on three sides belongs to the same bank.
    // Its four corners can all be high while the centre block is low.
    if hi > 1. && (own > 0 || hi < 2.) {
        let u = smooth(x);
        let v = smooth(z);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let y = mix(mix(a, b, u), mix(c, d, u), v);
        let dx = mix(a - b, c - d, v) * 6. * x * (1. - x);
        let dz = mix(a - c, b - d, u) * 6. * z * (1. - z);
        if own == POST {
            return Some(around_post(x, y, z, [dx, dz]));
        }
        return Some(point(x, y, z, [dx, dz]));
    }
    if own == POST || hi == 0. || hi == lo || (edge_x && edge_z) {
        return None;
    }
    let run = own == SNOW
        && ((tiles[0][1] == DROP && tiles[2][1] > 0)
            || (tiles[2][1] == DROP && tiles[0][1] > 0)
            || (tiles[1][0] == DROP && tiles[1][2] > 0)
            || (tiles[1][2] == DROP && tiles[1][0] > 0));
    // The outside tile shares the exact profile of the raised edge.
    let east_west = (a > 0. && c > 0. && a != c) || (b > 0. && d > 0. && b != d);
    let north_south = (a > 0. && b > 0. && a != b) || (c > 0. && d > 0. && c != d);
    let inside =
        own == SNOW && (tiles[1][0] > 0 || tiles[1][2] > 0) && (tiles[0][1] > 0 || tiles[2][1] > 0);
    if !run && !inside && !east_west && !north_south {
        return None;
    }
    if !run && !inside && hi <= 1. {
        if edge_x {
            let (first, last) = if x == 0. { (a, c) } else { (b, d) };
            if tiles[1][(x as usize) * 2] == -1 || first.min(last) == 0. || first == last {
                return None;
            }
        }
        if edge_z {
            let (first, last) = if z == 0. { (a, b) } else { (c, d) };
            if tiles[(z as usize) * 2][1] == -1 || first.min(last) == 0. || first == last {
                return None;
            }
        }
    }
    // Use the same falloff as a single drift on the flanks, and keep
    // most of the uphill tangent through each intermediate step.
    let blend = |t: f32, start: bool, end: bool, crest: f32| {
        if !run && (start || end) {
            let (weight, rate) = falloff(if start { 1. - t } else { t }, width, crest);
            return (if start { weight } else { 1. - weight }, rate);
        }
        let k = 0.06;
        (t + k * (smooth(t) - t), 1. + k * (6. * t * (1. - t) - 1.))
    };
    let mix = |p: f32, q: f32, t: f32| p + (q - p) * t;
    let (u, du) = blend(
        x,
        a == 0. && c == 0.,
        b == 0. && d == 0.,
        mix(a.max(b), c.max(d), z),
    );
    let (v, dv) = blend(
        z,
        a == 0. && b == 0.,
        c == 0. && d == 0.,
        mix(a.max(c), b.max(d), x),
    );
    let y = mix(mix(a, b, u), mix(c, d, u), v);
    let dx = if edge_x && !run && hi <= 1. {
        0.
    } else {
        mix(a - b, c - d, v) * du
    };
    let dz = if edge_z && !run && hi <= 1. {
        0.
    } else {
        mix(a - c, b - d, u) * dv
    };
    let mut slope = [dx, dz];
    let mut height = y;
    if run {
        // Roll the shoulder towards open air. Pin both ends of each
        // riser so neighbouring sections still share the same outline.
        for (i, j, axis, distance, sign) in [
            (0, 1, 0, x, -1.),
            (2, 1, 0, 1. - x, 1.),
            (1, 0, 1, z, -1.),
            (1, 2, 1, 1. - z, 1.),
        ] {
            if tiles[j][i] == DROP && tiles[2 - j][2 - i] <= 0 {
                let t = (1. - distance / 0.48).max(0.);
                let loft = 0.35 * y * (1. - y);
                height += loft * t * t * (1. - t);
                slope[axis] += sign * loft * t * (3. * t - 2.) / 0.48;
            }
        }
    }
    Some(point(x, height.min(hi), z, slope))
}

fn vertex(tiles: &Patch, [wx, wz]: [i32; 2], x: f32, z: f32) -> Vertex {
    let own = tiles[1][1];
    let base = f32::from(own.max(0)) / 8.;
    // Keep the wind phase identical on the two sides of a section seam.
    let phase = |block: i32, t: f32| {
        ((block.rem_euclid(4096) as f32 + t) % 4096.) * std::f32::consts::TAU / 4096.
    };
    let u = phase(wx, x);
    let v = phase(wz, z);
    let wind = (u * 517. + v * 221.).sin() * (v * 763. - u * 359.).cos();
    let width = 0.91 + 0.075 * wind;
    if let Some(v) = terrace(tiles, x, z, width) {
        return v;
    }
    let mut surface = base;
    let mut slope = [0., 0.];
    let mut rim = 1f32;
    let mut lip = 1f32;
    let mut outward = [0., 0.];
    for (j, row) in tiles.iter().enumerate() {
        for (i, &height) in row.iter().enumerate() {
            if height == own {
                continue;
            }
            let dx = [x, 0., x - 1.][i];
            let dz = [z, 0., z - 1.][j];
            let d = (dx * dx + dz * dz).sqrt();
            if matches!(height, -1 | DROP) || (own > 0 && height.max(0) < own) {
                if height == -1 {
                    rim = rim.min(smooth(d / 0.29));
                }
                if d < lip {
                    lip = d;
                    outward = if d > 0. {
                        [-dx / d, -dz / d]
                    } else {
                        [i as f32 - 1., j as f32 - 1.]
                    };
                }
                continue;
            }
            // Distance to the footprint rounds a convex corner in both axes.
            // Absolute heights keep the same envelope on either side of a step.
            let step = f32::from(height.max(0)) / 8.;
            if d >= width {
                continue;
            }
            let (weight, rate) = falloff(d, width, step);
            let h = step * weight;
            if h > surface {
                surface = h;
                let rate = step * rate;
                let direction = if d > 0. {
                    [dx / d, dz / d]
                } else {
                    [1. - i as f32, 1. - j as f32]
                };
                slope = direction.map(|k| k * rate);
            }
        }
    }
    let mut y = base + (surface - base) * rim;
    if own == POST {
        return around_post(x, y, z, slope);
    } else if own != 0 && lip < 1. {
        let scale = if own == SNOW { 1. } else { base };
        let rate = scale * 0.5 / width * (1. - smooth((surface - base) * 8.));
        let tilt = rate * (1. - lip) * (1. - 3. * lip);
        for i in 0..2 {
            slope[i] += tilt * outward[i];
        }
        y += rate * lip * (1. - lip).powi(2);
    }
    // A vertex at a four-way junction belongs to four meshes. Pick its
    // tangent from the same four cells even when two crests have equal height.
    if (x == 0. || x == 1.) && (z == 0. || z == 1.) {
        let i = x as usize;
        let j = z as usize;
        let high = |h: i8| {
            if own == SNOW && lip == 0. && surface == 0. {
                if h == SNOW { 1. } else { 0. }
            } else {
                f32::from(h.max(0)) / 8.
            }
        };
        let [a, b, c, d] = [
            tiles[j][i],
            tiles[j][i + 1],
            tiles[j + 1][i],
            tiles[j + 1][i + 1],
        ]
        .map(high);
        let k = 0.25 / width;
        let tilt = |h: f32| h.clamp(-2., 2.) * k;
        slope = [tilt(a + c - b - d), tilt(a + b - c - d)];
    }
    let y = y.min(surface.max(1.));
    point(x, y, z, slope)
}

fn around_post(x: f32, y: f32, z: f32, slope: [f32; 2]) -> Vertex {
    // Keep the centre clear while the drift wraps a lantern or post.
    let dx = x - 0.5;
    let dz = z - 0.5;
    let r = (dx * dx + dz * dz).sqrt();
    let t = ((r - 0.28) / 0.22).clamp(0., 1.);
    let mask = smooth(t);
    let gradient = 6. * t * (1. - t) * y / (0.22 * r.max(0.001));
    let slope = [
        slope[0] * mask - dx * gradient,
        slope[1] * mask - dz * gradient,
    ];
    point(x, y * mask, z, slope)
}

fn point(x: f32, y: f32, z: f32, slope: [f32; 2]) -> Vertex {
    // The snow shader works in world space, leaving both sprite UVs
    // available for the horizontal components of a smooth unit normal.
    let scale = 0.5 / (1. + slope[0] * slope[0] + slope[1] * slope[1]).sqrt();
    ([x, y, z], slope.map(|n| 0.5 + n * scale))
}

// Reserve the fine grid for high banks. A dusting needs only four
// quads. Constrain shared edges to the coarser of the two profiles.
fn resolution(height: i8) -> usize {
    match height {
        ..=1 => 2,
        2..=4 => 4,
        _ => N,
    }
}

// A diagonal crest needs at least one path around the corner. Use
// ordinary floor (0) on sand. A DROP can be water, so it must not
// switch the slope to the straight profile of a descending snow run.
pub fn sand_patch(sample: impl Fn(i32, i32) -> i8) -> Option<Patch> {
    let mut tiles: Patch =
        std::array::from_fn(|z| std::array::from_fn(|x| sample(x as i32 - 1, z as i32 - 1)));
    for z in [0, 2] {
        for x in [0, 2] {
            if tiles[1][x] == DROP && tiles[z][1] == DROP {
                tiles[z][x] = DROP;
            }
        }
    }
    tiles.iter().flatten().any(|&h| h == 8).then_some(tiles)
}

pub fn sand_banks(tiles: Patch, pos: [i32; 2], emit: impl FnMut([Vertex; 4])) {
    mesh(tiles, pos, 4, emit);
}

pub fn banks(tiles: Patch, pos: [i32; 2], emit: impl FnMut([Vertex; 4])) {
    mesh(tiles, pos, N, emit);
}

fn mesh(tiles: Patch, pos: [i32; 2], limit: usize, mut emit: impl FnMut([Vertex; 4])) {
    let base = f32::from(tiles[1][1].max(0)) / 8.;
    let density = |i: usize, j: usize| {
        let mut high = 0;
        for (z, row) in tiles.iter().enumerate() {
            for (x, &h) in row.iter().enumerate() {
                if x.abs_diff(i) <= 1 && z.abs_diff(j) <= 1 {
                    high = high.max(if h == SNOW { 4 } else { h });
                }
            }
        }
        resolution(high).min(limit)
    };
    let n = density(1, 1);
    let mut grid = Grid::default();
    for (z, row) in grid.iter_mut().enumerate().take(n + 1) {
        for (x, v) in row.iter_mut().enumerate().take(n + 1) {
            *v = vertex(&tiles, pos, x as f32 / n as f32, z as f32 / n as f32);
        }
    }
    for (a, b) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
        let step = n / density(a, b);
        if step <= 1 {
            continue;
        }
        let point = |t| {
            (
                if a == 1 { t } else { a * n / 2 },
                if b == 1 { t } else { b * n / 2 },
            )
        };
        for k in 1..n {
            if k % step == 0 {
                continue;
            }
            let (x, z) = point(k);
            let (x0, z0) = point(k - k % step);
            let (x1, z1) = point(k - k % step + step);
            let (p, u) = grid[z0][x0];
            let (q, v) = grid[z1][x1];
            let t = (k % step) as f32 / step as f32;
            grid[z][x].0[1] = p[1] + (q[1] - p[1]) * t;
            grid[z][x].1 = std::array::from_fn(|i| u[i] + (v[i] - u[i]) * t);
        }
    }
    surface(&grid, n, base, |_, _| true, &mut emit);
    // Close the exposed side of a run down to the original block.
    for (side, [i, j]) in [[1, 0], [2, 1], [1, 2], [0, 1]].into_iter().enumerate() {
        if tiles[j][i] != DROP {
            continue;
        }
        let edge = |k: usize| match side {
            0 => grid[0][k],
            1 => grid[k][n],
            2 => grid[n][n - k],
            _ => grid[n - k][0],
        };
        let wall = |v: [f32; 3], h| {
            (
                [v[0], h, v[2]],
                [v[if i == 1 { 0 } else { 2 }], (1f32 - h).max(0.)],
            )
        };
        for k in 0..n {
            let (p, _) = edge(k);
            let (q, _) = edge(k + 1);
            if p[1].max(q[1]) <= base + 0.0005 {
                continue;
            }
            emit([wall(p, p[1]), wall(q, q[1]), wall(q, base), wall(p, base)]);
        }
    }
}

type Grid = [[Vertex; N + 1]; N + 1];

fn surface(
    grid: &Grid,
    n: usize,
    base: f32,
    include: impl Fn(usize, usize) -> bool,
    mut emit: impl FnMut([Vertex; 4]),
) {
    for z in 0..n {
        for x in 0..n {
            if !include(x, z) {
                continue;
            }
            let mut face = [
                grid[z][x],
                grid[z + 1][x],
                grid[z + 1][x + 1],
                grid[z][x + 1],
            ];
            // Both triangles must include a raised corner to avoid z-fighting.
            if let Some(first) = face.iter().position(|(p, _)| p[1] > base + 0.0005) {
                face.rotate_left(first);
                emit(face);
            }
        }
    }
}

// Evaluate the same spill on the two halves of a stair. A full bank
// reaches the riser. Weaker drifts leave some wood or stone showing.
pub fn tread(tiles: Patch, mask: u8, upper: bool, emit: impl FnMut([Vertex; 4])) {
    let high = |i: usize, j: usize| mask & (4 << (i + 4 * j)) != 0;
    let base = if upper { 0. } else { 0.5 };
    let depth = |x: f32, z: f32| {
        let mut supply = 0f32;
        let mut edge = 1f32;
        for (j, row) in tiles.iter().enumerate() {
            for (i, &height) in row.iter().enumerate() {
                if (i, j) == (1, 1) || height == 0 {
                    continue;
                }
                let dx = [x, 0., x - 1.][i];
                let dz = [z, 0., z - 1.][j];
                let distance = (dx * dx + dz * dz).sqrt();
                if height > 0 {
                    let falloff = 1. - smooth((distance - 0.5) * 2.);
                    supply = supply.max(falloff * f32::from(height) / 8.);
                } else if i == 1 || j == 1 {
                    edge = edge.min(smooth(distance / 0.28));
                }
            }
        }
        let mut inset = 0.5f32;
        for j in 0..2 {
            for i in 0..2 {
                if high(i, j) == upper {
                    continue;
                }
                let delta = |t: f32, k: usize| ((t - 0.5 * k as f32 - 0.25).abs() - 0.25).max(0.);
                let dx = delta(x, i);
                let dz = delta(z, j);
                inset = inset.min((dx * dx + dz * dz).sqrt());
            }
        }
        let cap = if upper {
            0.16 * smooth(inset / 0.28)
        } else {
            0.5 - 0.36 * smooth(inset / 0.5)
        };
        supply * edge * cap
    };
    let step = 1. / N as f32;
    let heights: [[f32; N + 1]; N + 1] =
        std::array::from_fn(|j| std::array::from_fn(|i| depth(i as f32 * step, j as f32 * step)));
    let grid = std::array::from_fn(|j: usize| {
        std::array::from_fn(|i: usize| {
            let difference = |i: usize, f: &dyn Fn(usize) -> f32| {
                let a = i.saturating_sub(1);
                let b = (i + 1).min(N);
                (f(a) - f(b)) / ((b - a) as f32 * step)
            };
            let slope = [
                difference(i, &|x| heights[j][x]),
                difference(j, &|z| heights[z][i]),
            ];
            point(
                i as f32 * step,
                base + heights[j][i],
                j as f32 * step,
                slope,
            )
        })
    });
    surface(
        &grid,
        N,
        base,
        |x, z| high(x * 2 / N, z * 2 / N) == upper,
        emit,
    );
}

// Horizon keeps every quad inside its 16-block section. Split a
// crossing triangle on the same plane from either side of the border.
pub fn clip(face: [Vertex; 4], bottom: i32, mut emit: impl FnMut([Vertex; 4])) {
    let above = bottom > 0;
    let limit = (if above { bottom } else { bottom + 16 }) as f32;
    let outside = |v: Vertex| {
        if above {
            v.0[1] < limit
        } else {
            v.0[1] > limit
        }
    };
    if !face.iter().copied().any(outside) {
        emit(face);
        return;
    }
    for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
        let mut polygon = [face[a]; 4];
        let mut n = 0;
        for (i, j) in [(a, b), (b, c), (c, a)] {
            let (p, u) = face[i];
            let (q, v) = face[j];
            if !outside(face[i]) {
                polygon[n] = face[i];
                n += 1;
            }
            if (p[1] - limit) * (q[1] - limit) < 0. {
                let t = (limit - p[1]) / (q[1] - p[1]);
                let mix = |a: f32, b: f32| a + (b - a) * t;
                polygon[n] = (
                    [mix(p[0], q[0]), limit, mix(p[2], q[2])],
                    [mix(u[0], v[0]), mix(u[1], v[1])],
                );
                n += 1;
            }
        }
        if n >= 3 {
            if n == 3 {
                polygon[3] = polygon[2];
            }
            emit(polygon);
        }
    }
}

// SectionQuad stores light in whole levels. Keep the fractional
// part in the low nibble of the red tint for the material shader.
pub fn lamplight(samples: &[[f32; 3]; 3], x: f32, z: f32) -> (u8, u8) {
    let pick = |p: f32| ((p + 0.5) as usize, (p + 0.5).fract());
    let (i, u) = pick(x);
    let (j, v) = pick(z);
    let row = |r: usize| samples[r][i] * (1. - u) + samples[r][i + 1] * u;
    let level = (row(j) * (1. - v) + row(j + 1) * v).clamp(0., 15.);
    let fixed = (level * 16.).round() as u8;
    (fixed >> 4, fixed & 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sand_needs_a_connected_step() {
        assert!(sand_patch(|_, _| 0).is_none());
        assert!(sand_patch(|x, _| if x == 0 { 0 } else { DROP }).is_none());
        assert!(
            sand_patch(|x, z| match (x, z) {
                (1, 1) => 8,
                (1, 0) | (0, 1) => DROP,
                _ => 0,
            })
            .is_none()
        );
        assert!(sand_patch(|x, z| if (x, z) == (1, 1) { 8 } else { 0 }).is_some());
    }

    #[test]
    fn sand_at_the_end_of_a_waterfront_step_has_no_crack() {
        let edge = |z: i32, side| {
            let tiles = sand_patch(|dx, dz| match dx {
                -1 => DROP,
                1 if z + dz >= 0 => 8,
                _ => 0,
            })
            .unwrap();
            let mut seam = [None; 5];
            sand_banks(tiles, [0, z], |face| {
                for (p, _) in face {
                    if p[2] == side {
                        seam[(4.0 * p[0]) as usize] = Some(p[1]);
                    }
                }
            });
            seam
        };
        assert_eq!(edge(-1, 1.0), edge(0, 0.0));
    }

    #[test]
    fn sandy_slopes_agree_across_sections() {
        let tiles = sand_patch(|x, _| if x == 1 { 8 } else { 0 }).unwrap();
        let boundary = |z, edge| {
            let mut seam = [None; 5];
            let mut count = 0;
            sand_banks(tiles, [-1, z], |face| {
                count += 1;
                for (p, uv) in face {
                    assert!(p.iter().all(|v| (0.0..=1.0).contains(v)));
                    if p[2] == edge {
                        seam[(4.0 * p[0]) as usize] = Some((p[1], uv));
                    }
                }
            });
            assert_eq!(count, 16);
            seam.map(Option::unwrap)
        };
        let edge = boundary(-1, 1.0);
        assert_eq!(edge, boundary(0, 0.0));
        assert_eq!(edge[0].0, 0.0);
        assert_eq!(edge[4].0, 1.0);
        assert!(edge.windows(2).all(|p| p[0].0 < p[1].0));
    }

    #[test]
    fn snow_wraps_the_foot_of_a_lantern() {
        let tiles = [[8; 3], [0, POST, 0], [0; 3]];
        assert_eq!(vertex(&tiles, [0, 0], 0.5, 0.).0[1], 1.);
        assert_eq!(vertex(&tiles, [0, 0], 0.5, 0.5).0[1], 0.);
    }

    #[test]
    fn neighbouring_banks_agree_on_lamplight() {
        let a = [[14., 13., 12.]; 3];
        let b = [[13., 12., 11.]; 3];
        assert_eq!(lamplight(&a, 1., 0.5), (12, 8));
        assert_eq!(lamplight(&a, 1., 0.5), lamplight(&b, 0., 0.5));
    }

    #[test]
    fn thin_cover_uses_fewer_faces_and_joins_a_finer_grid() {
        let coarse = [[1; 3], [0; 3], [0; 3]];
        let fine = [[8, 1, 1], [0; 3], [0; 3]];
        let mut count = 0;
        let mut seam = [0f32; 3];
        banks(coarse, [0, 0], |face| {
            count += 1;
            for ([x, y, z], _) in face {
                if x == 0. {
                    seam[(z * 2.) as usize] = y;
                }
            }
        });
        assert_eq!(count, 4);
        assert!(seam[0] > seam[1] && seam[1] > seam[2]);
        banks(fine, [-1, 0], |face| {
            for ([x, y, z], _) in face {
                if x == 1. {
                    let i = if z < 0.5 { 0 } else { 1 };
                    let t = z * 2. - i as f32;
                    assert!((y - (seam[i] * (1. - t) + seam[i + 1] * t)).abs() < 1e-6);
                }
            }
        });
    }

    #[test]
    fn thin_snow_on_dirt_hides_the_whole_riser() {
        for layers in 1..=8 {
            let tiles = [[8 + layers; 3], [1; 3], [1; 3]];
            let height = |z| vertex(&tiles, [15, -1], 0.5, z).0[1];
            assert_eq!(height(0.), 1. + layers as f32 / 8.);
            assert_eq!(height(1.), 0.125);
            for k in 0..N {
                assert!(height(k as f32 / N as f32) > height((k + 1) as f32 / N as f32));
            }
        }
        let notch = [[9; 3], [9, 1, 9], [1; 3]];
        banks(notch, [0, 0], |face| {
            assert!(face.iter().all(|(p, _)| p[1] == 1.125));
        });
    }

    #[test]
    fn snowy_grass_notch_joins_the_next_chunk_without_a_crease() {
        let left = [[1, 9, 9], [1; 3], [1; 3]];
        let right = [[9, 9, 1], [1; 3], [1; 3]];
        for k in 0..=N {
            let z = k as f32 / N as f32;
            let (p, a) = vertex(&left, [-1, 0], 1., z);
            let (q, b) = vertex(&right, [0, 0], 0., z);
            assert_eq!((p[1], a), (q[1], b));
        }
    }

    #[test]
    fn tuft_at_a_snowy_ledge_keeps_the_shared_edge() {
        let grass = [[9; 3], [1, POST, 1], [1; 3]];
        let snow = [[9; 3], [1, 1, POST], [1; 3]];
        for k in 0..=N {
            let z = k as f32 / N as f32;
            let (p, a) = vertex(&grass, [0, 0], 0., z);
            let (q, b) = vertex(&snow, [-1, 0], 1., z);
            assert_eq!((p[1], a), (q[1], b));
        }
        assert_eq!(vertex(&grass, [0, 0], 0.5, 0.5).0[1], 0.);
    }

    #[test]
    fn full_step_reaches_the_crown_and_rounds_both_corners() {
        let bank = [[8; 3], [SNOW; 3], [SNOW; 3]];
        let top = [[SNOW; 3], [SNOW; 3], [-1; 3]];
        let (p, n) = vertex(&bank, [0, 0], 0.5, 0.);
        let (q, m) = vertex(&top, [0, -1], 0.5, 1.);
        assert_eq!(p[1], 1. + q[1]);
        assert_eq!(n, m);
        assert!(vertex(&top, [0, -1], 0.5, 0.75).0[1] > 0.05);
        assert!(!needs_bank(&[[1; 3]; 3]));
        assert!(needs_bank(&top));
    }

    #[test]
    fn level_full_blocks_need_no_extra_faces() {
        banks([[0; 3]; 3], [0, 0], |_| panic!("unexpected quad"));
    }

    #[test]
    fn all_layer_steps_reach_the_upper_surface() {
        for low in 0..8 {
            for high in low + 1..=8 {
                let mut peak = 0f32;
                banks([[high; 3], [low; 3], [low; 3]], [-16, 15], |face| {
                    let [(a, _), (b, _), (c, _), _] = face;
                    assert!((b[2] - a[2]) * (c[0] - a[0]) > (b[0] - a[0]) * (c[2] - a[2]));
                    assert!(a[1] > low as f32 / 8.);
                    for ([x, y, z], [u, v]) in face {
                        assert!([x, y, z, u, v].into_iter().all(|n| (0.0..=1.).contains(&n)));
                        assert!(y >= low as f32 / 8.);
                        peak = peak.max(y);
                    }
                });
                assert!(peak >= high as f32 / 8. && peak <= (high as f32 / 8. + 0.14).min(1.));
            }
        }
    }

    #[test]
    fn changing_ledge_height_matches_across_section_boundary() {
        let left = [[4, 4, 3], [2; 3], [2; 3]];
        let right = [[4, 3, 3], [2; 3], [2; 3]];
        for k in 0..=N {
            let z = k as f32 / N as f32;
            let (a, na) = vertex(&left, [15, 0], 1., z);
            let (b, nb) = vertex(&right, [16, 0], 0., z);
            assert_eq!((a[1], na), (b[1], nb));
        }
    }

    #[test]
    fn powder_wraps_a_diagonal_corner_but_stops_at_bare_ground() {
        let mut tiles = [[2; 3]; 3];
        tiles[0][0] = 4;
        let y = |p: &Patch, x, z| vertex(p, [0, 0], x, z).0[1];
        assert!(y(&tiles, 0., 0.) >= 0.5);
        assert!(y(&tiles, 0.25, 0.25) > y(&tiles, 0.75, 0.75));
        tiles[1][0] = -1;
        assert_eq!(y(&tiles, 0., 0.25), 0.25);
    }
    #[test]
    fn layer_run_rises_without_a_dip_at_each_step() {
        let steps = [1, 3, 5, 7, 8];
        for (z, w) in steps.windows(3).enumerate() {
            let patch = [[w[0]; 3], [w[1]; 3], [w[2]; 3]];
            let mut last = w[1] as f32 / 8.;
            for k in 1..=N {
                let (p, _) = vertex(&patch, [15, z as i32], 0.5, k as f32 / N as f32);
                assert!(p[1] > last && p[1] - last < 0.04);
                last = p[1];
            }
            assert_eq!(last, w[2] as f32 / 8.);
        }
    }

    #[test]
    fn exposed_shoulder_rounds_over_and_closes_at_the_side() {
        let patch = [[DROP; 3], [SNOW, SNOW, DROP], [8, 8, DROP]];
        let height = |x| vertex(&patch, [0, 0], x, 0.5).0[1];
        assert!(height(0.875) > height(1.));
        assert_eq!(height(1.), height(0.5));
        assert_eq!(
            height(1.) + 1.,
            vertex(
                &[[8, SNOW, SNOW], [8, SNOW, SNOW], [16, SNOW, SNOW]],
                [1, 0],
                0.,
                0.5
            )
            .0[1]
        );
        let mut sides = 0;
        banks(patch, [0, 0], |face| {
            if face.iter().all(|(p, _)| p[0] == 1.) {
                assert_eq!(face[2].0[1], 0.);
                assert_eq!(face[3].0[1], 0.);
                sides += 1;
            }
        });
        assert_eq!(sides, N);
    }

    #[test]
    fn stair_spill_stays_on_the_correct_quarters() {
        for mask in [0x3f, 0xf3, 0x77, 0xbb, 0xb3, 0xfb] {
            for upper in [false, true] {
                tread([[0; 3]; 3], mask, upper, |_| panic!("dry stairs"));
                let mut count = 0;
                tread([[8; 3]; 3], mask, upper, |face| {
                    count += 1;
                    let centre = |axis: usize| (face[0].0[axis] + face[2].0[axis]) * 0.5;
                    let bit = 2 + usize::from(centre(0) > 0.5) + 4 * usize::from(centre(2) > 0.5);
                    assert_eq!(mask & (1 << bit) != 0, upper);
                    for ([_, y, _], _) in face {
                        assert!(if upper {
                            (0.0..=0.16).contains(&y)
                        } else {
                            (0.5..=1.0).contains(&y)
                        });
                    }
                });
                let quarters = (mask & 0xcc).count_ones() as usize;
                assert_eq!(
                    count,
                    N * N / 4 * if upper { quarters } else { 4 - quarters }
                );
            }
        }
    }
    #[test]
    fn crossing_a_section_keeps_the_same_silhouette_and_normals() {
        let bank = [[32; 3], [SNOW; 3], [SNOW; 3]];
        for border in 1..4 {
            let seam = |bottom| {
                let mut vertices = Vec::new();
                banks(bank, [1, 1], |quad| {
                    clip(quad, bottom, |face| {
                        for (p, n) in face {
                            assert!((0.0..=16.0).contains(&(p[1] - bottom as f32)));
                            if p[1] == border as f32 {
                                vertices.push((p, n));
                            }
                        }
                    })
                });
                vertices.sort_by(|a, b| a.partial_cmp(b).unwrap());
                vertices.dedup();
                vertices
            };
            let lower = seam(border - 16);
            assert!(lower.len() >= N);
            assert_eq!(lower, seam(border));
        }
    }
}
