// Which clicks start a gesture. The animal's mod owns the interaction and the
// inventory. In particular a visible offer does not mean food was accepted.
use crate::actor::{self, SELF};
use crate::clips::{self, Clip};
use mod_api::*;

fn offered(target: &str, item: &str) -> bool {
    match target {
        "snowbound:husky" => matches!(
            item,
            "foodandfestivities:husky_ration"
                | "snowbound:dog_food"
                | "snowbound:dog_harness"
                | "minecraft:bone"
                | "minecraft:cod"
                | "minecraft:salmon"
        ),
        "snowbound:reindeer" => {
            matches!(item, "minecraft:wheat" | "minecraft:sweet_berries")
                || (item.starts_with("snowbound:") && item.ends_with("_saddle"))
        }
        "friendsandfoes:penguin" | "friendsandfoes:seal" => matches!(
            item,
            "foodandfestivities:fish_treat"
                | "minecraft:cod"
                | "minecraft:salmon"
                | "angler:silver_herring"
                | "angler:vendace"
                | "angler:glow_fish"
                | "angler:blind_fish"
        ),
        "friendsandfoes:ptarmigan" => {
            matches!(item, "minecraft:wheat_seeds" | "deepwild:mimosa_seeds")
        }
        "friendsandfoes:muskox" => {
            matches!(item, "minecraft:wheat" | "friendsandfoes:muskox_pack")
        }
        "friendsandfoes:capybara" => item == "minecraft:melon_slice",
        "friendsandfoes:fennec" => item == "minecraft:rabbit",
        "friendsandfoes:thieving_monkey" => {
            matches!(item, "minecraft:apple" | "minecraft:cocoa_beans")
        }
        "friendsandfoes:candle_bee" => matches!(
            item,
            "minecraft:dandelion" | "minecraft:poppy" | "minecraft:sunflower"
        ),
        "friendsandfoes:narwhal" => item == "minecraft:salmon",
        "friendsandfoes:feathered_raptor" => {
            matches!(item, "minecraft:chicken" | "friendsandfoes:raptor_saddle")
        }
        "friendsandfoes:jellyfish" | "angler:glow_fish" => item == "minecraft:water_bucket",
        "angler:anglerfish" => item == "minecraft:glow_berries",
        "angler:wolffish" => item == "minecraft:cod",
        id if id.starts_with("minecraft:") && (id.ends_with("_boat") || id.ends_with("_raft")) => {
            item == "angler:glowing_lure"
        }
        _ => false,
    }
}

/// Saddles and packs are laid on, food is held out.
fn gives(item: &str) -> &'static Clip {
    let worn = ["_saddle", "_harness", "_pack"];
    if worn.iter().any(|tail| item.ends_with(tail)) {
        &clips::FIT
    } else {
        &clips::OFFER
    }
}

fn begin(hand: Hand, clip: &'static Clip) {
    actor::with(SELF, |a| a.gesture(crate::now(0.), hand, clip));
}

// Read the ordinary client ray before an animal can consume the click.
// This also works when Snowbound handles the entity before our listener.
pub fn interact(host: &dyn ClientHost, animate: bool) -> bool {
    let Some(CrosshairTarget::Entity { entity, .. }) = host.crosshair_target() else {
        return false;
    };
    let Some(kind) = entity.kind(host) else {
        return false;
    };
    let target = kind.id(host).to_string();
    for hand in [Hand::Main, Hand::Off] {
        if hand == Hand::Off && target.starts_with("snowbound:") {
            continue;
        }
        let item = host
            .local_held_stack(hand)
            .map(|stack| stack.item().id(host).to_string());
        if let Some(item) = item.filter(|item| offered(&target, item)) {
            if animate && host.setting_bool("meals").unwrap_or(true) {
                begin(hand, gives(&item));
            }
            return true;
        }
    }
    false
}

pub fn item(host: &dyn ClientHost, e: &RightClickItemEvent<'_>) {
    if !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let clip = match e.click.stack.item().id(host).to_string().as_str() {
        "snowbound:dog_whistle" | "friendsandfoes:keeper_whistle" | "friendsandfoes:echo_horn" => {
            &clips::WHISTLE
        }
        "snowbound:sled" | "snowbound:dog_sled" => &clips::SET_DOWN,
        _ => return,
    };
    begin(e.click.hand, clip);
}

pub fn place(host: &dyn ClientHost, event: &RightClickBlockEvent<'_>) {
    if !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let Some(stack) = event.click.stack else {
        return;
    };
    if matches!(
        stack.item().id(host).to_string().as_str(),
        "friendsandfoes:raptor_egg"
            | "friendsandfoes:vine_rope"
            | "friendsandfoes:jellyfish_bucket"
            | "angler:glow_fish_bucket"
    ) {
        begin(event.click.hand, &clips::SET_DOWN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_appropriate_foods_trigger_an_offer() {
        for bird in ["friendsandfoes:penguin", "friendsandfoes:seal"] {
            assert!(offered(bird, "angler:glow_fish"));
            assert!(!offered(bird, "angler:anglerfish"));
        }
        assert!(offered("snowbound:husky", "snowbound:dog_food"));
        assert!(!offered("snowbound:reindeer", "snowbound:dog_food"));
        assert!(!offered("minecraft:wolf", "minecraft:bone"));
    }
    #[test]
    fn equipment_targets_match_their_owners() {
        for (target, item) in [
            ("friendsandfoes:muskox", "friendsandfoes:muskox_pack"),
            (
                "friendsandfoes:feathered_raptor",
                "friendsandfoes:raptor_saddle",
            ),
            ("friendsandfoes:jellyfish", "minecraft:water_bucket"),
            ("angler:glow_fish", "minecraft:water_bucket"),
            ("angler:anglerfish", "minecraft:glow_berries"),
            ("angler:wolffish", "minecraft:cod"),
            ("minecraft:bamboo_raft", "angler:glowing_lure"),
            ("minecraft:oak_chest_boat", "angler:glowing_lure"),
        ] {
            assert!(offered(target, item));
            assert!(!offered("minecraft:horse", item));
        }
    }
    #[test]
    fn saddles_take_both_hands_and_food_one() {
        for item in [
            "snowbound:night_saddle",
            "snowbound:dog_harness",
            "friendsandfoes:muskox_pack",
        ] {
            assert!(std::ptr::eq(gives(item), &clips::FIT), "{item}");
        }
        assert!(std::ptr::eq(gives("minecraft:cod"), &clips::OFFER));
    }
}
