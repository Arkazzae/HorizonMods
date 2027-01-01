//! How everything here swims: it turns towards where it wants to go, a little each tick, and never into rock.
use crate::{Pos, mobs::Point};
use mod_api::*;

pub fn block(at: Point) -> Pos {
    at.map(|v| v.floor() as i32)
}
pub fn is_wet(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    l.is_loaded(h, at) && l.fluid_height(h, at).is_some_and(|height| height > 0.) && l.block(h, at).is_some_and(|block| block.id(h) != "minecraft:lava")
}
pub fn add(at: Point, by: Point, times: f64) -> Point {
    std::array::from_fn(|i| at[i] + by[i] * times)
}
pub fn length(v: Point) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}
/// The way from one place to another, one block long.
pub fn way(from: Point, to: Point) -> Point {
    let v = add(to, from, -1.);
    v.map(|n| n / length(v).max(0.01))
}

/// Switches off what the game would do with a fish.
pub fn wake(h: &mut dyn ServerHost, e: EntityRef) {
    if let Some(mob) = h.mob(e) {
        mob.set_no_ai(h, true);
        // The game holds a mob without a mind still in the water unless this is on.
        mob.set_navigation_ticks(h, true);
    }
    e.set_no_gravity(h, true);
}
/// On land it can only flop. Tells whether it is in the water.
pub fn is_afloat(h: &mut dyn ServerHost, e: EntityRef) -> bool {
    let wet = e.is_in_water(h) == Some(true);
    if e.no_gravity(h) != Some(wet) {
        e.set_no_gravity(h, wet);
    }
    wet
}

/// Whether there is water for so many blocks on a way.
pub fn is_free(h: &dyn ServerHost, l: LevelRef, at: Point, way: Point, far: f64) -> bool {
    let steps = (far / 0.9).ceil().max(1.);
    (1..=steps as i32).all(|n| is_wet(h, l, block(add(at, way, far * f64::from(n) / steps))))
}
/// The way closest to the one it wants that has water for so many blocks.
pub fn clear_way(h: &dyn ServerHost, l: LevelRef, at: Point, want: Point, far: f64, luck: u32) -> Option<Point> {
    if length(want) < 0.01 || is_free(h, l, at, want, far) {
        return Some(want);
    }
    let side = if luck & 1 == 0 { 1. } else { -1. };
    let turned = |by: f64, up: f64| {
        let (sin, cos) = (by * side).to_radians().sin_cos();
        let v = [want[0] * cos - want[2] * sin, (want[1] + up) * 0.8, want[0] * sin + want[2] * cos];
        v.map(|n| n / length(v).max(0.01) * length(want))
    };
    let tries = [(40., 0.), (-40., 0.), (0., 0.7), (0., -0.7), (85., 0.2), (-85., -0.2), (130., 0.), (180., 0.), (0., 3.), (0., -3.)];
    tries.into_iter().map(|(by, up)| turned(by, up)).find(|way| is_free(h, l, at, *way, far))
}

/// Swims on with the speed `v`, which turns to `goal`. `v` is what it had a tick ago.
pub fn drive(h: &mut dyn ServerHost, l: LevelRef, e: EntityRef, pos: Point, v: &mut Point, goal: Point, turn: f64) {
    *v = std::array::from_fn(|i| v[i] + (goal[i] - v[i]) * turn);
    let middle = [pos[0], pos[1] + 0.2, pos[2]];
    let next = add(middle, *v, 2.5);
    if !is_wet(h, l, block(next)) {
        // Along the wall, if that is possible.
        let free = |i: usize| {
            let mut at = middle;
            at[i] = next[i];
            is_wet(h, l, block(at))
        };
        let open = [free(0), free(1), free(2)];
        *v = std::array::from_fn(|i| if open[i] { v[i] } else { -v[i] * 0.2 });
    }
    e.set_velocity(h, *v);
    if v[0].hypot(v[2]) > 0.008 {
        turn_to(h, e, *v);
    }
}
/// Swims on with this speed, whatever is in the way.
pub fn drive_free(h: &mut dyn ServerHost, e: EntityRef, v: Point) {
    e.set_velocity(h, v);
    if v[0].hypot(v[2]) > 0.008 {
        turn_to(h, e, v);
    }
}
/// Looks along a way.
pub fn turn_to(h: &mut dyn ServerHost, e: EntityRef, way: Point) {
    let yaw = (-way[0]).atan2(way[2]).to_degrees() as f32;
    e.set_rotation(h, yaw, 0.);
    let _ = e.set_body_yaw(h, yaw);
}
