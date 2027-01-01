//! The column above a gravity lift. It carries whatever is in it up, or lets it down gently when it has redstone power.
use crate::Pos;
use mod_api::*;

/// Blocks that a lift reaches.
const HIGH: i32 = 24;
const UP: f64 = 0.28;
const DOWN: f64 = -0.2;

/// Where the column of the lift at `pos` ends: at the first block that bodies can't pass.
pub fn top(h: &dyn Host, l: LevelRef, [x, y, z]: Pos) -> i32 {
    let shut = |y: i32| {
        let part = [f64::from(x) + 0.3, f64::from(y) + 0.1, f64::from(z) + 0.3, f64::from(x) + 0.7, f64::from(y) + 0.9, f64::from(z) + 0.7];
        l.has_collisions(h, part) != Some(false)
    };
    (y + 1..=y + HIGH).find(|y| shut(*y)).unwrap_or(y + HIGH + 1)
}

/// The next speed of a body whose feet are at `at`. It slows down below the top and stays there.
pub fn speed(now: f64, at: f64, top: f64, up: bool, ticks: i64) -> f64 {
    let wanted = if up { ((top - 1.2 - at) * 0.15).clamp(-0.1, UP) } else { DOWN };
    now + (wanted - now) * (1. - 0.8_f64.powi(ticks as i32))
}

/// The lift that carries a body at this point: whether it goes up, and where its column ends.
pub fn below(h: &dyn Host, l: LevelRef, at: [f64; 3]) -> Option<(bool, i32)> {
    let [x, y, z] = at.map(|n| n.floor() as i32);
    for y in (y - HIGH..=y).rev() {
        let state = h.block_state_string(l.block_state(h, [x, y, z])?)?;
        if let Some(rest) = state.strip_prefix("deepwild:gravity_lift") {
            let top = top(h, l, [x, y, z]);
            return (at[1] < f64::from(top)).then(|| (rest.contains("way=up"), top));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_comes_to_rest_below_the_top() {
        let (mut at, mut v) = (1., 0.);
        for _ in 0..400 {
            v = speed(v, at, 20., true, 1);
            at += v;
        }
        assert!((at - 18.8).abs() < 0.1 && v.abs() < 0.01, "{at} {v}");
        for _ in 0..60 {
            v = speed(v, at, 20., false, 1);
            at += v;
        }
        assert!(at < 9. && v >= DOWN, "{at} {v}");
    }
}
