use mod_api::*;
use std::collections::HashMap;
use std::sync::OnceLock;

// Update tags are built without a host, including on the chunk-sending worker.
// Only the displayed item's identifier is public. Stacks stay in server storage.
static ITEMS: OnceLock<HashMap<ItemKey, String>> = OnceLock::new();
pub fn load(host: &dyn ServerHost) {
    ITEMS.get_or_init(|| {
        host.item_keys()
            .into_iter()
            .map(|k| (k, k.id(host)))
            .collect()
    });
}

const SINGLE: &str = "furnitureanddecor:single";
pub fn register(r: &mut dyn Registrar) {
    let desk = r.block_key("furnitureanddecor:spruce_desk");
    r.block_part(desk, Desk);
    for (name, slots) in [
        ("spruce_trunk", 27),
        ("spruce_cabinet", 9),
        ("spruce_wardrobe", 27),
        ("spruce_shelf", 1),
        ("spruce_table", 1),
        ("stocking_diamond", 1),
        ("stocking_fir", 1),
        ("stocking_snowflake", 1),
    ] {
        let id = format!("furnitureanddecor:{name}");
        let block = r.block_key(&id);
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        if slots == 1 {
            r.block_entity_part(&kind, Single(name))
                .expect("registered one-slot storage");
        }
        let indices: Vec<_> = (0..slots).collect();
        let menu = match slots {
            1 => SINGLE,
            9 => "minecraft:generic_9x1",
            _ => "minecraft:generic_9x3",
        };
        r.block_container(
            &block,
            ModContainer {
                slots,
                faces: std::array::from_fn(|_| indices.clone()),
                inputs: indices.clone(),
                outputs: indices,
                menu: Some(menu.into()),
            },
        );
        if name.starts_with("stocking_") {
            r.block_part(block, Stocking);
        }
    }
    for colour in crate::presents::PAPERS {
        let block = r.block_key(&format!("furnitureanddecor:gift_{colour}"));
        r.block_part(block, Gift(colour));
    }
}

struct Single(&'static str);
#[mod_api::horizon_part]
impl BlockPart for Single {
    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        if !self.0.starts_with("stocking_") {
            host.block_entity_sync([event.pos.x, event.pos.y, event.pos.z]);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.entity().level(host)?;
        let entity = host.block_entity(level, event.click.pos)?;
        (player.open_menu(host, entity) == Ok(true)).then_some(InteractionResult::SuccessServer)
    }
}
#[mod_api::horizon_part]
impl BlockEntityPart for Single {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        if self.0.starts_with("stocking_") {
            return None;
        }
        let item = event
            .entity
            .items
            .first()
            .and_then(Option::as_ref)
            .and_then(|stack| ITEMS.get()?.get(&stack.item()))
            .cloned()
            .unwrap_or_default();
        Some(Compound::from([(
            "display_item".into(),
            Tag::String(item.as_str().into()),
        )]))
    }
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(Tag::String(id)) = event.entity.nbt.get(&"display_item".into()) else {
            return;
        };
        let id = id.to_string_lossy();
        if id.is_empty() {
            return;
        }
        let Some(key) = Identifier::parse(&id)
            .ok()
            .and_then(|id| host.item_key(&id))
        else {
            return;
        };
        let shelf = self.0 == "spruce_shelf";
        let angle = match event
            .state
            .property(&host.block_states(), "facing")
            .ok()
            .flatten()
        {
            Some("west") => -90.,
            Some("north") => 180.,
            Some("east") => 90.,
            _ => 0.,
        };
        let draw = &mut event.draw;
        draw.push();
        draw.rotate_about([0., 1., 0.], angle, [0.5, 0., 0.5]);
        draw.translate(if shelf {
            [0.5, 1.08, 0.27]
        } else {
            [0.5, 1.22, 0.5]
        });
        draw.scale([0.6; 3]);
        draw.item(&ItemStack::of(key), ItemDisplayContext::Fixed, None, 0);
        draw.pop();
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 176.,
            height: 142.,
            slots: vec![Some([80., 25.])],
            inventory_x: 8.,
            inventory_y: 60.,
            ..Screen::default()
        })
    }
}

struct Stocking;
#[mod_api::horizon_part]
impl BlockPart for Stocking {
    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(entity) = host.block_entity(event.level, pos) else {
            return;
        };
        let full = matches!(entity.item_slot(host, 0), Ok(Some(_)));
        let Some(state) = host.block_state_string(event.state) else {
            return;
        };
        let next = if full {
            state.replace("alternate=false", "alternate=true")
        } else {
            state.replace("alternate=true", "alternate=false")
        };
        if next != state
            && let Some(next) = host.block_state_id(&next)
        {
            let _ = event
                .level
                .set_block(host, pos, next, BlockUpdateFlags::CLIENTS);
        }
    }
}

struct Gift(&'static str);
#[mod_api::horizon_part]
impl BlockPart for Gift {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main {
            return None;
        }
        let player = host.player(click.player)?;
        if player.is_spectator(host) != Some(false) {
            return None;
        }
        let level = player.entity().level(host)?;
        let opened = event
            .state
            .with(&host.block_states(), "alternate", "true")
            .ok()?;
        if opened == event.state || level.block_state(host, click.pos) != Some(event.state) {
            return None;
        }
        let [x, y, z] = click.pos.map(|v| v as f64 + 0.5);
        let wild = event.state.with(&host.block_states(), "wild", "true").ok() == Some(event.state);
        let loot = level
            .roll_loot(
                host,
                if wild {
                    "furnitureanddecor:treasure"
                } else {
                    "furnitureanddecor:present"
                },
                [x, y, z],
                None,
                Some(player.entity()),
            )
            .ok()??;
        if loot.is_empty() {
            return None;
        }
        if level.set_block(
            host,
            click.pos,
            opened,
            BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
        ) != Ok(true)
        {
            return None;
        }
        if wild && crate::presents::awaken(host, level, click.pos, self.0, player.entity()) {
            return Some(InteractionResult::SuccessServer);
        }
        for stack in loot {
            let _ = level.spawn_item(host, x, y + 0.4, z, stack, 10);
        }
        level.play_sound(
            host,
            "minecraft:block.bundle.drop_contents",
            [x, y, z],
            SoundSource::Blocks,
            1.,
            1.,
        );
        Some(InteractionResult::SuccessServer)
    }
}

struct Desk;
#[mod_api::horizon_part]
impl BlockPart for Desk {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let PlacementSource::Player { yaw, .. } = event.context.source else {
            return None;
        };
        Some(level.state_with_property(event.state, "facing", crate::hearth::opposite(yaw)))
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let id = |name| Identifier::parse(name).ok();
        let slot = host.registry_protocol_id(&id("minecraft:menu")?, &id("minecraft:crafting")?)?;
        let key = *host.menu_keys().get(slot as usize)?;
        let player = host.player(event.click.player)?;
        let keep = player.inventory(host)?.iter().map(|s| s.item()).collect();
        player.open_station(host, key, vec![], keep).ok()??;
        Some(InteractionResult::SuccessServer)
    }
}

pub fn lid(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], uuid: u128, open: bool) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    let Some(state) = level
        .block_state(host, pos)
        .and_then(|s| host.block_state_string(s))
    else {
        return;
    };
    if !matches!(
        state.split('[').next(),
        Some(
            "furnitureanddecor:spruce_trunk"
                | "furnitureanddecor:spruce_wardrobe"
                | "furnitureanddecor:spruce_cabinet"
        )
    ) {
        return;
    }
    if !open
        && let Some(viewers) = host
            .block_entity(level, pos)
            .and_then(|be| be.viewers(host))
        && viewers.into_iter().any(|p| Some(p) != host.player(uuid))
    {
        return;
    }
    let changed = if open {
        state.replace("alternate=false", "alternate=true")
    } else {
        state.replace("alternate=true", "alternate=false")
    };
    if state != changed
        && let Some(next) = host.block_state_id(&changed)
        && level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS) == Ok(true)
    {
        let sound = if open {
            "minecraft:block.chest.open"
        } else {
            "minecraft:block.chest.close"
        };
        level.play_sound(
            host,
            sound,
            pos.map(|x| x as f64 + 0.5),
            SoundSource::Blocks,
            0.6,
            1.,
        );
    }
}
