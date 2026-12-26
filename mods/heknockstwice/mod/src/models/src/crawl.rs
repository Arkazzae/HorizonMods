//! A stride starts with a planted diagonal pair and ends with a sudden pull.
//! Use the same score on both sides of the network so the feet move before the hips.
use crate::turn::{add, angles, dot, length, sub, times, transposed, turn, turned};

const PULL: [f32; 24] = [
    0., 0., 0.18, 0.54, 0.61, 0.23, 0., 0.12, 0.6, 0.58, 0.26, 0., 0., 0., 0., 0., 0.34, 0.64,
    0.58, 0., 0., 0.42, 0.62, 0.52,
];
pub fn crawl_speed(tick: i64) -> f64 {
    f64::from(PULL[tick.rem_euclid(24) as usize])
}
pub fn claw_strike(tick: i64) -> bool {
    matches!(tick.rem_euclid(24), 2 | 7 | 16 | 21)
}

/// Reach and lift of each diagonal pair. The long pause before the third pull is intentional.
pub fn footfall(tick: i64, left: bool) -> (f32, f32) {
    let frame = tick.rem_euclid(24) as usize;
    let (a, b, sign) = match frame {
        0..=5 => (0, 6, 1.),
        6..=10 => (6, 11, -1.),
        11..=18 => (11, 19, 1.),
        _ => (19, 24, -1.),
    };
    let travel = PULL[a..frame].iter().sum::<f32>() / PULL[a..b].iter().sum::<f32>();
    let planted = left == (sign > 0.);
    if planted {
        (1. - 2. * travel, 0.)
    } else {
        (-1. + 2. * travel, 4. * travel * (1. - travel))
    }
}

fn down_to([x, y, z]: [f64; 3]) -> [f64; 3] {
    [(-z).atan2(x.hypot(y)), 0., x.atan2(-y)]
}

/// Solve a two-link chain from the shoulder or hip to a fixed target, with an outward pole.
/// The third joint points the fingers into the contact plane, independently of the elbow.
pub fn reach(target: [f32; 3], lengths: [f32; 2], pole: [f32; 3], tip: [f32; 3]) -> [[f32; 3]; 3] {
    let goal = target.map(f64::from);
    let [a, b] = lengths.map(f64::from);
    let d = length(goal).max(0.001);
    let axis = goal.map(|v| v / d);
    let d = d.clamp((a - b).abs() + 0.001, a + b - 0.001);
    let along = (a * a + d * d - b * b) / (2. * d);
    let height = (a * a - along * along).max(0.).sqrt();
    let pole = pole.map(f64::from);
    let perp = add(pole, axis, -dot(pole, axis));
    let joint = add(
        axis.map(|v| v * along),
        perp,
        height / length(perp).max(1e-6),
    );
    let upper = down_to(joint);
    let inverse = transposed(&turn(upper));
    let lower = down_to(turned(&inverse, sub(axis.map(|v| v * d), joint)));
    let wrist = times(
        &transposed(&turn(lower)),
        &times(&inverse, &turn(down_to(tip.map(f64::from)))),
    );
    [
        upper.map(|v| v as f32),
        lower.map(|v| v as f32),
        angles(&wrist),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claws_reach_the_wall_without_stretching() {
        for n in 0..24 {
            let (f, l) = footfall(n, true);
            let target = [13., 9. * f, 9. - l * 4.];
            let [a, b, c] = reach(target, [14., 19.], [1., -0.4, -0.5], [0., 0., 1.]);
            let upper = turn(a.map(f64::from));
            let lower = times(&upper, &turn(b.map(f64::from)));
            let end = add(
                turned(&upper, [0., -14., 0.]),
                turned(&lower, [0., -19., 0.]),
                1.,
            );
            assert!(length(sub(end, target.map(f64::from))) < 0.001);
            let nail = turned(&times(&lower, &turn(c.map(f64::from))), [0., -1., 0.]);
            assert!(nail[2] > 0.999);
        }
    }
    #[test]
    fn there_are_holds_between_the_four_lunges() {
        assert_eq!((0..24).filter(|&n| claw_strike(n)).count(), 4);
        assert!((11..16).all(|n| crawl_speed(n) == 0.));
        assert_eq!(footfall(11, true), footfall(15, true));
    }
}
