//! Achievements of every mod hang from one shared root. No mod may own its namespace, so each
//! brings the same file, and any one of them is enough for the whole tree.
use mod_api::*;

const ROOT: &str = r#"{
  "display": {
    "icon": { "id": "minecraft:spruce_sapling" },
    "title": "HorizonMods",
    "description": {
      "translate": "advancements.horizonmods.root.description",
      "fallback": "The world is bigger than you remember"
    },
    "background": "minecraft:block/spruce_planks",
    "show_toast": false,
    "announce_to_chat": false
  },
  "criteria": { "joined": { "trigger": "minecraft:tick" } }
}"#;

pub fn root(event: &mut DataPackFilesEvent<'_>) {
    event
        .files
        .push(("advancement/horizonmods:root".into(), ROOT.into()));
}

/// Completes achievement `id` (`angler:first_catch`). Repeating it does nothing.
#[allow(dead_code)]
pub fn earn(host: &mut dyn ServerHost, player: PlayerRef, id: &str) {
    award(host, player, id, None);
}

/// Completes one of its criteria: an item ID, or a number from "1" up.
#[allow(dead_code)]
pub fn step(host: &mut dyn ServerHost, player: PlayerRef, id: &str, criterion: &str) {
    award(host, player, id, Some(criterion));
}

fn award(host: &mut dyn ServerHost, player: PlayerRef, id: &str, criterion: Option<&str>) {
    if let Ok(id) = Identifier::parse(id) {
        player.award_advancement(host, &id, criterion);
    }
}
