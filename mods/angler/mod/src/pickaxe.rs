// The Diver's Pickaxe takes back what the game slows down in water.
use mod_api::*;

fn mining_factor(ground: bool, under: bool, submerged: f32) -> f32 {
    let gravity = if ground { 1. } else { 5. };
    if under {
        gravity / submerged.clamp(0.2, 1.)
    } else {
        gravity
    }
}

pub fn mine(h: &dyn Host, event: &mut PlayerBreakSpeedEvent) {
    let Some(e) = h.entity(event.player) else {
        return;
    };
    if e.is_in_water(h) != Some(true) {
        return;
    }
    let player = LivingRef::new(e);
    if player
        .hand_item(h, Hand::Main)
        .is_some_and(|s| s.item().id(h) == "angler:diver_pickaxe")
    {
        let speed = player
            .attribute_value(h, "minecraft:submerged_mining_speed")
            .unwrap_or(0.2);
        event.new_speed *= mining_factor(
            e.on_ground(h) == Some(true),
            e.is_under_water(h) == Some(true),
            speed as f32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diver_tool_only_reverses_vanilla_penalties() {
        for (ground, under, affinity) in [
            (true, true, 0.2),
            (false, true, 0.2),
            (false, true, 1.),
            (false, false, 0.2),
        ] {
            let base = 6.;
            let current =
                base * (if under { affinity } else { 1. }) * (if ground { 1. } else { 0.2 });
            assert!((current * mining_factor(ground, under, affinity) - base).abs() < 0.0001);
        }
    }
}
