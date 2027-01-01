//! Wood that stays in the caves turns to rock, a little at a time, while somebody is around to see it.
use super::field;
use crate::{Pos, place::Dice};
use mod_api::*;

/// How many blocks around a player are looked at each second, and how far from them.
const LOOKS: u64 = 12;
const AROUND: i32 = 8;
/// What wood goes through, from the first change to the last.
const STAGES: [&str; 3] = ["fading", "turning", "noctite"];

/// What a block turns into next. Logs keep the way they lie.
fn next(state: &str) -> Option<String> {
    let (name, rest) = state.split_at(state.find('[').unwrap_or(state.len()));
    let (from, name) = name.split_once(':')?;
    let (kind, shape) = name.rsplit_once('_')?;
    if !matches!(shape, "planks" | "log") {
        return None;
    }
    let stage = match from {
        "minecraft" => STAGES[0],
        "deepwild" => STAGES.get(STAGES.iter().position(|stage| *stage == kind)? + 1)?,
        _ => return None,
    };
    Some(format!("deepwild:{stage}_{shape}{rest}"))
}

/// Belongs to `level_tick_post` on the server.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h).filter(|now| now % 20 == 0) else { return };
    for who in l.online_players(h).unwrap_or_default() {
        let Some(at) = who.entity().block_position(h) else { continue };
        if !field::inside(h, l, at) {
            continue;
        }
        let mut dice = Dice((now as u64).rotate_left(20) ^ who.uuid() as u64);
        for _ in 0..LOOKS {
            let pos: Pos = at.map(|n| n + dice.roll(-AROUND, AROUND));
            let state = l.block_state(h, pos).and_then(|state| h.block_state_string(state));
            let turned = state.and_then(|state| next(&state)).and_then(|state| h.block_state_id(&state));
            if let Some(turned) = turned.filter(|_| field::inside(h, l, pos)) {
                let _ = l.set_block(h, pos, turned, BlockUpdateFlags::CLIENTS);
                let middle = pos.map(|n| f64::from(n) + 0.5);
                l.play_sound(h, "minecraft:block.deepslate.place", middle, SoundSource::Blocks, 0.25, 0.6);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wood_ends_as_rock() {
        let all = |from: &str| std::iter::successors(next(from), |state| next(state)).collect::<Vec<_>>();
        assert_eq!(all("minecraft:oak_log[axis=x]"), ["fading", "turning", "noctite"].map(|stage| format!("deepwild:{stage}_log[axis=x]")));
        assert_eq!(all("minecraft:dark_oak_planks").last().unwrap(), "deepwild:noctite_planks");
        assert!(next("minecraft:chest[facing=north]").is_none() && next("deepwild:noctite").is_none() && next("minecraft:stone").is_none());
    }

    #[test]
    fn every_stage_is_a_block() {
        for (stage, shape) in STAGES.iter().flat_map(|stage| ["planks", "log"].map(|shape| (stage, shape))) {
            assert!(std::path::Path::new(&format!("data/deepwild/horizon/block/{stage}_{shape}.json")).exists());
        }
    }
}
