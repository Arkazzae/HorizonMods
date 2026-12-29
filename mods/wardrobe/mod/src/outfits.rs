//! Keep achievement IDs stable for worlds from the seven-slot version.
use crate::{
    achievements::{earn, step},
    model,
    slots::Slot,
};
use mod_api::{PlayerRef, ServerHost};

fn family(id: &str) -> Option<&str> {
    let name = id.strip_prefix("wardrobe:")?;
    let (family, _) = name.split_once('_')?;
    // The antler headband belongs to the shearling outfit.
    Some(family)
}

pub fn award(h: &mut dyn ServerHost, p: PlayerRef, clothes: &[&str]) {
    if clothes.is_empty() {
        return;
    }
    earn(h, p, "wardrobe:dress");
    let mut garments = clothes.iter().filter_map(|id| model::find(id));
    let Some(hat) = garments.clone().find(|g| g.slot == Slot::Hat) else {
        return;
    };
    let Some(body) = garments.find(|g| !g.layers.is_empty()) else {
        return;
    };
    earn(h, p, "wardrobe:seven");
    if family(hat.id) == family(body.id) {
        earn(h, p, "wardrobe:set");
        if body.layer(Slot::Ornament).is_some() {
            step(h, p, "wardrobe:careers", hat.id);
        }
    } else {
        earn(h, p, "wardrobe:disaster");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_outfits_have_one_model_for_each_body_layer() {
        let json = include_str!("../data/wardrobe/advancement/careers.json");
        let (_, criteria) = json.split_once("\"criteria\"").unwrap();
        let mut careers = 0;
        for g in model::all().iter().filter(|g| !g.layers.is_empty()) {
            assert_eq!(g.layer(Slot::Hat), None);
            for slot in [
                Slot::Scarf,
                Slot::Sweater,
                Slot::Pants,
                Slot::Boots,
                Slot::Mittens,
            ] {
                assert!(g.layer(slot).is_some(), "{} {slot:?}", g.id);
            }
            if g.layer(Slot::Ornament).is_some() {
                let hat = format!("wardrobe:{}_hat", family(g.id).unwrap());
                assert!(model::find(&hat).is_some());
                assert!(criteria.contains(&format!("\"{hat}\"")));
                careers += 1;
            }
        }
        assert_eq!(careers, criteria.matches("_hat\"").count());
    }
}
