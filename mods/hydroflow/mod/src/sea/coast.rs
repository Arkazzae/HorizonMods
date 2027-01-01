//! How a wave comes ashore. Each column of water near a coast knows how long a wave still needs from there to the land, so
//! the crests follow every bay and headland, and how much of the high sea reaches it.
//!
//! The time is the solution of |grad t| = 1 / speed, found by sweeps over the square (Zhao, 2005), with the speed of long
//! waves over shallow ground, the root of gravity times depth.
use super::chart::{SIDE, STEP};

/// What the shaders and the splashes read: seconds to the shore, blocks of water and how exposed the place is, a byte each.
pub type Coast = [u32; 256];
/// The fourth byte of every word, which no stream ever has: they keep their level in it.
pub const MARK: u32 = 255 << 24;
/// A second in the lowest byte.
pub const SECOND: f32 = 14.;
/// Blocks from the shore in which waves feel it.
const REACH: u16 = 28 * STEP;
/// Water less open than this anywhere near has no surf.
const POND: f32 = 0.12;
/// Less land than this in a square of five is a post or a boat and not a coast.
const LAND: usize = 6;

fn speed(depth: u8) -> f32 {
    (9.81 * f32::from(depth).max(0.5)).sqrt()
}

/// The coast of the chunk in the middle. `shore` is the distance of each column to the nearest without sea and `open` how
/// open the sea is around a corner, 0 to 1. None far from any land.
pub fn coast(deep: &dyn Fn(usize, usize) -> u8, shore: &[u16], open: &dyn Fn(usize, usize) -> f32) -> Option<Box<Coast>> {
    let own = || (0..256).map(|i| (32 + i % 16, 32 + i / 16));
    let near = |x: usize, z: usize| (1..REACH).contains(&shore[z * SIDE + x]);
    if !own().any(|(x, z)| near(x, z)) {
        return None;
    }
    // The open water around the corners and the middles of the sides, each seen from no further than both chunks know.
    let mut seen = [[0_f32; 3]; 3];
    for (j, row) in seen.iter_mut().enumerate() {
        for (i, most) in row.iter_mut().enumerate() {
            let (x, z) = (32 + 8 * i, 32 + 8 * j);
            for k in 0..49 {
                let (dx, dz) = (k % 7 * 8, k / 7 * 8);
                let away = (dx as f32 - 24.).hypot(dz as f32 - 24.);
                if away <= 28. {
                    *most = most.max(open(x + dx - 24, z + dz - 24) * (1. - 0.25 * away / 28.));
                }
            }
        }
    }
    if seen.as_flattened().iter().all(|&most| most < POND) {
        return None;
    }

    let mut land = vec![false; SIDE * SIDE];
    for z in 2..SIDE - 2 {
        for x in 2..SIDE - 2 {
            land[z * SIDE + x] = deep(x, z) == 0
                && (0..25).filter(|k| deep(x + k % 5 - 2, z + k / 5 - 2) == 0).count() >= LAND;
        }
    }
    let mut time = vec![f32::INFINITY; SIDE * SIDE];
    for z in 1..SIDE - 1 {
        for x in 1..SIDE - 1 {
            let i = z * SIDE + x;
            if near(x, z) && [i - 1, i + 1, i - SIDE, i + SIDE].iter().any(|&i| land[i]) {
                time[i] = 0.5 / speed(deep(x, z));
            }
        }
    }
    for round in 0..8 {
        for j in 1..SIDE - 1 {
            for i in 1..SIDE - 1 {
                let x = if round & 1 == 0 { i } else { SIDE - 1 - i };
                let z = if round & 2 == 0 { j } else { SIDE - 1 - j };
                if !near(x, z) {
                    continue;
                }
                let at = z * SIDE + x;
                let (a, b) = (time[at - 1].min(time[at + 1]), time[at - SIDE].min(time[at + SIDE]));
                let least = a.min(b);
                if least.is_infinite() {
                    continue;
                }
                let step = 1. / speed(deep(x, z));
                let gap = (a - b).abs();
                let new = if gap >= step { least + step } else { 0.5 * (a + b + (2. * step * step - gap * gap).sqrt()) };
                time[at] = time[at].min(new);
            }
        }
    }

    let mut words = Box::new([0; 256]);
    for (word, (x, z)) in words.iter_mut().zip(own()) {
        let (i, j) = ((x - 32) / 8, (z - 32) / 8);
        let (u, v) = (((x - 32) % 8) as f32 / 8. + 0.0625, ((z - 32) % 8) as f32 / 8. + 0.0625);
        let row = |j: usize| seen[j][i] * (1. - u) + seen[j][i + 1] * u;
        let open = row(j) * (1. - v) + row(j + 1) * v;
        let (time, away) = (time[z * SIDE + x], f32::from(shore[z * SIDE + x]) / f32::from(REACH));
        if !near(x, z) || time.is_infinite() {
            continue;
        }
        // A pond or a river mouth is never open enough. Further out the waves of the high sea take over, a few columns
        // before the times end, or the shaders would see a shore there.
        let open = ((open - POND) / (0.6 - POND)).clamp(0., 1.) * (1. - ((away - 0.5) / 0.35).clamp(0., 1.));
        let byte = |v: f32| v.round().clamp(0., 255.) as u32;
        *word = MARK | byte(open * 255.) << 16 | byte(f32::from(deep(x, z)) * 10.) << 8 | byte(time * SECOND).max(1);
    }
    words.iter().any(|&word| word & 255 << 16 != 0).then_some(words)
}

#[cfg(test)]
mod tests {
    use super::super::chart::tests::chart_at;
    use super::*;

    fn seconds(word: u32) -> f32 {
        (word & 255) as f32 / SECOND
    }

    /// Land in the west, and a bed that falls by one block in three.
    fn beach(x: i32, _: i32) -> u8 {
        (x / 3 + 1).clamp(0, 24) as u8 * u8::from(x >= 4)
    }

    #[test]
    fn waves_need_longer_from_further_out() {
        let chart = chart_at([0, 0], beach);
        let words = chart.1.expect("a coast");
        for row in words.chunks_exact(16) {
            assert!(row[..4].iter().all(|&word| word == 0), "land has no waves");
            assert!(row[4..].iter().all(|word| word >> 24 == 255));
            assert!(row[4..].windows(2).all(|pair| seconds(pair[0]) < seconds(pair[1])));
        }
        // Two blocks deep a wave runs 4.4 blocks in a second.
        let gap = seconds(words[6]) - seconds(words[4]);
        assert!((gap - 2. / 4.4).abs() < 0.12, "{gap}");
    }

    #[test]
    fn neighbours_tell_the_same_time() {
        let bay = |x: i32, z: i32| ((f64::from((x - 16).pow(2) + (z - 5).pow(2)).sqrt() - 9.) / 2.).clamp(0., 24.) as u8;
        let (west, east) = (chart_at([0, 0], bay).1.unwrap(), chart_at([1, 0], bay).1.unwrap());
        for z in 0..16 {
            let (a, b) = (west[z * 16 + 15], east[z * 16]);
            if a != 0 && b != 0 {
                assert!((seconds(a) - seconds(b)).abs() < 0.5, "{} {}", seconds(a), seconds(b));
                assert!((a >> 16 & 255).abs_diff(b >> 16 & 255) < 40, "{a:x} {b:x}");
            }
        }
    }

    #[test]
    fn ponds_rivers_and_posts_have_no_surf() {
        assert!(chart_at([0, 0], |x, z| if (x - 8).pow(2) + (z - 8).pow(2) < 90 { 6 } else { 0 }).1.is_none());
        assert!(chart_at([0, 0], |x, _| if (2..14).contains(&x) { 9 } else { 0 }).1.is_none());
        assert!(chart_at([0, 0], |x, z| if [x, z] == [8, 8] { 0 } else { 24 }).1.is_none_or(|w| w.iter().all(|&w| w == 0)));
        assert!(chart_at([0, 0], |_, _| 24).1.is_none(), "the high sea is no coast");
        // Where the times end nothing is drawn any more.
        for words in (0..4).filter_map(|x| chart_at([x, 0], beach).1) {
            for row in words.chunks_exact(16) {
                assert!(row.windows(2).all(|pair| pair[1] != 0 || pair[0] >> 16 & 255 == 0));
            }
        }
    }
}
