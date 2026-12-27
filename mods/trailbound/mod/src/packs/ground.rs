//! Store the original item on the block entity. A window is valid only for
//! the specific block entity the player clicked, in reach in the same level.
use super::*;
use crate::{Deed, Pos, distance, queue};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy)]
struct Visit {
    block: BlockEntityRef,
    pos: Pos,
    key: u64,
    window: i32,
    dirty: bool,
}

static VISITS: LazyLock<Mutex<HashMap<u128, Visit>>> = LazyLock::new(Default::default);

pub(crate) fn leave(player: u128) {
    lock(&VISITS).remove(&player);
}
pub(crate) fn closed() {
    lock(&VISITS).clear();
}

fn visit(host: &dyn ServerHost, p: PlayerRef, pos: Pos) -> Option<Visit> {
    let level = p.entity().level(host)?;
    let center = pos.map(|v| f64::from(v) + 0.5);
    if level != host.level(host.dimension())?
        || distance(p.entity().eye_position(host)?, center) > 6.
        || !p.may_interact(host, pos)?
    {
        return None;
    }
    Some(Visit {
        block: host.block_entity_identity(level, pos)?,
        pos,
        key: p.entity().id().into(),
        window: 0,
        dirty: false,
    })
}

pub(crate) fn holder(host: &dyn ServerHost, p: PlayerRef) -> Option<Holder> {
    let v = *lock(&VISITS).get(&p.uuid())?;
    (visit(host, p, v.pos)?.block == v.block).then_some(Holder::BlockEntity(v.pos))
}

pub(crate) fn access(host: &mut dyn ServerHost, player: PlayerRef, pos: Pos) {
    let Some(v) = visit(host, player, pos) else {
        return;
    };
    let Some((pack, _)) = worn(host, Holder::BlockEntity(pos)) else {
        return;
    };
    lock(&VISITS).insert(player.uuid(), v);
    if let Some(window) = open_at(host, player, pack, GROUND, v.key) {
        lock(&VISITS).insert(player.uuid(), Visit { window, ..v });
    } else {
        leave(player.uuid());
    }
}

// Horizon refreshes the acting player's provider key. Other viewers use
// their own keys for reach checks, so refresh those windows after commit.
pub(super) fn changed(key: u64) {
    let mut visits = lock(&VISITS);
    let Some(block) = visits.values().find(|v| v.key == key).map(|v| v.block) else {
        return;
    };
    for v in visits.values_mut() {
        if v.block == block && v.key != key {
            v.dirty = true;
        }
    }
}

pub(crate) fn tick(host: &mut dyn ServerHost, p: PlayerRef) {
    let v = {
        let mut visits = lock(&VISITS);
        let Some(v) = visits.get_mut(&p.uuid()) else {
            return;
        };
        let saved = *v;
        v.dirty = false;
        saved
    };
    if host.menu(p.uuid(), v.window).is_none() {
        leave(p.uuid());
        return;
    }
    let Some(place) = holder(host, p) else {
        host.close_menu(p.uuid());
        leave(p.uuid());
        return;
    };
    if v.dirty
        && let Some((pack, _)) = worn(host, place)
    {
        bind(host, p, v.window, pack, GROUND, v.key);
    }
}

pub(super) struct Placed;
#[mod_api::horizon_part]
impl BlockPart for Placed {
    fn use_without_item(
        &self,
        _: &mut dyn ServerHost,
        e: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        queue(e.click.player, Deed::GroundPack(e.click.pos));
        Some(InteractionResult::SuccessServer)
    }
}
#[mod_api::horizon_part]
impl BlockEntityPart for Placed {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
    fn block_entity_submit(&self, host: &dyn ClientHost, e: &mut BlockEntitySubmitEvent<'_>) {
        let Some(pack) = e.block.strip_prefix("trailbound:").and_then(Pack::from_id) else {
            return;
        };
        let facing = host
            .client_session()
            .client_level()
            .and_then(|l| l.block_property(host, e.pos, "facing"));
        let angle = match facing.as_deref() {
            Some("north") => 180.,
            Some("east") => 90.,
            Some("west") => -90.,
            _ => 0.,
        };
        let draw = &mut e.draw;
        draw.push();
        draw.translate([0.5, 0., 0.5]);
        draw.rotate_about([0., 1., 0.], angle, [0.; 3]);
        draw.model_part(model::placed(pack), "trailbound:entity/packs", 0xffffff);
        draw.pop();
    }
    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        e: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let BlockPos { x, y, z } = e.pos;
        if let Ok(Some(items)) = WORN.get_existing(level, Holder::BlockEntity([x, y, z])) {
            e.drops.extend(
                items
                    .into_iter()
                    .flatten()
                    .filter_map(|(item, _)| item.to_stack(1)),
            );
        }
    }
}
