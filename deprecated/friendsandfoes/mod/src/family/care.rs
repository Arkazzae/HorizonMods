use super::*;
static BAGS: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "muskox_pack",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: false,
    sync: false,
};
pub(super) fn register(r: &mut dyn Registrar) {
    r.entity_capability_before_game(
        &ENTITY_ITEMS,
        "friendsandfoes:muskox",
        |h, e: EntityRef, ()| {
            if !tagged(&e.tags(h)?, "cff_pack") {
                return None;
            }
            let storage = AttachedItems::new(&BAGS, Holder::Entity(e.id()), 18, 99, |_| true)?;
            Some(Box::new(storage) as Box<dyn ResourceHandler<ItemResource>>)
        },
    );
}
fn worn(h: World, e: EntityRef, name: &str, on: bool) {
    let _ = crate::mob_models::look(h, e, |look| look.wears = on.then(|| vec![name.to_owned()]));
}
fn open(h: World, e: EntityRef, p: PlayerRef) {
    let title = Text::translate("item.friendsandfoes.muskox_pack", vec![]);
    let Ok(Some(menu)) = h.open_menu(p.uuid(), 2, title, vec![], MenuReplace::CloseFirst) else {
        return;
    };
    let slots = (0..18)
        .map(|slot| MenuSlotPlace::EntityItems { entity: e, slot })
        .collect();
    if p.back_mod_menu_slots(h, menu, slots).is_err() {
        h.close_menu(p.uuid());
    }
}
pub fn drops(h: World, event: &mut LivingDropsEvent<'_>) {
    let Some(k) = Kind::from(event.kind) else {
        return;
    };
    if !family(k.name()) {
        return;
    }
    let Some(e) = h.entity(event.entity) else {
        return;
    };
    let Some(tags) = e.tags(h) else { return };
    let Some(at) = e.position(h) else { return };
    if young(
        &tags,
        e.level(h).and_then(|l| l.game_time(h)).unwrap_or_default(),
    ) {
        event.drops.clear();
        return;
    }
    let mut drop = |s| event.drops.push(ItemDrop::new(s, at, [0., 0.15, 0.], 10));
    if tagged(&tags, "cff_saddle")
        && let Some(s) = stack(h, SADDLE)
    {
        drop(s)
    }
    if tagged(&tags, "cff_pack") {
        if let Some(s) = stack(h, PACK) {
            drop(s)
        }
        let holder = Holder::Entity(e.id());
        if let Ok(Some(items)) = BAGS.get_existing(h, holder)
            && BAGS.set(h, holder, vec![]).is_ok()
        {
            for (resource, n) in items.into_iter().flatten() {
                if let Some(s) = resource.to_stack(n) {
                    drop(s)
                }
            }
        }
    }
}
fn sit(h: World, e: EntityRef, on: bool) {
    if on {
        e.add_tag(h, "cff_sit");
    } else {
        e.remove_tag(h, "cff_sit");
    }
    LivingRef::new(e).set_in_sitting_pose(h, on);
    if let Some(now) = e.level(h).and_then(|l| l.game_time(h)) {
        let clip = if on
            && matches!(
                kind(h, e).as_str(),
                "friendsandfoes:fennec" | "friendsandfoes:seal"
            ) {
            "rest"
        } else {
            ""
        };
        animate(h, e, clip, now);
    }
    e.play_sound(
        h,
        "minecraft:entity.experience_orb.pickup",
        0.5,
        if on { 0.85 } else { 1.3 },
    );
}
fn bound(whistle: &ItemStack) -> Option<u128> {
    let Tag::Compound(data) = whistle
        .components()?
        .as_nbt()
        .get(&"minecraft:custom_data".into())?
    else {
        return None;
    };
    let Tag::String(value) = data.get(&"cff_pet".into())? else {
        return None;
    };
    value.to_string().ok()?.parse().ok()
}
pub fn item(h: World, event: &ItemClick<'_>) -> Option<InteractionResult> {
    if event.stack.item().id(h).to_string() != WHISTLE {
        return None;
    }
    let p = h.player(event.player)?;
    if p.is_spectator(h)? {
        return None;
    }
    let uuid = bound(event.stack)?;
    let l = p.entity().level(h)?;
    let at = p.entity().position(h)?;
    p.entity()
        .play_sound(h, "minecraft:block.note_block.flute", 1., 1.4);
    if let Some(e) = near(h, l, at, 32.)
        .into_iter()
        .find(|e| e.uuid(h) == Some(uuid))
        && owner(&e.tags(h)?) == Some(p.uuid())
        && e.is_vehicle(h) == Some(false)
    {
        sit(h, e, false);
        h.mob(e)?.move_to(h, at, 1.3);
    }
    Some(InteractionResult::Consume)
}
pub fn interact(h: World, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let k = Kind::from(event.kind)?;
    if !family(k.name()) {
        return None;
    }
    // A client without a predicted entity interaction can try both hands.
    // The second empty hand must not immediately undo the first command.
    if event.hand != Hand::Main && event.stack.is_none() {
        return Some(InteractionResult::Consume);
    }
    let p = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if p.is_spectator(h)? || !e.is_alive(h)? || e.distance_to_sqr(h, p.entity().position(h)?)? > 25.
    {
        return None;
    }
    let t = e.tags(h)?;
    let hand = LivingRef::new(p.entity());
    let held = hand.hand_item(h, event.hand);
    let id = held
        .as_ref()
        .map(|s| s.item().id(h).to_string())
        .unwrap_or_default();
    let sneaking = p.is_secondary_use_active(h) == Some(true);
    let now = e.level(h)?.game_time(h)?;
    let baby = young(&t, now);
    if !id.is_empty()
        && crate::wildlife::accepts(k, &id)
        && (owner(&t).is_some_and(|who| who != p.uuid())
            || k.id == RAPTOR && !baby && owner(&t).is_none())
    {
        return Some(InteractionResult::Consume);
    }
    if k.name() == "muskox" && !baby {
        if tagged(&t, "cff_pack") {
            if id == "minecraft:shears" {
                let slots = BAGS
                    .get_existing(h, Holder::Entity(e.id()))
                    .ok()?
                    .unwrap_or_default();
                if slots.iter().all(Option::is_none) && e.remove_tag(h, "cff_pack") {
                    worn(h, e, "pack", false);
                    let gift = stack(h, PACK)?;
                    let _ = p.give_stack(h, gift);
                }
            } else if sneaking {
                open(h, e, p)
            } else {
                return None;
            }
        } else if id == PACK && consume(h, p, event.hand, held?) {
            e.add_tag(h, "cff_pack");
            worn(h, e, "pack", true);
            e.play_sound(h, "minecraft:entity.donkey.chest", 1., 1.);
        } else {
            return None;
        }
        return Some(InteractionResult::Consume);
    }
    if owner(&t) != Some(p.uuid()) {
        return None;
    }
    if id == WHISTLE && sneaking {
        let mut whistle = held?;
        let data = Compound::from([(
            "cff_pet".into(),
            Tag::String(e.uuid(h)?.to_string().as_str().into()),
        )]);
        whistle
            .apply_components(&Compound::from([(
                "minecraft:custom_data".into(),
                Tag::Compound(data),
            )]))
            .ok()?;
        hand.set_hand_item(h, event.hand, Some(whistle)).ok()?;
        e.play_sound(h, "minecraft:block.note_block.flute", 1., 1.8);
    } else if k.name() == "fennec" && id == "minecraft:brush" {
        sit(h, e, false);
        work::search(h, e, now);
    } else if k.id == RAPTOR && !baby && id == SADDLE && !tagged(&t, "cff_saddle") {
        if consume(h, p, event.hand, held?) {
            e.add_tag(h, "cff_saddle");
            worn(h, e, "saddle", true);
            e.play_sound(h, "minecraft:entity.horse.saddle", 0.8, 1.);
        }
    } else if (id.is_empty() || id == "minecraft:air")
        && event.hand == Hand::Main
        && e.is_vehicle(h) != Some(true)
    {
        if k.id == RAPTOR && !baby && tagged(&t, "cff_saddle") {
            if sneaking {
                if e.remove_tag(h, "cff_saddle") {
                    worn(h, e, "saddle", false);
                    let gift = stack(h, SADDLE)?;
                    let _ = p.give_stack(h, gift);
                }
            } else {
                sit(h, e, false);
                h.mob(e)?.stop(h);
                if p.entity().start_riding(h, e, false) {
                    achievements::earn(h, p, "friendsandfoes:raptor");
                }
            }
        } else {
            sit(h, e, !tagged(&t, "cff_sit"))
        }
    } else {
        return None;
    }
    Some(InteractionResult::Consume)
}
