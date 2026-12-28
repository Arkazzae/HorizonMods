// Inputs come from a held stack. An absent mod cannot provide its items, so
// optional foods need no startup registry lookup or dependency on its SDK.
use crate::species::Kind;

pub(super) fn accepts_food(kind: Kind, item: &str) -> bool {
    if item == "deepwild:mimosa_seeds" {
        return kind.name() == "ptarmigan";
    }
    matches!(
        item,
        "foodandfestivities:fish_treat"
            | "angler:silver_herring"
            | "angler:vendace"
            | "angler:glow_fish"
            | "angler:blind_fish"
    ) && matches!(kind.name(), "penguin" | "seal")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angler_foods_only_extend_fish_eaters() {
        for kind in crate::species::SPECIES {
            for food in [
                "angler:silver_herring",
                "angler:vendace",
                "angler:glow_fish",
                "angler:blind_fish",
            ] {
                assert_eq!(
                    accepts_food(kind, food),
                    matches!(kind.name(), "penguin" | "seal")
                );
            }
            assert!(!accepts_food(kind, "angler:bait"));
        }
    }
}
