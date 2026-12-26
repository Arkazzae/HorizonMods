//! Sitting on furniture: using a seat puts an empty display entity where one sits and lets the player ride it. Sneaking
//! gets up, as from any mount, and the empty seat is taken away.

use std::sync::Mutex;

const MOD_ID: &str = "christmasdecor";
use mod_api::{
    BlockKey, BlockPart, BlockState, Compound, EntityJoinLevelEvent, Hand, InteractionResult,
    LevelRef, Registrar, ServerHost, SoundSource, Tag, UseWithoutItemEvent,
};

const SEATS: &[(&str, f64)] = &[
    ("spruce_chair", 9.),
    ("spruce_stool", 10.),
    ("spruce_bench", 9.),
    ("spruce_sofa", 11.),
    ("spruce_armchair", 10.5),
    ("rocking_chair", 10.),
    ("red_floor_cushion", 5.),
    ("green_floor_cushion", 5.),
    ("cream_floor_cushion", 5.),
    ("navy_floor_cushion", 5.),
    ("winter_rug", 1.),
    ("winter_rug_small", 1.),
    ("winter_rug_square", 1.),
];

/// Marks our seat entities.
const MARK: &str = "christmasdecor_seat";

/// A seat in the world: its level, its entity and the block it belongs to.
struct Seat {
    dimension: &'static str,
    entity: u32,
    block: [i32; 3],
    place: i32,
    /// Ticks since it appeared: a new seat waits for its rider.
    age: u32,
}

static TAKEN: Mutex<Vec<Seat>> = Mutex::new(Vec::new());

// Mounting during the use callback moves the player while Horizon is still
// validating the click. Finish the click before changing the rider's position.
struct Pending {
    player: u128,
    dimension: &'static str,
    block: [i32; 3],
    state: BlockState,
    height: f64,
}
static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());

/// How long an empty seat may stay.
const PATIENCE: u32 = 5;

pub fn register(registrar: &mut dyn Registrar) {
    for &(block, height) in SEATS {
        let key = registrar.block_key(&format!("{MOD_ID}:{block}"));
        registrar.block_part(key, Furniture(height));
    }
}

/// One kind of seat.
struct Furniture(f64);

#[mod_api::horizon_part]
impl BlockPart for Furniture {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let dimension = host
            .player(click.player)?
            .entity()
            .level(host)?
            .dimension_id();
        let mut pending = PENDING.lock().ok()?;
        pending.retain(|p| p.player != click.player);
        pending.push(Pending {
            player: click.player,
            dimension,
            block: click.pos,
            state: event.state,
            height: self.0 / 16.0,
        });
        Some(InteractionResult::SuccessServer)
    }
}

fn sit(host: &mut dyn ServerHost, request: Pending) -> Option<()> {
    let Pending {
        player,
        dimension,
        block,
        state,
        height,
    } = request;
    let who = host.player(player)?;
    let entity = who.entity();
    let level = entity.level(host)?;
    if who.is_spectator(host)?
        || entity.is_passenger(host)?
        || level.dimension_id() != dimension
        || level.block_state(host, block)? != state
    {
        return None;
    }
    let state = host.block_state_string(state)?;
    let yaw = front(&state).unwrap_or_default();
    // All three cells share one set of occupied seats. Prefer the cushion hit by the player.
    let (block, preferred) = crate::footprint::sofa_seat(&state, block).unwrap_or((block, 0));
    let sofa_places = match preferred {
        -13 => [-13, 0, 13],
        13 => [13, 0, -13],
        _ => [0, -13, 13],
    };
    let (places, depth): (&[i32], i32) = match state.split('[').next().unwrap_or_default() {
        "christmasdecor:spruce_sofa" => (&sofa_places, 3),
        "christmasdecor:spruce_bench" => (&[-6, 6], 0),
        "christmasdecor:spruce_armchair" | "christmasdecor:rocking_chair" => (&[0], 3),
        _ => (&[0], 0),
    };
    let (place, at) = places.iter().find_map(|&place| {
        if occupied(host, dimension, block, place) {
            return None;
        }
        let (x, z) = match yaw {
            90 => (-depth, place),
            180 => (-place, -depth),
            -90 => (depth, -place),
            _ => (place, depth),
        };
        let at = [
            block[0] as f64 + 0.5 + x as f64 / 16.,
            block[1] as f64 + height,
            block[2] as f64 + 0.5 + z as f64 / 16.,
        ];
        let pos = at.map(|n| n.floor() as i32);
        for y in 0..=1 {
            let p = [pos[0], pos[1] + y, pos[2]];
            if p != block
                && level.state_is_suffocating(host, level.block_state(host, p)?, p) != Some(false)
            {
                return None;
            }
        }
        Some((place, at))
    })?;
    let tag = format!("{MARK}:{},{},{}:{place}", block[0], block[1], block[2]);
    let nbt = Compound::from([(
        "Tags".into(),
        Tag::List(vec![Tag::String(tag.as_str().into())]),
    )]);
    let seat = host.summon(dimension, "minecraft:block_display", at, nbt)?;
    let uuid = host.entity(seat)?.uuid(host)?;
    remember(dimension, seat, block, place);
    if !host
        .commands()
        .run_command(&format!("ride {} mount {}", text(player), text(uuid)))
    {
        return None;
    }
    host.commands()
        .run_command(&format!("rotate {} {yaw} 10", text(player)));
    level.play_sound(
        host,
        "minecraft:block.wood.place",
        at,
        SoundSource::Blocks,
        0.6,
        1.0,
    );
    Some(())
}

/// The way the front of a piece looks, for those that have one.
fn front(state: &str) -> Option<i32> {
    let facing = state.split_once("facing=")?.1.split([',', ']']).next()?;
    match facing {
        "south" => Some(0),
        "west" => Some(90),
        "north" => Some(180),
        "east" => Some(-90),
        _ => None,
    }
}

/// A UUID the way commands read it.
fn text(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

fn occupied(host: &mut dyn ServerHost, dimension: &str, block: [i32; 3], place: i32) -> bool {
    let Ok(taken) = TAKEN.lock() else { return true };
    taken.iter().any(|seat| {
        seat.dimension == dimension
            && seat.block == block
            && seat.place == place
            && host
                .entity(seat.entity)
                .is_some_and(|entity| entity.is_vehicle(host) == Some(true))
    })
}

fn remember(dimension: &'static str, entity: u32, block: [i32; 3], place: i32) {
    if let Ok(mut taken) = TAKEN.lock() {
        match taken
            .iter_mut()
            .find(|seat| seat.dimension == dimension && seat.entity == entity)
        {
            Some(seat) => {
                seat.block = block;
                seat.place = place;
            }
            None => taken.push(Seat {
                dimension,
                entity,
                block,
                place,
                age: 0,
            }),
        }
    }
}

/// Seats that come back with their chunk or their rider are watched like new ones.
pub fn joins(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != "minecraft:block_display" {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(tags) = entity.tags(host) else {
        return;
    };
    for tag in tags {
        let Some((anchor, place)) = tag
            .strip_prefix(MARK)
            .and_then(|t| t.strip_prefix(':'))
            .and_then(|t| t.split_once(':'))
        else {
            continue;
        };
        let Ok(block) = anchor
            .split(',')
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
        else {
            continue;
        };
        if let (Ok(block), Ok(place), Some(level)) =
            (block.try_into(), place.parse(), entity.level(host))
        {
            remember(level.dimension_id(), event.entity, block, place);
        }
    }
}

/// Takes away the seats of `level` that nobody sits on, or whose block is gone.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id();
    let requests: Vec<_> = match PENDING.lock() {
        Ok(mut queue) => queue.extract_if(.., |r| r.dimension == dimension).collect(),
        Err(_) => return,
    };
    for request in requests {
        sit(host, request);
    }
    let Ok(mut taken) = TAKEN.lock() else { return };
    taken.retain_mut(|seat| {
        if seat.dimension != dimension {
            return true;
        }
        // Gone with its chunk: it is told again when it comes back.
        let Some(entity) = host.entity(seat.entity) else {
            return false;
        };
        seat.age = seat.age.saturating_add(1);
        let ridden = entity.is_vehicle(host) == Some(true);
        if (ridden || seat.age <= PATIENCE) && is_seat(host, level, seat.block) {
            return true;
        }
        entity.discard(host);
        false
    });
}

fn is_seat(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    SEATS
        .iter()
        .any(|(name, _)| host.block_key(&format!("{MOD_ID}:{name}")) == Some::<BlockKey>(block))
}

pub fn close() {
    if let Ok(mut pending) = PENDING.lock() {
        pending.clear();
    }
    if let Ok(mut taken) = TAKEN.lock() {
        taken.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sitter_looks_where_the_front_does() {
        assert_eq!(
            front("christmasdecor:spruce_armchair[facing=north]"),
            Some(180)
        );
        assert_eq!(front("christmasdecor:spruce_stool"), None);
    }

    #[test]
    fn seat_models_exist() {
        let tab = include_str!("../data/christmasdecor/horizon/creative_tab/holiday.json");
        for (name, _) in SEATS {
            assert!(tab.contains(&format!("\"christmasdecor:{name}\"")));
        }
    }
}
