//! Black crystal takes the colours away. How much depends on how many of its blocks are near in the open air: it doesn't
//! work through rock. The light stays as it is. A scolopendra that is up does the same. The effect lies over the finished
//! picture, so it looks the same with every shader pack and without any.
use crate::{Pos, crystal, scolopendra};
use mod_api::*;
use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, OnceLock, PoisonError},
    time::Instant,
};

const EFFECT: &str = "deepwild:grey";
/// Blocks of air through which it works.
const REACH: i32 = 12;
/// The most of the colours that goes.
const MOST: f32 = 0.85;
/// Ticks between two looks around.
const LOOKS: i64 = 4;

/// The blocks, and how much each of them takes.
static BLACK: OnceLock<[(BlockKey, f32); 3]> = OnceLock::new();

#[derive(Default)]
struct Grey {
    /// Black blocks that the game came across around the player.
    known: HashSet<Pos>,
    /// What the blocks around ask for, and what is shown.
    goal: f32,
    shown: f32,
    at: Option<Instant>,
}
static GREY: Mutex<Option<Grey>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Grey) -> T) -> T {
    f(GREY.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default())
}

pub fn register(r: &mut dyn Registrar) {
    let keys = [(crystal::BLACK, 2.), (crystal::BLACK_DRUSE, 1.), (crystal::BLACK_POINTED, 1.)];
    let _ = BLACK.set(keys.map(|(name, much)| (r.block_key(name), much)));
}
fn black(state: BlockState) -> Option<f32> {
    BLACK.get()?.iter().find(|(key, _)| *key == state.block()).map(|(_, much)| *much)
}

/// Belongs to `block_animate_tick`. The game picks over a thousand blocks around the player in every tick, most of them
/// close, so a black one is found soon and nobody has to search for it.
pub fn animate(e: &BlockAnimateTickEvent<'_>) {
    if black(e.state).is_some() {
        with(|grey| grey.known.insert(e.pos));
    }
}

/// Goes through the air from a place and adds up the black blocks on the way. `look` says how much a block takes, and
/// whether air goes on through it.
fn around(from: Pos, mut look: impl FnMut(Pos) -> (f32, bool)) -> f32 {
    let mut seen = HashSet::from([from]);
    let mut edge = vec![from];
    let mut sum = 0.;
    for far in 0..=REACH {
        let mut next = Vec::new();
        for at in edge {
            let (much, open) = look(at);
            sum += much * (1. - far as f32 / (REACH + 1) as f32).powi(2);
            if !open && far > 0 {
                continue;
            }
            for (axis, by) in [(0, 1), (0, -1), (1, 1), (1, -1), (2, 1), (2, -1)] {
                let mut to = at;
                to[axis] += by;
                if seen.insert(to) {
                    next.push(to);
                }
            }
        }
        edge = next;
    }
    1. - (-sum / 14.).exp()
}

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    let eye = host.camera().map(|camera| camera.position.map(|v| v.floor() as i32));
    let level = host.local_player().and_then(|me| me.entity().level(host));
    let (Some(eye), Some(l)) = (eye, level) else { return reset() };
    if l.game_time(host).is_some_and(|now| now % LOOKS != 0) {
        return;
    }
    let mut known = with(|grey| std::mem::take(&mut grey.known));
    known.retain(|at| (0..3).all(|i| (at[i] - eye[i]).abs() <= REACH + 4) && l.block_state(host, *at).and_then(black).is_some());
    let goal = if known.is_empty() {
        0.
    } else {
        let mut open = HashMap::new();
        around(eye, |at| {
            let Some(state) = l.block_state(host, at) else { return (0., false) };
            let air = *open.entry(state).or_insert_with(|| {
                let shape = host.block_states().collision(state);
                !matches!(shape, Some(StateCollision::Fixed(boxes)) if boxes == [[0., 0., 0., 1., 1., 1.]])
            });
            (black(state).unwrap_or(0.), air)
        })
    };
    with(|grey| {
        grey.known.extend(known);
        grey.goal = goal;
    });
}

/// Belongs to `mod_post_effects`.
pub fn effects(e: &mut ModPostEffectsEvent<'_>) {
    let fear = scolopendra::view::dread() as f32;
    let shown = with(|grey| {
        let dt = grey.at.map_or(0., |at| at.elapsed().as_secs_f32()).min(0.25);
        grey.at = Some(Instant::now());
        let goal = MOST * grey.goal.max(fear * 0.94);
        grey.shown += (goal - grey.shown) * (1. - (-dt * 2.2).exp());
        grey.shown
    });
    if shown > 0.01
        && let Ok(id) = Identifier::parse(EFFECT)
    {
        e.effects.push(ModPostEffect::new(id, [shown, 0., 0., 0.]));
    }
}

/// Belongs to `client_player_logging_out`.
pub fn reset() {
    with(|grey| *grey = Grey::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall of black crystal at x = 4, and rock at x = 2 where `shut` says so.
    fn look(shut: bool) -> impl Fn(Pos) -> (f32, bool) {
        move |[x, _, _]| match x {
            4 => (2., false),
            2 if shut => (0., false),
            _ => (0., true),
        }
    }

    #[test]
    fn it_works_through_air_and_not_through_rock() {
        assert!(around([0; 3], look(false)) > 0.8);
        assert_eq!(around([0; 3], look(true)), 0.);
    }

    #[test]
    fn a_single_block_takes_little_and_only_from_close() {
        let one = |far| around([0; 3], move |at| if at == [far, 0, 0] { (2., false) } else { (0., true) });
        assert!((0.08..0.2).contains(&one(1)), "{}", one(1));
        assert!(one(11) < 0.01 && one(14) == 0.);
    }
}
