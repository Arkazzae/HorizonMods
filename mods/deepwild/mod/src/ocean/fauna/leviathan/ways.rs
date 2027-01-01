//! How something as big as a house gets through a sea full of columns.
use super::super::swim;
use crate::mobs::Point;
use mod_api::*;

/// Half the room that it needs, to the sides and above.
const WIDE: f64 = 3.3;
const HIGH: f64 = 2.6;
/// It stays below the ceiling of the water.
const TOP: f64 = 55.;

/// How many of five points across its body are in rock there.
pub fn broad(h: &dyn ServerHost, l: LevelRef, at: Point, way: Point) -> usize {
    let flat = way[0].hypot(way[2]).max(0.01);
    let side = [-way[2] / flat * WIDE, 0., way[0] / flat * WIDE];
    let points = [at, swim::add(at, side, 1.), swim::add(at, side, -1.), [at[0], at[1] + HIGH, at[2]], [at[0], at[1] - HIGH, at[2]]];
    points.into_iter().filter(|point| !swim::is_wet(h, l, swim::block(*point))).count()
}
/// The way closest to the one it wants on which nothing is in front of it for so many blocks.
pub fn steer(h: &dyn ServerHost, l: LevelRef, pos: Point, want: Point, far: f64) -> Point {
    let long = swim::length(want).max(0.01);
    let want = want.map(|v| v / long);
    let is_free = |way: Point| {
        let steps = ((far + super::TIP) / 4.) as i32;
        let end = pos[1] + way[1] * (far + super::TIP);
        end < TOP && (2..=steps).all(|n| broad(h, l, swim::add(pos, way, f64::from(n) * 4.), way) == 0)
    };
    for up in [0., 0.5, -0.5, 1.1] {
        for by in [0., 22., -22., 45., -45., 75., -75., 110., -110., 160.] {
            let (sin, cos) = f64::to_radians(by).sin_cos();
            let way = [want[0] * cos - want[2] * sin, want[1] * 0.8 + up, want[0] * sin + want[2] * cos];
            let long = swim::length(way).max(0.01);
            let way = way.map(|v| v / long);
            if is_free(way) {
                return way;
            }
        }
    }
    // Where there is no room at all it has to squeeze through, upwards and out.
    let way = [want[0], 0.6, want[2]];
    way.map(|v| v / swim::length(way))
}
/// Turns a speed towards a way by no more than an angle, and makes it so fast.
pub fn turned(v: &mut Point, to: Point, most: f64, fast: f64) {
    let old = swim::length(*v);
    let way = if old > 0.001 { v.map(|n| n / old) } else { to };
    let long = swim::length(to).max(0.001);
    let to = to.map(|n| n / long);
    let cos = (0..3).map(|i| way[i] * to[i]).sum::<f64>().clamp(-1., 1.);
    let mut side: Point = std::array::from_fn(|i| to[i] - way[i] * cos);
    if swim::length(side) < 0.01 {
        // Straight back is the one way without a side to turn to.
        side = [-way[2], 0., way[0]];
    }
    let (sin, near) = most.min(cos.acos()).sin_cos();
    let long = swim::length(side).max(0.001);
    let way: Point = std::array::from_fn(|i| way[i] * near + side[i] / long * sin);
    let speed = old + (fast - old).clamp(-0.05, 0.06);
    *v = way.map(|n| n * speed);
}
/// Drifts without turning.
pub fn glide(h: &mut dyn ServerHost, e: EntityRef, v: &mut Point, goal: Point, yaw: f32) {
    *v = std::array::from_fn(|i| v[i] + (goal[i] - v[i]) * 0.06);
    e.set_velocity(h, *v);
    e.set_rotation(h, yaw, 0.);
}

#[test]
fn something_big_turns_slowly() {
    let mut v = [0.5, 0., 0.];
    for _ in 0..10 {
        turned(&mut v, [0., 0., 1.], 0.05, 0.5);
    }
    let angle = v[2].atan2(v[0]);
    assert!((0.3..0.7).contains(&angle), "{angle}");
    assert!((swim::length(v) - 0.5).abs() < 0.01);
    for _ in 0..90 {
        turned(&mut v, [-1., 0., 0.], 0.05, 0.5);
    }
    assert!(v[0] < -0.49);
}
