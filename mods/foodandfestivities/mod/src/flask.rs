//! The flask travels with the stack, including inside Trailbound packs.
use super::kitchen;
use mod_api::*;

const EMPTY: &str = "foodandfestivities:expedition_flask";
const INSULATED: &str = "foodandfestivities:insulated_flask";
const PREFIX: &str = "foodandfestivities:flask_";
const SOUPS: [&str; 3] = ["glacier_chowder", "burbot_soup", "borscht"];

fn portion(mut stack: ItemStack, left: i32, until: i64, insulated: bool) -> Option<ItemStack> {
    let data = Compound::from([
        ("portions".into(), Tag::Int(left)),
        ("hot_until".into(), Tag::Long(until)),
        ("insulated".into(), Tag::Byte(insulated as i8)),
    ]);
    stack
        .set_components(Compound::from([(
            "minecraft:custom_data".into(),
            Tag::Compound(data),
        )]))
        .ok()?;
    Some(stack)
}

pub fn fill(h: &mut dyn ServerHost, e: &UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let c = e.click;
    if c.hand != Hand::Main {
        return None;
    }
    let id = c.stack?.item().id(h).to_string();
    if id != EMPTY && id != INSULATED {
        return None;
    }
    let p = h.player(c.player)?;
    let living = LivingRef::new(p.entity());
    let level = p.entity().level(h)?;
    let used = Some(InteractionResult::SuccessServer);
    if p.is_spectator(h)?
        || !p.entity().is_alive(h)?
        || !kitchen::nearby(p.entity().eye_position(h)?, c.pos)
    {
        return used;
    }
    let filling = living
        .hand_item(h, Hand::Off)
        .filter(|s| s.count() >= 4)
        .and_then(|s| {
            let name = s.item().id(h).to_string();
            let kind = name.strip_prefix("foodandfestivities:")?;
            let filled = kitchen::stack(h, &format!("{PREFIX}{kind}"))?;
            Some((s, filled, SOUPS.contains(&kind)))
        });
    let Some((food, filled, soup)) = filling else {
        let _ = p.action_bar(
            h,
            Text::translate("message.foodandfestivities.fill", vec![]),
        );
        return used;
    };
    let insulated = id == INSULATED;
    let until = level.game_time(h)? + if insulated { 12000 } else { 6000 };
    let filled = portion(filled, 4, until, insulated)?;
    let creative = p.is_creative(h)?;
    let bowls = if soup && !creative {
        let mut s = kitchen::stack(h, "minecraft:bowl")?;
        s.set_count(4).ok()?;
        Some(s)
    } else {
        None
    };
    let result = h.transaction(|h, _| {
        living
            .set_hand_item(h, Hand::Main, Some(filled))
            .map_err(|_| ())?;
        if !creative {
            living
                .set_hand_item(h, Hand::Off, food.shrink(4))
                .map_err(|_| ())?;
        }
        if let Some(b) = bowls {
            p.give_stack(h, b).map_err(|_| ())?;
        }
        Ok::<_, ()>(())
    });
    if result.is_ok() {
        show(h, p, true, 4)
    }
    used
}

fn show(h: &mut dyn ServerHost, p: PlayerRef, hot: bool, n: i32) {
    let label = if hot { "hot" } else { "cool" };
    let _ = p.action_bar(
        h,
        Text::translate(
            format!("message.foodandfestivities.{label}"),
            vec![Text::literal(n.to_string())],
        ),
    );
}

pub fn finish(side: HostSide<'_>, e: &mut LivingEntityUseItemFinishEvent<'_>) -> Option<()> {
    if e.entity.is_some() {
        return None;
    }
    let HostSide::Server(h) = side else {
        return None;
    };
    if !e.stack.item().id(h).to_string().starts_with(PREFIX) {
        return None;
    }
    let p = h.players().acting_player()?;
    let Tag::Compound(data) = e
        .stack
        .components()?
        .as_nbt()
        .get(&"minecraft:custom_data".into())?
    else {
        return None;
    };
    let Tag::Int(left) = data.get(&"portions".into())? else {
        return None;
    };
    let Tag::Long(until) = data.get(&"hot_until".into())? else {
        return None;
    };
    let insulated = matches!(data.get(&"insulated".into()), Some(Tag::Byte(1)));
    let hot = p.entity().level(h)?.game_time(h)? < *until;
    let n = (*left).clamp(1, 4) - 1;
    *e.result = if n == 0 {
        kitchen::stack(h, if insulated { INSULATED } else { EMPTY })
    } else {
        portion(e.stack.clone(), n, *until, insulated)
    };
    show(h, p, hot, n);
    Some(())
}
