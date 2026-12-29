//! The Brood Mother of Deepwild leaves her head behind, to hang on a wall.
use mod_api::*;
use std::{collections::BTreeSet, sync::Mutex};

const HEAD: &str = "furnitureanddecor:trophy_brood_mother";
const MOTHER: &str = "deepwild:brood_mother";

// Both halves can break before the footprint is removed at the end of the tick.
// In particular, explosions roll loot for each block after removing them all.
type Claims = BTreeSet<(&'static str, [i32; 3])>;
static CLAIMS: Mutex<Claims> = Mutex::new(BTreeSet::new());

pub fn clear() {
    CLAIMS.lock().unwrap().clear();
}

fn claim(claims: &mut Claims, dimension: &'static str, state: &str, pos: [i32; 3]) -> bool {
    let Some(center) = crate::footprint::center(state, pos) else { return true };
    claims.insert((dimension, center))
}

pub fn broken(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if event.drops.is_empty() || level.state_block(event.state) != Some(HEAD) {
        return;
    }
    let p = event.pos;
    if let Some(state) = level.state_string(event.state)
        && !claim(&mut CLAIMS.lock().unwrap(), event.dimension.key().id(), &state, [p.x, p.y, p.z])
    {
        event.drops.clear();
    }
}

#[test]
fn breaking_both_halves_gives_one_head_in_either_order() {
    let lower = format!("{HEAD}[alternate=true,facing=north,segment=center]");
    let upper = format!("{HEAD}[alternate=false,facing=north,segment=upper]");
    for (first, second, y, other) in [(&lower, &upper, 2, 3), (&upper, &lower, 3, 2)] {
        let mut claims = Claims::new();
        assert!(claim(&mut claims, "a", first, [0, y, 0]));
        assert!(!claim(&mut claims, "a", second, [0, other, 0]));
        assert!(claim(&mut claims, "a", second, [1, other, 0]));
        assert!(claim(&mut claims, "b", second, [0, other, 0]));
    }
}

pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != MOTHER {
        return;
    }
    let Some(mother) = host.entity(event.entity) else {
        return;
    };
    let off = Ok(Some(GameRuleValue::Bool(false)));
    if mother
        .level(host)
        .is_none_or(|l| l.game_rule(host, "minecraft:mob_drops") == off)
    {
        return;
    }
    if let Some(at) = mother.position(host)
        && let Some(key) = host.item_key(&Identifier::parse(HEAD).unwrap())
        && let Some(head) = ItemStack::new(key, 1)
    {
        event
            .drops
            .push(ItemDrop::new(head, at, [0., 0.25, 0.], 10));
    }
}

/// The head screams when a click wakes it up. It is smaller than she was, so its voice is higher.
pub fn voice(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], state: &str) {
    if !state.starts_with(HEAD) || !host.is_loaded("deepwild") {
        return;
    }
    let (sound, volume, pitch) = if state.contains("alternate=true") {
        ("deepwild:entity.brood_mother.roar", 0.35, 1.35)
    } else {
        ("deepwild:entity.brood_mother.heartbeat", 0.6, 1.2)
    };
    let at = at.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
}
