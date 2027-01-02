//! The copper pot. The stove cooks in the pot above it, and everybody takes a serving from it,
//! wherever it stands, as they would from a cake.
use super::{
    ID, Recipe, bag, flask,
    generated::DISHES,
    kitchen::{Bench, stack},
    menu,
};
use mod_api::*;

pub const POT: &str = "foodandfestivities:copper_pot";
pub const ROOM: i32 = 8;
const EMPTY: &str = "empty";
const BOWL: &str = "minecraft:bowl";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(POT);
    r.block_part(block, Pot);
    let item = r.item_key(POT);
    r.item_part(item, Pot);
}

/// What a pot holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Inside {
    /// The dish without its namespace, as in the state.
    dish: Option<&'static str>,
    pub left: i32,
}

fn known(dish: &str) -> Option<&'static str> {
    DISHES.iter().find(|(id, _)| *id == dish).map(|(id, _)| *id)
}

impl Inside {
    fn read(dish: &str, servings: &str) -> Self {
        let left = servings.strip_prefix('s').and_then(|n| n.parse().ok()).unwrap_or(0);
        let dish = known(dish).filter(|_| left > 0);
        Self { dish, left: if dish.is_some() { left.min(ROOM) } else { 0 } }
    }
    /// Names the state, for the block as for its item.
    fn write(&self) -> [(&'static str, String); 2] {
        let dish = self.dish.filter(|_| self.left > 0);
        let left = if dish.is_some() { self.left } else { 0 };
        [("dish", dish.unwrap_or(EMPTY).into()), ("servings", format!("s{left}"))]
    }
    fn less(&self, servings: i32) -> Self {
        Self { left: self.left - servings, ..self.clone() }
    }
    /// The pot after one more batch, or the reason why it can't take it.
    pub fn cook(&self, r: &Recipe) -> Result<Self, &'static str> {
        let dish = r.output.split_once(':').and_then(|(_, id)| known(id));
        if self.dish.is_some() && self.dish != dish {
            return Err("other");
        }
        let left = self.left + r.count as i32;
        if left > ROOM { Err("brim") } else { Ok(Self { dish, left }) }
    }
}

/// The pot at a place.
pub fn look(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Inside> {
    let state = level.block_state(host, pos)?;
    (state.block() == host.block_key(POT)?).then_some(())?;
    let states = host.block_states();
    let read = |name| state.property(&states, name).ok().flatten();
    Some(Inside::read(read("dish")?, read("servings")?))
}

pub fn above([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}

pub fn set(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], inside: &Inside) -> Option<()> {
    let mut state = level.block_state(host, pos)?;
    for (name, value) in inside.write() {
        state = state.with(&host.block_states(), name, &value).ok()?;
    }
    (level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS) == Ok(true)).then_some(())
}

/// What a click on a pot does. Both sides ask it.
#[derive(Debug, PartialEq)]
enum Aim {
    Flask,
    /// A bowl in the hand.
    Bowl,
    /// An empty hand takes a serving too, with a bowl from the bag.
    Serve,
    PickUp,
    /// An empty pot on a stove opens the stove.
    Stove,
}

fn is(host: &dyn Host, stack: &ItemStack, id: &str) -> bool {
    stack.item().id(host).to_string() == id
}

fn aim(host: &dyn Host, click: &BlockClick<'_>) -> Option<(Aim, Inside)> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let inside = look(host, level, click.pos)?;
    let [x, y, z] = click.pos;
    let on_stove = || Some(level.block(host, [x, y - 1, z])? == host.block_key("foodandfestivities:stove")?);
    let aim = match click.stack {
        Some(held) if is(host, held, flask::FLASK) => Aim::Flask,
        Some(held) if is(host, held, BOWL) && inside.dish.is_some() => Aim::Bowl,
        Some(_) => return None,
        None if click.hand != Hand::Main => return None,
        None if player.is_secondary_use_active(host)? => Aim::PickUp,
        None if inside.dish.is_some() => Aim::Serve,
        None if on_stove()? => Aim::Stove,
        None => return None,
    };
    Some((aim, inside))
}

/// The pot answers on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::Block {
        return Flow::Continue;
    }
    match aim(host, event.click) {
        Some((Aim::Stove, _)) => menu::show_soups(),
        Some(_) => {}
        None => return Flow::Continue,
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

/// The dish and how many servings of it are left.
fn portions(dish: &str, left: impl ToString) -> Text {
    let name = Text::translate(format!("item.{ID}.{dish}"), vec![]);
    Text::translate(format!("message.{ID}.pot"), vec![name, Text::literal(left.to_string())])
}

/// Takes a bowl out of the bag, if the dish needs one.
fn bowl(host: &mut dyn ServerHost, player: PlayerRef) -> Option<bool> {
    let before = bag::read(host, player)?;
    let mut after = before.clone();
    let slot = after.iter_mut().find(|slot| slot.as_ref().is_some_and(|s| is(host, s, BOWL)));
    let Some(slot) = slot else {
        return Some(false);
    };
    *slot = slot.take()?.shrink(1);
    bag::write(host, player, &before, after).ok()?;
    Some(true)
}

fn act(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let (aim, inside) = aim(host, click)?;
    let used = Some(InteractionResult::SuccessServer);
    let Some(player) = bag::worker(host, click.player, click.pos) else {
        return used;
    };
    let level = player.entity().level(host)?;
    let holder = LivingRef::new(player.entity());
    let free = player.is_creative(host)?;
    let needs_bowl = DISHES.iter().any(|(id, bowl)| *bowl && Some(*id) == inside.dish);
    let dish = inside.dish.map(|dish| format!("{ID}:{dish}"));
    let sound = match aim {
        Aim::Stove => {
            let [x, y, z] = click.pos;
            return Bench("stove").open(host, click.player, [x, y - 1, z]);
        }
        Aim::PickUp => {
            let mut pot = stack(host, POT)?;
            if inside.dish.is_some() {
                let state = inside.write().map(|(name, value)| (name.into(), Tag::String(value.as_str().into())));
                let state = Compound::from([("minecraft:block_state".into(), Tag::Compound(Compound::from(state)))]);
                pot.set_components(state).ok()?;
            }
            if !player.may_interact(host, click.pos)? || !level.remove_block(host, click.pos, false) {
                return used;
            }
            holder.set_hand_item(host, Hand::Main, Some(pot)).ok()?;
            "minecraft:block.copper.break"
        }
        Aim::Flask => {
            let Some(dish) = dish else {
                flask::say(host, player, "empty");
                return used;
            };
            let went = flask::pour(host, player, click.hand, &dish, inside.left)?;
            if went == 0 {
                return used;
            }
            set(host, level, click.pos, &inside.less(went))?;
            "minecraft:item.bottle.fill"
        }
        Aim::Bowl | Aim::Serve => {
            let made = stack(host, &dish?)?;
            if aim == Aim::Bowl && !needs_bowl {
                // Drinks come in their own mug, so the bowls stay in the hand.
                player.give_stack(host, made).ok()?;
            } else if aim == Aim::Bowl {
                let left = if free { click.stack.cloned() } else { click.stack?.clone().shrink(1) };
                let (hand, rest) = if left.is_none() { (Some(made), None) } else { (left, Some(made)) };
                holder.set_hand_item(host, click.hand, hand).ok()?;
                if let Some(rest) = rest {
                    player.give_stack(host, rest).ok()?;
                }
            } else {
                if needs_bowl && !free && !bowl(host, player)? {
                    flask::say(host, player, "bowl");
                    return used;
                }
                holder.set_hand_item(host, Hand::Main, Some(made)).ok()?;
            }
            let rest = inside.less(1);
            set(host, level, click.pos, &rest)?;
            let _ = player.action_bar(host, portions(inside.dish?, rest.left));
            "minecraft:item.bottle.fill"
        }
    };
    let at = click.pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.8, 1.);
    used
}

/// Everything a click changes, or nothing of it.
fn answer(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    host.transaction(|host, _| act(host, click).ok_or(())).ok()
}

struct Pot;

#[mod_api::horizon_part]
impl BlockPart for Pot {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        answer(host, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        answer(host, event.click)
    }
}

#[mod_api::horizon_part]
impl ItemPart for Pot {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let words = || {
            let Tag::Compound(state) = event.stack.components()?.as_nbt().get(&"minecraft:block_state".into())? else {
                return None;
            };
            let read = |name: &str| match state.get(&name.into())? {
                Tag::String(value) => Some(value.to_string_lossy()),
                _ => None,
            };
            let inside = Inside::read(&read("dish")?, &read("servings")?);
            Some(portions(inside.dish?, inside.left))
        };
        if let Some(words) = words() {
            event.lines.push((words, 0xffffa46b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::RECIPES;

    fn recipe(dish: &str) -> &'static Recipe {
        RECIPES.iter().find(|r| r.output.ends_with(dish)).unwrap()
    }

    #[test]
    fn one_coal_fills_a_pot_with_one_dish() {
        let mut pot = Inside::read("empty", "s0");
        for left in 1..=ROOM {
            pot = pot.cook(recipe(":borscht")).unwrap();
            assert_eq!(pot.left, left);
        }
        assert_eq!(pot.cook(recipe(":borscht")), Err("brim"));
        assert_eq!(pot.cook(recipe(":hot_cocoa")), Err("other"));
    }

    #[test]
    fn the_last_serving_leaves_an_empty_pot() {
        let pot = Inside::read("borscht", "s4");
        assert_eq!(pot.less(1).write()[1].1, "s3");
        let empty = pot.less(4).write();
        assert_eq!(empty.each_ref().map(|(_, value)| value.as_str()), ["empty", "s0"]);
        assert!(Inside::read(&empty[0].1, &empty[1].1).cook(recipe(":hot_cocoa")).is_ok());
        // A state from a broken save is an empty pot.
        assert_eq!(Inside::read("jam", "s4"), Inside::read("empty", "s0"));
    }

    #[test]
    fn every_dish_of_the_pot_is_cooked_on_the_stove() {
        for r in RECIPES {
            let listed = known(r.output.split_once(':').unwrap().1).is_some();
            assert_eq!(listed, r.pot, "{}", r.output);
            assert!(!r.pot || r.station == "stove" && r.count == 1);
        }
    }
}
