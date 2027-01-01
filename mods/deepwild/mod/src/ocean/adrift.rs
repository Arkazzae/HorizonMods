//! Items and experience orbs in a current of the caves or the sea. The engine pushes them with all its strength however
//! slowly the water runs, and in water hardly anything slows them down, so they would race far ahead of it. Here they
//! drift as fast as the water. Hydroflow does the same in its rivers, see `rivers::drift` there.
use super::{
    noise::Spot,
    pull,
    stream::{DRIFT, length},
};
use crate::mobs::Point;
use mod_api::*;
use std::{
    collections::HashSet,
    sync::{Mutex, MutexGuard, PoisonError},
};

const ITEM: &str = "minecraft:item";
const ORB: &str = "minecraft:experience_orb";
/// What running water adds to their speed in a tick, the same in any current.
const PUSH: f64 = 0.014;

/// All of them that are loaded, and whether it is an item.
static ADRIFT: Mutex<Option<HashSet<(u32, bool)>>> = Mutex::new(None);

fn all() -> MutexGuard<'static, Option<HashSet<(u32, bool)>>> {
    ADRIFT.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn join(id: u32, kind: &str) {
    if kind == ITEM || kind == ORB {
        all().get_or_insert_default().insert((id, kind == ITEM));
    }
}
pub fn leave(id: u32) {
    if let Some(all) = all().as_mut() {
        all.remove(&(id, true));
        all.remove(&(id, false));
    }
}
pub fn clear() {
    *all() = None;
}

/// Belongs to the tick of the overworld.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let near: Vec<_> = match all().as_ref() {
        Some(all) if pull::runs() => all.iter().copied().collect(),
        _ => return,
    };
    for (id, is_item) in near {
        let Some(e) = h.entity(id) else { continue };
        let Some(flow) = e.position(h).and_then(|at| pull::own_flow(h, l, at)) else { continue };
        if e.level(h) == Some(l)
            && let Some(speed) = e.velocity(h)
        {
            // The end of its last tick has pushed an item already, but not an orb.
            e.set_velocity(h, carried(speed, flow, is_item));
        }
    }
}
/// The speed with which something goes into its next tick, in which the water pushes it once more before it moves.
fn carried(speed: Point, flow: Spot, pushed: bool) -> Point {
    let strength = length(flow).max(1e-6);
    std::array::from_fn(|i| {
        let way = f64::from(flow[i] / strength);
        let now = if pushed { speed[i] - way * PUSH } else { speed[i] };
        // In level water it floats or sinks as it always does.
        let held = if i == 1 { way.abs() } else { 1. };
        now + (f64::from(flow[i] * DRIFT) - now) * 0.25 * held - way * PUSH
    })
}

#[test]
fn what_falls_into_a_current_drifts_as_fast_as_the_water() {
    for flow in [[2.5, 0., 0.], [-0.6, 0., 0.8], [0.3, 1.9, 0.], [0., -2., 0.9]] {
        for pushed in [true, false] {
            let (mut speed, mut moved) = ([0.3, 0., -0.2], [0.; 3]);
            let push = flow.map(|v| f64::from(v / length(flow)) * PUSH);
            for _ in 0..200 {
                // A tick of the game: the water pushes, it moves and slows down, and the water pushes an item again.
                speed = carried(speed, flow, pushed);
                moved = std::array::from_fn(|i| speed[i] + push[i]);
                speed = std::array::from_fn(|i| moved[i] * if i == 1 { 0.98 } else { 0.97 } + if pushed { push[i] } else { 0. });
            }
            let [now, water] = [moved.map(|v| v as f32), flow.map(|v| v * DRIFT)].map(length);
            assert!((0.85..1.02).contains(&(now / water)), "{now} in water that runs {water}");
        }
    }
}
