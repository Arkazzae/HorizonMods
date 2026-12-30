//! The grappling hook in the game. The player's own client does the physics, like a ride; the server lets them hang in
//! the air, pulls what the hook caught and passes the rope on to the others, who only draw it.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use crate::MOD_ID;
use crate::ray_box;
use crate::server_activity::fallen;
use crate::{
    Body, Glimpse, Grapple, GrappleEvent, GrappleInput, Grip, Hook, News, Pace, Rope, Space,
    Strike, TICK, game_yaw, heading_of,
    tuning::{pace::LOST, rope_reach},
};
use mod_api::{
    ClientHost, ClipBlock, ClipFluid, EntityRef, Hand, Host, LevelRef, PayloadCodec, PayloadId,
    PayloadRegistrar, PlayerRef, ServerHost, SoundPlay, SoundSource, SubmitCustomGeometryEvent,
    Text, ToClient, ToServer,
};

use super::gear;
use super::ropes::{Drawn, State};

type Point = [f64; 3];

const EYES: f64 = 1.62;
/// Volume of a player's box, the unit of weight on a rope.
const PLAYER: f64 = 0.6 * 0.6 * 1.8;
/// How near the hook must be to a body for the server to believe it.
const NEAR_BODY: f64 = 2.5;
/// Fastest a hooked body is pulled, blocks a second.
const PULL: f64 = 16.0;
/// How far away others see the rope.
const SEEN: f64 = 128.0;
/// Radians the drum turns for a block of rope.
const DRUM: f64 = 4.0;

#[derive(PayloadCodec, Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    x: f32,
    y: f32,
    z: f32,
}

impl Spot {
    fn new(p: Point) -> Self {
        let [x, y, z] = p.map(|v| v as f32);
        Self { x, y, z }
    }

    fn point(self) -> Point {
        [self.x, self.y, self.z].map(f64::from)
    }
}

/// What the client says while the hook is out, see [`Pace`], and the others get to draw.
#[derive(PayloadCodec, Clone, Debug, Default, PartialEq)]
pub struct Told {
    /// The player's entity, filled in by the server.
    who: i32,
    /// A delayed update must never reattach a severed line.
    cast: i32,
    state: u8,
    chain: bool,
    /// The launcher hangs on the belt while the hands hold something else, filled in by the server.
    belt: bool,
    /// Rope that is out, in blocks.
    out: f32,
    /// The entity the hook sits in, 0 for none, and how fast it is pulled, blocks a second.
    body: i32,
    pull: f32,
    /// The hook, then the corners the rope lies on.
    pins: Vec<Spot>,
}

/// A player who is pulled by somebody's hook: only their own client can move them.
#[derive(PayloadCodec, Clone, Copy, Debug, Default)]
pub struct Pulled {
    by: i32,
    way: Spot,
}

impl Told {
    /// What is new since the last message.
    fn news(&self, said: Option<&Self>) -> News {
        let Some(said) = said else {
            return News::Turned;
        };
        let kind = |t: &Self| (t.state, t.chain, t.belt, t.body, t.pull > 0.0);
        if kind(self) != kind(said) {
            return News::Turned;
        }
        let far = |a: &Spot, b: &Spot| distance(a.point(), b.point()) > 0.02;
        let moved = (self.out - said.out).abs() > 0.02
            || (self.pull - said.pull).abs() > 0.1
            || self.pins.len() != said.pins.len()
            || self.pins.iter().zip(&said.pins).any(|(a, b)| far(a, b));
        if moved { News::Moved } else { News::Same }
    }
}

static TO_SERVER: OnceLock<ToServer<Told>> = OnceLock::new();
static TO_CLIENT: OnceLock<ToClient<Told>> = OnceLock::new();
static PULLED: OnceLock<ToClient<Pulled>> = OnceLock::new();

pub(super) fn register(view: &mut PayloadRegistrar<'_>) {
    let up = view.play_to_server_typed::<Told>(PayloadId(format!("{MOD_ID}:rope")), |told, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        server_told(host, player, told);
        Ok(())
    });
    let down =
        view.play_to_client_typed::<Told>(PayloadId(format!("{MOD_ID}:rope_seen")), |told, _| {
            if told.state == State::Stowed as u8 {
                let mut mine = lock(&MINE);
                if let Some(m) = mine
                    .as_mut()
                    .filter(|m| m.who == told.who && m.cast == told.cast)
                {
                    let stop = m.grapple.carrying;
                    *m = Mine {
                        stop,
                        ..Mine::default()
                    };
                }
            }
            if told.pull <= 0. {
                lock(&PULL_ME).take_if(|p| p.by == told.who);
            }
            lock(&HEARD).push(told);
            Ok(())
        });
    let pulled = view.play_to_client_typed::<Pulled>(
        PayloadId(format!("{MOD_ID}:rope_pull")),
        |pulled, _| {
            *lock(&PULL_ME) = Some(pulled);
            Ok(())
        },
    );
    let _ = TO_SERVER.set(up);
    let _ = TO_CLIENT.set(down);
    let _ = PULLED.set(pulled);
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn rope_of(item: &str) -> Option<Rope> {
    match item {
        "grappling_hook" => Some(Rope::Vine),
        "chain_grappling_hook" => Some(Rope::Chain),
        _ => None,
    }
}

fn launcher_id(rope: Rope) -> &'static str {
    match rope {
        Rope::Vine => "grappling_hook",
        Rope::Chain => "chain_grappling_hook",
    }
}

fn kind(host: &dyn Host, entity: EntityRef) -> String {
    entity
        .kind(host)
        .map(|k| k.id(host).to_string())
        .unwrap_or_default()
}

/// The middle of a body and its weight in players, if a hook holds in it.
fn catch(host: &dyn Host, entity: EntityRef) -> Option<([Point; 2], f64)> {
    if entity.is_alive(host) != Some(true) || entity.spectator(host) == Some(true) {
        return None;
    }
    let kind = kind(host, entity);
    let loose = matches!(
        kind.as_str(),
        "minecraft:item" | "minecraft:minecart" | "minecraft:tnt"
    ) || kind.ends_with("_boat")
        || kind.ends_with("_raft");
    if !loose && !crate::lives(host, entity) {
        return None;
    }
    let [low, high] = entity.bounding_box(host)?;
    Some(([low, high], weight(&kind, low, high)))
}

fn weight(kind: &str, low: Point, high: Point) -> f64 {
    match kind {
        // Crouching, swimming and pose changes must not change who gets pulled.
        "minecraft:player" => 1.,
        "minecraft:warden" => 4.,
        _ => (0..3).map(|i| high[i] - low[i]).product::<f64>() / PLAYER,
    }
}

fn middle([low, high]: [Point; 2]) -> Point {
    std::array::from_fn(|i| (low[i] + high[i]) / 2.0)
}

pub fn distance(a: Point, b: Point) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

// --- the server ---

/// Players who were told how the hook works since the world was opened.
static TAUGHT: Mutex<Vec<u128>> = Mutex::new(Vec::new());

/// A hook that holds, by its player.
struct Held {
    told: Told,
    level: LevelRef,
    /// Ticks since the client spoke of it.
    quiet: u32,
}

static HELD: Mutex<BTreeMap<u128, Held>> = Mutex::new(BTreeMap::new());

static CUT: Mutex<BTreeMap<u128, i32>> = Mutex::new(BTreeMap::new());

fn sever(host: &mut dyn ServerHost, uuid: u128) {
    let Some(held) = lock(&HELD).remove(&uuid) else {
        return;
    };
    let Told { who, cast, .. } = held.told;
    lock(&CUT).insert(uuid, cast);
    if let Some(down) = TO_CLIENT.get() {
        // The two ends may now be in different dimensions, far outside SEEN.
        let _ = down.send_to_all(
            host,
            &Told {
                who,
                cast,
                ..Default::default()
            },
        );
    }
}

pub fn relocated(host: &mut dyn ServerHost, entity: u32) {
    let affected: Vec<_> = lock(&HELD)
        .iter()
        .filter_map(|(&uuid, held)| {
            (held.told.who as u32 == entity
                || (held.told.body != 0 && held.told.body as u32 == entity))
                .then_some(uuid)
        })
        .collect();
    for uuid in affected {
        sever(host, uuid);
    }
}

pub fn teleported(host: &mut dyn ServerHost, uuid: u128) {
    if let Some(p) = host.player(uuid) {
        relocated(host, p.entity().id());
    }
    sever(host, uuid);
}

pub(super) fn closed() {
    lock(&TAUGHT).clear();
    lock(&HELD).clear();
    lock(&CUT).clear();
}

fn server_told(host: &mut dyn ServerHost, player: PlayerRef, mut told: Told) {
    let entity = player.entity();
    let (Some(at), Some(level)) = (entity.position(host), entity.level(host)) else {
        return;
    };
    if lock(&CUT).get(&player.uuid()) == Some(&told.cast) {
        return;
    }
    let cast = told.cast;
    let item = gear::held(host, player, Hand::Main).unwrap_or_default();
    told.belt = rope_of(&item).is_none();
    let kind = if told.chain { Rope::Chain } else { Rope::Vine };
    let rope = (rope_of(&item) == Some(kind)
        || crate::slot_of(host, player, launcher_id(kind)).is_some())
    .then_some(kind);
    if rope.is_none()
        || fallen(host, player.uuid())
        || told.pins.len() > 40
        || !told.out.is_finite()
        || !told.pull.is_finite()
        || told
            .pins
            .iter()
            .any(|p| !p.point().iter().all(|v| v.is_finite()) || distance(p.point(), at) > 50.)
    {
        told = Told::default();
    }
    let holds = told.state == State::Holding as u8
        && rope.is_some_and(|rope| server_holds(host, level, player, at, rope, &told));
    if told.state == State::Holding as u8 && !holds {
        // A missing anchor also ends the owner's prediction.
        if lock(&HELD)
            .get(&player.uuid())
            .is_some_and(|h| h.told.cast == cast)
        {
            sever(host, player.uuid());
            return;
        }
        told = Told::default();
    }
    told.who = entity.id() as i32;
    if holds || told.state == State::Flying as u8 {
        lock(&HELD).insert(
            player.uuid(),
            Held {
                told: told.clone(),
                level,
                quiet: 0,
            },
        );
    } else {
        lock(&HELD).remove(&player.uuid());
    }
    if let Some(down) = TO_CLIENT.get() {
        let _ = down.send_near(host, level, at, SEEN, Some(player), &told);
    }
}

/// Whether a player's hook holds in a block.
pub fn hangs(uuid: u128) -> bool {
    lock(&HELD)
        .get(&uuid)
        .is_some_and(|h| h.told.state == State::Holding as u8 && h.told.body == 0)
}

/// Lets players hang on what they last told of and pulls the bodies on their hooks: every tick, however often the
/// clients speak.
pub(super) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let ids: Vec<u128> = lock(&HELD).keys().copied().collect();
    for uuid in ids {
        let Some(player) = host.player(uuid) else {
            sever(host, uuid);
            continue;
        };
        let entity = player.entity();
        if entity.level(host) != Some(level) {
            continue;
        }
        let told = lock(&HELD).get_mut(&uuid).and_then(|held| {
            held.quiet += 1;
            (held.level == level && held.quiet <= LOST).then(|| held.told.clone())
        });
        let Some(told) =
            told.filter(|_| !fallen(host, uuid) && entity.is_alive(host) == Some(true))
        else {
            sever(host, uuid);
            continue;
        };
        if told.state != State::Holding as u8 {
            continue;
        }
        let Some(at) = entity.position(host) else {
            continue;
        };
        let rope = if told.chain { Rope::Chain } else { Rope::Vine };
        if !server_holds(host, level, player, at, rope, &told) {
            sever(host, uuid);
            continue;
        }
        if told.body != 0 {
            let Some(body) = host.entity(told.body as u32) else {
                continue;
            };
            let Some((bounds, weight)) = catch(host, body) else {
                continue;
            };
            // Recheck authority here. A heavy mob keeps its own motion even if
            // the client asks for a tug. A pulled mob cannot support the shooter.
            if crate::towable(weight) {
                if told.pull > 0. {
                    let towards = told
                        .pins
                        .get(1)
                        .map_or([at[0], at[1] + 0.9, at[2]], |p| p.point());
                    pull(
                        host,
                        told.who,
                        body,
                        middle(bounds),
                        towards,
                        f64::from(told.pull).min(PULL),
                    );
                }
                continue;
            }
        }
        player.hold_up(host);
    }
}

/// False when nothing holds the hook there.
fn server_holds(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    at: Point,
    rope: Rope,
    told: &Told,
) -> bool {
    let Some(hook) = told
        .pins
        .first()
        .map(|p| p.point())
        .filter(|p| p.iter().all(|v| v.is_finite()))
    else {
        return false;
    };
    if distance(hook, at) > rope_reach(rope) + 6.0 {
        return false;
    }
    if told.body == 0 {
        if !gear::near_block(host, level, hook) {
            return false;
        }
    } else {
        let Some(body) = host
            .entity(told.body as u32)
            .filter(|b| b.level(host) == Some(level))
        else {
            return false;
        };
        let Some((bounds, _)) = catch(host, body) else {
            return false;
        };
        let away: f64 = (0..3)
            .map(|i| {
                (bounds[0][i] - hook[i])
                    .max(hook[i] - bounds[1][i])
                    .max(0.0)
                    .powi(2)
            })
            .sum();
        // A moving body can already be ahead of the last pin by one
        // round-trip and the client's interpolation interval. Only allow
        // this margin after the initial catch has passed the strict check.
        let reeling = lock(&HELD).get(&player.uuid()).is_some_and(|h| {
            h.told.cast == told.cast && h.told.body == told.body && h.told.pull > 0.
        });
        let margin = if reeling { PULL * 4. * TICK } else { 0. };
        if body.id() == player.entity().id() || away.sqrt() > NEAR_BODY + margin {
            return false;
        }
    }
    if !lock(&TAUGHT).contains(&player.uuid()) {
        lock(&TAUGHT).push(player.uuid());
        let _ = player.action_bar(
            host,
            Text::translate(format!("message.{MOD_ID}.hook.hint"), Vec::new()),
        );
    }
    true
}

fn pull(
    host: &mut dyn ServerHost,
    by: i32,
    body: EntityRef,
    from: Point,
    towards: Point,
    speed: f64,
) {
    let long = distance(from, towards);
    if long < 0.8 {
        return;
    }
    let mut way: Point = std::array::from_fn(|i| (towards[i] - from[i]) / long * speed * TICK);
    if body.on_ground(host) == Some(true) {
        // off the ground, or it would only scrape along
        way[1] += 0.12;
    }
    let puller = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity() == body);
    match (puller, PULLED.get()) {
        (Some(player), Some(down)) => {
            let _ = down.send(
                host,
                player,
                &Pulled {
                    by,
                    way: Spot::new(way),
                },
            );
        }
        (Some(_), None) => {}
        (None, _) => {
            body.set_velocity(host, way);
            body.reset_fall_distance(host);
        }
    }
}

// --- the client ---

/// The hook of this client's own player.
#[derive(Default)]
struct Mine {
    who: i32,
    cast: i32,
    grapple: Grapple,
    /// The body it sits in.
    body: Option<EntityRef>,
    drawn: Drawn,
    /// The drum's angle in radians, now and a tick ago.
    spin: [f64; 2],
    /// Ticks since the shot.
    fired: u32,
    /// Velocity we asked vanilla to move by. Reconcile after ordinary collisions.
    wanted: Option<Point>,
    /// End of the last vanilla move. Any following jump is external to travel.
    end: Option<Point>,
    /// A cut can arrive between travel and the next tick.
    stop: bool,
    pulled: bool,
    /// The launcher hangs on the belt: the hands hold something else.
    belt: bool,
    last: Option<Point>,
    /// What the server was told last, and when it is time for more.
    said: Option<Told>,
    pace: Pace,
}

#[derive(Default)]
struct Keys {
    /// The use key was let go since it was last acted on.
    armed: bool,
    /// Clicks that wait for the next tick: shoot and let go.
    shoot: bool,
    release: bool,
    jumped: bool,
}

static MINE: Mutex<Option<Mine>> = Mutex::new(None);
static KEYS: Mutex<Keys> = Mutex::new(Keys {
    armed: true,
    shoot: false,
    release: false,
    jumped: false,
});
static HEARD: Mutex<Vec<Told>> = Mutex::new(Vec::new());
static NEXT_CAST: AtomicI32 = AtomicI32::new(1);
static PULL_ME: Mutex<Option<Pulled>> = Mutex::new(None);
/// The ropes of others by their entity.
static OTHERS: Mutex<Option<HashMap<u32, Other>>> = Mutex::new(None);

#[derive(Default)]
struct Other {
    drawn: Drawn,
    /// The last word, the ticks since then, and where the hook is meanwhile.
    told: Told,
    quiet: u32,
    hook: Glimpse,
}

/// What the player's hands and view need to know.
#[derive(Clone, Copy, Debug, Default)]
pub struct Launcher {
    /// The hook is out.
    pub out: bool,
    pub holds: bool,
    /// Ticks since the shot.
    pub fired: u32,
    /// The drum's angle, now and a tick ago.
    pub spin: [f64; 2],
    /// 1 when the player just hangs.
    pub load: f64,
}

pub fn launcher() -> Launcher {
    let mine = lock(&MINE);
    let Some(mine) = mine.as_ref() else {
        return Launcher::default();
    };
    Launcher {
        out: mine.grapple.hook != Hook::Stowed,
        holds: matches!(mine.grapple.hook, Hook::Holding(_)),
        fired: mine.fired,
        spin: mine.spin,
        load: mine.grapple.load,
    }
}

/// A push from outside while hanging, in blocks a second. False when the rope doesn't carry the player.
pub fn push(by: Point) -> bool {
    let mut mine = lock(&MINE);
    let Some(mine) = mine.as_mut().filter(|m| m.grapple.carrying) else {
        return false;
    };
    mine.grapple.push(by);
    true
}

/// Use fires once per press. Holding the key then winds the rope.
pub(super) fn used(item: &str) {
    let mut keys = lock(&KEYS);
    if rope_of(item).is_some() && keys.armed {
        (keys.armed, keys.shoot) = (false, true);
    }
}

/// The attack key opens the hook. True when it did, and the click is taken.
pub fn attacked() -> bool {
    let holds = lock(&MINE)
        .as_ref()
        .is_some_and(|m| m.grapple.hook != Hook::Stowed);
    if holds {
        lock(&KEYS).release = true;
    }
    holds
}

struct World<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
    me: EntityRef,
}

impl Space for World<'_> {
    fn clip(&self, from: Point, to: Point) -> Option<Point> {
        let hit = self
            .level
            .clip(self.host, from, to, ClipBlock::Collider, ClipFluid::None)?;
        // an anchor lies on its block: the last hair doesn't count
        (!hit.miss && distance(hit.location, to) > 0.03).then_some(hit.location)
    }

    fn strike(&self, from: Point, to: Point) -> Option<Strike> {
        let wall = self
            .level
            .clip(self.host, from, to, ClipBlock::Collider, ClipFluid::None)
            .filter(|hit| !hit.miss);
        let far = distance(from, wall.as_ref().map_or(to, |hit| hit.location));
        let way: Point = std::array::from_fn(|i| (to[i] - from[i]) / distance(from, to).max(1e-9));
        let low = std::array::from_fn(|i| from[i].min(to[i]) - 3.0);
        let high = std::array::from_fn(|i| from[i].max(to[i]) + 3.0);
        let mut best: Option<(f64, EntityRef, f64)> = None;
        for entity in self
            .level
            .entities_in(self.host, low, high)
            .unwrap_or_default()
        {
            if entity.id() == self.me.id() || entity.is_passenger(self.host) == Some(true) {
                continue;
            }
            let Some(([low, high], weight)) = catch(self.host, entity) else {
                continue;
            };
            // small things are easier to hook than to hit
            let hit = ray_box(from, way, low.map(|v| v - 0.25), high.map(|v| v + 0.25));
            if let Some(hit) = hit.filter(|hit| *hit <= far && best.is_none_or(|(b, ..)| *hit < b))
            {
                best = Some((hit, entity, weight));
            }
        }
        if let Some((hit, entity, weight)) = best {
            let at = std::array::from_fn(|i| from[i] + way[i] * hit);
            return Some(Strike {
                at,
                grip: Grip::Body {
                    id: entity.id(),
                    weight,
                },
                holds: true,
            });
        }
        wall.map(|hit| Strike {
            at: hit.location,
            grip: Grip::Block,
            holds: !hit.world_border,
        })
    }
}

fn sound(host: &dyn ClientHost, id: &str, at: Point, volume: f32, pitch: f32) {
    let play = SoundPlay::at(id, SoundSource::Players, at)
        .with_volume(volume)
        .with_pitch(pitch);
    host.play_local_sound(&play, 0);
}

/// What a hook sounds like when its state changes, the own one and the others'.
pub(super) fn heard(host: &dyn ClientHost, before: State, now: State, at: Point, chain: bool) {
    if before == now {
        return;
    }
    let pitch = if chain { 0.85 } else { 1.0 };
    match (before, now) {
        (State::Stowed | State::Returning, State::Flying) => {
            sound(host, &format!("{MOD_ID}:hook.fly"), at, 0.9, pitch)
        }
        (State::Flying, State::Holding) => {
            sound(host, &format!("{MOD_ID}:hook.bite"), at, 1.0, pitch)
        }
        (State::Holding, _) => sound(host, "minecraft:item.lead.break", at, 0.8, 0.8 * pitch),
        (State::Returning, State::Stowed) => {
            sound(host, "minecraft:item.crossbow.loading_end", at, 0.35, 1.5)
        }
        _ => {}
    }
}

/// Whether the own player still has the launcher of this rope.
fn carries(host: &dyn ClientHost, rope: Rope) -> bool {
    let wanted = format!("{MOD_ID}:{}", launcher_id(rope));
    host.local_inventory().is_some_and(|all| {
        all.iter()
            .flatten()
            .any(|s| s.item().id(host).to_string() == wanted)
    })
}

pub(super) fn carry(host: &mut dyn ClientHost, player: PlayerRef) {
    if let Some(rate) = wind(host, player)
        && let Some(at) = player.entity().position(host)
    {
        if crate::now(host) % 8 == 0 {
            sound(host, "toysandgadgets:hook.winch", at, 0.3, 0.9 + 0.3 * rate)
        }
    }
}
pub fn reset() {
    lock(&MINE).take();
    lock(&OTHERS).take();
    lock(&HEARD).clear();
    lock(&PULL_ME).take();
    *lock(&KEYS) = Keys {
        armed: true,
        shoot: false,
        release: false,
        jumped: false,
    };
}
/// How fast the winch turns under load, 1 at full speed, or `None` while it doesn't.
fn wind(host: &mut dyn ClientHost, player: PlayerRef) -> Option<f32> {
    let entity = player.entity();
    let (Some(at), Some(level), Some(turn)) = (
        entity.position(host),
        entity.level(host),
        entity.rotation(host),
    ) else {
        return None;
    };
    let mut mine = lock(&MINE).take().unwrap_or_default();
    let relocated = mine.end.is_some_and(|end| distance(end, at) > 0.05);
    if mine.stop || (relocated && (mine.grapple.carrying || mine.pulled)) {
        // A same-level teleport can preserve the previous tick's velocity.
        host.set_local_player_velocity([0.; 3]);
    }
    if relocated || mine.stop {
        // Includes short teleports and predicted crystal travel, before the
        // server notification arrives. Drop the whole history, including input.
        if mine.grapple.hook != Hook::Stowed {
            mine.grapple.stow();
            tell(host, &mut mine);
        }
        lock(&PULL_ME).take();
        *lock(&KEYS) = Keys::default();
        mine = Mine::default();
    }
    mine.who = entity.id() as i32;
    let pulled = lock(&PULL_ME).take();
    mine.pulled = pulled.is_some();
    if let Some(pull) = pulled {
        host.set_local_player_velocity(pull.way.point());
    }
    let down = fallen(host, player.uuid());
    let pressed = |name: &str| {
        host.mapping(name)
            .ok()
            .flatten()
            .is_some_and(|key| key.down)
    };
    let (using, sneak, jump) = (
        pressed("key.use"),
        pressed("key.sneak"),
        pressed("key.jump"),
    );
    let (shoot, release, hop) = {
        let mut keys = lock(&KEYS);
        keys.armed |= !using;
        let hop = jump && !keys.jumped;
        keys.jumped = jump;
        (
            std::mem::take(&mut keys.shoot),
            std::mem::take(&mut keys.release),
            hop,
        )
    };
    let axis = |name: &str| f64::from(u8::from(pressed(name)));
    let (ahead, side) = (
        axis("key.forward") - axis("key.back"),
        axis("key.left") - axis("key.right"),
    );
    let item = gear::held(host, player, Hand::Main).unwrap_or_default();
    let vel = mine.last.replace(at).map_or([0.0; 3], |last| {
        std::array::from_fn(|i| (at[i] - last[i]) / TICK)
    });
    // Somebody who lies there lets go of the rope, as a rider does.
    let away =
        entity.is_passenger(host) == Some(true) || down || entity.is_alive(host) != Some(true);
    // a rope that holds stays on the belt, so the hands are free; it must be let go of to fly
    let on_belt = matches!(mine.grapple.hook, Hook::Holding(_))
        && item != "glider"
        && carries(host, mine.grapple.rope);
    let in_hand = rope_of(&item);
    let Some(rope) = in_hand
        .or(on_belt.then_some(mine.grapple.rope))
        .filter(|_| !away)
    else {
        if mine.grapple.hook != Hook::Stowed {
            if mine.grapple.carrying && !away {
                host.set_local_player_velocity(mine.grapple.vel.map(|v| v * TICK));
            }
            mine.grapple.stow();
            tell(host, &mut mine);
        }
        *lock(&MINE) = Some(Mine {
            last: mine.last,
            pulled: mine.pulled,
            ..Mine::default()
        });
        return None;
    };
    mine.belt = in_hand.is_none();
    if mine.grapple.rope != rope {
        if mine.grapple.hook != Hook::Stowed {
            mine.grapple.stow();
            tell(host, &mut mine);
        }
        mine.drawn = Drawn::new(rope == Rope::Chain);
        mine.grapple = Grapple::new(rope);
    }
    let heading = heading_of(turn[0]);
    let pitch = f64::from(turn[1]).to_radians();
    let eyes = [at[0], at[1] + EYES, at[2]];
    let was = State::of(&mine.grapple.hook);
    mine.fired = mine.fired.saturating_add(1);
    if shoot {
        let look = [
            heading.sin() * pitch.cos(),
            -pitch.sin(),
            heading.cos() * pitch.cos(),
        ];
        if mine.grapple.fire(eyes, look, vel) {
            mine.cast = NEXT_CAST.fetch_add(1, Ordering::Relaxed);
            (mine.fired, mine.body) = (0, None);
            mine.drawn = Drawn::new(rope == Rope::Chain);
        }
    }
    if let Hook::Holding(Grip::Body { .. }) = mine.grapple.hook {
        if let Some(body) = mine.body.filter(|b| b.level(host) == Some(level))
            && let Some((bounds, _)) = catch(host, body)
        {
            mine.grapple.move_anchor(middle(bounds));
        } else {
            mine.grapple.stow();
        }
    }

    let input = GrappleInput {
        reel: match () {
            () if sneak => -1.0,
            () if using && !mine.belt => 1.0,
            () => 0.0,
        },
        swing: [
            ahead * heading.sin() + side * heading.cos(),
            ahead * heading.cos() - side * heading.sin(),
        ],
        hop: hop && mine.grapple.carrying,
        release,
    };
    let ground = host.local_is_on_ground();
    let body = Body {
        pos: at,
        vel,
        on_ground: ground,
    };
    let out = mine.grapple.out;
    let step = mine.grapple.step(
        &body,
        &input,
        &World {
            host,
            level,
            me: entity,
        },
    );
    // One ordinary travel step supplies collision resolution and both render
    // interpolation endpoints. Moving before vanilla used to skip an endpoint.
    mine.wanted = step.carry;
    if let Some(wanted) = step.carry {
        host.set_local_player_velocity(wanted);
        host.reset_local_fall_distance();
    }
    if let Some(fling) = step.fling {
        host.set_local_player_velocity(fling.map(|v| v * TICK));
    }
    if let Some(GrappleEvent::Caught {
        grip: Grip::Body { id, .. },
        ..
    }) = step.event
    {
        mine.body = host.entity(id);
    }

    // the drum turns with the rope and rattles when it is wound under load
    mine.spin[0] = mine.spin[1];
    mine.spin[1] += (out - mine.grapple.out) * DRUM;
    let wound =
        matches!(mine.grapple.hook, Hook::Holding(_)) && (mine.spin[1] - mine.spin[0]).abs() > 0.02;
    let winds = wound.then_some((mine.grapple.winch.abs() / 12.0) as f32);
    if let Some(GrappleEvent::Slipped { at }) = step.event {
        sound(host, &format!("{MOD_ID}:hook.slip"), at, 0.9, 1.0);
    }
    let now = State::of(&mine.grapple.hook);
    heard(
        host,
        was,
        now,
        if now == State::Holding {
            mine.grapple.at().unwrap_or(at)
        } else {
            at
        },
        rope == Rope::Chain,
    );

    if now == State::Stowed && was != State::Stowed {
        mine.drawn = Drawn::new(rope == Rope::Chain);
        mine.body = None;
        tell(host, &mut mine);
    } else if now != State::Stowed {
        let mut path = mine.grapple.pins.clone();
        if path.is_empty() {
            path.extend(mine.grapple.at());
        }
        path.push(crate::hand(at));
        mine.drawn.step(host, level, now, &path, mine.grapple.out);
        if matches!(step.event, Some(GrappleEvent::Caught { .. })) {
            mine.drawn.pluck();
        }
        let pull = step.tug.map_or(0.0, |tug| tug.speed);
        tell_pull(host, &mut mine, pull);
    }
    *lock(&MINE) = Some(mine);
    winds
}

pub fn moved(host: &dyn ClientHost, player: PlayerRef) {
    let mut mine = lock(&MINE);
    let Some(mine) = mine.as_mut() else { return };
    mine.end = player.entity().position(host);
    if let (Some(wanted), Some(start), Some(end)) = (mine.wanted.take(), mine.last, mine.end) {
        mine.grapple.settle(wanted, crate::maths::sub(end, start));
    }
}

pub fn carrying() -> bool {
    lock(&MINE).as_ref().is_some_and(|m| m.grapple.carrying)
}

fn tell(host: &mut dyn ClientHost, mine: &mut Mine) {
    tell_pull(host, mine, 0.0);
}

/// Says how it stands with the hook, when it is time to.
fn tell_pull(host: &mut dyn ClientHost, mine: &mut Mine, pull: f64) {
    let grapple = &mine.grapple;
    let mut pins: Vec<Spot> = grapple.pins.iter().map(|p| Spot::new(*p)).collect();
    if pins.is_empty() {
        pins.extend(grapple.at().map(Spot::new));
    }
    let body = match grapple.hook {
        Hook::Holding(Grip::Body { id, .. }) => id as i32,
        _ => 0,
    };
    let told = Told {
        who: 0,
        cast: mine.cast,
        state: State::of(&grapple.hook) as u8,
        chain: grapple.rope == Rope::Chain,
        belt: mine.belt,
        out: grapple.out as f32,
        body,
        pull: pull as f32,
        pins,
    };
    if mine.pace.due(told.news(mine.said.as_ref()))
        && let Some(up) = TO_SERVER.get()
    {
        let _ = up.send(host, &told);
        mine.said = Some(told);
    }
}

/// The ropes of others. Belongs to `client_tick_post`.
pub(super) fn client_tick(host: &dyn ClientHost) {
    if host.local_player().is_none() {
        reset();
        return;
    }
    let told = std::mem::take(&mut *lock(&HEARD));
    let mut others = lock(&OTHERS);
    let others = others.get_or_insert_with(HashMap::new);
    let mut news: HashMap<u32, Told> = told.into_iter().map(|t| (t.who as u32, t)).collect();
    for who in news.keys() {
        others.entry(*who).or_default();
    }
    others.retain(
        |who,
         Other {
             drawn,
             told,
             quiet,
             hook,
         }| {
            let Some(entity) = host.entity(*who) else {
                return false;
            };
            let (Some(at), Some(level)) = (entity.position(host), entity.level(host)) else {
                return false;
            };
            if let Some(new) = news.remove(who) {
                let seen = new.pins.first().map(|p| p.point()).unwrap_or(at);
                let thrown = State::from(new.state) == State::Flying && told.who == 0;
                if thrown {
                    // it left the hand a tick ago
                    *hook = Glimpse::new([at[0], at[1] + 1.4, at[2]]);
                }
                if thrown || new.state == told.state {
                    hook.heard(seen);
                } else {
                    *hook = Glimpse::new(seen);
                }
                (*told, *quiet) = (new, 0);
            } else {
                hook.quiet();
                *quiet += 1;
                if *quiet >= LOST {
                    return false;
                }
            }
            let now = State::from(told.state);
            if now == State::Stowed {
                heard(host, drawn.state, now, at, told.chain);
                return false;
            }
            let mut path: Vec<Point> = told.pins.iter().map(|p| p.point()).collect();
            path.truncate(16);
            let hook = hook.now();
            let Some(end) = path.first_mut() else {
                return false;
            };
            *end = hook;
            if drawn.state == State::Stowed {
                *drawn = Drawn::new(told.chain);
            }
            heard(
                host,
                drawn.state,
                now,
                if now == State::Holding { hook } else { at },
                told.chain,
            );
            let caught = now == State::Holding && drawn.state != now;
            path.push(crate::hand(at));
            drawn.step(
                host,
                level,
                now,
                &path,
                f64::from(told.out).clamp(0.0, 64.0),
            );
            if caught {
                drawn.pluck();
            }
            true
        },
    );
}

/// Where the own rope leads from the hand.
pub fn leads_to() -> Option<Point> {
    lock(&MINE).as_ref()?.drawn.leads_to()
}

/// The same for somebody else.
pub fn points_at(player: u32) -> Option<Point> {
    let others = lock(&OTHERS);
    others.as_ref()?.get(&player)?.drawn.leads_to()
}

/// Where the player's end of a rope is.
fn tied_at(
    host: &dyn ClientHost,
    who: EntityRef,
    partial: f32,
    drawn: &Drawn,
    belt: bool,
) -> Point {
    if belt {
        return crate::hands::belt(host, who, partial);
    }
    crate::hands::mouth(host, who, partial, drawn.leads_to())
}

/// Belongs to `submit_custom_geometry`.
pub(super) fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let partial = f64::from(event.view.partial_tick);
    if let Some(mine) = lock(&MINE)
        .as_ref()
        .filter(|m| m.grapple.hook != Hook::Stowed)
        && let Some(me) = host.local_player().map(PlayerRef::entity)
    {
        let hook = mine
            .body
            .filter(|_| mine.drawn.state == State::Holding)
            .and_then(|b| {
                let at = b.position_at(host, partial as f32)?;
                let now = b.position(host)?;
                let middle = middle(catch(host, b)?.0);
                Some(std::array::from_fn(|i| at[i] + middle[i] - now[i]))
            });
        let from = tied_at(host, me, partial as f32, &mine.drawn, mine.belt);
        mine.drawn.draw(event, partial, hook, from);
    }
    if let Some(others) = lock(&OTHERS).as_ref() {
        for (who, Other { drawn, told, .. }) in others {
            let Some(entity) = host.entity(*who) else {
                continue;
            };
            let from = tied_at(host, entity, partial as f32, drawn, told.belt);
            drawn.draw(event, partial, None, from);
        }
    }
}

/// The way from a player's hand to their hook in the game's degrees, to turn the arm there.
pub fn arm(from: Point, to: Point) -> (f32, f32) {
    let way: Point = std::array::from_fn(|i| to[i] - from[i]);
    let yaw = game_yaw(way[0].atan2(way[2]));
    (
        yaw,
        -(way[1].atan2(way[0].hypot(way[2])).to_degrees()) as f32,
    )
}
pub fn leave(uuid: u128) {
    lock(&HELD).remove(&uuid);
    lock(&CUT).remove(&uuid);
    lock(&TAUGHT).retain(|v| *v != uuid);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn teleporting_either_end_severs_only_its_lines_and_rejects_delayed_updates() {
        let mut h = mod_api::testing::FakeHost::new();
        h.join(11, 51);
        h.join(12, 52);
        h.join(13, 53);
        let level = h.players.get(11).unwrap().level;
        for (uuid, who, body) in [(11, 51, 52), (12, 52, 0), (13, 53, 0)] {
            let told = Told {
                who,
                body,
                cast: 7,
                state: State::Holding as u8,
                ..Default::default()
            };
            lock(&HELD).insert(
                uuid,
                Held {
                    told,
                    level,
                    quiet: 0,
                },
            );
        }
        teleported(&mut h, 12);
        for id in [11, 12] {
            assert!(!lock(&HELD).contains_key(&id));
            assert_eq!(lock(&CUT).get(&id), Some(&7));
        }
        assert!(hangs(13));
        closed();
    }
    #[test]
    fn reeling_overrides_the_mass_of_another_player_but_never_a_warden() {
        let light = |kind, size| crate::towable(weight(kind, [0.; 3], size));
        assert!(light("minecraft:chicken", [0.4, 0.7, 0.4]));
        assert!(light("minecraft:zombie", [0.6, 1.95, 0.6]));
        assert!(light("minecraft:player", [0.6, 1.8, 0.6]));
        assert!(light("minecraft:player", [1., 3., 1.]));
        assert!(!light("minecraft:warden", [0.6, 1., 0.6]));
        assert!(!light("minecraft:warden", [0.9, 2.9, 0.9]));
    }
}
