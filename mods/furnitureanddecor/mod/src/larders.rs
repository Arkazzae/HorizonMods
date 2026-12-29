//! Kitchen cupboards. Their doors swing with the menu, and the things behind
//! them are the ones that somebody put there.
use crate::household::{self, Piece};
use crate::interactive::PIECES;
use crate::slots;
use mod_api::*;

/// How many there are of each thing on show.
const COUNTS: &str = "counts";

pub fn piece(name: &str) -> Option<&'static Piece> {
    PIECES.iter().find(|piece| piece.name == name)
}

/// The first kinds of things in a cupboard, with the number of each.
fn kinds(items: &[Option<ItemStack>], most: usize) -> Vec<(ItemStack, u32)> {
    let mut kinds: Vec<(ItemStack, u32)> = Vec::new();
    for stack in items.iter().flatten() {
        if let Some(kind) = kinds.iter_mut().find(|(k, _)| k.is_stackable_with(stack)) {
            kind.1 += stack.count();
        } else if kinds.len() < most {
            kinds.push((stack.clone(), stack.count()));
        }
    }
    kinds
}

pub struct Larder(pub &'static Piece);

#[mod_api::horizon_part]
impl BlockPart for Larder {
    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        host.block_entity_sync([event.pos.x, event.pos.y, event.pos.z]);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Larder {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let most = self.0.spots.len();
        let (stacks, counts): (Vec<_>, Vec<_>) = kinds(&event.entity.items, most)
            .into_iter()
            .map(|(stack, count)| (Some(stack), count as i32))
            .unzip();
        let mut places = stacks;
        places.resize(most, None);
        let mut tag = slots::tag(&places);
        tag.insert(COUNTS.into(), Tag::IntArray(counts));
        Some(tag)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let nbt = &event.entity.nbt;
        let counts = match nbt.get(&COUNTS.into()) {
            Some(Tag::IntArray(counts)) => counts.as_slice(),
            _ => &[],
        };
        let things: Vec<_> = counts
            .iter()
            .enumerate()
            .map(|(i, &count)| Some((slots::shown(host, nbt, i)?, count.max(1) as u32)))
            .collect();
        household::show(host, event, self.0, &things);
        household::settle(&mut *event.draw, event.pos);
    }
}
