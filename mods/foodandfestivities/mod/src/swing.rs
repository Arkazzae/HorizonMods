//! Things that hang and swing when somebody brushes past.
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

type Pos = [i32; 3];

/// Something that hangs. Its angles run about the x and the z axis of the world.
#[derive(Clone, Copy, Default)]
struct Swing {
    angle: [f32; 2],
    before: [f32; 2],
    speed: [f32; 2],
}

/// How much of its angle and of its speed a swing loses in a tick.
const PULL: f32 = 0.1;
const DRAG: f32 = 0.09;
/// The degrees a tick that somebody adds who moves one block a tick, and the most of them.
const PUSH: f64 = 11.;
const FASTEST: f32 = 9.;
const STILL: f32 = 0.04;

impl Swing {
    fn step(&mut self, push: [f32; 2]) {
        self.before = self.angle;
        for i in 0..2 {
            self.speed[i] += push[i] - PULL * self.angle[i] - DRAG * self.speed[i];
            self.speed[i] = self.speed[i].clamp(-FASTEST, FASTEST);
            self.angle[i] += self.speed[i];
        }
    }
    fn rests(&self) -> bool {
        let all = [self.angle, self.before, self.speed];
        all.as_flattened().iter().all(|v| v.abs() < STILL)
    }
}

static SWINGS: LazyLock<Mutex<HashMap<Pos, Swing>>> = LazyLock::new(Default::default);
fn swings() -> Option<MutexGuard<'static, HashMap<Pos, Swing>>> {
    SWINGS.lock().ok()
}

/// A client tick of something that hangs. Whoever moves through `area`, a box in the block,
/// takes it along.
pub fn swing(host: &dyn ClientHost, pos: Pos, area: [f64; 6]) -> Option<()> {
    let level = host.local_player()?.entity().level(host)?;
    let corner = |from: usize| std::array::from_fn(|i| f64::from(pos[i]) + area[from + i]);
    let mut push = [0.; 2];
    for entity in level.entities_in(host, corner(0), corner(3))? {
        let (Some(now), Some(before)) = (entity.position(host), entity.previous_position(host))
        else {
            continue;
        };
        let [x, _, z] = std::array::from_fn(|i| (now[i] - before[i]) * PUSH);
        push[0] -= z as f32;
        push[1] += x as f32;
    }
    let mut swings = swings()?;
    if push == [0.; 2] && !swings.contains_key(&pos) {
        return None;
    }
    let swing = swings.entry(pos).or_default();
    swing.step(push);
    if swing.rests() {
        swings.remove(&pos);
    }
    Some(())
}

/// Gives something that hangs a push, in degrees a tick.
pub fn nudge(pos: Pos, push: [f32; 2]) {
    if let Some(mut swings) = swings() {
        swings.entry(pos).or_default().step(push);
    }
}

/// How far something that hangs leans now, in degrees about the x and the z axis.
pub fn lean(pos: Pos, partial: f32) -> [f32; 2] {
    let swing = swings().and_then(|swings| swings.get(&pos).copied());
    let Swing { angle, before, .. } = swing.unwrap_or_default();
    std::array::from_fn(|i| before[i] + (angle[i] - before[i]) * partial)
}

/// Forgets the world that the client leaves.
pub fn reset() {
    if let Some(mut swings) = swings() {
        swings.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_push_swings_out_and_comes_to_rest() {
        let mut swing = Swing::default();
        swing.step([0., 4.]);
        let mut far: f32 = 0.;
        let mut back: f32 = 0.;
        for _ in 0..200 {
            swing.step([0.; 2]);
            far = far.max(swing.angle[1]);
            back = back.min(swing.angle[1]);
        }
        assert!((5. ..30.).contains(&far), "{far}");
        assert!(back < 0. && -back < far, "{back}");
        assert!(swing.rests());
        assert_eq!(swing.angle[0], 0.);
    }
}
