//! How a wave comes ashore. Each column of water near a coast knows how long a wave still needs from there to the land, so
//! the crests follow every bay and headland, and how much of the high sea reaches it.
//!
//! The time is the solution of |grad t| = 1 / speed, found by sweeps over the square (Zhao, 2005), with the speed of long
//! waves over shallow ground, the root of gravity times depth.
use super::chart::{SIDE, STEP};

/// What the shaders and the splashes read: seconds to the shore in twelve bits, blocks of water in five and how exposed the
/// place is in seven.
pub type Coast = [u32; 256];
/// The fourth byte of every word, which no stream ever has: they keep their level in it.
pub const MARK: u32 = 255 << 24;
/// A second in the lowest bits. The shaders take slopes from the times of neighbours, so a coarser one shows as steps.
pub const SECOND: f32 = 200.;
/// Blocks from the shore in which waves feel it.
const REACH: u16 = 28 * STEP;
/// Water less open than this anywhere near has no surf.
const POND: f32 = 0.12;
/// Columns to each side over which the times are levelled.
const ROUND: usize = 3;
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
        if !near(x, z) || time[z * SIDE + x].is_infinite() {
            continue;
        }
        let (time, away) = (level(&time, x, z), f32::from(shore[z * SIDE + x]) / f32::from(REACH));
        // A pond or a river mouth is never open enough. Further out the waves of the high sea take over, a few columns
        // before the times end, or the shaders would see a shore there.
        let open = ((open - POND) / (0.6 - POND)).clamp(0., 1.) * (1. - ((away - 0.5) / 0.35).clamp(0., 1.));
        *word = pack(time, deep(x, z), open);
    }
    words.iter().any(|&word| read(word).is_some_and(|(.., open)| open > 0.)).then_some(words)
}

/// Where waves for two shores meet, the way they run turns round from one column to the next. Seen from above that is a line
/// on the water, so the times are levelled over a few columns. Pairs keep an even slope as it is, also beside the land.
fn level(time: &[f32], x: usize, z: usize) -> f32 {
    const WIDE: usize = 2 * ROUND + 1;
    let (mut sum, mut all) = (time[z * SIDE + x], 1.);
    for (dx, dz) in (0..WIDE * WIDE / 2).map(|k| (k % WIDE, k / WIDE)) {
        let pair = [(x + dx - ROUND, z + dz - ROUND), (x + ROUND - dx, z + ROUND - dz)].map(|(x, z)| time[z * SIDE + x]);
        if pair.iter().all(|time| time.is_finite()) {
            sum += pair[0] + pair[1];
            all += 2.;
        }
    }
    sum / all
}

pub fn pack(time: f32, depth: u8, open: f32) -> u32 {
    let most = |v: f32, most: f32| v.round().clamp(0., most) as u32;
    MARK | most(open * 127., 127.) << 17 | u32::from(depth.min(31)) << 12 | most(time * SECOND, 4095.).max(1)
}

/// Seconds to the shore, blocks of water and how exposed the place is. None for a word that says nothing of a coast.
pub fn read(word: u32) -> Option<(f32, f32, f32)> {
    let part = |shift: u32, most: u32| (word >> shift & most) as f32;
    (word >= MARK).then(|| (part(0, 4095) / SECOND, part(12, 31), part(17, 127) / 127.))
}

#[cfg(test)]
mod tests {
    use super::super::chart::tests::chart_at;
    use super::*;

    fn seconds(word: u32) -> f32 {
        read(word).unwrap().0
    }

    fn open(word: u32) -> f32 {
        read(word).map_or(0., |(.., open)| open)
    }

    #[test]
    fn a_word_keeps_what_it_was_given() {
        for (time, depth, share) in [(0.01, 1, 0.), (3.217, 9, 0.5), (19.9, 24, 1.)] {
            let (a, b, c) = read(pack(time, depth, share)).unwrap();
            assert!((a - time).abs() < 0.01 && b == f32::from(depth) && (c - share).abs() < 0.01, "{a} {b} {c}");
        }
        assert!(read(0x3e00_1122).is_none(), "a river");
    }

    #[test]
    fn waves_for_two_shores_part_softly() {
        // Land at both ends, and a fifth of a second from each column to the next.
        let time: Vec<f32> = (0..SIDE * SIDE).map(|i| i % SIDE).map(|x| match x {
            20..=60 => 0.2 * (x - 19).min(61 - x) as f32,
            _ => f32::INFINITY,
        }).collect();
        let steps: Vec<f32> = (20..60).map(|x| level(&time, x + 1, 40) - level(&time, x, 40)).collect();
        assert!(steps.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.1), "{steps:?}");
        assert!(steps[..10].iter().all(|step| (step - 0.2).abs() < 1e-3), "the way to one shore stays as it was: {steps:?}");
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
                assert!((open(a) - open(b)).abs() < 0.16, "{a:x} {b:x}");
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
                assert!(row.windows(2).all(|pair| pair[1] != 0 || open(pair[0]) == 0.));
            }
        }
    }
}
