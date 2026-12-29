//! The server's side of a ride: who drives what, whether the driver's moves could be true, and where the sled is.

use crate::server_activity::{RIDE, mark};
use std::{
    collections::HashMap,
    f64::consts::PI,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Instant,
};

use crate::MOD_ID;
use crate::achievements::{earn, step};
use crate::physics::{
    Load, Patch, Ride, RideGuard, RideInput, Saddle, Terrain, Trail, Vehicle, game_yaw, heading_of,
    tuning,
};
use mod_api::{
    AttributeModifier, AttributeOperation, BlockFace, Compound, EntityInteractEvent, EntityRef,
    Flow, Hand, Holder, Identifier, InteractionResult, LevelRef, LivingFallEvent, LivingRef,
    ModifierLifetime, MoveFail, PlayerMoveCheckEvent, PlayerMoveEvent, PlayerRef,
    RightClickItemEvent, ServerHost, SoundSource, Tag, Text,
};

use super::{
    DRIVING, Driving, LEAN_TO_CLIENT, Lean, SADDLE, TO_CLIENT, Telemetry, animals, ground::Ground,
    parked, saddles, team,
};

/// How near a player must be to get on, pick up or set down.
const REACH: f64 = 6.0;
/// How far away a sled can be set down, as a boat.
const SET_DOWN: f64 = 5.0;
/// The part of a fall a driver on a sled still feels.
const FALL_CUSHION: f64 = 0.6;
/// Whoever gets off slower than this steps down beside the ride, and it stays. Faster, both fly on.
const STEP_OFF: f64 = 3.0;
/// Faster than this a ride pushes animals and monsters out of its way.
const SHOVE: f64 = 3.0;
/// Blocks downhill on a sled that earn an achievement.
const DESCENT: f64 = 15.0;
/// A whistle this far from the start counts as a way home, which ends this near to it. The team stops up to
/// [`tuning::home::ARRIVED_AT_CLIFF`] short.
const WAY_HOME: f64 = 32.0;
const HOME: f64 = tuning::home::ARRIVED_AT_CLIFF + 2.0;
/// So many ticks after a landing the game has surely counted the fall.
const SETTLED: u32 = 5;
/// Radians by which a sled on a lead turns after it in a tick.
const TOWED_TURN: f64 = 0.16;
/// Ticks after getting on or off in which clients are made to ask again how big rider and mount are. More than once,
/// because a client has to know first who rides what.
const ASKS: [u32; 3] = [3, 20, 60];

struct Driver {
    /// Only entities whose shared visibility flag this ride actually changed.
    hidden: Vec<EntityRef>,
    boarding: bool,
    /// Where the client will sit, independent of when the first telemetry arrives.
    boarding_seat: Option<[f64; 3]>,
    /// Entity of the player.
    body: u32,
    mount: u32,
    level: LevelRef,
    guard: RideGuard,
    driving: Driving,
    heading: f64,
    /// How fast the driver's client says it goes, negative when it backs up.
    speed: f64,
    /// The server hears this driver's moves one by one, so there is nothing to read each tick.
    heard: bool,
    ticks: u32,
    /// Ticks since it last left the ground or came down.
    settled: u32,
    start: [f64; 3],
    /// The highest point since [`DESCENT`] last counted.
    top: f64,
    /// The driver whistled far from the start and is not back yet.
    homeward: bool,
}

impl Driver {
    fn restore(&self, host: &mut dyn ServerHost) {
        for entity in &self.hidden {
            entity.set_invisible(host, false);
        }
    }

    /// The mount and the animals in front of it.
    fn entities(&self) -> impl Iterator<Item = u32> + use<> {
        std::iter::once(self.mount)
            .chain(self.driving.dogs)
            .filter(|&id| id != 0)
    }
}

/// A ride nobody drives that still moves: a sled slides until it stands, falls when it has lost its ground or follows a
/// lead, a team that was whistled for runs to whoever called.
struct Coast {
    mount: u32,
    level: LevelRef,
    ride: Ride,
    home: Option<Trail>,
    /// It should stand as soon as it can.
    brake: bool,
    /// Where a tight lead ends, and how fast it pulls there in this tick.
    pulled: Option<([f64; 2], f64)>,
}

impl Coast {
    fn new(mount: u32, level: LevelRef, ride: Ride) -> Self {
        Self {
            mount,
            level,
            ride,
            home: None,
            brake: true,
            pulled: None,
        }
    }
}

struct Resized {
    entity: u32,
    level: LevelRef,
    ridden: bool,
    ticks: u32,
}

#[derive(Default)]
struct State {
    drivers: HashMap<u128, Driver>,
    coasting: Vec<Coast>,
    /// Riders and mounts whose size changed when somebody got on or off.
    resized: Vec<Resized>,
    /// The dog sled each player harnessed or drove last, for the whistle.
    teams: HashMap<u128, u32>,
    /// When each player whistled last: the game uses an item over and over while the key is down.
    whistled: HashMap<u128, f64>,
}

/// How long the dog whistle sounds.
const WHISTLE_SECONDS: f64 = 1.1;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> f64 {
    START.elapsed().as_secs_f64()
}

/// Whether somebody rides or drives this entity: its own mind must leave it alone.
pub fn holds(entity_id: u32) -> bool {
    let rides = {
        let state = state();
        state
            .drivers
            .values()
            .any(|d| d.entities().any(|e| e == entity_id))
            || state.coasting.iter().any(|c| c.mount == entity_id)
    };
    rides || parked::pulls(entity_id)
}

pub(super) fn is_driven(mount: u32) -> bool {
    state().drivers.values().any(|d| d.mount == mount)
}

/// What this player drives.
pub(super) fn drives(player: u128) -> Option<u32> {
    state().drivers.get(&player).map(|d| d.mount)
}

/// Lets a ride nobody drives fall or slide until it stands.
pub(super) fn coast(mount: u32, level: LevelRef, ride: Ride) {
    state().coasting.push(Coast::new(mount, level, ride));
}

/// Pulls a ride nobody drives towards the end of its lead, in this tick.
pub(super) fn pull(mount: u32, level: LevelRef, ride: Ride, end: [f64; 2], speed: f64) {
    let mut state = state();
    let at = state
        .coasting
        .iter()
        .position(|c| c.mount == mount)
        .unwrap_or_else(|| {
            state.coasting.push(Coast::new(mount, level, ride));
            state.coasting.len() - 1
        });
    state.coasting[at].pulled = Some((end, speed));
}

/// Nobody drives this any more, and it doesn't move by itself.
pub(super) fn leave(host: &mut dyn ServerHost, mount: u32) {
    let driver = state()
        .drivers
        .iter()
        .find(|(_, d)| d.mount == mount)
        .map(|(&uuid, _)| uuid);
    if let Some(driver) = driver {
        get_off(host, driver);
    }
    state().coasting.retain(|c| c.mount != mount);
}

fn astride(body: u32) -> Option<(u32, Vehicle)> {
    let state = state();
    let mine = |d: &&Driver| d.body == body && d.driving.vehicle().astride();
    state
        .drivers
        .values()
        .find(mine)
        .map(|d| (d.mount, d.driving.vehicle()))
}

/// Whoever rides astride looks from higher up. Belongs to `entity_size`, on the server's side of it.
pub(super) fn size(entity: u32, size: &mut [f32; 3]) {
    if let Some((_, vehicle)) = astride(entity) {
        size[2] += super::height(vehicle) as f32;
    }
}

/// Release only the visibility flags this driver owns, including failed mounts
/// and reconnects. Host calls must run outside the driver map lock.
fn remove_driver(host: &mut dyn ServerHost, player: u128) -> Option<Driver> {
    let driver = state().drivers.remove(&player)?;
    mark(host, &RIDE, player, false);
    driver.restore(host);
    Some(driver)
}

/// Nobody drives when they come back: a ride that was saved with them is forgotten. Belongs to `player_logged_in`.
pub fn joined(host: &mut dyn ServerHost, player: u128) {
    remove_driver(host, player);
    let _ = DRIVING.set(host, Holder::Player(player), None);
}

/// Belongs to `server_stopped`.
pub fn closed() {
    parked::closed();
    saddles::closed();
    *state() = State::default();
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// The vehicle an item sets down.
fn vehicle_of_item(name: &str) -> Option<&'static str> {
    ["sled", "dog_sled"]
        .into_iter()
        .find(|id| name.strip_prefix(MOD_ID).and_then(|n| n.strip_prefix(':')) == Some(*id))
}

/// Sets a sled down where a player looks, on the ground or on water, as a boat. Chests and doors in the way open as
/// usual, because the game asks them first. Belongs to `right_click_item`.
pub fn set_down(
    host: &mut dyn ServerHost,
    event: &RightClickItemEvent<'_>,
) -> Option<InteractionResult> {
    let click = &event.click;
    let item = click.stack.item().id(host).to_string();
    let id = vehicle_of_item(&item)?;
    let player = host.player(click.player)?;
    let entity = player.entity();
    let level = entity.level(host)?;
    if player.is_spectator(host)? || state().drivers.contains_key(&click.player) {
        return None;
    }
    let hit = entity
        .pick_with_fluids(host, SET_DOWN, true)
        .filter(|hit| !hit.miss)?;
    let [x, y, z] = hit.location;
    let at = match hit.face {
        BlockFace::Up => [x, y, z],
        BlockFace::North => [x, y, z - 0.6],
        BlockFace::South => [x, y, z + 0.6],
        BlockFace::West => [x - 0.6, y, z],
        BlockFace::East => [x + 0.6, y, z],
        _ => return Some(InteractionResult::Fail),
    };
    if !parked::room(host, level, at) {
        return Some(InteractionResult::Fail);
    }
    let yaw = entity.rotation(host)?[0];
    stand(host, level, id, at, yaw)?;
    level.play_sound(
        host,
        "minecraft:block.wood.place",
        at,
        SoundSource::Blocks,
        0.8,
        1.0,
    );
    take_one(host, player, click.hand)?;
    Some(InteractionResult::SuccessServer)
}

fn stand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    id: &str,
    at: [f64; 3],
    yaw: f32,
) -> Option<u32> {
    let dimension = level.dimension().id(host)?.to_string();
    let data = Compound::from(
        ["NoAI", "Silent", "PersistenceRequired", "Invulnerable"].map(|k| (k.into(), Tag::Byte(1))),
    );
    let spawned = host.summon(&dimension, &format!("{MOD_ID}:{id}"), at, data)?;
    let spawned = host.entity(spawned)?;
    spawned.set_rotation(host, yaw, 0.0);
    let vehicle = parked::vehicle(host, spawned);
    coast(
        spawned.id(),
        level,
        Ride::new(vehicle, Saddle::Trapper, at, heading_of(yaw)),
    );
    Some(spawned.id())
}

/// Everything a right click does to what can be ridden. `None`: the click isn't ours. Belongs to `entity_interact`.
pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.players().acting_player()?;
    let target = host.entity(event.entity as u32)?;
    let entity = player.entity();
    let level = entity.level(host)?;
    let near = distance(entity.position(host)?, target.position(host)?) <= REACH;
    if event.hand != Hand::Main || !near || player.is_spectator(host)? {
        return None;
    }
    let item = event
        .stack
        .map(|stack| stack.item().id(host).to_string())
        .unwrap_or_default();
    let held = item
        .strip_prefix(MOD_ID)
        .and_then(|n| n.strip_prefix(':'))
        .unwrap_or_default();
    let empty = event.stack.is_none();
    let sneaks = entity.is_shift_key_down(host)?;
    let kind = event.kind.strip_prefix(MOD_ID)?;
    // an animal in front of a sled is a part of it
    let whole = matches!(kind, ":reindeer" | ":husky")
        .then(|| team::sled_of(host, target))
        .flatten();
    let done = match kind {
        _ if whole.is_some() => sled(host, level, player, whole?, &item, sneaks),
        ":sled" | ":dog_sled" => sled(host, level, player, target, &item, sneaks),
        ":reindeer" => reindeer(host, level, player, target, held, empty, sneaks),
        ":husky" if held == "dog_harness" && animals::rideable(host, target, player) => {
            team::harness(host, level, target).map(|sled| {
                saddles::fastened(host, target);
                state().teams.insert(player.uuid(), sled);
                take_one(host, player, event.hand);
                for n in 1..=team::size(host, sled) {
                    step(host, player, "snowbound:team", &n.to_string());
                }
            })
        }
        _ => None,
    };
    done.map(|()| InteractionResult::Success)
}

/// Takes one item out of a hand, unless its player has no end of them.
pub(super) fn take_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) -> Option<()> {
    if player.is_creative(host)? {
        return Some(());
    }
    let living = LivingRef::new(player.entity());
    let mut held = living.hand_item(host, hand)?;
    let left = held.count() - 1;
    let held = (left > 0 && held.set_count(left).is_ok()).then_some(held);
    let _ = living.set_hand_item(host, hand, held);
    Some(())
}

/// A click on a sled or on what is in front of it. With a chest it is strapped on, sneaking opens it. Sneaking at one
/// without a chest lets the animals out first, and then packs the sled up.
fn sled(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    mount: EntityRef,
    item: &str,
    sneaks: bool,
) -> Option<()> {
    if parked::load(host, level, player, mount, item, sneaks).is_some() {
        return Some(());
    }
    if matches!(item, "minecraft:lead" | "minecraft:name_tag") {
        // the game's own business
        return None;
    }
    let vehicle = parked::vehicle(host, mount);
    if is_driven(mount.id()) {
        if !sneaks {
            ride_along(host, player, mount, vehicle);
        }
        return Some(());
    }
    if sneaks {
        let drop = if player.is_creative(host)? {
            None
        } else {
            player.entity().position(host)
        };
        if mount.passengers(host)?.is_empty() && !team::unharness(host, level, mount, drop) {
            pack_up(host, level, mount, player)?;
        }
        return Some(());
    }
    let mut driving = Driving {
        vehicle: vehicle_index(vehicle),
        ..Driving::default()
    };
    match vehicle {
        Vehicle::DogSled => {
            team::tidy(host, level, mount);
            let Some(dogs) = team::ready(host, mount) else {
                let text = Text::translate(format!("message.{MOD_ID}.sled.dogs"), Vec::new());
                let _ = player.action_bar(host, text);
                return Some(());
            };
            state().teams.insert(player.uuid(), mount.id());
            (driving.dogs, driving.pace) = (dogs, animals::team_pace(host, &dogs));
        }
        Vehicle::ReindeerSleigh => {
            team::tidy(host, level, mount);
            match team::reindeer(host, mount) {
                Some(reindeer) => {
                    driving.dogs[0] = reindeer.id();
                    driving.pace = animals::pace(host, reindeer).to_bits();
                }
                None => driving.vehicle = vehicle_index(Vehicle::Sled),
            }
        }
        _ => {}
    }
    get_on(host, level, player, mount, driving);
    Some(())
}

fn ride_along(host: &mut dyn ServerHost, player: PlayerRef, mount: EntityRef, vehicle: Vehicle) {
    let load = Load {
        passenger: true,
        cargo: parked::has_chest(host, mount.id()),
    };
    if vehicle.carries(load)
        && mount.passengers(host).is_some_and(|p| p.is_empty())
        && player.entity().vehicle(host).is_none()
        && !state().drivers.contains_key(&player.uuid())
    {
        player.entity().start_riding(host, mount, true);
    }
}

/// Saddling with a saddle in hand, getting on with an empty one, taking the saddle off with an empty one while
/// sneaking. Anything else is left to the animal.
fn reindeer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    animal: EntityRef,
    held: &str,
    empty: bool,
    sneaks: bool,
) -> Option<()> {
    let worn = SADDLE
        .get_existing(host, Holder::Entity(animal.id()))
        .ok()?
        .flatten();
    let item = player_item(host, player);
    if worn.is_some() && !animals::rideable(host, animal, player) {
        return None;
    }
    if item == "minecraft:shears"
        && let Some(worn) = worn
        && !is_driven(animal.id())
    {
        team::take_off(host, level, animal, player, worn);
        return Some(());
    }
    match (team::saddle_of_item(held), worn) {
        (Some(saddle), None) => {
            if animals::rideable(host, animal, player) && team::wear(host, animal, Some(saddle)) {
                earn(host, player, "snowbound:reindeer");
                take_one(host, player, Hand::Main)?;
                saddles::told(host, player, saddle);
            }
            Some(())
        }
        (None, Some(worn)) if empty && !is_driven(animal.id()) => {
            if sneaks && saddles::is(worn, Saddle::Pack) {
                if animals::rideable(host, animal, player) {
                    saddles::open(host, player, animal);
                }
            } else if sneaks {
                team::take_off(host, level, animal, player, worn);
            } else if animals::rideable(host, animal, player) {
                let pace = animals::pace(host, animal).to_bits();
                let vehicle = vehicle_index(Vehicle::Reindeer);
                get_on(
                    host,
                    level,
                    player,
                    animal,
                    Driving {
                        vehicle,
                        saddle: worn,
                        pace,
                        ..Driving::default()
                    },
                );
            }
            Some(())
        }
        _ => None,
    }
}

/// The id of what is in a player's main hand.
fn player_item(host: &dyn ServerHost, player: PlayerRef) -> String {
    let held = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    held.map(|held| held.item().id(host).to_string())
        .unwrap_or_default()
}

fn vehicle_index(vehicle: Vehicle) -> u8 {
    Vehicle::ALL
        .iter()
        .position(|v| *v == vehicle)
        .unwrap_or_default() as u8
}

fn get_on(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    mount: EntityRef,
    mut driving: Driving,
) {
    let entity = player.entity();
    let id = mount.id();
    let busy = state().drivers.contains_key(&player.uuid());
    if busy || entity.vehicle(host).is_some() || is_driven(id) {
        return;
    }
    let (Some(from), Some(turn)) = (entity.position(host), mount.rotation(host)) else {
        return;
    };
    state().coasting.retain(|c| c.mount != id);
    driving.mount = id;
    driving.cargo = parked::has_chest(host, id);
    if driving.pace == 0 {
        driving.pace = 1.0_f32.to_bits();
    }
    // whoever flew in creative mode sits down, and a lead that held the ride comes off
    if let Some(mut abilities) = player.abilities(host).filter(|abilities| abilities.flying) {
        abilities.flying = false;
        player.set_abilities(host, abilities);
    }
    if parked::is_led(host, mount) {
        let creative = player.is_creative(host) == Some(true);
        mount.detach_leash(host, !creative);
    }
    // the client takes the player from where they stand to the seat, and that is the first move to be checked
    let mut guard = RideGuard::new(driving.vehicle(), driving.saddle(), from, now());
    guard.pace = driving.pace();
    let mut driver = Driver {
        hidden: Vec::new(),
        boarding: true,
        boarding_seat: mount.position(host),
        body: entity.id(),
        mount: id,
        level,
        guard,
        driving,
        heading: heading_of(turn[0]),
        speed: 0.0,
        heard: false,
        ticks: 0,
        settled: 0,
        start: from,
        top: from[1],
        homeward: false,
    };
    // render_living_pre suppresses the delayed model but leaves its shadow.
    // Hide the original for the ride while the rider layer draws its replacement.
    for target in driver.entities() {
        if let Some(e) = host.entity(target)
            && e.is_invisible(host) == Some(false)
            && e.set_invisible(host, true)
        {
            driver.hidden.push(e);
        }
    }
    state().drivers.insert(player.uuid(), driver);
    if let Err(why) = DRIVING.set(host, Holder::Player(player.uuid()), Some(driving)) {
        eprintln!("{MOD_ID}: nobody can drive: {why:?}");
        remove_driver(host, player.uuid());
        return;
    }
    mark(host, &RIDE, player.uuid(), true);
    if driving.vehicle() == Vehicle::Reindeer {
        level.play_sound(
            host,
            &format!("{MOD_ID}:ride.mount"),
            from,
            SoundSource::Neutral,
            0.8,
            1.0,
        );
    }
    resized(
        level,
        driving
            .dogs
            .into_iter()
            .filter(|&dog| dog != 0)
            .chain([id, entity.id()]),
        true,
    );
}

fn pack_up(
    host: &mut dyn ServerHost,
    level: LevelRef,
    mount: EntityRef,
    player: PlayerRef,
) -> Option<()> {
    let kind = mount.kind(host)?.id(host).to_string();
    let [x, y, z] = mount.position(host)?;
    state().coasting.retain(|c| c.mount != mount.id());
    mount.discard(host);
    if !player.is_creative(host)? {
        team::drop_item(host, level, [x, y + 0.5, z], &kind);
    }
    Some(())
}

/// The dog whistle: the team the player had last comes to them. A driver's own client loosens the reins instead.
/// Belongs to `right_click_item`.
pub fn whistle(host: &mut dyn ServerHost, event: &RightClickItemEvent<'_>) -> Option<()> {
    let click = &event.click;
    let name = click.stack.item().id(host).to_string();
    if name.strip_prefix(MOD_ID) != Some(":dog_whistle") {
        return None;
    }
    let player = host.player(click.player)?;
    let entity = player.entity();
    let level = entity.level(host)?;
    let here = entity.position(host)?;
    let last = state().whistled.insert(click.player, now());
    if last.is_none_or(|last| now() - last > WHISTLE_SECONDS) {
        // their own client has played it already
        let sound = format!("{MOD_ID}:ride.whistle");
        level.play_sound_except(
            host,
            &sound,
            here,
            SoundSource::Players,
            2.0,
            1.0,
            Some(player),
        );
    }
    if let Some(driver) = state().drivers.get_mut(&click.player) {
        driver.homeward |= distance(here, driver.start) >= WAY_HOME;
    }
    let [x, _, z] = here;
    let sled = state().teams.get(&click.player).copied()?;
    let mount = host.entity(sled)?;
    if is_driven(sled) || mount.level(host) != Some(level) {
        return None;
    }
    let dogs = team::ready(host, mount)?;
    let at = mount.position(host)?;
    let heading = heading_of(mount.rotation(host)?[0]);
    if !state()
        .coasting
        .iter()
        .any(|c| c.mount == sled && c.home.is_some())
    {
        level.play_sound(
            host,
            &format!("{MOD_ID}:ride.team_leaves"),
            at,
            SoundSource::Neutral,
            1.5,
            1.0,
        );
    }
    let vehicle = Vehicle::DogSled;
    let mut ride = Ride::new(
        vehicle,
        Saddle::Trapper,
        team::middle(vehicle, at, heading),
        heading,
    );
    ride.pace = f64::from(f32::from_bits(animals::team_pace(host, &dogs)));
    ride.homeward = true;
    let mut state = state();
    state.coasting.retain(|c| c.mount != sled);
    state.coasting.push(Coast {
        home: Trail::new(vec![[x, z]]),
        ..Coast::new(sled, level, ride)
    });
    Some(())
}

/// The driver's client says how the ride looks; everybody else who sees the driver hears it.
pub(super) fn told(host: &mut dyn ServerHost, player: PlayerRef, mut told: Telemetry) {
    if !told.sane() {
        return;
    }
    let body = {
        let mut state = state();
        let Some(driver) = state.drivers.get_mut(&player.uuid()) else {
            return;
        };
        driver.boarding = false;
        driver.heading = told.heading.into();
        // never more than the checked moves allow
        let most = driver.guard.speed;
        driver.speed = f64::from(told.speed).clamp(-most, most);
        driver.body
    };
    told.rides_with(body);
    if let (Some(down), Some(entity)) = (TO_CLIENT.get(), host.entity(body)) {
        let _ = down.send_tracking_entity(host, entity, &told);
    }
}

/// A passenger leans, and the driver's client must know.
pub(super) fn leans(host: &mut dyn ServerHost, passenger: PlayerRef, lean: Lean) {
    let Some(mount) = passenger.entity().vehicle(host) else {
        return;
    };
    let driver = state()
        .drivers
        .iter()
        .find(|(_, d)| d.mount == mount.id())
        .map(|(&uuid, _)| uuid);
    if let (Some(down), Some(driver)) = (
        LEAN_TO_CLIENT.get(),
        driver.and_then(|uuid| host.player(uuid)),
    ) {
        let _ = down.send(
            host,
            driver,
            &Lean {
                side: lean.side.signum(),
            },
        );
    }
}

/// Refuses a move the sled could not have made. Belongs to `player_move`.
pub fn moved(host: &mut dyn ServerHost, event: &PlayerMoveEvent) -> Flow {
    let Some(level) = host
        .player(event.player)
        .and_then(|p| p.entity().level(host))
    else {
        return Flow::Continue;
    };
    let mut state = state();
    let Some(driver) = state.drivers.get_mut(&event.player) else {
        return Flow::Continue;
    };
    driver.heard = true;
    if check(host, level, driver, event.to) {
        Flow::Continue
    } else {
        Flow::Cancel
    }
}

fn check(host: &dyn ServerHost, level: LevelRef, driver: &mut Driver, to: [f64; 3]) -> bool {
    // Getting onto a stationary sled can span several blocks. Only the first
    // arrival at its server-known seat starts there. Check any remaining motion.
    if driver.ticks >= 20 {
        driver.boarding_seat = None;
    } else if let Some(seat) = driver.boarding_seat
        && distance(to, seat) <= 0.45
    {
        driver.boarding_seat = None;
        driver.guard.moved_by_server(seat, now());
    }
    let from = driver.guard.pos;
    let terrain = Patch::read(&Ground::new(host, level, from), from, tuning::blocks::REACH);
    match driver.guard.plausible(to, now(), 0.0, &terrain) {
        Ok(()) => true,
        Err(why) => {
            eprintln!("{MOD_ID}: refused a ride from {from:?} to {to:?}: {why:?}");
            false
        }
    }
}

/// Step height and bursty updates can exceed the normal walking limits. The ride guard checks each move.
pub fn vouched(event: &PlayerMoveCheckEvent<'_>) -> Flow {
    let ours = match event.reason {
        MoveFail::TooQuickly => state().drivers.contains_key(&event.player),
        MoveFail::Wrongly => state().drivers.contains_key(&event.player),
        _ => false,
    };
    if ours { Flow::Cancel } else { Flow::Continue }
}

/// Takes somebody off whatever they drive.
pub fn get_off(host: &mut dyn ServerHost, uuid: u128) {
    let Some(driver) = remove_driver(host, uuid) else {
        return;
    };
    let _ = DRIVING.set(host, Holder::Player(uuid), None);
    let vehicle = driver.guard.vehicle;
    let feet = driver.guard.pos;
    let flies = driver.guard.flight.is_some();
    let slow = driver.speed.abs() < STEP_OFF && !flies;
    let mut ride = Ride::new(
        vehicle,
        driver.driving.saddle(),
        team::middle(vehicle, feet, driver.heading),
        driver.heading,
    );
    ride.pace = driver.driving.pace();
    ride.loose = !slow;
    ride.airborne = flies;
    ride.vel = [
        driver.heading.sin() * driver.speed,
        0.0,
        driver.heading.cos() * driver.speed,
    ];
    {
        let mut state = state();
        let coast = Coast::new(driver.mount, driver.level, ride);
        state.coasting.push(Coast {
            brake: slow || vehicle.alive(),
            ..coast
        });
    }
    resized(driver.level, driver.entities().chain([driver.body]), false);
    let Some(entity) = host.player(uuid).map(PlayerRef::entity) else {
        return;
    };
    if slow
        && entity.level(host) == Some(driver.level)
        && entity.is_alive(host) == Some(true)
        && let Some(at) = parked::beside(host, driver.level, feet, driver.heading)
    {
        entity.teleport_to(host, at, None);
    }
}

/// Belongs to `level_tick_post`.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    saddles::tick(host, level);
    let drivers: Vec<u128> = state()
        .drivers
        .iter()
        .filter(|(_, d)| d.level == level)
        .map(|(&uuid, _)| uuid)
        .collect();
    for uuid in drivers {
        drive(host, level, uuid);
    }
    parked::tick(host, level);
    let (here, elsewhere) = std::mem::take(&mut state().coasting)
        .into_iter()
        .partition(|c| c.level == level);
    state().coasting = elsewhere;
    for coast in here {
        if let Some(coast) = slide(host, level, coast) {
            state().coasting.push(coast);
        }
    }
    ask_sizes(host, level);
}

/// One tick of a ride nobody drives. `None`: it stands now, or is gone.
fn slide(host: &mut dyn ServerHost, level: LevelRef, mut coast: Coast) -> Option<Coast> {
    let mount = host.entity(coast.mount)?;
    let ride = &mut coast.ride;
    let terrain = Patch::read(&Ground::new(host, level, ride.pos), ride.pos, ride.reach());
    if !terrain.known(ride.pos[0], ride.pos[2]) {
        return Some(coast);
    }
    let pulled = coast.pulled.take();
    if let Some(([x, z], speed)) = pulled {
        let way = [x - ride.pos[0], z - ride.pos[2]];
        let far = way[0].hypot(way[1]).max(0.1);
        let turn = (way[0].atan2(way[1]) - ride.heading + PI).rem_euclid(2.0 * PI) - PI;
        ride.heading += turn.clamp(-TOWED_TURN, TOWED_TURN);
        (ride.vel[0], ride.vel[2]) = (way[0] / far * speed, way[1] / far * speed);
        (ride.loose, ride.homeward) = (false, false);
    }
    let input = RideInput {
        brake: coast.brake && pulled.is_none() && !ride.homeward,
        ..RideInput::default()
    };
    let events = ride.step(&input, &terrain, coast.home.as_ref().map(|t| t as _));
    let moves = pulled.is_some() || ride.homeward || ride.speed() > 0.2 || ride.airborne;
    let mut at = team::back(ride.vehicle, ride.pos, ride.heading);
    // what comes to rest stands on the blocks, not on the smooth slope above or under them
    if !moves && terrain.known(at[0], at[2]) {
        at[1] = terrain.floor(at[0], at[2]);
    }
    let surface = terrain.surface(ride.pos[0], ride.pos[2]);
    let told = Telemetry::of(mount.id(), ride, surface, ride.homeward, &events)
        .loose(ride.vehicle, !moves);
    place(host, mount, at, ride.heading);
    if let Some(down) = TO_CLIENT.get() {
        let _ = down.send_tracking_entity(host, mount, &told);
    }
    shove(
        host,
        level,
        at,
        ride.heading,
        ride.forward_speed(),
        &[mount.id()],
    );
    moves.then_some(coast)
}

/// Puts a ride's entity down, and the animals in front of it.
fn place(host: &mut dyn ServerHost, mount: EntityRef, at: [f64; 3], heading: f64) {
    mount.teleport_to(host, at, Some([game_yaw(heading), 0.0]));
    team::place(host, mount, at, heading);
}

/// Animals and monsters go out of the way of whatever comes fast.
fn shove(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    heading: f64,
    speed: f64,
    spared: &[u32],
) {
    if speed.abs() < SHOVE {
        return;
    }
    let (sin, cos) = heading.sin_cos();
    let ahead = speed.signum() * 0.8;
    let [x, y, z] = [at[0] + sin * ahead, at[1], at[2] + cos * ahead];
    let force = (speed.abs() / 25.0).min(0.5);
    for other in level
        .entities_in(
            host,
            [x - 0.9, y - 0.2, z - 0.9],
            [x + 0.9, y + 1.4, z + 0.9],
        )
        .unwrap_or_default()
    {
        let id = other.id();
        if spared.contains(&id)
            || host.mob(other).is_none()
            || holds(id)
            || other.vehicle(host).is_some()
        {
            continue;
        }
        let Some(from) = other.position(host) else {
            continue;
        };
        let left = (from[0] - at[0]) * cos - (from[2] - at[2]) * sin;
        let (side, on) = (force.copysign(left), force * 0.5 * speed.signum());
        other.push(host, [sin * on + cos * side, 0.12, cos * on - sin * side]);
    }
}

/// Somebody got on or off, so these have another size now: a rider sits high, and the driver can look over the mount.
pub(super) fn resized(level: LevelRef, entities: impl IntoIterator<Item = u32>, ridden: bool) {
    let mut state = state();
    for entity in entities {
        state.resized.retain(|r| r.entity != entity);
        state.resized.push(Resized {
            entity,
            level,
            ridden,
            ticks: 0,
        });
    }
}

/// The engine asks for a size again only when the entity's scale changes, however little.
fn ask_sizes(host: &mut dyn ServerHost, level: LevelRef) {
    let mut asked = Vec::new();
    state().resized.retain_mut(|r| {
        if r.level != level {
            return true;
        }
        r.ticks += 1;
        let last = r.ticks >= ASKS[2];
        if ASKS.contains(&r.ticks) {
            let by = if last && !r.ridden {
                0.0
            } else {
                f64::from(r.ticks) * 1e-5
            };
            asked.push((r.entity, by));
        }
        !last
    });
    let Ok(id) = Identifier::parse(&format!("{MOD_ID}:ridden")) else {
        return;
    };
    for (entity, by) in asked {
        let Some(living) = host.entity(entity).map(LivingRef::new) else {
            continue;
        };
        if by == 0.0 {
            living.remove_attribute_modifier(host, "minecraft:scale", &id);
        } else {
            let modifier =
                AttributeModifier::new(id.clone(), by, AttributeOperation::AddMultipliedTotal);
            living.replace_attribute_modifier(
                host,
                "minecraft:scale",
                modifier,
                ModifierLifetime::Transient,
            );
        }
    }
}

fn drive(host: &mut dyn ServerHost, level: LevelRef, uuid: u128) {
    let Some(player) = host.player(uuid) else {
        return get_off(host, uuid);
    };
    let entity = player.entity();
    let (mount, ticks, team) = {
        let mut state = state();
        let Some(driver) = state.drivers.get_mut(&uuid) else {
            return;
        };
        driver.ticks += 1;
        (
            driver.mount,
            driver.ticks,
            driver.entities().collect::<Vec<_>>(),
        )
    };
    let stays = entity.level(host) == Some(level)
        && entity.is_alive(host) == Some(true)
        && entity.is_shift_key_down(host) != Some(true)
        && entity.vehicle(host).is_none()
        && player.is_spectator(host) != Some(true)
        && LivingRef::new(entity).is_sleeping(host) != Some(true);
    let mount = host
        .entity(mount)
        .filter(|mount| mount.is_alive(host) == Some(true));
    let (Some(mount), true, Some(feet)) = (mount, stays, entity.position(host)) else {
        return get_off(host, uuid);
    };
    if ticks % 10 == 0 {
        if team.iter().any(|&animal| {
            host.entity(animal)
                .is_none_or(|a| a.is_alive(host) != Some(true))
        }) {
            get_off(host, uuid);
            team::tidy(host, level, mount);
            return;
        }
        let burns = mount.is_in_lava(host) == Some(true) || entity.is_in_lava(host) == Some(true);
        if burns && parked::is_sled_entity(host, mount) {
            return parked::burn(host, level, mount);
        }
    }
    for id in deeds(uuid, feet) {
        earn(host, player, id);
    }
    // a single player's own moves may reach no `player_move`: then they are read here
    let owner = player.is_singleplayer_owner(host);
    let (back, heading, speed, strikes, settled, boarding) = {
        let mut state = state();
        let Some(driver) = state.drivers.get_mut(&uuid) else {
            return;
        };
        let back = (owner && !driver.heard && !check(host, level, driver, feet))
            .then_some(driver.guard.pos);
        if let Some(back) = back {
            driver.guard.moved_by_server(back, now());
        }
        driver.settled = if driver.guard.flight.is_none() {
            driver.settled + 1
        } else {
            0
        };
        (
            back,
            driver.heading,
            driver.speed,
            driver.guard.should_dismount(),
            driver.settled,
            driver.boarding,
        )
    };
    if let Some(back) = back {
        entity.teleport_to(host, back, None);
    }
    if settled >= SETTLED {
        // rolling down a slope is no fall, however long the slope is
        entity.reset_fall_distance(host);
    }
    // The client takes its initial position from the mount. Moving it to the player before
    // the first driving report pulls the seat backwards during the mounting animation.
    if boarding && ticks < 20 && !strikes {
        return;
    }
    place(host, mount, back.unwrap_or(feet), heading);
    let spared: Vec<u32> = team.iter().copied().chain([entity.id()]).collect();
    shove(host, level, feet, heading, speed, &spared);
    if strikes {
        get_off(host, uuid);
    }
}

/// What a driver at `feet` has just done.
fn deeds(uuid: u128, feet: [f64; 3]) -> impl Iterator<Item = &'static str> {
    let mut state = state();
    let (mut descended, mut home) = (false, false);
    if let Some(driver) = state.drivers.get_mut(&uuid) {
        let vehicle = driver.guard.vehicle;
        driver.top = driver.top.max(feet[1]);
        if vehicle != Vehicle::Reindeer && driver.top - feet[1] >= DESCENT {
            driver.top = feet[1];
            descended = true;
        }
        if driver.homeward && distance(feet, driver.start) <= HOME {
            driver.homeward = false;
            home = vehicle == Vehicle::DogSled || vehicle == Vehicle::ReindeerSleigh;
        }
    }
    [
        descended.then_some("snowbound:sled"),
        home.then_some("snowbound:whistle"),
    ]
    .into_iter()
    .flatten()
}

/// A command moved a driver: the ride goes on from there. Belongs to `player_teleported`.
pub fn teleported(player: u128, to: [f64; 3]) {
    if let Some(driver) = state().drivers.get_mut(&player) {
        driver.boarding_seat = None;
        driver.guard.moved_by_server(to, now());
        driver.top = to[1];
        driver.homeward = false;
    }
}

/// A sled takes a little of a fall. Belongs to `living_fall`.
pub fn fall(event: &mut LivingFallEvent<'_>) {
    if state().drivers.values().any(|d| d.body == event.entity) {
        event.distance *= FALL_CUSHION;
    }
}
