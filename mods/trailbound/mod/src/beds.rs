//! Vanilla bed placement, a four-place quilt and temporary respawn points.
use super::{Deed, lock, queue, say, sound};
use crate::{
    MOD_ID,
    achievements::earn,
    bag::{self, Bag, Claim, Point},
};
use mod_api::*;
use std::sync::Mutex;

const FILE: &str = "trailbound/bags.dat";
/// From how far one can be rolled up, in blocks.
const REACH: f64 = 7.0;

/// Somebody wakes up at a bag as long as it lies there, and what the file holds. Empty while no world is open.
static CLAIMS: Mutex<Option<(Vec<Claim>, String)>> = Mutex::new(None);
/// Bags of which a part is gone, until the next tick: where, and how the part looked.
static TORN: Mutex<Vec<(LevelDimension, [i32; 3], BlockState)>> = Mutex::new(Vec::new());
/// Whose respawn point is being given back: that isn't a new one.
static GIVES_BACK: Mutex<Option<u128>> = Mutex::new(None);
/// Who has just clicked a block with a bag and hasn't got it on the ground yet.
static LAYS: Mutex<Vec<u128>> = Mutex::new(Vec::new());

pub fn register(registrar: &mut dyn Registrar) {
    for bag in Bag::ALL {
        let id = format!("{MOD_ID}:{}", bag.id());
        let (block, item) = (registrar.block_key(&id), registrar.item_key(&id));
        registrar.block_part(block, Lies);
        registrar.item_part(item, Unrolls);
    }
}

pub fn closed() {
    lock(&CLAIMS).take();
    lock(&TORN).clear();
    lock(&GIVES_BACK).take();
    lock(&LAYS).clear();
}

/* ---------- The file ---------- */

fn with<T>(host: &dyn ServerHost, f: impl FnOnce(&mut Vec<Claim>) -> T) -> Option<T> {
    let mut state = lock(&CLAIMS);
    if state.is_none() {
        let text = match host.world_data_files().read(&ConfigPath::new(FILE).ok()?) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(ConfigFileError::NotFound) => String::new(),
            Err(_) => return None,
        };
        *state = Some((bag::decode(&text), text));
    }
    state.as_mut().map(|(all, _)| f(all))
}

/// Belongs to `level_save` and `server_stopping`.
pub fn save(host: &dyn ServerHost) {
    let mut state = lock(&CLAIMS);
    let Some((all, saved)) = state.as_mut() else {
        return;
    };
    let text = bag::encode(all);
    let Ok(path) = ConfigPath::new(FILE) else {
        return;
    };
    if text != *saved
        && host
            .world_data_files()
            .write(&path, text.as_bytes())
            .is_ok()
    {
        *saved = text;
    }
}

/* ---------- What lies where ---------- */

/// A part of a bag: which bag, the way from the feet to the head, whether this is the head, and the place in a quilt.
#[derive(Clone, Copy, Debug)]
struct Part {
    bag: Bag,
    ahead: [i32; 3],
    head: bool,
    place: i32,
}

/// The text of a block state, `mod:id[a=b,c=d]`, taken apart.
fn part(state: &str) -> Option<Part> {
    let (id, rest) = state
        .strip_prefix(MOD_ID)?
        .strip_prefix(':')?
        .split_once('[')?;
    let bag = Bag::from_id(id)?;
    let value = |key: &str| {
        let mut pairs = rest
            .trim_end_matches(']')
            .split(',')
            .filter_map(|pair| pair.split_once('='));
        pairs.find(|(name, _)| *name == key).map(|(_, value)| value)
    };
    let ahead = match value("facing")? {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        _ => [1, 0, 0],
    };
    let place = value("place")
        .and_then(|place| place.parse().ok())
        .unwrap_or(1);
    Some(Part {
        bag,
        ahead,
        head: value("part")? == "head",
        place,
    })
}

fn plain(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn add(a: [i32; 3], b: [i32; 3], times: i32) -> [i32; 3] {
    std::array::from_fn(|i| a[i] + b[i] * times)
}

fn at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Part> {
    part(&host.block_state_string(level.block_state(host, pos)?)?)
}

impl Part {
    fn feet(self, pos: [i32; 3]) -> [i32; 3] {
        if self.head {
            add(pos, self.ahead, -1)
        } else {
            pos
        }
    }

    /// Every block of the bag this part at `pos` belongs to: feet and heads, one pair for each place.
    fn all(self, pos: [i32; 3]) -> Vec<(i32, [i32; 3])> {
        let feet = self.feet(pos);
        let feet = if self.bag == Bag::Quilt {
            bag::whole(feet, self.ahead, self.place).to_vec()
        } else {
            vec![feet]
        };
        feet.into_iter()
            .enumerate()
            .flat_map(|(i, at)| [(i as i32, at), (i as i32, add(at, self.ahead, 1))])
            .collect()
    }
}

/// Without a word to the blocks beside: each part of a bag that loses the other one would go and drop something.
fn quietly() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE | BlockUpdateFlags::SUPPRESS_DROPS
}

/// Takes what is left of a bag away. The item falls once, with the first place, unless somebody rolls it up.
fn remove(host: &mut dyn ServerHost, level: LevelRef, torn: Part, pos: [i32; 3], drops: bool) {
    let Some(air) = host.block_state_id("minecraft:air") else {
        return;
    };
    for (place, there) in torn.all(pos) {
        let Some(left) = at(host, level, there) else {
            continue;
        };
        if left.bag != torn.bag
            || left.ahead != torn.ahead
            || (left.bag == Bag::Quilt && left.place != place)
        {
            continue;
        }
        if drops && torn.bag == Bag::Quilt && place == 0 && left.head {
            let _ = level.destroy_block(host, there, true, None, false);
        } else {
            let _ = level.set_block(host, there, air, quietly());
        }
    }
}

/* ---------- Unrolling ---------- */

/// Whether a place of the quilt fits here: nothing but air, snow or grass.
fn is_free(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos.map(f64::from);
    let empty = level.has_collisions(
        host,
        [x + 0.01, y + 0.3, z + 0.01, x + 0.99, y + 0.99, z + 0.99],
    ) == Some(false);
    let plain = level
        .block(host, pos)
        .map(|key| key.id(host).to_string())
        .is_some_and(|id| {
            matches!(
                id.strip_prefix("minecraft:").unwrap_or(&id),
                "air"
                    | "cave_air"
                    | "snow"
                    | "short_grass"
                    | "tall_grass"
                    | "fern"
                    | "large_fern"
                    | "dead_bush"
                    | "light"
            )
        });
    empty && plain
}

/// Belongs to `entity_place`: a refused bag stays in the hand.
pub fn placed(host: &mut dyn ServerHost, event: &EntityPlaceEvent) -> Flow {
    let Some(found) = host
        .block_state_string(event.state)
        .as_deref()
        .and_then(part)
    else {
        return Flow::Continue;
    };
    let Some(placer) = event.placer else {
        return Flow::Continue;
    };
    let Some(level) = placer.level(host) else {
        return Flow::Continue;
    };
    let player = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == placer.id());
    let pos = plain(event.pos);
    let under_water = placer.is_under_water(host) == Some(true);
    let why = under_water.then_some("wet");
    let why = why.or_else(|| {
        // the two blocks under the click are the game's own business
        let mut others = Part { place: 1, ..found }
            .all(pos)
            .into_iter()
            .filter(|(place, _)| *place != 1);
        let crowded = found.bag == Bag::Quilt
            && !others.all(|(_, pos)| {
                is_free(host, level, pos)
                    && player.is_some_and(|p| p.may_interact(host, pos) == Some(true))
            });
        crowded.then_some("no_room")
    });
    let Some(why) = why else {
        return Flow::Continue;
    };
    if let Some(player) = player {
        say(host, player, &format!("bag.{why}"), Vec::new());
        laid(player.uuid());
    }
    Flow::Cancel
}

fn item(host: &dyn ServerHost, bag: Bag) -> Option<ItemStack> {
    let id = Identifier::parse(&format!("{MOD_ID}:{}", bag.id())).ok()?;
    ItemStack::new(host.item_key(&id)?, 1)
}

/// The click has its answer: the bag lies there, or its player knows why it doesn't.
fn laid(player: u128) {
    lock(&LAYS).retain(|who| *who != player);
}

struct Unrolls;

#[mod_api::horizon_part]
impl ItemPart for Unrolls {
    /// The game says nothing when a wall, a mob or a body is in the way, so the click waits for `tick`.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Server(_)) {
            laid(event.player);
            lock(&LAYS).push(event.player);
        }
        None
    }

    /// The game has unrolled one place. A quilt has three more.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(found) = host
            .block_state_string(event.state)
            .as_deref()
            .and_then(part)
        else {
            return;
        };
        let Some(placer) = event.placer else { return };
        laid(placer.uuid());
        let Some(level) = placer.entity().level(host) else {
            return;
        };
        if found.bag != Bag::Quilt {
            return;
        }
        let facing = match found.ahead {
            [0, _, -1] => "north",
            [0, _, 1] => "south",
            [-1, ..] => "west",
            _ => "east",
        };
        // The clicked place is the second, `Part::all` counts from it.
        for (i, (place, pos)) in (Part { place: 1, ..found })
            .all(event.pos)
            .into_iter()
            .enumerate()
        {
            let part = if i % 2 == 0 { "foot" } else { "head" };
            let id = found.bag.id();
            let state =
                format!("{MOD_ID}:{id}[facing={facing},occupied=false,part={part},place={place}]");
            if let Some(state) = host.block_state_id(&state) {
                let _ = level.set_block(host, pos, state, quietly());
            }
        }
    }
}

/* ---------- Rolling up ---------- */

/// Belongs to `right_click_block` on both sides: crouching with an empty hand.
pub fn click(host: &dyn Host, server: bool, event: &mut RightClickBlockEvent<'_>) -> Flow {
    let click = event.click;
    if click.stack.is_some() || click.hand != Hand::Main {
        return Flow::Continue;
    }
    let crouches = host
        .entity(click.player_entity_id as u32)
        .and_then(|e| e.is_shift_key_down(host))
        == Some(true);
    let level = host
        .entity(click.player_entity_id as u32)
        .and_then(|player| player.level(host));
    let block = level
        .and_then(|level| level.block(host, click.pos))
        .map(|block| block.id(host).to_string());
    let lies = block
        .as_deref()
        .and_then(|id| id.strip_prefix(MOD_ID)?.strip_prefix(':'))
        .and_then(Bag::from_id);
    if !crouches || lies.is_none() {
        return Flow::Continue;
    }
    if server {
        queue(click.player, Deed::RollUp(click.pos));
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

pub fn roll_up(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, pos: [i32; 3]) {
    let middle = pos.map(|v| f64::from(v) + 0.5);
    let near = player
        .entity()
        .eye_position(host)
        .is_some_and(|eyes| crate::distance(eyes, middle) <= REACH);
    let Some(found) = at(host, level, pos).filter(|_| near) else {
        return;
    };
    let sleeps =
        |pos: [i32; 3]| level.block_property(host, pos, "occupied").as_deref() == Some("true");
    if player.may_build(host) != Some(true)
        || found
            .all(pos)
            .into_iter()
            .any(|(_, pos)| sleeps(pos) || player.may_interact(host, pos) != Some(true))
    {
        return;
    }
    let item = item(host, found.bag);
    remove(host, level, found, pos, false);
    if at(host, level, pos).is_some() {
        return;
    }
    if let Some(item) = item {
        let living = LivingRef::new(player.entity());
        if living.hand_item(host, Hand::Main).is_none() {
            let _ = living.set_hand_item(host, Hand::Main, Some(item));
        } else {
            let _ = player.give_stack(host, item);
        }
    }
    sound(host, level, middle, "minecraft:block.wool.break");
}

struct Lies;

#[mod_api::horizon_part]
impl BlockPart for Lies {
    fn on_block_state_change(&self, level: LevelSide, event: &mut OnBlockStateChangeEvent) {
        if matches!(level, LevelSide::Server(_)) && event.state == event.old {
            let mut torn = lock(&TORN);
            if torn.len() < 1024 {
                torn.push((event.dimension, plain(event.pos), event.old));
            }
        }
    }
}

/// Belongs to the level's tick.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef, here: &[PlayerRef]) {
    for player in here {
        if lock(&LAYS).contains(&player.uuid()) {
            laid(player.uuid());
            say(host, *player, "bag.in_the_way", Vec::new());
        }
    }
    if lock(&TORN).is_empty() {
        return;
    }
    let Some(dimension) = level.dimension().id(host).map(|id| id.to_string()) else {
        return;
    };
    let torn: Vec<([i32; 3], BlockState)> = {
        let mut all = lock(&TORN);
        let (mine, other): (Vec<_>, Vec<_>) = std::mem::take(&mut *all)
            .into_iter()
            .partition(|torn| torn.0.key().id() == dimension);
        *all = other;
        mine.into_iter().map(|(_, pos, old)| (pos, old)).collect()
    };
    for (pos, old) in torn {
        // Somebody who lies down changes the state too.
        if at(host, level, pos).is_some() {
            continue;
        }
        let Some(old) = host.block_state_string(old).as_deref().and_then(part) else {
            continue;
        };
        remove(host, level, old, pos, true);
        if old.head {
            gone(host, level, pos);
        }
    }
}

/// The night passed. Whoever sleeps in a bag at this moment slept through it.
pub fn morning(host: &mut dyn ServerHost, dimension: &str) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    for player in level.online_players(host).unwrap_or_default() {
        let bed = LivingRef::new(player.entity()).sleeping_pos(host);
        if bed.is_some_and(|pos| at(host, level, pos).is_some()) {
            earn(host, player, "trailbound:sleep");
        }
    }
}

/* ---------- Where one wakes up after a death ---------- */

/// Belongs to `player_set_spawn`, before the change: at a bag of ours what they had until now is written down.
pub fn sets_spawn(host: &mut dyn ServerHost, event: &PlayerSetSpawnEvent<'_>) {
    if *lock(&GIVES_BACK) == Some(event.player) {
        return;
    }
    let level = host.level(event.dimension);
    let bag = event
        .pos
        .zip(level)
        .filter(|(pos, level)| at(host, *level, *pos).is_some());
    let config = host
        .player(event.player)
        .and_then(|player| player.respawn_config(host))
        .flatten();
    let old = with(host, |all| {
        let found = all.iter().position(|claim| claim.player == event.player)?;
        Some(all.remove(found))
    })
    .flatten();
    let Some((pos, _)) = bag else { return };
    // From one bag to the next what counts is what they had before the first of them.
    let before = match old {
        Some(old) => old.before,
        None => config.map(|config| Point {
            dimension: config.position.dimension().to_string(),
            at: plain(config.position.pos()),
            yaw: config.yaw,
            forced: config.forced,
        }),
    };
    let claim = Claim {
        player: event.player,
        dimension: event.dimension.to_owned(),
        at: pos,
        before,
        gone: false,
    };
    with(host, |all| all.push(claim));
}

/// A bag is gone: whoever woke up there goes back to what they had before. For those who aren't here it is written
/// down: when they come back, the place isn't loaded yet.
fn gone(host: &mut dyn ServerHost, level: LevelRef, head: [i32; 3]) {
    let Some(dimension) = level.dimension().id(host).map(|id| id.to_string()) else {
        return;
    };
    let who = with(host, |all| {
        for claim in all
            .iter_mut()
            .filter(|claim| claim.at == head && claim.dimension == dimension)
        {
            claim.gone = true;
        }
        all.iter()
            .filter(|claim| claim.gone)
            .map(|claim| claim.player)
            .collect::<Vec<_>>()
    });
    for player in who.unwrap_or_default() {
        if let Some(player) = host.player(player) {
            give_back(host, player);
        }
    }
}

fn give_back(host: &mut dyn ServerHost, player: PlayerRef) {
    let claim = with(host, |all| {
        let found = all.iter().position(|claim| claim.player == player.uuid())?;
        Some(all.remove(found))
    });
    let Some(claim) = claim.flatten() else { return };
    let config = claim.before.and_then(|before| {
        let position = GlobalPos::new(
            Identifier::parse(&before.dimension).ok()?,
            BlockPos::new(before.at[0], before.at[1], before.at[2]),
        );
        Some(PlayerRespawnConfig {
            position,
            yaw: before.yaw,
            forced: before.forced,
        })
    });
    *lock(&GIVES_BACK) = Some(player.uuid());
    player.set_respawn_config(host, config);
    lock(&GIVES_BACK).take();
    say(host, player, "bag.gone", Vec::new());
}

/// Belongs to `player_logged_in`: their bag may be gone since they were here.
pub fn joined(host: &mut dyn ServerHost, player: PlayerRef) {
    let claim = with(host, |all| {
        all.iter()
            .find(|claim| claim.player == player.uuid())
            .cloned()
    })
    .flatten();
    if claim.is_some_and(|claim| claim.gone) {
        give_back(host, player);
    }
}

// Restrict the tucked pose to our sleeping bags. A regular bed keeps its animation.
static SLEEPER: Mutex<Option<u32>> = Mutex::new(None);
pub fn watch_sleeper(host: &dyn ClientHost, mob: &MobRender<'_>) {
    if mob.kind != "minecraft:player" {
        return;
    }
    let inside = || {
        let player = host.entity(mob.id)?;
        let pos = LivingRef::new(player).sleeping_pos(host)?;
        let state = player.level(host)?.block_state(host, pos)?;
        part(&host.block_state_string(state)?)
    };
    *lock(&SLEEPER) = inside().map(|_| mob.id);
}
pub fn pose_sleeper(e: &mut LivingModelPosedEvent<'_>) {
    if !e.layer.starts_with("minecraft:player")
        || e.entity
            .living
            .as_ref()
            .is_none_or(|s| s.bed_orientation.is_none())
        || *lock(&SLEEPER) != Some(e.entity.id)
    {
        return;
    }
    for name in ["left_arm", "right_arm"] {
        if let Some(mut arm) = e.model.pose_by_name(name) {
            [arm.x_rot, arm.y_rot, arm.z_rot] = [0.; 3];
            let _ = e.model.set_pose_by_name(name, arm);
        }
    }
    for name in ["left_leg", "right_leg"] {
        if let Some(mut leg) = e.model.pose_by_name(name) {
            leg.y -= 1.;
            let _ = e.model.set_pose_by_name(name, leg);
        }
    }
}
