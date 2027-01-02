//! What is in an Expedition Flask of Food & Festivities. The mods that react to a drink look
//! here, because the flask is one item for all of them.
use mod_api::*;

const FLASK: &str = "foodandfestivities:expedition_flask";
const CUSTOM: &str = "minecraft:custom_data";
const INSIDE: &str = "foodandfestivities:flask";

/// One pocket of the flask.
#[allow(dead_code)] // The mods that only react to a sip don't count them.
#[derive(Clone, Debug, PartialEq)]
pub struct Drink {
    /// The item that it was. Water is `minecraft:water_bottle`.
    pub id: String,
    pub left: i32,
    /// When a hot drink cools down, in game time. Cold drinks have none.
    pub hot_until: Option<i64>,
}

/// The pockets of a flask, and the one that somebody drinks from.
pub fn pockets(host: &dyn Host, stack: &ItemStack) -> Option<(Vec<Drink>, usize)> {
    if stack.item().id(host).to_string() != FLASK {
        return None;
    }
    Some(stack.components().and_then(|c| read(c.as_nbt())).unwrap_or_default())
}

fn read(components: &Compound) -> Option<(Vec<Drink>, usize)> {
    let Tag::Compound(custom) = components.get(&CUSTOM.into())? else {
        return None;
    };
    let Tag::Compound(inside) = custom.get(&INSIDE.into())? else {
        return None;
    };
    let Tag::List(list) = inside.get(&"drinks".into())? else {
        return None;
    };
    let drink = |tag: &Tag| {
        let Tag::Compound(data) = tag else {
            return None;
        };
        let (Tag::String(id), Tag::Int(left)) = (data.get(&"id".into())?, data.get(&"left".into())?) else {
            return None;
        };
        let hot_until = match data.get(&"hot_until".into()) {
            Some(Tag::Long(until)) => Some(*until),
            _ => None,
        };
        Some(Drink { id: id.to_string_lossy(), left: *left, hot_until })
    };
    let drinks: Vec<_> = list.iter().filter_map(drink).collect();
    let chosen = match inside.get(&"chosen".into()) {
        Some(Tag::Int(n)) => usize::try_from(*n).unwrap_or(0),
        _ => 0,
    };
    let last = drinks.len().saturating_sub(1);
    Some((drinks, chosen.min(last)))
}

/// What somebody drinks from this stack, if it is a flask with something in it.
pub fn sip(host: &dyn Host, stack: &ItemStack) -> Option<Drink> {
    let (drinks, chosen) = pockets(host, stack)?;
    drinks.into_iter().nth(chosen)
}

/// The components that keep the pockets.
#[allow(dead_code)] // Only Food & Festivities fills a flask.
pub fn pack(drinks: &[Drink], chosen: usize) -> Tag {
    let drink = |drink: &Drink| {
        let mut data = Compound::from([
            ("id".into(), Tag::String(drink.id.as_str().into())),
            ("left".into(), Tag::Int(drink.left)),
        ]);
        if let Some(until) = drink.hot_until {
            data.insert("hot_until".into(), Tag::Long(until));
        }
        Tag::Compound(data)
    };
    let inside = Compound::from([
        ("drinks".into(), Tag::List(drinks.iter().map(drink).collect())),
        ("chosen".into(), Tag::Int(chosen as i32)),
    ]);
    Tag::Compound(Compound::from([(INSIDE.into(), Tag::Compound(inside))]))
}

#[test]
fn a_flask_remembers_every_pocket() {
    let drinks = vec![
        Drink { id: "foodandfestivities:borscht".into(), left: 3, hot_until: Some(24000) },
        Drink { id: "minecraft:milk_bucket".into(), left: 1, hot_until: None },
    ];
    let saved = Compound::from([(CUSTOM.into(), pack(&drinks, 1))]);
    assert_eq!(read(&saved), Some((drinks.clone(), 1)));
    // A pocket that is gone leaves the last one.
    let saved = Compound::from([(CUSTOM.into(), pack(&drinks, 7))]);
    assert_eq!(read(&saved), Some((drinks, 1)));
    assert_eq!(read(&Compound::new()), None);
}
