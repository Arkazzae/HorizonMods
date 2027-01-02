//! The flask holds one kind of drink, as many sips as a pot has servings. The stack takes on the
//! food and the effects of the drink, so the game itself drinks it.
use super::{
    ID,
    achievements::earn,
    generated::HOT,
    kitchen::{known_as, stack},
    pot::{POT, ROOM},
    sips::{Drink, pack, sip},
};
use mod_api::*;

pub const FLASK: &str = "foodandfestivities:expedition_flask";
const WATER: &str = "minecraft:water_bottle";
const MILK: &str = "minecraft:milk_bucket";
const DRINKS: &str = "foodandfestivities:flask_drinks";
const SINK: &str = "furnitureanddecor:kitchen_sink";
const MILKED: [&str; 3] = ["minecraft:cow", "minecraft:mooshroom", "minecraft:goat"];
/// A full pot fills one flask.
const SIPS: i32 = ROOM;
/// A hot drink stays hot for one day of the game.
const HOT_FOR: i64 = 24000;
/// How far somebody reaches for water.
const REACH: f64 = 4.5;
const GREY: u32 = 0xffa8a8a8;
const WHITE: u32 = 0xffffffff;
const WARM: u32 = 0xffffa46b;

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(FLASK);
    r.item_part(item, Flask);
}

/// How much more of a drink fits in. Drinks don't mix.
fn room(inside: Option<&Drink>, id: &str) -> i32 {
    match inside {
        Some(drink) if drink.id == id => (SIPS - drink.left).max(0),
        Some(_) => 0,
        None => SIPS,
    }
}

/// The flask after as many sips as fit. The old ones take on the heat of the new ones.
fn add(inside: Option<&Drink>, id: &str, sips: i32, now: i64) -> Option<(Drink, i32)> {
    let sips = sips.min(room(inside, id));
    (sips > 0).then_some(())?;
    let old = inside.map_or(0, |d| d.left);
    let hot_until = HOT.contains(&id).then(|| {
        let heat = inside.and_then(|d| d.hot_until).map_or(0, |until| (until - now).max(0));
        now + (heat * i64::from(old) + HOT_FOR * i64::from(sips)) / i64::from(old + sips)
    });
    Some((Drink { id: id.into(), left: old + sips, hot_until }, sips))
}

/// The flask with this drink, or an empty one. Its name and the like stay.
fn with(host: &dyn Host, flask: &ItemStack, drink: Option<&Drink>) -> Option<ItemStack> {
    let id = |name: &str| ComponentId::new(name);
    let custom = id("minecraft:custom_data")?;
    let mut flask = ItemResource::of(flask);
    for name in ["minecraft:consumable", "minecraft:food"] {
        flask = flask.without_component(host, &id(name)?);
    }
    let Some(drink) = drink else {
        return flask.without_component(host, &custom).to_stack(1);
    };
    flask = flask.with_component(host, &custom, pack(drink)).ok()?;
    let inside = ItemResource::of(&stack(host, &drink.id)?);
    let consumable = id("minecraft:consumable")?;
    if let Some(Tag::Compound(mut how)) = inside.value(host, &consumable) {
        // Stews are eaten from a bowl, but drunk from a flask.
        how.insert("animation".into(), Tag::String("drink".into()));
        how.insert("sound".into(), Tag::String("minecraft:entity.generic.drink".into()));
        how.insert("has_consume_particles".into(), Tag::Byte(0));
        flask = flask.with_component(host, &consumable, Tag::Compound(how)).ok()?;
    }
    let food = id("minecraft:food")?;
    if let Some(value) = inside.value(host, &food) {
        flask = flask.with_component(host, &food, value).ok()?;
    }
    flask.to_stack(1)
}

/// The name of a drink without its bucket or bottle.
fn name(id: &str) -> Text {
    let (space, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let bare = [MILK, WATER, "minecraft:honey_bottle"].contains(&id);
    let key = if bare { format!("drink.{ID}.{path}") } else { format!("item.{space}.{path}") };
    Text::translate(key, vec![])
}

/// How a drink reads in a line: its name, the sips left and whether it is still hot.
fn line(drink: &Drink, now: i64) -> (Text, bool) {
    let hot = drink.hot_until.is_some_and(|until| now < until);
    let key = match drink.hot_until {
        Some(_) if hot => "hot",
        Some(_) => "cool",
        None => "sip",
    };
    let words = vec![name(&drink.id), Text::literal(drink.left.to_string())];
    (Text::translate(format!("message.{ID}.{key}"), words), hot)
}

pub fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.action_bar(host, Text::translate(format!("message.{ID}.{key}"), vec![]));
}

/// Pours into the flask in the hand. Returns how many sips went in.
pub fn pour(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, id: &str, sips: i32) -> Option<i32> {
    let holder = LivingRef::new(player.entity());
    let now = player.entity().level(host)?.game_time(host)?;
    let flask = holder.hand_item(host, hand)?;
    let inside = sip(host, &flask);
    let Some((drink, went)) = add(inside.as_ref(), id, sips, now) else {
        say(host, player, if inside?.id == id { "full" } else { "mixed" });
        return Some(0);
    };
    let filled = with(host, &flask, Some(&drink))?;
    holder.set_hand_item(host, hand, Some(filled)).ok()?;
    let (words, hot) = line(&drink, now);
    let _ = player.action_bar(host, Text::translate(format!("message.{ID}.poured"), vec![words]));
    if hot {
        earn(host, player, "foodandfestivities:flask");
    }
    Some(went)
}

/// What a click with the flask does before anybody drinks. Both sides ask it.
#[derive(Debug, PartialEq)]
enum Aim {
    /// The drink in the other hand, and how many sips one of it has.
    Hand(String, i32),
    Water,
    /// Sneaking pours the drink out, so that another one can go in.
    Out,
}

/// The name of something that goes into a flask.
fn drinkable(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    let id = known_as(host, stack);
    let tags = host.tags();
    let listed = || {
        let tag = tags.key(&Identifier::parse(DRINKS).ok()?)?;
        tags.is_in_tag(stack.item(), tag)
    };
    (id == WATER || listed() == Some(true)).then_some(id)
}

/// Whether somebody looks at a spring or another source of water.
fn at_water(host: &dyn Host, player: PlayerRef) -> Option<bool> {
    let entity = player.entity();
    let level = entity.level(host)?;
    let (eye, look) = (entity.eye_position(host)?, entity.view_vector(host)?);
    let end = [0, 1, 2].map(|i| eye[i] + look[i] * REACH);
    let hit = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::Water)?;
    let source = level.fluid_state(host, hit.block)?.source;
    Some(!hit.miss && source && player.may_interact(host, hit.block)?)
}

fn aim(host: &dyn Host, player: PlayerRef, flask: &ItemStack, hand: Hand) -> Option<Aim> {
    let inside = sip(host, flask);
    let room = |id: &str| room(inside.as_ref(), id);
    if hand == Hand::Main
        && let Some(other) = LivingRef::new(player.entity()).hand_item(host, Hand::Off)
        && let Some(id) = drinkable(host, &other)
        && room(&id) > 0
    {
        // A bucket fills the whole flask.
        let sips = if id == MILK { SIPS } else { 1 };
        return Some(Aim::Hand(id, sips));
    }
    if room(WATER) > 0 && at_water(host, player)? {
        return Some(Aim::Water);
    }
    (inside.is_some() && player.is_secondary_use_active(host)?).then_some(Aim::Out)
}

fn sound(host: &mut dyn ServerHost, player: PlayerRef, sound: &str) -> Option<()> {
    let at = player.entity().position(host)?;
    let level = player.entity().level(host)?;
    level.play_sound(host, sound, at, SoundSource::Players, 0.8, 1.);
    Some(())
}

fn act(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, aim: Aim) -> Option<()> {
    let holder = LivingRef::new(player.entity());
    match aim {
        Aim::Out => {
            let flask = holder.hand_item(host, hand)?;
            let drink = sip(host, &flask)?;
            let empty = with(host, &flask, None)?;
            holder.set_hand_item(host, hand, Some(empty)).ok()?;
            let words = vec![name(&drink.id)];
            let _ = player.action_bar(host, Text::translate(format!("message.{ID}.out"), words));
            sound(host, player, "minecraft:item.bucket.empty")?;
        }
        Aim::Water => {
            pour(host, player, hand, WATER, SIPS)?;
            sound(host, player, "minecraft:item.bottle.fill")?;
        }
        Aim::Hand(id, each) => {
            let other = holder.hand_item(host, Hand::Off)?;
            let inside = sip(host, &holder.hand_item(host, hand)?);
            let fit = (room(inside.as_ref(), &id) + each - 1) / each;
            let used = (other.count() as i32).min(fit).max(1) as u32;
            let vessel = vessel(host, &other, used);
            pour(host, player, hand, &id, used as i32 * each)?;
            if !player.is_creative(host)? {
                let left = other.shrink(used);
                // The empty bowls go where the drink was, if that hand is free now.
                let (left, rest) = if left.is_none() { (vessel, None) } else { (left, vessel) };
                holder.set_hand_item(host, Hand::Off, left).ok()?;
                if let Some(rest) = rest {
                    player.give_stack(host, rest).ok()?;
                }
            }
            sound(host, player, "minecraft:item.bottle.empty")?;
        }
    }
    Some(())
}

/// What stays of so many drinks: bowls, bottles or a bucket.
fn vessel(host: &dyn Host, drink: &ItemStack, count: u32) -> Option<ItemStack> {
    let rest = ItemResource::of(drink).value(host, &ComponentId::new("minecraft:use_remainder")?)?;
    let Tag::Compound(rest) = rest else {
        return None;
    };
    let Tag::String(id) = rest.get(&"id".into())? else {
        return None;
    };
    let mut made = stack(host, &id.to_string_lossy())?;
    made.set_count(count).ok()?;
    Some(made)
}

struct Flask;

#[mod_api::horizon_part]
impl ItemPart for Flask {
    fn use_item(&self, side: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match side {
            HostSide::Client(host) => {
                let player = host.player(event.player)?;
                aim(host, player, event.stack, event.hand)?;
                Some(InteractionResult::Consume)
            }
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                let aim = aim(host, player, event.stack, event.hand)?;
                if player.is_spectator(host) == Some(false) {
                    let _ = host.transaction(|host, _| act(host, player, event.hand, aim).ok_or(()));
                }
                Some(InteractionResult::SuccessServer)
            }
        }
    }

    fn use_on(&self, side: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let at = |host: &dyn Host, id: &str| {
            let level = host.player(event.player)?.entity().level(host)?;
            (level.block(host, event.pos)? == host.block_key(id)?).then_some(())
        };
        match side {
            HostSide::Client(host) => {
                at(host, POT).or_else(|| at(host, SINK))?;
                Some(InteractionResult::Consume)
            }
            HostSide::Server(host) => {
                // Nobody who sneaks at a pot wants to pour the soup out.
                if at(host, POT).is_some() {
                    return Some(InteractionResult::Consume);
                }
                at(host, SINK)?;
                let player = host.player(event.player)?;
                if pour(host, player, event.hand, WATER, SIPS)? > 0 {
                    sound(host, player, "minecraft:item.bottle.fill")?;
                }
                Some(InteractionResult::SuccessServer)
            }
        }
    }

    fn item_interact_mob(
        &self,
        side: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        if !MILKED.contains(&event.kind) {
            return None;
        }
        let adult = |host: &dyn Host| {
            let animal = LivingRef::new(host.entity(event.entity as u32)?);
            (animal.baby(host)? != true).then_some(())
        };
        match side {
            HostSide::Client(host) => {
                adult(host)?;
                Some(InteractionResult::Consume)
            }
            HostSide::Server(host) => {
                adult(host)?;
                let player = host.players().acting_player()?;
                if pour(host, player, event.hand, MILK, SIPS)? > 0 {
                    let goat = event.kind == "minecraft:goat";
                    let milk = if goat { "minecraft:entity.goat.milk" } else { "minecraft:entity.cow.milk" };
                    sound(host, player, milk)?;
                }
                Some(InteractionResult::SuccessServer)
            }
        }
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let mut hint = "flask";
        if let Some(drink) = sip(host, event.stack) {
            let now = host.local_player().and_then(|p| p.entity().level(host)?.game_time(host));
            let (words, hot) = line(&drink, now.unwrap_or(0));
            event.lines.push((words, if hot { WARM } else { WHITE }));
            hint = "pour_out";
        }
        event.lines.push((Text::translate(format!("message.{ID}.{hint}"), vec![]), GREY));
    }

    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        if let Some(drink) = sip(host, event.stack) {
            *event.bar = Some(((drink.left * 13 / SIPS).clamp(1, 13), 0x6fb7d8));
        }
    }
}

/// After a sip. In creative mode the flask stays as it was.
pub fn finish(h: &mut dyn ServerHost, e: &mut LivingEntityUseItemFinishEvent<'_>) -> Option<()> {
    let mut drink = sip(h, e.stack)?;
    let player = h.players().acting_player()?;
    let now = player.entity().level(h)?.game_time(h)?;
    if player.is_creative(h)? {
        *e.result = Some(e.stack.clone());
    } else {
        drink.left -= 1;
        *e.result = with(h, e.stack, Some(&drink).filter(|d| d.left > 0));
    }
    let _ = player.action_bar(h, line(&drink, now).0);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOUP: &str = "foodandfestivities:borscht";

    #[test]
    fn a_flask_takes_eight_sips_of_one_drink() {
        let (soup, went) = add(None, SOUP, 5, 0).unwrap();
        assert_eq!((soup.left, went), (5, 5));
        for other in [MILK, WATER, "foodandfestivities:hot_cocoa"] {
            assert_eq!(add(Some(&soup), other, 1, 0), None);
        }
        let (full, went) = add(Some(&soup), SOUP, 8, 0).unwrap();
        assert_eq!((full.left, went), (8, 3));
        assert_eq!(add(Some(&full), SOUP, 1, 0), None);
    }

    #[test]
    fn fresh_soup_warms_up_the_old_one() {
        let (soup, _) = add(None, SOUP, 2, 0).unwrap();
        assert_eq!(soup.hot_until, Some(HOT_FOR));
        // Two cold sips and two hot ones are hot for half as long.
        let (soup, _) = add(Some(&soup), SOUP, 2, HOT_FOR * 2).unwrap();
        assert_eq!(soup.hot_until, Some(HOT_FOR * 2 + HOT_FOR / 2));
        assert_eq!(add(None, MILK, 8, 0).unwrap().0.hot_until, None);
    }
}
