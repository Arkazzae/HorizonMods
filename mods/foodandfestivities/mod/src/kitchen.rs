use super::larder::{self, Larder};
use super::{ID, Recipe, achievements::earn, generated::RECIPES};
use mod_api::*;
use std::collections::HashMap;

pub const FUEL: &[&str] = &["minecraft:coal", "minecraft:charcoal"];

pub struct Bench(pub &'static str);

pub fn uses_heat(station: &str) -> bool {
    super::generated::HEATED.contains(&station)
}

impl Bench {
    fn open(
        &self,
        host: &mut dyn ServerHost,
        who: u128,
        pos: [i32; 3],
    ) -> Option<InteractionResult> {
        let player = host.player(who)?;
        if player.is_secondary_use_active(host) == Some(true) {
            return None;
        }
        let station = format!("{ID}:{}", self.0);
        let index = host.registry_protocol_id(
            &Identifier::parse("minecraft:menu").ok()?,
            &Identifier::parse(&station).ok()?,
        )?;
        let key = *host.menu_keys().get(usize::try_from(index).ok()?)?;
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
        self.open(host, event.click.player, event.click.pos)
    }
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if self.0 == "stove"
            && let Some(result) = super::flask::fill(host, event)
        {
            return Some(result);
        }
        self.open(host, event.click.player, event.click.pos)
    }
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
type Inventory = Vec<Option<ItemStack>>;

/// An ingredient for one slot of the grid, from the bag or from the furniture nearby.
pub struct Found {
    pub stack: ItemStack,
    pub nearby: bool,
}
/// Everything at hand. The bag goes first.
struct Stock {
    bag: Inventory,
    names: Vec<Option<String>>,
    larder: Larder,
    fetched: Vec<&'static str>,
}
impl Stock {
    fn new(host: &dyn Host, bag: Inventory, larder: Larder) -> Self {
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
fn insert(host: &dyn Host, slots: &mut Inventory, id: &str, mut count: u32) -> Option<()> {
    let base = stack(host, id)?;
    let limit = host.max_stack_size(base.item())?.max(1);
    for s in slots.iter_mut().flatten() {
        if !s.is_stackable_with(&base) {
            continue;
        }
        let n = count.min(limit.saturating_sub(s.count()));
        s.set_count(s.count() + n).ok()?;
        count -= n;
        if count == 0 {
            return Some(());
        }
    }
    for s in slots.iter_mut().filter(|s| s.is_none()) {
        let mut next = base.clone();
        next.set_count(count.min(limit)).ok()?;
        count -= next.count();
        *s = Some(next);
        if count == 0 {
            return Some(());
        }
    }
    None
}
pub struct Plan {
    pub grid: [Option<Found>; 9],
    pub enough: bool,
    pub has_fuel: bool,
    /// What comes from the furniture, one by one.
    fetched: Vec<&'static str>,
    after: Option<Inventory>,
}
impl Plan {
    pub fn status(&self) -> &'static str {
        if !self.enough || !self.has_fuel {
            "need"
        } else if self.after.is_none() {
            "full"
        } else {
            "cook"
        }
    }
}
pub fn plan(host: &dyn Host, bag: Inventory, larder: Larder, r: &Recipe, remaining: u8) -> Plan {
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
        && insert(host, &mut slots, r.output, r.count).is_some()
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
    }
}
/// How many of each ingredient there are at hand, in the bag and nearby.
pub fn at_hand(host: &dyn Host, bag: &Inventory, larder: &Larder) -> Larder {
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
pub fn nearby(eye: [f64; 3], pos: [i32; 3]) -> bool {
    (0..3)
        .map(|i| (eye[i] - pos[i] as f64 - 0.5).powi(2))
        .sum::<f64>()
        <= 64.0
}
fn station_state(current: &str, r: &Recipe) -> Option<String> {
    let h = heat(current);
    let mut next = current.replace(&format!("heat=h{h}"), &format!("heat=h{}", (h + 7) % 8));
    if r.station == "stove" {
        let dish = next.split_once("dish=")?.1.split([',', ']']).next()?;
        let id = r.output.split_once(':')?.1;
        next = next.replace(&format!("dish={dish}"), &format!("dish={id}"));
    }
    Some(next.replace("warm=cold", "warm=hot"))
}
pub fn craft(
    host: &mut dyn ServerHost,
    who: u128,
    pos: [i32; 3],
    station: &str,
    button: i32,
) -> Option<()> {
    let r = RECIPES.get(usize::try_from(button).ok()?)?;
    let player = host.player(who)?;
    let entity = player.entity();
    let level = entity.level(host)?;
    let state = level.block_state(host, pos)?;
    let current = host.block_state_string(state)?;
    if r.station != station
        || !current.starts_with(&format!("{ID}:{station}["))
        || player.is_spectator(host)?
        || !entity.is_alive(host)?
        || !nearby(entity.eye_position(host)?, pos)
    {
        return None;
    }
    let mut before = vec![None; 36];
    for (i, s) in player.inventory_slots(host)? {
        if let Some(place) = before.get_mut(i as usize) {
            *place = Some(s)
        }
    }
    // Somebody else may have changed the furniture, so look again.
    let around = larder::look(host, level, pos);
    let plan = plan(host, before.clone(), around.clone(), r, heat(&current));
    let Some(after) = plan.after else {
        larder::send(host, player, around);
        return Some(());
    };
    let next = if uses_heat(station) {
        Some(host.block_state_id(&station_state(&current, r)?)?)
    } else {
        None
    };
    // Plan all stacks, including empty containers, before touching the world.
    host.transaction(|host, tx| {
        larder::fetch(host, tx, level, pos, &plan.fetched).ok_or(())?;
        for (i, (old, new)) in before.iter().zip(after).enumerate() {
            if old == &new {
                continue;
            }
            player
                .set_inventory_slot(host, i as u32, new)
                .map_err(|_| ())?;
        }
        if let Some(next) = next {
            super::block_timers::arm(host, level, pos, if station == "oven" { 1200 } else { 600 })?;
            if level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS) != Ok(true) {
                return Err(());
            }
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
        let recipe = RECIPES
            .iter()
            .find(|r| r.output.ends_with(":hot_cocoa"))
            .unwrap();
        let mut state = "foodandfestivities:stove[dish=borscht,facing=north,heat=h0]".to_string();
        for left in (0..8).rev() {
            state = station_state(&state, recipe).unwrap();
            assert!(state.contains("dish=hot_cocoa,facing=north"));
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
            ("minecraft:bowl".into(), 1),
        ]);
        assert!(!covers(&all, recipe, 1));
        all.insert("minecraft:beetroot".into(), 3);
        assert!(covers(&all, recipe, 1));
        // A cold stove takes a piece of coal as well.
        assert!(!covers(&all, recipe, 0));
        all.insert("minecraft:charcoal".into(), 1);
        assert!(covers(&all, recipe, 0));
    }
    #[test]
    fn reach_is_measured_to_center() {
        assert!(nearby([8.5, 0.5, 0.5], [0; 3]));
        assert!(!nearby([8.6, 0.5, 0.5], [0; 3]));
    }
}
