//! Sitting on furniture: using a seat puts an empty display entity where one sits and lets the player ride it. Sneaking
//! gets up, as from any mount, and the empty seat is taken away.

use std::sync::Mutex;

use crate::{achievements::earn, interactive::SEATS};
use mod_api::{
    BlockPart, BlockState, BlockUpdateFlags, ClientHost, Compound, EntityJoinLevelEvent, Flow,
    Hand, Host, HostBlockStates, HumanoidPart, InteractionResult, LevelRef, PlayerBodyPose,
    Registrar, ServerHost, SetPlayerPoseEvent, SoundSource, Tag, UseItemOnBlockEvent,
    UseItemOnEvent, UsePhase, UseWithoutItemEvent,
};

/// Marks our seat entities.
const MARK: &str = "furnitureanddecor_seat";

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
        let key = registrar.block_key(block);
        registrar.block_part(key, Furniture(height));
    }
}

/// One kind of seat.
struct Furniture(f64);

fn handles(hand: Hand, holding: bool, sneaking: bool) -> bool {
    hand == Hand::Main && !(holding && sneaking)
}

// Stop client-side placement, eating and off-hand prediction on a seat click.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let c = event.click;
    if event.phase == UsePhase::Block
        && let Some(player) = host.player(c.player)
        && let Some(level) = player.level(host)
        && is_seat(host, level, c.pos)
        && player
            .is_secondary_use_active(host)
            .is_some_and(|s| handles(c.hand, c.stack.is_some(), s))
    {
        *event.cancellation_result = InteractionResult::Consume;
        return Flow::Cancel;
    }
    Flow::Continue
}

#[mod_api::horizon_part]
impl BlockPart for Furniture {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = event.click;
        let sneak = host.player(c.player)?.is_secondary_use_active(host)?;
        handles(c.hand, c.stack.is_some(), sneak).then_some(InteractionResult::TryWithEmptyHand)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let slide = player.is_secondary_use_active(host)?;
        if !handles(click.hand, click.stack.is_some(), slide) {
            return None;
        }
        if player.is_spectator(host)? || player.entity().is_passenger(host)? {
            return Some(InteractionResult::Consume);
        }
        let level = player.entity().level(host)?;
        let dimension = level.dimension_id();
        let mut block = click.pos;
        let mut state = event.state;
        let current = host.block_state_string(state)?;
        if current.starts_with("furnitureanddecor:spruce_chair[") {
            if occupied(host, dimension, block, 0) {
                return Some(InteractionResult::Consume);
            }
            let Some(moved) = move_chair(host, level, block, state, &current, slide) else {
                return Some(InteractionResult::Consume);
            };
            (block, state) = moved;
            if slide {
                return Some(InteractionResult::SuccessServer);
            }
        }
        let mut pending = PENDING.lock().ok()?;
        pending.retain(|p| p.player != click.player);
        pending.push(Pending {
            player: click.player,
            dimension,
            block,
            state,
            height: self.0 / 16.0,
        });
        Some(InteractionResult::SuccessServer)
    }
}

fn chair_position(state: &str, pose: &str) -> Option<String> {
    let current = state.split_once("slide=")?.1.split([',', ']']).next()?;
    Some(state.replace(&format!("slide={current}"), &format!("slide={pose}")))
}

fn move_chair(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: BlockState,
    current: &str,
    slide: bool,
) -> Option<([i32; 3], BlockState)> {
    let [x, y, z] = pos;
    let (dx, dz) = match front(current)? {
        90 => (-1, 0),
        180 => (0, -1),
        -90 => (1, 0),
        _ => (0, 1),
    };
    let ahead = [x + dx, y, z + dz];
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    let mut target = pos;
    let pose = if !current.contains("slide=out") {
        "out"
    } else {
        let neighbor = level.block_state(host, ahead)?;
        let name = host.block_state_string(neighbor)?;
        if let Some(edge) = crate::footprint::table_edge(&name, ahead, pos) {
            // A legacy chair sits inside the half-cell overhang. Pull it
            // into free space before restoring the table's missing hitbox.
            target = [x - dx, y, z - dz];
            if host.block_states().is_air(level.block_state(host, target)?) != Some(true) {
                return None;
            }
            let edge = host.block_state_id(&edge)?;
            level.set_block(host, target, state, flags).ok()?;
            if level.set_block(host, pos, edge, flags).is_err() {
                let air = host.block_state_id("minecraft:air")?;
                let _ = level.set_block(host, target, air, flags);
                return None;
            }
            "out"
        } else if !slide {
            return Some((pos, state));
        } else if at_half_edge(&name, dx != 0) {
            "deep"
        } else if matches!(
            name.split('[').next()?,
            "furnitureanddecor:spruce_table"
                | "furnitureanddecor:table_pedestal"
                | "furnitureanddecor:table_dining"
                | "furnitureanddecor:table_feast"
        ) || host.block_states().is_air(neighbor) == Some(true)
        {
            "near"
        } else {
            return None;
        }
    };
    let next = host.block_state_id(&chair_position(current, pose)?)?;
    if next != state {
        level.set_block(host, target, next, flags).ok()?;
    }
    level.play_sound(
        host,
        "minecraft:block.wooden_trapdoor.close",
        target.map(|n| n as f64 + 0.5),
        SoundSource::Blocks,
        0.42,
        if pose == "out" { 1.1 } else { 0.85 },
    );
    Some((target, next))
}

// Only the short dimension of a feast table and the long dimension
// of a dining table end halfway across the last occupied cell.
fn at_half_edge(state: &str, along_x: bool) -> bool {
    let width_on_x = matches!(front(state), Some(0 | 180));
    match state.split('[').next() {
        Some("furnitureanddecor:table_feast") => along_x != width_on_x,
        Some("furnitureanddecor:table_dining") => along_x == width_on_x,
        _ => false,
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
        "furnitureanddecor:spruce_sofa" => (&sofa_places, 3),
        "furnitureanddecor:spruce_bench" => (&[-6, 6], 0),
        "furnitureanddecor:spruce_armchair" | "furnitureanddecor:rocking_chair" => (&[0], 3),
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
    earn(host, who, "furnitureanddecor:sit");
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

fn is_seat(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    let id = block.id(host);
    SEATS.iter().any(|(name, _)| *name == id)
}

// Entity tags are server-only. Clients can identify the display mount by the
// seat directly at its feet, including either outside cushion of a sofa.
pub fn pose(host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
    if event.player.pitch < -40.
        && let Some(mount) = event.player_ref.entity().vehicle(host)
        && mount
            .kind(host)
            .is_some_and(|k| k.id(host) == "minecraft:block_display")
        && let Some(level) = host.client_session().client_level()
        && let Some(at) = mount.position(host)
        && is_seat(host, level, at.map(|x| x.floor() as i32))
    {
        tip_head(event.pose);
    }
}

fn tip_head(pose: &mut PlayerBodyPose) {
    let part = HumanoidPart::Head;
    let Some(mut head) = pose.get(part) else {
        return;
    };
    // Ease the last 50 degrees of upward look into a shorter neck rotation.
    // Lift the helmet clear of the collar. Only change the rendered pose.
    let t = ((-head.x_rot.to_degrees() - 40.) / 50.).clamp(0., 1.);
    if t > 0. {
        head.x_rot = -(40. + 50. / 3. * (1. - (1. - t).powi(3))).to_radians();
        head.y -= 2.5 * t * t * (3. - 2. * t);
        let _ = pose.set(part, head);
    }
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
    fn main_hand_sits_with_any_item_and_sneak_reserves_item_use() {
        for holding in [false, true] {
            assert!(handles(Hand::Main, holding, false));
            assert_eq!(handles(Hand::Main, holding, true), !holding);
            assert!(!handles(Hand::Off, holding, false));
        }
    }

    #[test]
    fn head_eases_up_smoothly_without_moving_the_body_or_turning_sideways() {
        let mut last_pitch = 0.;
        for degrees in 0..=90 {
            let mut initial = [0.; 9];
            initial[3] = -(degrees as f32).to_radians();
            initial[4] = 0.6;
            let mut pose = PlayerBodyPose::from_model([initial; 6], [initial; 6]);
            tip_head(&mut pose);
            let head = pose.get(HumanoidPart::Head).unwrap();
            let pitch = -head.x_rot.to_degrees();
            assert!(pitch >= last_pitch - 0.001 && pitch <= last_pitch + 1.001);
            if degrees <= 40 {
                assert_eq!(head, pose.vanilla(HumanoidPart::Head).unwrap());
            }
            assert_eq!(head.y_rot, initial[4]);
            assert_eq!(
                pose.get(HumanoidPart::Body),
                pose.vanilla(HumanoidPart::Body)
            );
            last_pitch = pitch;
        }
        assert!((50.0..60.0).contains(&last_pitch));
    }

    #[test]
    fn a_sitter_looks_where_the_front_does() {
        assert_eq!(
            front("furnitureanddecor:spruce_armchair[facing=north]"),
            Some(180)
        );
        assert_eq!(front("furnitureanddecor:spruce_stool"), None);
    }

    #[test]
    fn chair_slide_preserves_facing_and_follows_rotated_table_edges() {
        let chair = "furnitureanddecor:spruce_chair[facing=east,slide=out]";
        let tucked = chair_position(chair, "deep").unwrap();
        assert_eq!(front(&tucked), Some(-90));
        assert_eq!(chair_position(&tucked, "out").as_deref(), Some(chair));
        for (facing, along_x) in [
            ("west", true),
            ("east", true),
            ("north", false),
            ("south", false),
        ] {
            let feast = format!("furnitureanddecor:table_feast[facing={facing},segment=front]");
            assert!(at_half_edge(&feast, along_x));
            assert!(!at_half_edge(&feast, !along_x));
            let dining = feast
                .replace("table_feast", "table_dining")
                .replace("front", "right");
            assert!(at_half_edge(&dining, !along_x));
            assert!(!at_half_edge(&dining, along_x));
        }
    }
}
