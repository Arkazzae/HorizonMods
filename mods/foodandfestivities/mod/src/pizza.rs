//! A pizza stands on the table, and everybody eats it piece by piece, as they would a cake.
use super::{ID, bag, generated::PIZZA, meals};
use mod_api::*;

const DISH: &str = "foodandfestivities:pizza";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(DISH);
    r.block_part(block, Pizza);
    let item = r.item_key(DISH);
    r.item_part(item, Pizza);
}

/// How many pieces are left where somebody clicks.
fn left(host: &dyn Host, click: &BlockClick<'_>) -> Option<(LevelRef, i32)> {
    let level = host.player(click.player)?.entity().level(host)?;
    let state = host.block_state_string(level.block_state(host, click.pos)?)?;
    let left = state.strip_prefix(DISH)?.strip_prefix("[pieces=")?.strip_suffix(']')?;
    Some((level, left.parse().ok()?))
}

/// The pizza answers on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let click = event.click;
    let eats = || {
        let player = host.player(click.player)?;
        let bends = click.stack.is_some() && player.is_secondary_use_active(host)?;
        Some(!bends && player.can_eat(host, false)? && left(host, click).is_some())
    };
    if event.phase != UsePhase::Block || click.hand != Hand::Main || eats() != Some(true) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

fn eat(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let (level, left) = left(host, click)?;
    let player = bag::worker(host, click.player, click.pos)?;
    if !player.can_eat(host, false)? {
        return None;
    }
    if left > 1 {
        let rest = host.block_state_id(&format!("{DISH}[pieces={}]", left - 1))?;
        level.set_block(host, click.pos, rest, BlockUpdateFlags::CLIENTS).ok()?;
    } else if !level.remove_block(host, click.pos, false) {
        return None;
    }
    let (_, nutrition, saturation) = PIZZA;
    meals::bite(host, player, DISH, nutrition, saturation);
    let at = click.pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, "minecraft:entity.generic.eat", at, SoundSource::Players, 0.6, 1.);
    Some(InteractionResult::SuccessServer)
}

struct Pizza;

#[mod_api::horizon_part]
impl BlockPart for Pizza {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        host.transaction(|host, _| eat(host, event.click).ok_or(())).ok()
    }
}

#[mod_api::horizon_part]
impl ItemPart for Pizza {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((Text::translate(format!("message.{ID}.pizza"), vec![]), 0xffa8a8a8));
    }
}
