use super::{PlayerRef, REPORT, ServerHost};
use crate::achievements::earn;
use crate::weather::Climate;
use mod_api::{LivingEntityUseItemFinishEvent, Tag};

const REGULAR: &str = "weatherfront:pierogi";
const POLAR: &str = "weatherfront:polar_pierogi";

pub fn insulation(h: &dyn ServerHost, p: PlayerRef) -> u8 {
    if p.has_item_cooldown(h, POLAR) == Some(true) {
        25
    } else if p.has_item_cooldown(h, REGULAR) == Some(true) {
        15
    } else {
        0
    }
}

fn warmth(id: &str, hot: bool) -> Option<f32> {
    let points = match id {
        "hot_cocoa" => 25.,
        "borscht" => 20.,
        "foragers_soup" => 25.,
        "burbot_soup" => 30.,
        "dried_fruit_compote" => 10.,
        "sulfur_tea" => 40.,
        "glacier_chowder" => 35.,
        "mint_candy_drop" => -5.,
        _ => return None,
    };
    Some(points / if hot { 100. } else { 200. })
}

/// What cools an overheated player, as a part of a whole cold drink.
fn coolness(id: &str) -> Option<f32> {
    match id {
        "foodandfestivities:snatcher_juice" | "foodandfestivities:dried_fruit_compote" | "minecraft:milk_bucket" => Some(1.),
        "minecraft:potion" => Some(0.6),
        "foodandfestivities:mint_candy_drop" | "foodandfestivities:ice_pancakes" => Some(0.4),
        "minecraft:melon_slice" => Some(0.25),
        _ => None,
    }
}

pub fn finish(h: &mut dyn ServerHost, e: &LivingEntityUseItemFinishEvent<'_>) -> Option<()> {
    if e.entity.is_some() {
        return None;
    }
    let id = e.stack.item().id(h).to_string();
    let p = h.players().acting_player()?;
    if let Some(share) = coolness(&id)
        && let Some(mut report) = REPORT.get_existing(h, p.uuid()).ok()?
        && report.body.heat > 0.
    {
        report.body.refresh(share);
        REPORT.set(h, p.uuid(), report).ok()?;
    }
    let meal = id.strip_prefix("foodandfestivities:")?;
    if matches!(meal, "pierogi" | "polar_pierogi") {
        let (start, end, ticks) = if meal == "pierogi" {
            (REGULAR, POLAR, 3600)
        } else {
            (POLAR, REGULAR, 6000)
        };
        p.remove_item_cooldown(h, end);
        p.set_item_cooldown(h, start, ticks);
        return Some(());
    }
    let flask = meal.strip_prefix("flask_");
    let (dish, hot) = if let Some(dish) = flask {
        let Tag::Compound(data) = e
            .stack
            .components()?
            .as_nbt()
            .get(&"minecraft:custom_data".into())?
        else {
            return None;
        };
        let Tag::Long(until) = data.get(&"hot_until".into())? else {
            return None;
        };
        (dish, p.entity().level(h)?.game_time(h)? < *until)
    } else {
        (meal, true)
    };
    let delta = warmth(dish, hot)?;
    if flask.is_some() && hot && delta > 0. && freezes(h, p) {
        earn(h, p, "weatherfront:soup");
    }
    let mut report = REPORT.get_existing(h, p.uuid()).ok()?.unwrap_or_default();
    report.body.warmth = (report.body.warmth + delta).clamp(0., 1.);
    if flask.is_some() && !hot {
        report.body.refresh(0.6);
    }
    REPORT.set(h, p.uuid(), report).ok()
}

/// Whether the player stands in a cold biome.
fn freezes(h: &dyn ServerHost, p: PlayerRef) -> bool {
    let climate = || {
        let entity = p.entity();
        let eye = entity.eye_position(h)?.map(|n| n.floor() as i32);
        Some(crate::conditions(h, entity.level(h)?, eye, 0)?.1)
    };
    climate() == Some(Climate::Cold)
}

#[test]
fn cooling_halves_heat_only() {
    assert_eq!(warmth("glacier_chowder", true), Some(0.35));
    assert_eq!(warmth("glacier_chowder", false), Some(0.175));
    assert_eq!(warmth("mint_candy_drop", true), Some(-0.05));
    assert_eq!(warmth("ice_pancakes", true), None);
}
