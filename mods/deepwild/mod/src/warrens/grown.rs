//! What grows in the nest: eggs and feelers on the floor, glands, fringes and cocoons under the roof. Feelers pull back
//! from whoever walks past, and acid bubbles.
use super::{acid, spray};
use crate::block_timers;
use mod_api::*;
use std::sync::OnceLock;

pub(super) const FEELERS: &str = "deepwild:brood_feelers";
const OUT: &str = "deepwild:brood_feelers[hidden=false]";
pub(super) const IN: &str = "deepwild:brood_feelers[hidden=true]";
const STANDS: [&str; 2] = ["deepwild:brood_eggs", FEELERS];
const HANGS: [&str; 3] = ["deepwild:acid_gland", "deepwild:cocoon", "deepwild:brood_fringe"];
/// Feelers feel steps from so far, and wait so many ticks before they look out again.
const FEELS: i32 = 2;
const WAITS: i64 = 50;
/// How often a block of acid bubbles and a gland drips.
const BUBBLES: f32 = 0.02;
const DRIPS: f32 = 0.06;

struct Seen {
    acid: BlockKey,
    gland: BlockKey,
}
static SEEN: OnceLock<Seen> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    for (names, hangs) in [(&STANDS[..], false), (&HANGS[..], true)] {
        for name in names {
            let key = r.block_key(name);
            r.block_part(key, Grown { hangs });
        }
    }
    let _ = SEEN.set(Seen {
        acid: r.block_key(super::acid::ID),
        gland: r.block_key(HANGS[0]),
    });
}

/// Falls when what holds it is gone.
struct Grown {
    hangs: bool,
}
impl Grown {
    fn held(&self, level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
        let (y, face) = if self.hangs { (y + 1, BlockFace::Down) } else { (y - 1, BlockFace::Up) };
        level.face_sturdy([x, y, z], face, SupportType::Center)
    }
}
#[mod_api::horizon_part]
impl BlockPart for Grown {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        self.held(level, e.pos)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if self.held(level, e.pos)? { None } else { level.block_state_id("minecraft:air") }
    }
}

/// Feelers around the feet of a player who does not sneak pull back.
pub fn startle(h: &mut dyn ServerHost, who: PlayerRef) -> Option<()> {
    let e = who.entity();
    let l = e.level(h)?;
    if l.game_time(h)? % 5 != 0 || who.is_spectator(h)? || e.is_shift_key_down(h)? {
        return None;
    }
    let [x, y, z] = e.position(h)?.map(|v| v.floor() as i32);
    let key = h.block_key(FEELERS)?;
    let gone = h.block_state_id(IN)?;
    for (dx, dz) in (-FEELS..=FEELS).flat_map(|dx| (-FEELS..=FEELS).map(move |dz| (dx, dz))) {
        for dy in -1..=1 {
            let pos = [x + dx, y + dy, z + dz];
            if !l.is_loaded(h, pos) || l.block(h, pos) != Some(key) {
                continue;
            }
            if l.block_state(h, pos) != Some(gone) {
                let _ = l.set_block(h, pos, gone, BlockUpdateFlags::CLIENTS);
            } else if l.game_time(h)? % 20 != 0 {
                continue;
            }
            let _ = block_timers::arm(h, l, pos, WAITS);
        }
    }
    Some(())
}
pub fn advance(state: &str) -> Option<(String, i64)> {
    (state == IN).then(|| (OUT.into(), 0))
}

pub fn animate(host: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
    let Some(seen) = SEEN.get() else { return };
    let block = e.state.block();
    if block != seen.acid && block != seen.gland {
        return;
    }
    let [x, y, z] = e.pos.map(f64::from);
    let mut roll = || f64::from(e.random.next_float());
    let (chance, a, b) = (roll() as f32, roll(), roll());
    if block == seen.gland && chance < DRIPS {
        spray::drop(host, [x + 0.3 + a * 0.4, y + 0.1, z + 0.3 + b * 0.4]);
    } else if block == seen.acid && chance < BUBBLES
        && let Some(surface) = acid::surface_at(host, e.pos)
    {
        spray::bubble(host, [x + a, surface + 0.04, z + b]);
    }
}

#[test]
fn feelers_look_out_again() {
    assert_eq!(advance(IN), Some((OUT.into(), 0)));
    assert_eq!(advance(OUT), None);
}
