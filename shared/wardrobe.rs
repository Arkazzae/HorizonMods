//! Read the same places for loose clothing in older versions of Wardrobe
//! and the individual layers of a combined outfit in newer ones.
use mod_api::{ItemPlace, PlayerRef, ServerHost};

const BODY: [&str; 6] = [
    "wardrobe:hat",
    "wardrobe:scarf",
    "wardrobe:sweater",
    "wardrobe:pants",
    "wardrobe:boots",
    "wardrobe:mittens",
];

fn worn(h: &mut dyn ServerHost, p: PlayerRef, provider: &'static str) -> Option<String> {
    let place = ItemPlace::Mod { provider, key: p.entity().id().into() };
    Some(place.stack(h)?.item().id(h).to_string())
}

/// Angler counts the tackle belt, even when a pack occupies the back.
#[allow(dead_code)]
pub fn fisher(h: &mut dyn ServerHost, p: PlayerRef) -> bool {
    BODY.into_iter().chain(["wardrobe:ornament"]).all(|slot| {
        worn(h, p, slot).is_some_and(|id| id.starts_with("wardrobe:fisher_"))
    })
}

/// The Crystal Sloth recognises every colour. The baby is optional.
#[allow(dead_code)]
pub fn sloth(h: &mut dyn ServerHost, p: PlayerRef) -> bool {
    BODY.into_iter().all(|slot| {
        let part = slot.trim_start_matches("wardrobe:");
        worn(h, p, slot).is_some_and(|id| {
            id.strip_prefix("wardrobe:sloth_").is_some_and(|name| name.starts_with(part))
        })
    })
}
