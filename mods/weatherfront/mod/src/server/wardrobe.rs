//! Optional, server-side clothing. Only read registered inventory places, never
//! a saved attachment that may belong to a mod absent from this world.
use crate::exposure::body::Protection;
use mod_api::{ClientHost, ItemPlace, ItemTooltipEvent, PlayerRef, ServerHost, Text};

pub(super) fn worn(host: &mut dyn ServerHost, player: PlayerRef) -> Protection {
    let mut protection = Protection::default();
    let key = u64::from(player.entity().id());
    for provider in SLOTS {
        if let Some(stack) = (ItemPlace::Mod { provider, key }).stack(host) {
            add(
                &mut protection,
                provider,
                &stack.item().id(host).to_string(),
            );
        }
    }
    protection
}

// Ornaments have no gameplay effects. Each other slot contributes at most once.
const SLOTS: [&str; 6] = [
    "wardrobe:hat",
    "wardrobe:scarf",
    "wardrobe:sweater",
    "wardrobe:pants",
    "wardrobe:boots",
    "wardrobe:mittens",
];

// Percentages of heat loss and incoming precipitation blocked by this piece.
fn values(provider: &str, item: &str) -> Option<(u8, u8)> {
    let id = item.strip_prefix("wardrobe:")?;
    Some(match (provider, id) {
        (
            "wardrobe:hat",
            "bobble_hat" | "green_bobble_hat" | "navy_bobble_hat" | "cream_bobble_hat"
            | "santa_hat",
        ) => (12, 5),
        ("wardrobe:hat", "elf_hat") => (9, 5),
        ("wardrobe:hat", "earmuffs") => (10, 5),
        ("wardrobe:hat", "tree_hat") => (4, 5),
        ("wardrobe:hat", "ranger_hat") => (5, 10),
        ("wardrobe:hat", "miner_hat") => (2, 12),
        ("wardrobe:hat", "gardener_hat") => (1, 4),
        ("wardrobe:hat", "captain_hat") => (4, 9),
        ("wardrobe:hat", "mechanic_hat") => (6, 7),
        ("wardrobe:hat", "mage_hat") => (8, 9),
        ("wardrobe:hat", "fisher_hat") => (4, 12),
        ("wardrobe:hat", "forager_hat") => (3, 14),
        ("wardrobe:hat", "sloth_hat" | "sloth_hat_rose" | "sloth_hat_honey") => (13, 6),
        ("wardrobe:hat", "exterminator_hat") => (3, 8),
        ("wardrobe:hat", "larva_hat") => (5, 3),
        (
            "wardrobe:scarf",
            "striped_scarf" | "green_striped_scarf" | "navy_striped_scarf" | "cream_striped_scarf",
        ) => (15, 3),
        ("wardrobe:scarf", "snowman_scarf") => (18, 3),
        ("wardrobe:scarf", "ranger_scarf") => (9, 4),
        ("wardrobe:scarf", "miner_scarf") => (6, 3),
        ("wardrobe:scarf", "gardener_scarf") => (5, 2),
        ("wardrobe:scarf", "captain_scarf") => (2, 1),
        ("wardrobe:scarf", "mechanic_scarf") => (9, 3),
        ("wardrobe:scarf", "mage_scarf") => (12, 4),
        ("wardrobe:scarf", "fisher_scarf") => (8, 2),
        ("wardrobe:scarf", "forager_scarf") => (6, 3),
        ("wardrobe:scarf", "sloth_scarf" | "sloth_scarf_rose" | "sloth_scarf_honey") => (16, 3),
        ("wardrobe:scarf", "exterminator_scarf") => (6, 2),
        ("wardrobe:scarf", "larva_scarf") => (16, 3),
        ("wardrobe:sweater", "reindeer_sweater") => (30, 9),
        (
            "wardrobe:sweater",
            "snowflake_sweater" | "tree_sweater" | "snowman_sweater" | "nordic_sweater"
            | "light_up_sweater",
        ) => (28, 9),
        ("wardrobe:sweater", "ranger_sweater") => (18, 20),
        ("wardrobe:sweater", "miner_sweater") => (11, 12),
        ("wardrobe:sweater", "gardener_sweater") => (5, 5),
        ("wardrobe:sweater", "captain_sweater") => (6, 8),
        ("wardrobe:sweater", "mechanic_sweater") => (12, 19),
        ("wardrobe:sweater", "mage_sweater") => (18, 12),
        ("wardrobe:sweater", "fisher_sweater") => (11, 22),
        ("wardrobe:sweater", "forager_sweater") => (15, 5),
        ("wardrobe:sweater", "sloth_sweater" | "sloth_sweater_rose" | "sloth_sweater_honey") => (29, 9),
        ("wardrobe:sweater", "exterminator_sweater") => (10, 14),
        ("wardrobe:sweater", "larva_sweater") => (29, 8),
        ("wardrobe:pants", "ranger_pants") => (10, 12),
        ("wardrobe:pants", "miner_pants") => (9, 10),
        ("wardrobe:pants", "gardener_pants") => (5, 6),
        ("wardrobe:pants", "captain_pants") => (6, 9),
        ("wardrobe:pants", "mechanic_pants") => (8, 12),
        ("wardrobe:pants", "mage_pants") => (9, 8),
        ("wardrobe:pants", "fisher_pants") => (8, 14),
        ("wardrobe:pants", "forager_pants") => (9, 5),
        ("wardrobe:pants", "sloth_pants") => (17, 7),
        ("wardrobe:pants", "exterminator_pants") => (8, 9),
        ("wardrobe:pants", "larva_pants") => (17, 7),
        ("wardrobe:pants", "polar_pants") => (17, 10),
        ("wardrobe:pants", "santa_pants") => (16, 7),
        ("wardrobe:pants", "elf_pants") => (12, 6),
        ("wardrobe:pants", "reindeer_pants") => (18, 8),
        ("wardrobe:pants", "nordic_pants") => (15, 6),
        ("wardrobe:pants", "lights_pants") => (13, 6),
        ("wardrobe:boots", "ranger_boots") => (6, 12),
        ("wardrobe:boots", "miner_boots") => (5, 13),
        ("wardrobe:boots", "gardener_boots") => (3, 22),
        ("wardrobe:boots", "captain_boots") => (2, 10),
        ("wardrobe:boots", "mechanic_boots") => (5, 12),
        ("wardrobe:boots", "mage_boots") => (5, 8),
        ("wardrobe:boots", "fisher_boots") => (4, 20),
        ("wardrobe:boots", "forager_boots") => (4, 19),
        ("wardrobe:boots", "sloth_boots") => (12, 9),
        ("wardrobe:boots", "exterminator_boots") => (4, 20),
        ("wardrobe:boots", "larva_boots") => (12, 8),
        ("wardrobe:boots", "polar_boots") => (12, 14),
        ("wardrobe:boots", "santa_boots") => (10, 13),
        ("wardrobe:boots", "elf_boots") => (7, 9),
        ("wardrobe:boots", "reindeer_boots") => (13, 10),
        ("wardrobe:boots", "nordic_boots") => (10, 8),
        ("wardrobe:boots", "lights_boots") => (8, 11),
        ("wardrobe:mittens", "mittens" | "green_mittens" | "navy_mittens" | "cream_mittens") => {
            (8, 3)
        }
        ("wardrobe:mittens", "ranger_mittens") => (5, 6),
        ("wardrobe:mittens", "miner_mittens") => (6, 5),
        ("wardrobe:mittens", "gardener_mittens") => (2, 4),
        ("wardrobe:mittens", "captain_mittens") => (3, 2),
        ("wardrobe:mittens", "mechanic_mittens") => (4, 5),
        ("wardrobe:mittens", "mage_mittens") => (5, 3),
        ("wardrobe:mittens", "fisher_mittens") => (5, 5),
        ("wardrobe:mittens", "forager_mittens") => (3, 2),
        ("wardrobe:mittens", "sloth_mittens") => (9, 3),
        ("wardrobe:mittens", "exterminator_mittens") => (4, 6),
        ("wardrobe:mittens", "larva_mittens") => (9, 3),

        _ => return None,
    })
}

fn add(total: &mut Protection, provider: &str, item: &str) {
    if let Some((warmth, water)) = values(provider, item) {
        total.layer(warmth, water, provider == "wardrobe:boots");
    }
}

include!("outfits.rs");

// Only the tooltip needs to unpack an outfit. On the server Wardrobe already
// exposes each piece through its own inventory place.
fn tooltip(item: &str) -> Option<(u8, u8)> {
    item.strip_prefix("wardrobe:")?;
    if let Some((_, layers)) = OUTFITS.iter().find(|(id, _)| *id == item) {
        let mut total = Protection::default();
        for (&slot, &piece) in SLOTS[1..].iter().zip(layers) {
            add(&mut total, slot, piece);
        }
        return Some(total.percentages());
    }
    SLOTS.iter().find_map(|slot| values(slot, item))
}

pub fn clothing_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let item = event.stack.item().id(host).to_string();
    let Some((warmth, water)) = tooltip(&item) else {
        return;
    };
    for (key, percent) in [("warmth", warmth), ("water", water)] {
        let text = Text::translate(
            format!("tooltip.weatherfront.{key}"),
            vec![Text::literal(percent.to_string())],
        );
        event.lines.push((text, 0xff7fb2ff));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outfit_matches_its_worn_body_layers() {
        assert!(!OUTFITS.is_empty());
        for &(id, layers) in OUTFITS {
            let mut worn = Protection::default();
            for (&slot, item) in SLOTS[1..].iter().zip(layers) {
                assert!(values(slot, item).is_some(), "{id}: {item} in {slot}");
                add(&mut worn, slot, item);
            }
            assert_eq!(tooltip(id), Some(worn.percentages()), "{id}");
            assert!(values("wardrobe:sweater", id).is_none());
        }
    }

    #[test]
    fn outfit_tooltips_apply_the_caps_and_leave_room_for_a_separate_hat() {
        assert_eq!(tooltip("wardrobe:fisher_outfit"), Some((36, 60)));
        assert_eq!(tooltip("wardrobe:santa_outfit"), Some((65, 35)));
        for colour in ["", "_rose", "_honey"] {
            assert_eq!(tooltip(&format!("wardrobe:sloth_outfit{colour}")), Some((65, 31)));
        }
        assert_eq!(tooltip("wardrobe:fisher_hat"), Some((4, 12)));
        assert_eq!(tooltip("wardrobe:fisher_ornament"), None);
        assert_eq!(tooltip("minecraft:fisher_outfit"), None);
    }

    #[test]
    fn unrelated_items_and_wrong_slots_have_no_effect() {
        let mut p = Protection::default();
        for (slot, id) in [
            ("wardrobe:boots", "minecraft:leather_boots"),
            ("wardrobe:boots", "wardrobe:polar_pants"),
            ("wardrobe:ornament", "wardrobe:light_garland"),
            ("wardrobe:ornament", "wardrobe:fisher_ornament"),
            ("wardrobe:boots", "wardrobe:fisher_pants"),
            ("trailbound:worn_pack", "wardrobe:polar_boots"),
            ("wardrobe:hat", "wardrobe:reindeer_antlers"),
        ] {
            add(&mut p, slot, id);
        }
        assert_eq!(p, Protection::default());
    }

    #[test]
    fn brood_clothing_protects_in_its_slot_and_ornaments_are_cosmetic() {
        for outfit in ["exterminator", "larva"] {
            for provider in SLOTS {
                let slot = provider.strip_prefix("wardrobe:").unwrap();
                let id = format!("wardrobe:{outfit}_{slot}");
                assert!(values(provider, &id).is_some());
            }
            assert_eq!(values("wardrobe:ornament", &format!("wardrobe:{outfit}_ornament")), None);
        }
    }

    #[test]
    fn fishing_outfit_reaches_rain_cap_and_only_boots_slow_wading() {
        let mut p = Protection::default();
        for provider in SLOTS {
            let slot = provider.strip_prefix("wardrobe:").unwrap();
            add(&mut p, provider, &format!("wardrobe:fisher_{slot}"));
        }
        let mut expected = Protection::default();
        expected.layer(36, 40, false);
        expected.layer(4, 20, true);
        assert_eq!(p, expected);
    }

    #[test]
    fn boots_and_pants_combine_independently() {
        let mut p = Protection::default();
        add(&mut p, "wardrobe:pants", "wardrobe:polar_pants");
        add(&mut p, "wardrobe:boots", "wardrobe:gardener_boots");
        let mut expected = Protection::default();
        expected.layer(17, 10, false);
        expected.layer(3, 22, true);
        assert_eq!(p, expected);
    }
}
