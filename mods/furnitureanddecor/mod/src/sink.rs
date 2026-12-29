//! A sink with a tap. It fills buckets and bottles, and its own trough.
use crate::household;
use crate::interactive::{BASIN, FALL, SPOUT};
use mod_api::*;

const NAME: &str = "kitchen_sink";
const BLOCK: &str = "furnitureanddecor:kitchen_sink";
/// The game time at which somebody last turned the tap on.
const OPENED: &str = "opened";
/// How long the water runs then, and how long it falls until it hits the trough.
const RUNS: f64 = 26.;
const FALLS: f64 = 4.;

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type(NAME).blocks(&[BLOCK]).build();
    r.block_entity_part(&kind, Sink).expect("registered sink");
}

#[derive(Clone, Copy, PartialEq)]
enum Aim {
    /// Water for the trough.
    Fill,
    Drain,
    /// Water for the thing in the hand.
    Bucket,
    Bottle,
    /// A bucket of water for the trough.
    Pour,
    /// Another bucket for a full trough.
    Nothing,
}

fn is(host: &dyn Host, stack: &ItemStack, id: &str) -> bool {
    let key = Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
    key == Some(stack.item())
}

fn is_full(host: &dyn Host, state: BlockState) -> bool {
    let states = host.block_states();
    state.property(&states, "alternate").ok().flatten() == Some("true")
}

/// What a click on the sink is about to do. Both sides ask it, so nobody pours
/// the water next to the sink.
fn aim(host: &dyn Host, state: BlockState, click: &BlockClick<'_>) -> Option<Aim> {
    let full = is_full(host, state);
    match click.stack {
        None if click.hand != Hand::Main => None,
        None => Some(if full { Aim::Drain } else { Aim::Fill }),
        Some(stack) if is(host, stack, "minecraft:bucket") => Some(Aim::Bucket),
        Some(stack) if is(host, stack, "minecraft:glass_bottle") => Some(Aim::Bottle),
        Some(stack) if is(host, stack, "minecraft:water_bucket") => {
            Some(if full { Aim::Nothing } else { Aim::Pour })
        }
        Some(_) => None,
    }
}

/// The block acts on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let click = event.click;
    let hit = || {
        let level = host.player(click.player)?.entity().level(host)?;
        let state = level.block_state(host, click.pos)?;
        (Some(state.block()) == host.block_key(BLOCK)).then_some(())?;
        aim(host, state, click)
    };
    if event.phase != UsePhase::Block || hit().is_none() {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

fn item(host: &dyn Host, id: &str) -> Option<ItemStack> {
    Some(ItemStack::of(host.item_key(&Identifier::parse(id).ok()?)?))
}

/// Swaps one thing in the hand for another, as at a cauldron.
fn swap(host: &mut dyn ServerHost, click: &BlockClick<'_>, made: ItemStack) -> Option<()> {
    let player = host.player(click.player)?;
    if player.has_infinite_materials(host)? {
        return Some(());
    }
    let hand = LivingRef::new(player.entity());
    let left = click.stack?.clone().split(1).remainder;
    if left.is_none() {
        hand.set_hand_item(host, click.hand, Some(made)).ok()?;
    } else {
        hand.set_hand_item(host, click.hand, left).ok()?;
        player.give_stack(host, made).ok()?;
    }
    Some(())
}

fn act(
    host: &mut dyn ServerHost,
    state: BlockState,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let aim = aim(host, state, click)?;
    let sound = match aim {
        Aim::Nothing => return Some(InteractionResult::Consume),
        Aim::Fill => "minecraft:item.bucket.fill",
        Aim::Drain => "minecraft:item.bucket.empty",
        Aim::Bucket => {
            let water = item(host, "minecraft:water_bucket")?;
            swap(host, click, water)?;
            "minecraft:item.bucket.fill"
        }
        Aim::Bottle => {
            let mut water = item(host, "minecraft:potion")?;
            let what = Compound::from([("potion".into(), Tag::String("minecraft:water".into()))]);
            let what = Compound::from([("minecraft:potion_contents".into(), Tag::Compound(what))]);
            water.set_components(what).ok()?;
            swap(host, click, water)?;
            "minecraft:item.bottle.fill"
        }
        Aim::Pour => {
            let bucket = item(host, "minecraft:bucket")?;
            swap(host, click, bucket)?;
            "minecraft:item.bucket.empty"
        }
    };
    if matches!(aim, Aim::Fill | Aim::Drain | Aim::Pour) {
        let full = if aim == Aim::Drain { "false" } else { "true" };
        let next = state.with(&host.block_states(), "alternate", full).ok()?;
        let _ = level.set_block(host, click.pos, next, BlockUpdateFlags::CLIENTS);
    }
    if matches!(aim, Aim::Fill | Aim::Bucket | Aim::Bottle) {
        let now = Compound::from([(OPENED.into(), Tag::Long(level.game_time(host)?))]);
        let entity = host.block_entity(level, click.pos)?;
        entity.merge_data_quiet(host, now).ok()?;
        host.block_entity_sync(click.pos);
    }
    let at = click.pos.map(|v| f64::from(v) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.);
    Some(InteractionResult::SuccessServer)
}

struct Sink;

#[mod_api::horizon_part]
impl BlockPart for Sink {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        act(host, event.state, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        act(host, event.state, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Sink {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let opened = event.entity.nbt.get(&OPENED.into())?;
        Some(Compound::from([(OPENED.into(), opened.clone())]))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let (pos, state) = (event.pos, event.state);
        let draw = &mut *event.draw;
        let since = match event.entity.nbt.get(&OPENED.into()) {
            Some(&Tag::Long(at)) => {
                ((draw.game_time() - at) as f64 + f64::from(draw.partial())).max(0.)
            }
            _ => RUNS,
        };
        let full = household::openness(pos, is_full(host, state), draw.animation_time(), RUNS);
        let part = |name: &str| format!("furnitureanddecor:hanging/{NAME}_{name}");
        draw.push();
        household::face(host, draw, state);
        let tint = host.block_tint_color(state, 0, pos).unwrap_or(0x3f76e4);
        let [bottom, brim] = BASIN;
        let top = bottom + (brim - bottom) * full;
        if full > 0. {
            draw.push();
            draw.translate([0., top, 0.]);
            household::part(draw, &part("water"), tint);
            draw.pop();
        }
        if since < RUNS {
            // It starts to fall at the tap, and its last drops leave the tap first.
            let fallen = |since: f64| (since / FALLS).clamp(0., 1.).powi(2) as f32;
            let [low, high] = [fallen(since), fallen(since + FALLS - RUNS)];
            let way = SPOUT - top;
            draw.push();
            draw.translate([0., SPOUT - way * high, 0.]);
            draw.scale([1., way * (low - high).max(0.01) / FALL, 1.]);
            household::part(draw, &part("stream"), tint);
            draw.pop();
        }
        draw.pop();
        if since >= RUNS {
            household::settle(draw, pos);
        }
    }
}
