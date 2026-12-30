use crate::achievements::earn;
use crate::server_activity::{RESCUE, mark};
use crate::{
    MOD_ID,
    config::rules,
    distance, lock, message, nbt,
    rescue::{self, Downed, End},
    wire::{self, STATUS, Status},
};
use mod_api::*;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

const PLAYER: &str = "minecraft:player";
const LYING: [f32; 3] = [0.6, 1.1, 0.9];
const SPEED: &str = "minecraft:movement_speed";
/// A rescue in the last moment starts with no more ticks than that.
const THREAD: u32 = 100;

/// Kept on a player: whether they lie there, and since when they are up again.
#[derive(Clone, Debug, Default, PartialEq)]
struct Saved {
    lies: bool,
    remaining: i64,
    whole: i64,
    /// The game's time of the last getting up, or -1.
    up_at: i64,
    cause: String,
}

static FALLEN: AttachmentType<Saved> = AttachmentType {
    namespace: MOD_ID,
    name: "fallen",
    default: || Saved {
        up_at: -1,
        ..Saved::default()
    },
    codec: Some(AttachmentCodec {
        encode: |saved| {
            Ok(Compound::from([
                ("lies".into(), Tag::Long(saved.lies.into())),
                ("remaining".into(), Tag::Long(saved.remaining)),
                ("whole".into(), Tag::Long(saved.whole)),
                ("up_at".into(), Tag::Long(saved.up_at)),
                ("cause".into(), Tag::String(saved.cause.as_str().into())),
            ]))
        },
        decode: |data| {
            Ok(Saved {
                lies: nbt::long(data, "lies")? != 0,
                remaining: nbt::long(data, "remaining")?,
                whole: nbt::long(data, "whole")?,
                up_at: nbt::long(data, "up_at")?,
                cause: nbt::text(data, "cause")?,
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

struct Lies {
    state: Downed,
    cause: String,
    by: Option<u32>,
    settled: bool,
    gives_up: bool,
}

impl Lies {
    fn saved(&self) -> Saved {
        Saved {
            lies: true,
            remaining: self.state.remaining.into(),
            whole: self.state.whole.into(),
            up_at: -1,
            cause: self.cause.clone(),
        }
    }
}

static HELPERS: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static DOWN: LazyLock<Mutex<HashMap<u128, Lies>>> = LazyLock::new(Default::default);
static SAFE: LazyLock<Mutex<HashMap<u32, i64>>> = LazyLock::new(Default::default);
static CLEARING: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static LAST: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static HURT: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Default::default);

pub fn lies(who: u128) -> bool {
    lock(&DOWN).contains_key(&who)
}
pub fn lying(id: u32) -> bool {
    lock(&SAFE).get(&id) == Some(&i64::MAX)
}

pub fn dies(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) -> Flow {
    if event.kind != PLAYER {
        return Flow::Continue;
    }
    let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == event.entity)
    else {
        return Flow::Continue;
    };
    let who = player.uuid();
    let r = rules();
    if lock(&LAST).remove(&who)
        || lies(who)
        || rescue::is_final(event.source.damage_type)
        || !r.downed
        || player.is_creative(host) != Some(false)
        || player.is_spectator(host) != Some(false)
    {
        clear(host, player);
        return Flow::Continue;
    }
    let living = LivingRef::new(player.entity());
    if !living.set_health(host, 1.) {
        return Flow::Continue;
    }
    let up_at = FALLEN
        .get_existing(host, Holder::Player(who))
        .ok()
        .flatten()
        .map_or(-1, |s| s.up_at);
    let now = player
        .entity()
        .level(host)
        .and_then(|l| l.game_time(host))
        .unwrap_or(0);
    let state = Downed::fall((up_at >= 0).then_some(now - up_at), r);
    let by = u32::try_from(event.source.causing)
        .ok()
        .filter(|id| *id != 0 || event.source.damage_type == "minecraft:player_attack");
    let down = Lies {
        state,
        cause: event.source.damage_type.to_owned(),
        by,
        settled: false,
        gives_up: false,
    };
    let _ = FALLEN.set(host, Holder::Player(who), down.saved());
    lay(host, player, down);
    Flow::Cancel
}

fn lay(host: &mut dyn ServerHost, player: PlayerRef, down: Lies) {
    mark(host, &RESCUE, player.uuid(), true);
    // A backpack request can already be queued for this tick. Publish the
    // fallen player's status before any mod processes its pending actions.
    publish_status(host, Holder::Player(player.uuid()), down.state, rules());
    lock(&SAFE).insert(player.entity().id(), i64::MAX);
    lock(&DOWN).insert(player.uuid(), down);
}
fn clear_status(host: &mut dyn ServerHost, uuid: u128) {
    // The player can be temporarily unavailable while changing levels. A
    // failed removal must not leave the old pose on observers indefinitely.
    if STATUS.remove(host, Holder::Player(uuid)).is_err() {
        lock(&CLEARING).insert(uuid);
    } else {
        lock(&CLEARING).remove(&uuid);
    }
}

fn clear(host: &mut dyn ServerHost, player: PlayerRef) {
    mark(host, &RESCUE, player.uuid(), false);
    clear_status(host, player.uuid());
    lock(&DOWN).remove(&player.uuid());
    lock(&SAFE).remove(&player.entity().id());
}

pub fn incoming_damage(event: &LivingIncomingDamageEvent<'_>) -> Flow {
    let safe = u32::try_from(event.entity).is_ok_and(|id| lock(&SAFE).contains_key(&id));
    if safe && !rescue::is_final(event.source.damage_type) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// Belongs to `armor_hurt`: the blow that ends it is stronger than any other, and what they wear would fall to pieces
/// by it instead of lying beside them.
pub fn armor_hurt(event: &ArmorHurtEvent<'_>) -> Flow {
    if event.player.is_some_and(|who| lock(&LAST).contains(&who)) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn hurt(event: &LivingDamagePostEvent<'_>) {
    if event.kind == PLAYER
        && let Ok(id) = u32::try_from(event.entity)
    {
        lock(&HURT).insert(id);
    }
}
/// Mobs of the game don't look for somebody who lies there. Belongs to `living_visibility`.
pub fn visibility(event: &mut LivingVisibilityEvent) {
    if lying(event.entity.entity().id()) {
        event.visibility = 0.0;
    }
}

/// Belongs to `entity_size` on both sides: each knows it in its own way.
pub fn size(h: &dyn Host, event: &mut EntitySizeEvent<'_>) {
    let id = event.entity.id();
    // An integrated client's copy can still show the last tick of a rescue
    // when the server refreshes the standing player's cached dimensions.
    if lying(id)
        || (crate::client::down(id)
            && h.query(&STATUS).is_ok_and(|rows| {
                rows.iter().flatten().any(|row| {
                    matches!(row.holder, AttachmentHolder::Player(p) if p.entity() == event.entity)
                        && row.value.seconds > 0
                })
            }))
    {
        *event.size = LYING;
    }
}

fn input(host: &dyn ServerHost, here: &[PlayerRef], helper: PlayerRef) {
    let uuid = helper.uuid();
    let Some(input) = wire::take(uuid) else {
        return;
    };
    if lies(uuid) {
        if input.action == wire::GIVE_UP
            && let Some(l) = lock(&DOWN).get_mut(&uuid)
        {
            l.gives_up = true;
        }
        return;
    }
    let target = here
        .iter()
        .find(|p| p.entity().id() == input.target as u32)
        .copied();
    let help = target
        .filter(|p| input.action == wire::HELP && lies(p.uuid()) && near(host, *p, helper))
        .map(|p| p.uuid());
    for (who, l) in lock(&DOWN).iter_mut() {
        if Some(*who) == help {
            l.state.hold(uuid);
        } else if l.state.help.is_some_and(|h| h.by == uuid) {
            l.state.help = None;
        }
    }
}

fn near(host: &dyn ServerHost, who: PlayerRef, helper: PlayerRef) -> bool {
    let at = |p: PlayerRef| p.entity().position(host);
    let (Some(a), Some(b)) = (at(who), at(helper)) else {
        return false;
    };
    distance(a, b) <= rules().reach
        && helper.is_spectator(host) == Some(false)
        && LivingRef::new(helper.entity()).has_line_of_sight(host, who.entity()) == Some(true)
}

fn name(host: &dyn ServerHost, player: PlayerRef) -> Text {
    Text::literal(player.name(host).unwrap_or_default())
}

fn tell_all(host: &mut dyn ServerHost, key: &str, args: &[Text], except: Option<u128>) {
    for player in host.players().server_players() {
        if Some(player.uuid()) != except {
            let _ = player.tell(host, message(key, args.to_vec()));
        }
    }
}

fn crawl(host: &mut dyn ServerHost, living: LivingRef, slow: bool) {
    let Ok(id) = Identifier::parse("lifeline:crawl") else {
        return;
    };
    if slow {
        let by = AttributeModifier::new(id, 0.22 - 1.0, AttributeOperation::AddMultipliedTotal);
        living.replace_attribute_modifier(host, SPEED, by, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, SPEED, &id);
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef, now: i64, here: &[PlayerRef]) {
    lock(&SAFE).retain(|_, until| now < *until);
    if !lock(&CLEARING).is_empty() {
        for p in here {
            if lock(&CLEARING).contains(&p.uuid()) && !lies(p.uuid()) {
                clear_status(host, p.uuid());
                p.entity().refresh_dimensions(host);
            }
        }
    }
    for &p in here {
        input(host, here, p);
    }
    let hurt = {
        let mut hurt = lock(&HURT);
        here.iter()
            .filter(|p| hurt.remove(&p.entity().id()))
            .map(|p| p.uuid())
            .collect::<HashSet<_>>()
    };
    for &p in here {
        if p.entity().is_alive(host) == Some(true) {
            lock(&LAST).remove(&p.uuid());
        }
        if lies(p.uuid()) {
            one(host, level, now, here, &hurt, p);
        }
    }
    // A rescuer must finish or release the interaction before travelling.
    let active: HashSet<_> = lock(&DOWN)
        .values()
        .filter_map(|l| l.state.help.map(|helper| helper.by))
        .collect();
    let previous = std::mem::replace(&mut *lock(&HELPERS), active.clone());
    for id in active.symmetric_difference(&previous) {
        mark(host, &RESCUE, *id, active.contains(id) || lies(*id));
    }
}

fn one(
    host: &mut dyn ServerHost,
    level: LevelRef,
    now: i64,
    here: &[PlayerRef],
    hurt: &HashSet<u128>,
    player: PlayerRef,
) {
    let who = player.uuid();
    let living = LivingRef::new(player.entity());
    if player.entity().is_alive(host) != Some(true)
        || player.is_creative(host) == Some(true)
        || player.is_spectator(host) == Some(true)
    {
        rise(host, player, -1);
        return;
    }
    let (first, helper) = {
        let mut down = lock(&DOWN);
        let Some(l) = down.get_mut(&who) else { return };
        (
            !std::mem::replace(&mut l.settled, true),
            l.state.help.map(|h| h.by),
        )
    };
    if first {
        player.entity().stop_riding(host);
        player.entity().clear_fire(host);
        player.entity().set_swimming(host, false);
        player.entity().refresh_dimensions(host);
        crawl(host, living, true);
        host.close_menu(who);
        let name = name(host, player);
        tell_all(host, "fallen", &[name], Some(who));
    }
    let valid = helper.is_some_and(|by| {
        !hurt.contains(&by)
            && !lies(by)
            && here.iter().any(|p| {
                p.uuid() == by && p.entity().is_alive(host) == Some(true) && near(host, player, *p)
            })
    });
    let r = rules();
    let (end, state, saved, killer) = {
        let mut down = lock(&DOWN);
        let Some(l) = down.get_mut(&who) else { return };
        let end = if l.gives_up {
            Some(End::Out)
        } else {
            l.state.step(valid, r.revive)
        };
        (
            end,
            l.state,
            (now % 20 == 0 || end == Some(End::Out)).then(|| l.saved()),
            l.by,
        )
    };
    match end {
        Some(End::Up(by)) => {
            up(host, level, now, player, by);
            earn(host, player, "lifeline:rescued");
            if let Some(helper) = host.player(by) {
                earn(host, helper, "lifeline:rescue");
                if state.remaining <= THREAD {
                    earn(host, helper, "lifeline:last");
                }
            }
        }
        Some(End::Out) => out(host, player, &saved.unwrap().cause, killer),
        None => {
            if living.health(host).is_some_and(|v| v > 1.) {
                living.set_health(host, 1.);
            }
            let holder = Holder::Player(who);
            if let Some(saved) = saved {
                let _ = FALLEN.set(host, holder, saved);
            }
            publish_status(host, holder, state, r);
        }
    }
}

fn publish_status(
    host: &mut dyn ServerHost,
    holder: Holder,
    state: Downed,
    r: crate::config::Rules,
) {
    let shown = Status {
        seconds: state.remaining.div_ceil(20),
        percent: (state.remaining * 100).div_ceil(state.whole),
        progress: state.help.map_or(0, |h| h.done * 100 / r.revive),
        by: state
            .help
            .and_then(|h| host.player(h.by))
            .map(|p| p.entity().id()),
        reach: r.reach,
    };
    if STATUS.get_existing(host, holder).ok().flatten().as_ref() != Some(&shown) {
        let _ = STATUS.set(host, holder, shown);
    }
}

fn rise(host: &mut dyn ServerHost, player: PlayerRef, up_at: i64) {
    clear(host, player);
    // Refresh even on dry land when vanilla's standing pose has not changed.
    // The next movement tick chooses the pose that fits the player's surroundings.
    player.entity().set_swimming(host, false);
    player.entity().refresh_dimensions(host);
    crawl(host, LivingRef::new(player.entity()), false);
    let _ = FALLEN.set(
        host,
        Holder::Player(player.uuid()),
        Saved {
            up_at,
            ..Saved::default()
        },
    );
}

fn up(host: &mut dyn ServerHost, level: LevelRef, now: i64, player: PlayerRef, by: u128) {
    rise(host, player, now);
    let entity = player.entity();
    let living = LivingRef::new(entity);
    let most = living.max_health(host).unwrap_or(20.0);
    living.set_health(host, rules().health.min(most));
    let shield = rules().shield;
    if shield > 0 {
        lock(&SAFE).insert(entity.id(), now + i64::from(shield));
    }
    // Whatever brought them down must not do it again before they can do anything about it.
    // Weatherfront looks after its own cold.
    entity.clear_fire(host);
    entity.set_ticks_frozen(host, 0);
    if let Some(air) = entity.max_air_supply(host) {
        entity.set_air_supply(host, air);
    }
    let friend = host
        .player(by)
        .map_or_else(|| Text::literal(""), |friend| name(host, friend));
    let who = name(host, player);
    tell_all(host, "up", &[who, friend], None);
    if let Some(at) = entity.position(host) {
        level.play_sound(
            host,
            "minecraft:entity.player.levelup",
            at,
            SoundSource::Players,
            0.6,
            1.2,
        );
    }
}

fn out(host: &mut dyn ServerHost, player: PlayerRef, cause: &str, killer: Option<u32>) {
    rise(host, player, -1);
    let entity = player.entity();
    lock(&LAST).insert(player.uuid());
    let killer = killer.and_then(|by| host.entity(by));
    let cause = if killer.is_none() && rescue::names_somebody(cause) {
        "minecraft:generic"
    } else {
        cause
    };
    entity.hurt(host, cause, 1.0e6, killer, killer);
    if lock(&LAST).contains(&player.uuid()) {
        entity.hurt(host, "minecraft:generic_kill", f32::MAX, None, None);
    }
}

pub fn joined(host: &mut dyn ServerHost, who: u128) {
    let Some(player) = host.player(who) else {
        return;
    };
    let holder = Holder::Player(who);
    clear_status(host, who);
    if LivingRef::new(player.entity())
        .health(host)
        .is_some_and(|h| h <= 0.)
    {
        lock(&LAST).insert(who);
        return;
    }
    let Ok(Some(saved)) = FALLEN.get_existing(host, holder) else {
        return;
    };
    if !saved.lies {
        return;
    }
    if !rules().downed {
        rise(host, player, -1);
        return;
    }
    let whole = saved.whole.clamp(1, 72000) as u32;
    let state = Downed {
        whole,
        remaining: saved.remaining.clamp(1, whole.into()) as u32,
        help: None,
    };
    lay(
        host,
        player,
        Lies {
            state,
            cause: saved.cause,
            by: None,
            settled: false,
            gives_up: false,
        },
    );
}

// On disconnect, player_leaving is the last hook with a writable player.
pub fn leaving(host: &mut dyn ServerHost, who: u128) {
    let saved = lock(&DOWN).get(&who).map(Lies::saved);
    if let Some(saved) = saved {
        let _ = FALLEN.set(host, Holder::Player(who), saved);
    }
    mark(host, &RESCUE, who, false);
    if let Some(p) = host.player(who) {
        lock(&SAFE).remove(&p.entity().id());
        lock(&HURT).remove(&p.entity().id());
    }
}

pub fn left(who: u128) {
    wire::take(who);
    lock(&LAST).remove(&who);
    lock(&CLEARING).remove(&who);
    lock(&HELPERS).remove(&who);
    let mut down = lock(&DOWN);
    down.remove(&who);
    for l in down.values_mut() {
        if l.state.help.is_some_and(|h| h.by == who) {
            l.state.help = None;
        }
    }
}
pub fn closed() {
    lock(&HELPERS).clear();
    lock(&DOWN).clear();
    lock(&SAFE).clear();
    lock(&LAST).clear();
    lock(&CLEARING).clear();
    lock(&HURT).clear();
    wire::clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{prelude::PlayersHost, testing::FakeHost};

    #[test]
    fn leaving_saves_the_last_tick_before_player_removal_and_releases_the_old_id() {
        let mut host = FakeHost::new();
        host.join(81, 93);
        let player = host.player(81).unwrap();
        let holder = Holder::Player(player.uuid());
        let down = Lies {
            state: Downed::fall(None, rules()),
            cause: "minecraft:fall".into(),
            by: None,
            settled: true,
            gives_up: false,
        };
        FALLEN
            .set(&mut host.attachments, holder, down.saved())
            .unwrap();
        lay(&mut host, player, down);
        // A helper who reconnects before the next tick must start again.
        {
            let mut down = lock(&DOWN);
            let state = &mut down.get_mut(&81).unwrap().state;
            state.hold(82);
            state.step(true, 100);
        }
        crate::Lifeline.player_logged_out(
            &mut host,
            &mut PlayerLoggedOutEvent {
                player: 82,
                name: "Guide",
            },
        );
        assert!(lock(&DOWN)[&81].state.help.is_none());
        // Disconnect between two periodic saves.
        for _ in 0..13 {
            lock(&DOWN).get_mut(&81).unwrap().state.step(false, 100);
        }
        crate::Lifeline.player_leaving(
            &mut host,
            &mut PlayerLeavingEvent {
                player: 81,
                name: "Scout",
                reason: "Disconnected",
            },
        );
        let saved = FALLEN
            .get_existing(&mut host.attachments, holder)
            .unwrap()
            .unwrap();
        host.players = Default::default();
        crate::Lifeline.player_logged_out(
            &mut host,
            &mut PlayerLoggedOutEvent {
                player: 81,
                name: "Scout",
            },
        );
        assert_eq!(saved.remaining, saved.whole - 13);
        assert!(!lying(93) && !lies(81));
    }

    #[test]
    fn fallen_status_is_visible_before_the_first_tick_and_removed_on_clear() {
        let mut host = FakeHost::new();
        host.players.join(7, 37, host.level.level());
        let player = host.player(7).unwrap();
        let down = Lies {
            state: Downed::fall(None, rules()),
            cause: "minecraft:fall".into(),
            by: None,
            settled: false,
            gives_up: false,
        };
        lay(&mut host, player, down);
        let holder = Holder::Player(player.uuid());
        assert!(
            host.attachments
                .holds(holder, "lifeline", "status")
                .unwrap()
        );
        clear(&mut host, player);
        assert!(
            !host
                .attachments
                .holds(holder, "lifeline", "status")
                .unwrap()
        );
    }
}
