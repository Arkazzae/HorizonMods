// Short, local-only gestures. The animal's mod owns the interaction and
// inventory. In particular a visible offer does not mean food was accepted.
use mod_api::*;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Offer,
    Whistle,
    SetDown,
}

impl Action {
    fn duration(self) -> u8 {
        match self {
            Self::Whistle => 15,
            Self::Offer | Self::SetDown => 10,
        }
    }

    fn amount(self, tick: f32) -> f32 {
        let t = tick / f32::from(self.duration());
        let ease = |q: f32| {
            let f = q.clamp(0., 1.);
            f * f * (3. - 2. * f)
        };
        ease(t / 0.4) * ease((1. - t) / 0.32)
    }

    // The camera is aligned to the crosshair. Stay inside normal arm reach
    // even if the player clicked at the far end of the interaction range.
    pub fn wrist(self, amount: f32, side: f32) -> [f32; 3] {
        let start = [0.36, -0.46, -0.69];
        let end = match self {
            Self::Offer => [0.14, -0.19, -0.91],
            Self::Whistle => [0.045, -0.2, -0.4],
            Self::SetDown => [0.19, -0.5, -0.91],
        };
        let mut at = std::array::from_fn(|i| start[i] + (end[i] - start[i]) * amount);
        at[0] *= side;
        at[1] += 0.045 * (amount * std::f32::consts::PI).sin();
        at
    }
}

#[derive(Clone)]
pub struct Gesture {
    pub hand: Hand,
    pub stack: ItemStack,
    pub action: Action,
    tick: u8,
}

static GESTURE: Mutex<Option<Gesture>> = Mutex::new(None);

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

fn begin(action: Action, hand: Hand, stack: ItemStack) {
    let mut slot = GESTURE.lock().unwrap();
    // The engine may repeat a click while Use is down.
    if slot.is_none() {
        *slot = Some(Gesture {
            hand,
            stack,
            action,
            tick: 0,
        });
    }
}

// Read the ordinary client ray before an animal can consume the click.
// This also works when Snowbound handles the entity before our listener.
pub fn interact(host: &dyn ClientHost) -> bool {
    if !host.setting_bool("meals").unwrap_or(true) {
        return false;
    }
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
        if let Some(stack) = host.local_held_stack(hand)
            && offered(&target, &stack.item().id(host).to_string())
        {
            begin(Action::Offer, hand, stack);
            return true;
        }
    }
    false
}

pub fn item(host: &dyn ClientHost, e: &RightClickItemEvent<'_>) {
    if !host.setting_bool("meals").unwrap_or(true) {
        return;
    }
    let action = match e.click.stack.item().id(host).to_string().as_str() {
        "snowbound:dog_whistle" | "friendsandfoes:keeper_whistle" | "friendsandfoes:echo_horn" => {
            Action::Whistle
        }
        "snowbound:sled" | "snowbound:dog_sled" => Action::SetDown,
        _ => return,
    };
    begin(action, e.click.hand, e.click.stack.clone());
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
        begin(Action::SetDown, event.click.hand, stack.clone());
    }
}

pub fn clear() {
    *GESTURE.lock().unwrap() = None;
}

pub fn tick() {
    let mut slot = GESTURE.lock().unwrap();
    if let Some(g) = &mut *slot {
        g.tick += 1;
        if g.tick >= g.action.duration() {
            *slot = None;
        }
    }
}

pub fn frame(partial: f32) -> Option<(Gesture, f32)> {
    let g = GESTURE.lock().unwrap().clone()?;
    let amount = g.action.amount(f32::from(g.tick) + partial);
    Some((g, amount))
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
    fn gestures_return_to_rest_with_mirrored_hands() {
        for action in [Action::Offer, Action::Whistle, Action::SetDown] {
            let duration = f32::from(action.duration());
            assert_eq!(action.amount(0.), 0.);
            assert_eq!(action.amount(duration), 0.);
            assert_eq!(action.amount(duration * 0.5), 1.);
            for i in 0..=100 {
                let t = action.amount(duration * i as f32 / 100.);
                let [x, y, z] = action.wrist(t, 1.);
                assert_eq!([-x, y, z], action.wrist(t, -1.));
                assert!(x > 0. && y < 0. && z >= -1.);
            }
        }
    }
}
