use super::{dice, share};

/// Mean distance between the middles of two plates.
pub const PLATE: i32 = 768;
/// No stream comes closer to the edge of its plate. Neither channel nor valley reaches further than this from the
/// middle of a stream, so a column only has to ask the plate it lies in.
pub const BAND: f32 = 48.;

fn middle(seed: i64, [px, pz]: [i32; 2]) -> [f64; 2] {
    let at = |p: i32, salt| (f64::from(p) + 0.2 + 0.6 * f64::from(share(dice(seed, px, pz, salt)))) * f64::from(PLATE);
    [at(px, 1), at(pz, 2)]
}

/// The plate around a place, and how far its edge is.
pub fn plate_and_edge(seed: i64, x: i32, z: i32) -> ([i32; 2], f32) {
    let here = [x.div_euclid(PLATE), z.div_euclid(PLATE)];
    let place = [f64::from(x), f64::from(z)];
    let near: [_; 9] = std::array::from_fn(|i| {
        let plate = [here[0] + i as i32 % 3 - 1, here[1] + i as i32 / 3 - 1];
        let m = middle(seed, plate);
        (plate, m, (m[0] - place[0]).powi(2) + (m[1] - place[1]).powi(2))
    });
    let own = near.iter().min_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
    let edge = near
        .iter()
        .filter(|other| other.0 != own.0)
        .map(|other| (other.2 - own.2) / (2. * (other.1[0] - own.1[0]).hypot(other.1[1] - own.1[1])))
        .fold(f64::MAX, f64::min);
    (own.0, edge as f32)
}

pub fn plate_of(seed: i64, x: i32, z: i32) -> [i32; 2] {
    plate_and_edge(seed, x, z).0
}
