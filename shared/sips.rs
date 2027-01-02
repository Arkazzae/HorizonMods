//! What is in an Expedition Flask of Food & Festivities. The mods that react to a drink look
//! here, because the flask is one item for all of them.
use mod_api::*;

const FLASK: &str = "foodandfestivities:expedition_flask";
const CUSTOM: &str = "minecraft:custom_data";
const INSIDE: &str = "foodandfestivities:flask";

/// The one drink of a flask.
#[allow(dead_code)] // The mods that only react to a sip don't count them.
#[derive(Clone, Debug, PartialEq)]
pub struct Drink {
    /// The item that it was. Water is `minecraft:water_bottle`.
    pub id: String,
    pub left: i32,
    /// When a hot drink cools down, in game time. Cold drinks have none.
    pub hot_until: Option<i64>,
}

/// What is in this stack, if it is a flask with something in it.
pub fn sip(host: &dyn Host, stack: &ItemStack) -> Option<Drink> {
    (stack.item().id(host).to_string() == FLASK).then_some(())?;
    read(stack.components()?.as_nbt())
}

fn read(components: &Compound) -> Option<Drink> {
    let Tag::Compound(custom) = components.get(&CUSTOM.into())? else {
        return None;
    };
    let Tag::Compound(data) = custom.get(&INSIDE.into())? else {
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
}

/// The component that keeps the drink.
#[allow(dead_code)] // Only Food & Festivities fills a flask.
pub fn pack(drink: &Drink) -> Tag {
    let mut data = Compound::from([
        ("id".into(), Tag::String(drink.id.as_str().into())),
        ("left".into(), Tag::Int(drink.left)),
    ]);
    if let Some(until) = drink.hot_until {
        data.insert("hot_until".into(), Tag::Long(until));
    }
    Tag::Compound(Compound::from([(INSIDE.into(), Tag::Compound(data))]))
}

#[test]
fn a_flask_remembers_its_drink() {
    for hot_until in [Some(24000), None] {
        let drink = Drink { id: "foodandfestivities:borscht".into(), left: 3, hot_until };
        let saved = Compound::from([(CUSTOM.into(), pack(&drink))]);
        assert_eq!(read(&saved), Some(drink));
    }
    assert_eq!(read(&Compound::new()), None);
}
