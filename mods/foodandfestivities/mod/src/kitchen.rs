use super::larder::{self, Larder};
use super::{
    ID, Recipe,
    achievements::earn,
    bag::{self, Bag},
    generated::{JOBS, MOVED, RECIPES, STATIONS},
    pot::{self, Inside, POT},
};
use mod_api::*;
use std::collections::HashMap;

pub const FUEL: &[&str] = &["minecraft:coal", "minecraft:charcoal"];

pub struct Bench(pub &'static str);

pub fn uses_heat(station: &str) -> bool {
    station == "stove"
}

impl Bench {
    pub fn open(
        &self,
        host: &mut dyn ServerHost,
        who: u128,
        pos: [i32; 3],
    ) -> Option<InteractionResult> {
        let player = host.player(who)?;
        if player.is_secondary_use_active(host) == Some(true) {
            return None;
        }
        let key = bag::menu(host, &format!("{ID}:{}", self.0))?;
        let title = Text::translate(format!("block.{ID}.{}", self.0), vec![]);
        let data = pos.into_iter().flat_map(i32::to_le_bytes).collect();
        let opened =
            player.open_mod_menu(host, key, title, data, Some(pos), MenuReplace::CloseFirst);
        if let (Ok(Some(_)), Some(level)) = (opened, player.entity().level(host)) {
            let around = larder::look(host, level, pos);
            larder::send(host, player, around);
        }
        Some(InteractionResult::SuccessServer)
    }
}
#[mod_api::horizon_part]
impl BlockPart for Bench {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if puts_pot(host, event.click) {
            return None;
        }
        self.open(host, event.click.player, event.click.pos)
    }
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if puts_pot(host, event.click) {
            return None;
        }
        self.open(host, event.click.player, event.click.pos)
    }
}

/// Whether a click puts a pot on top of a station. It opens the menu otherwise.
fn puts_pot(host: &dyn Host, click: &BlockClick<'_>) -> bool {
    let pot = click.stack.is_some_and(|s| s.item().id(host).to_string() == POT);
    pot && click.hit.face == [0, 1, 0]
}

pub fn heat(state: &str) -> u8 {
    state
        .split_once("heat=h")
        .and_then(|(_, s)| s.chars().next()?.to_digit(10))
        .unwrap_or(0)
        .min(7) as u8
}
fn potion(name: &str) -> Option<&'static str> {
    match name {
        "minecraft:water_bottle" => Some("minecraft:water"),
        "minecraft:fire_resistance" => Some("minecraft:fire_resistance"),
        _ => None,
    }
}
pub fn stack(host: &dyn Host, id: &str) -> Option<ItemStack> {
    let potion = potion(id);
    let name = if potion.is_some() {
        "minecraft:potion"
    } else {
        id
    };
    let mut stack = ItemStack::of(host.item_key(&Identifier::parse(name).ok()?)?);
    if let Some(value) = potion {
        let inside = Compound::from([("potion".into(), Tag::String(value.into()))]);
        stack
            .set_components(Compound::from([(
                "minecraft:potion_contents".into(),
                Tag::Compound(inside),
            )]))
            .ok()?;
    }
    Some(stack)
}
/// The name of a stack in the recipes. They tell some potions apart.
pub fn known_as(host: &dyn Host, stack: &ItemStack) -> String {
    let name = stack.item().id(host).to_string();
    if name != "minecraft:potion" {
        return name;
    }
    let potion = stack
        .components()
        .and_then(|c| c.as_nbt().get(&"minecraft:potion_contents".into()))
        .and_then(|data| match data {
            Tag::Compound(data) => data.get(&"potion".into()),
            _ => None,
        });
    let Some(Tag::String(potion)) = potion else {
        return name;
    };
    match &*potion.to_string_lossy() {
        "minecraft:water" => "minecraft:water_bottle".into(),
        "minecraft:fire_resistance" | "minecraft:long_fire_resistance" => {
            "minecraft:fire_resistance".into()
        }
        _ => name,
    }
}
/// The dish that somebody eats, also when it comes from a flask.
pub fn drunk_as(host: &dyn Host, stack: &ItemStack) -> String {
    super::sips::sip(host, stack).map_or_else(|| stack.item().id(host).to_string(), |drink| drink.id)
}
/// The stations act on the server alone. End the click here on the client, so nobody eats or
/// plants what they hold or empties a bucket over one.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let click = event.click;
    let hit = || {
        let level = host.player(click.player)?.entity().level(host)?;
        let state = host.block_state_string(level.block_state(host, click.pos)?)?;
        let id = state.split('[').next()?;
        let old = MOVED.iter().any(|(old, _)| *old == id);
        let here = id.strip_prefix(ID)?.strip_prefix(':')?;
        Some(old || STATIONS.contains(&here))
    };
    if event.phase != UsePhase::Block || puts_pot(host, click) || hit() != Some(true) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

/// An ingredient for one slot of the grid, from the bag or from the furniture nearby.
pub struct Found {
    pub stack: ItemStack,
    pub nearby: bool,
}
/// Everything at hand. The bag goes first.
struct Stock {
    bag: Bag,
    names: Vec<Option<String>>,
    larder: Larder,
    fetched: Vec<&'static str>,
}
impl Stock {
    fn new(host: &dyn Host, bag: Bag, larder: Larder) -> Self {
        let name = |stack: &Option<ItemStack>| Some(known_as(host, stack.as_ref()?));
        Self {
            names: bag.iter().map(name).collect(),
            bag,
            larder,
            fetched: vec![],
        }
    }
    fn take(&mut self, host: &dyn Host, ids: &[&'static str]) -> Option<Found> {
        for id in ids {
            let mut places = self.bag.iter_mut().zip(&self.names);
            let Some((slot, _)) =
                places.find(|(slot, name)| slot.is_some() && name.as_deref() == Some(id))
            else {
                continue;
            };
            let stack = slot.as_mut()?;
            let one = stack.clone();
            if stack.count() == 1 {
                *slot = None
            } else {
                stack.set_count(stack.count() - 1).ok()?
            }
            return Some(Found {
                stack: one,
                nearby: false,
            });
        }
        for id in ids {
            if let Some(left) = self.larder.get_mut(*id).filter(|left| **left > 0) {
                *left -= 1;
                self.fetched.push(id);
                return Some(Found {
                    stack: stack(host, id)?,
                    nearby: true,
                });
            }
        }
        None
    }
}
fn insert(host: &dyn Host, bag: &mut Bag, id: &str, count: u32) -> Option<()> {
    let made = bag::of(&stack(host, id)?, count)?;
    let limit = host.max_stack_size(made.item())?.max(1);
    bag::insert(bag, &made, limit)
}
pub struct Plan {
    pub grid: [Option<Found>; 9],
    pub enough: bool,
    pub has_fuel: bool,
    /// What comes from the furniture, one by one.
    fetched: Vec<&'static str>,
    after: Option<Bag>,
    /// The pot with one more serving, or what is wrong with it.
    pot: Result<Option<Inside>, &'static str>,
}
impl Plan {
    pub fn status(&self) -> &'static str {
        if let Err(wrong) = self.pot {
            wrong
        } else if !self.enough {
            "need"
        } else if !self.has_fuel {
            "cold"
        } else if self.after.is_none() {
            "full"
        } else {
            "cook"
        }
    }
}
pub fn plan(
    host: &dyn Host,
    bag: Bag,
    larder: Larder,
    r: &Recipe,
    remaining: u8,
    above: Option<&Inside>,
) -> Plan {
    let pot = match above {
        _ if !r.pot => Ok(None),
        None => Err("no_pot"),
        Some(inside) => inside.cook(r).map(Some),
    };
    let mut enough = true;
    let mut stock = Stock::new(host, bag, larder);
    let grid = r.slots.map(|choices| {
        let got = stock.take(host, choices);
        if !choices.is_empty() && got.is_none() {
            enough = false
        }
        got
    });
    let has_fuel = !uses_heat(r.station) || remaining > 0 || stock.take(host, FUEL).is_some();
    let mut slots = stock.bag;
    let after = (enough
        && has_fuel
        && pot.is_ok()
        && (r.pot || insert(host, &mut slots, r.output, r.count).is_some())
        && r.returns
            .iter()
            .all(|id| insert(host, &mut slots, id, 1).is_some()))
    .then_some(slots);
    Plan {
        grid,
        enough,
        has_fuel,
        fetched: stock.fetched,
        after,
        pot,
    }
}
/// How many of each ingredient there are at hand, in the bag and nearby.
pub fn at_hand(host: &dyn Host, bag: &Bag, larder: &Larder) -> Larder {
    let mut all = larder.clone();
    for stack in bag.iter().flatten() {
        *all.entry(known_as(host, stack)).or_default() += stack.count();
    }
    all
}
/// Whether that is enough for a recipe. Cheap enough to ask for a whole menu every frame.
pub fn covers(all: &Larder, r: &Recipe, remaining: u8) -> bool {
    let mut used: HashMap<&str, u32> = HashMap::new();
    let mut take = |ids: &[&'static str]| {
        ids.iter().any(|id| {
            let used = used.entry(id).or_default();
            let left = all.get(*id).is_some_and(|n| n > used);
            *used += u32::from(left);
            left
        })
    };
    r.slots.iter().all(|ids| ids.is_empty() || take(ids))
        && (!uses_heat(r.station) || remaining > 0 || take(FUEL))
}
/// How long the coals glow after a dish, in ticks.
fn burns(r: &Recipe) -> i64 {
    if JOBS[r.job].0 == "baking" { 1200 } else { 600 }
}
fn station_state(current: &str) -> String {
    let h = heat(current);
    let next = current.replace(&format!("heat=h{h}"), &format!("heat=h{}", (h + 7) % 8));
    next.replace("warm=cold", "warm=hot")
}
pub fn craft(
    host: &mut dyn ServerHost,
    who: u128,
    pos: [i32; 3],
    station: &str,
    button: i32,
) -> Option<()> {
    let r = RECIPES.get(usize::try_from(button).ok()?)?;
    let player = bag::worker(host, who, pos)?;
    let level = player.entity().level(host)?;
    let current = host.block_state_string(level.block_state(host, pos)?)?;
    if r.station != station || !current.starts_with(&format!("{ID}:{station}[")) {
        return None;
    }
    let before = bag::read(host, player)?;
    // Somebody else may have changed the furniture, so look again.
    let around = larder::look(host, level, pos);
    let pot = pot::look(host, level, pot::above(pos));
    let plan = plan(host, before.clone(), around.clone(), r, heat(&current), pot.as_ref());
    let Some(after) = plan.after else {
        larder::send(host, player, around);
        return Some(());
    };
    let next = if uses_heat(station) {
        Some(host.block_state_id(&station_state(&current))?)
    } else {
        None
    };
    // Plan all stacks, including empty containers, before touching the world.
    host.transaction(|host, tx| {
        larder::fetch(host, tx, level, pos, &plan.fetched).ok_or(())?;
        bag::write(host, player, &before, after)?;
        if let Some(next) = next {
            super::block_timers::arm(host, level, pos, burns(r))?;
            if level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS) != Ok(true) {
                return Err(());
            }
        }
        if let Ok(Some(inside)) = &plan.pot {
            pot::set(host, level, pot::above(pos), inside).ok_or(())?;
        }
        Ok(())
    })
    .ok()?;
    let around = larder::look(host, level, pos);
    larder::send(host, player, around);
    let sound = if !uses_heat(station) {
        "minecraft:block.wood.place"
    } else {
        "minecraft:block.furnace.fire_crackle"
    };
    level.play_sound(
        host,
        sound,
        pos.map(|x| x as f64 + 0.5),
        SoundSource::Blocks,
        0.8,
        1.05,
    );
    earn(host, player, "foodandfestivities:cook");
    if r.output == "foodandfestivities:borscht" {
        earn(host, player, "foodandfestivities:borscht");
    }
    Some(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meals_spend_one_fuel_every_eight_servings() {
        let mut state = "foodandfestivities:stove[facing=north,heat=h0,warm=cold]".to_string();
        for left in (0..8).rev() {
            state = station_state(&state);
            assert!(state.contains("facing=north") && state.contains("warm=hot"));
            assert_eq!(heat(&state), left);
        }
    }
    #[test]
    fn a_recipe_needs_as_many_as_it_has_slots() {
        let recipe = RECIPES
            .iter()
            .find(|r| r.output.ends_with(":borscht"))
            .unwrap();
        let mut all = Larder::from([
            ("minecraft:beetroot".into(), 2),
            ("minecraft:carrot".into(), 1),
        ]);
        assert!(!covers(&all, recipe, 1));
        all.insert("minecraft:beetroot".into(), 3);
        assert!(covers(&all, recipe, 1));
        // A cold stove takes a piece of coal as well.
        assert!(!covers(&all, recipe, 0));
        all.insert("minecraft:charcoal".into(), 1);
        assert!(covers(&all, recipe, 0));
    }
}
