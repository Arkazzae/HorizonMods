//! What the clothes on a player earn.
use crate::{
    achievements::{earn, step},
    model,
    slots::COUNT,
};
use mod_api::{PlayerRef, ServerHost};
use std::collections::BTreeSet;

/// Eight Careers must stay possible without Deepwild.
const GUESTS: [&str; 2] = ["exterminator", "larva"];

/// The outfit a garment belongs to: `wardrobe:miner_hat` to `miner`. A piece that goes with
/// nothing else has none.
fn outfit(id: &str) -> Option<&str> {
    let name = |id: &'static str| id.strip_prefix("wardrobe:")?.split('_').next();
    let own = model::all().iter().find(|g| g.id == id)?;
    let first = name(own.id)?;
    model::all()
        .iter()
        .any(|g| g.slot != own.slot && name(g.id) == Some(first))
        .then_some(first)
}

pub fn award(h: &mut dyn ServerHost, p: PlayerRef, clothes: &[&str]) {
    if clothes.is_empty() {
        return;
    }
    earn(h, p, "wardrobe:dress");
    if clothes.len() < COUNT {
        return;
    }
    earn(h, p, "wardrobe:seven");
    let outfits: BTreeSet<_> = clothes.iter().map(|id| outfit(id)).collect();
    match outfits.first() {
        Some(Some(one)) if outfits.len() == 1 => {
            earn(h, p, "wardrobe:set");
            if !GUESTS.contains(one) {
                step(h, p, "wardrobe:careers", &format!("wardrobe:{one}_hat"));
            }
        }
        // Pieces without an outfit sort first.
        Some(Some(_)) if outfits.len() == COUNT => earn(h, p, "wardrobe:disaster"),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_garment_knows_its_outfit() {
        assert_eq!(outfit("wardrobe:miner_ornament"), Some("miner"));
        assert_eq!(outfit("wardrobe:green_striped_scarf"), Some("green"));
        assert_eq!(outfit("wardrobe:earmuffs"), None);
        assert_eq!(outfit("minecraft:stone"), None);
    }

    #[test]
    fn both_guest_outfits_fill_all_slots() {
        for name in GUESTS {
            for slot in crate::slots::Slot::ALL {
                assert!(model::all().iter().any(|g| g.slot == slot && outfit(g.id) == Some(name)));
            }
        }
    }

    /// The achievement lists every other outfit that fills all seven places.
    #[test]
    fn careers_are_the_full_outfits() {
        let full: BTreeSet<_> = model::all()
            .iter()
            .filter_map(|g| outfit(g.id))
            .filter(|name| !GUESTS.contains(name))
            .filter(|name| {
                model::all()
                    .iter()
                    .filter(|g| outfit(g.id) == Some(name))
                    .count()
                    == COUNT
            })
            .map(|name| format!("\"wardrobe:{name}_hat\""))
            .collect();
        let json = include_str!("../data/wardrobe/advancement/careers.json");
        let (_, criteria) = json.split_once("\"criteria\"").unwrap();
        assert_eq!(criteria.matches("_hat\"").count(), full.len());
        assert!(full.iter().all(|hat| criteria.contains(hat)), "{full:?}");
    }
}
