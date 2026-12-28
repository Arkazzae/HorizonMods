// Inputs come from a held stack. An absent mod cannot provide its items, so
// optional foods need no startup registry lookup or dependency on its SDK.
use crate::{raw_fish::raw_fish, species::Kind};

pub(super) fn accepts_food(kind: Kind, item: &str) -> bool {
    if item == "deepwild:mimosa_seeds" {
        return kind.name() == "ptarmigan";
    }
    (item == "foodandfestivities:fish_treat" || raw_fish(item))
        && matches!(kind.name(), "penguin" | "seal")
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
                "angler:polar_grayling",
                "angler:burbot",
            ] {
                assert_eq!(
                    accepts_food(kind, food),
                    matches!(kind.name(), "penguin" | "seal")
                );
            }
            assert!(!accepts_food(kind, "angler:bait"));
            assert!(!accepts_food(kind, "angler:precooked_trout"));
        }
    }
}
