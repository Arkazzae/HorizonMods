//! Turns and places for what no clip can do: a long body and a bar that faces whoever looks.

/// A turn as three rows of a matrix.
pub(crate) type Turn = [[f64; 3]; 3];

pub(crate) fn add(a: [f64; 3], b: [f64; 3], times: f64) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i] + b[i] * times)
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    add(a, b, -1.0)
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// Around x, then y, then z: the order in which the game turns a part.
pub(crate) fn turn([x, y, z]: [f64; 3]) -> Turn {
    let ([sx, cx], [sy, cy], [sz, cz]) = ([x.sin(), x.cos()], [y.sin(), y.cos()], [z.sin(), z.cos()]);
    [
        [cz * cy, cz * sy * sx - sz * cx, cz * sy * cx + sz * sx],
        [sz * cy, sz * sy * sx + cz * cx, sz * sy * cx - cz * sx],
        [-sy, cy * sx, cy * cx],
    ]
}

pub(crate) fn look([yaw, pitch]: [f64; 2]) -> Turn {
    turn([pitch, yaw, 0.0])
}

pub(crate) fn angles(m: &Turn) -> [f32; 3] {
    [m[2][1].atan2(m[2][2]), -m[2][0].clamp(-1.0, 1.0).asin(), m[1][0].atan2(m[0][0])].map(|v| v as f32)
}

pub(crate) fn ahead(m: &Turn) -> [f64; 3] {
    m.map(|row| row[2])
}

pub(crate) fn transposed(m: &Turn) -> Turn {
    [0, 1, 2].map(|i| [0, 1, 2].map(|k| m[k][i]))
}

pub(crate) fn times(a: &Turn, b: &Turn) -> Turn {
    [0, 1, 2].map(|i| [0, 1, 2].map(|k| (0..3).map(|n| a[i][n] * b[n][k]).sum()))
}

pub(crate) fn turned(m: &Turn, v: [f64; 3]) -> [f64; 3] {
    m.map(|row| dot(row, v))
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
