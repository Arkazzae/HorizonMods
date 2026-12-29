use super::{PlayerRef, REPORT, ServerHost};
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

pub fn finish(h: &mut dyn ServerHost, e: &LivingEntityUseItemFinishEvent<'_>) -> Option<()> {
    if e.entity.is_some() {
        return None;
    }
    let id = e.stack.item().id(h).to_string();
    let meal = id.strip_prefix("foodandfestivities:")?;
    let p = h.players().acting_player()?;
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
    let (dish, hot) = if let Some(dish) = meal.strip_prefix("flask_") {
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
    let mut report = REPORT.get_existing(h, p.uuid()).ok()?.unwrap_or_default();
    report.body.warmth = (report.body.warmth + delta).clamp(0., 1.);
    REPORT.set(h, p.uuid(), report).ok()
}

#[test]
fn cooling_halves_heat_only() {
    assert_eq!(warmth("glacier_chowder", true), Some(0.35));
    assert_eq!(warmth("glacier_chowder", false), Some(0.175));
    assert_eq!(warmth("mint_candy_drop", true), Some(-0.05));
    assert_eq!(warmth("ice_pancakes", true), None);
}
