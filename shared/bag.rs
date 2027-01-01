//! The bag of a player, as the stations and the stores see it.
use mod_api::*;

/// The 36 slots, the hotbar first.
pub type Bag = Vec<Option<ItemStack>>;

pub fn read(host: &dyn Host, player: PlayerRef) -> Option<Bag> {
    let mut bag = vec![None; 36];
    for (i, stack) in player.inventory_slots(host)? {
        if let Some(slot) = bag.get_mut(i as usize) {
            *slot = Some(stack);
        }
    }
    Some(bag)
}

/// Writes the slots that changed. Call it in a transaction, so that they all change or none.
pub fn write(host: &mut dyn ServerHost, player: PlayerRef, old: &Bag, new: Bag) -> Result<(), ()> {
    for (i, (old, new)) in old.iter().zip(new).enumerate() {
        if *old != new {
            player
                .set_inventory_slot(host, i as u32, new)
                .map_err(|_| ())?;
        }
    }
    Ok(())
}

/// As many of the same thing, or nothing at all.
pub fn of(stack: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut stack = stack.clone();
    stack.set_count(count).ok()?;
    Some(stack)
}

/// Puts things into the first places that take them, if there is room for all.
pub fn insert(bag: &mut Bag, made: &ItemStack, limit: u32) -> Option<()> {
    let mut left = made.count();
    for stack in bag.iter_mut().flatten() {
        if left > 0 && stack.is_stackable_with(made) {
            let more = left.min(limit.saturating_sub(stack.count()));
            stack.set_count(stack.count() + more).ok()?;
            left -= more;
        }
    }
    for slot in bag.iter_mut().filter(|slot| slot.is_none()) {
        if left == 0 {
            break;
        }
        *slot = Some(of(made, left.min(limit))?);
        left -= left.min(limit);
    }
    (left == 0).then_some(())
}

/// Whether a block is close enough to work at.
pub fn nearby(eye: [f64; 3], pos: [i32; 3]) -> bool {
    let far = |i: usize| (eye[i] - f64::from(pos[i]) - 0.5).powi(2);
    far(0) + far(1) + far(2) <= 64.
}

/// The player at a station, if they may still use it.
pub fn worker(host: &dyn Host, who: u128, pos: [i32; 3]) -> Option<PlayerRef> {
    let player = host.player(who)?;
    let entity = player.entity();
    let able = !player.is_spectator(host)?
        && entity.is_alive(host)?
        && nearby(entity.eye_position(host)?, pos);
    able.then_some(player)
}

/// The menu that a block opens.
pub fn menu(host: &dyn Host, id: &str) -> Option<MenuKey> {
    let menus = Identifier::parse("minecraft:menu").ok()?;
    let slot = host.registry_protocol_id(&menus, &Identifier::parse(id).ok()?)?;
    host.menu_keys().get(usize::try_from(slot).ok()?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach_is_measured_to_the_middle_of_the_block() {
        assert!(nearby([8.5, 0.5, 0.5], [0; 3]));
        assert!(!nearby([8.6, 0.5, 0.5], [0; 3]));
    }
}
