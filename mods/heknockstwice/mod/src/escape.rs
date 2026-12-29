use crate::achievements::earn;
use crate::server_activity::fallen;
use crate::{MOD_ID, nbt, realm};
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, Flow, Holder, LevelRef, LivingDeathEvent, LivingRef,
    PlayerRef, ServerHost, Tag, Text,
};
use mod_api::{RuntimeGenerator, RuntimeLevel, RuntimeLevelError};
use std::sync::Mutex;

use crate::descent::{self, FULL as LIMIT};
#[derive(Clone, Debug, PartialEq)]
struct Ticket {
    dimension: String,
    home: [f64; 3],
    end: Option<i64>,
    resume: Option<[f64; 3]>,
    greeted: bool,
    next_voice: i64,
}

static TICKET: AttachmentType<Option<Ticket>> = AttachmentType {
    namespace: MOD_ID,
    name: "return",
    default: || None,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let Some(t) = value else {
                return Ok(Compound::new());
            };
            let mut out =
                Compound::from([("dimension".into(), Tag::String(t.dimension.as_str().into()))]);
            if let Some(end) = t.end {
                out.insert("end".into(), Tag::Long(end));
            }
            for (k, v) in ["x", "y", "z"].into_iter().zip(t.home) {
                out.insert(k.into(), Tag::Long(v.to_bits() as i64));
            }
            out.insert("greeted".into(), Tag::Long(i64::from(t.greeted)));
            out.insert("voice".into(), Tag::Long(t.next_voice));
            if let Some(pos) = t.resume {
                for (k, v) in ["rx", "ry", "rz"].into_iter().zip(pos) {
                    out.insert(k.into(), Tag::Long(v.to_bits() as i64));
                }
            }
            Ok(out)
        },
        decode: |data| {
            let Ok(dimension) = nbt::text(data, "dimension") else {
                return Ok(None);
            };
            let n = |k| nbt::long(data, k).map(|v| f64::from_bits(v as u64));
            Ok(Some(Ticket {
                dimension,
                home: [n("x")?, n("y")?, n("z")?],
                resume: match (n("rx"), n("ry"), n("rz")) {
                    (Ok(x), Ok(y), Ok(z)) => Some([x, y, z]),
                    _ => None,
                },
                end: nbt::long(data, "end").ok(),
                greeted: nbt::long(data, "greeted").unwrap_or(0) != 0,
                next_voice: nbt::long(data, "voice").unwrap_or(0),
            }))
        },
    }),
};

fn read(host: &mut dyn ServerHost, p: PlayerRef) -> Option<Ticket> {
    TICKET
        .get_existing(host, Holder::Player(p.uuid()))
        .ok()
        .flatten()
        .flatten()
}

// The runtime registry publishes a newly opened level only after the tick.
// Queue by UUID, never by transient entity handles or player names.
struct Arrival {
    who: u128,
    ticket: Ticket,
    pos: [f64; 3],
    rot: [f32; 2],
    waited: u8,
}
static WAITING: Mutex<Vec<Arrival>> = Mutex::new(Vec::new());
static LOGIN: Mutex<Vec<u128>> = Mutex::new(Vec::new());

/// A death that waits until its player is home. Nobody else may enter a
/// private valley, so whatever fell there would be out of reach for good.
struct Doom {
    who: u128,
    cause: &'static str,
    waited: u8,
}
static DOOMED: Mutex<Vec<Doom>> = Mutex::new(Vec::new());
/// Ticks for the way home, and for the blow that waits there.
const TRAVELS: u8 = 40;
const LANDS: u8 = 200;
/// Whoever still has two minutes was home early.
const EARLY: i64 = 2 * 60 * 20;

fn doomed(who: u128) -> Option<u8> {
    let list = DOOMED.lock().unwrap();
    list.iter().find(|d| d.who == who).map(|d| d.waited)
}

/// The attacker stays behind, so its blow would arrive without a name.
fn cause_at_home(damage: &str) -> &'static str {
    match damage {
        "minecraft:generic_kill" => "minecraft:generic_kill",
        _ => "minecraft:generic",
    }
}

/// Belongs to `living_death`. A player changes level only after the tick, so
/// the death is held back here and `finish` lets it happen at home.
pub fn dies(host: &mut dyn ServerHost, e: &LivingDeathEvent<'_>) -> Flow {
    if e.kind != "minecraft:player" {
        return Flow::Continue;
    }
    let Some(p) = host
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == e.entity)
    else {
        return Flow::Continue;
    };
    let who = p.uuid();
    let own = p
        .entity()
        .level(host)
        .and_then(|l| l.dimension().id(host))
        .is_some_and(|id| realm::owner(&id) == Some(who));
    let waited = doomed(who);
    if !own
        || read(host, p).is_none()
        || waited.is_some_and(|n| n >= TRAVELS)
        || !LivingRef::new(p.entity()).set_health(host, 1.)
    {
        return Flow::Continue;
    }
    if waited.is_none() {
        DOOMED.lock().unwrap().push(Doom {
            who,
            cause: cause_at_home(e.source.damage_type),
            waited: 0,
        });
    }
    Flow::Cancel
}

fn finish(host: &mut dyn ServerHost) {
    // Not in the loop's head, which would keep the lock while blows land.
    let list = std::mem::take(&mut *DOOMED.lock().unwrap());
    for mut doom in list {
        let Some(p) = host.player(doom.who) else {
            // Leaving the game does not call it off.
            doom.waited = 0;
            DOOMED.lock().unwrap().push(doom);
            continue;
        };
        let e = p.entity();
        let inside = e
            .level(host)
            .and_then(|l| l.dimension().id(host))
            .is_some_and(|id| realm::is_realm(&id));
        if inside && doom.waited == 0 {
            crate::hunt::stop(host, p);
            if home(host, p) {
                doom.waited = 1;
            } else {
                doom.waited = TRAVELS;
            }
        } else if inside && doom.waited < TRAVELS {
            doom.waited += 1;
        } else {
            // `dies` has to see that this one may no longer be put off.
            doom.waited = doom.waited.saturating_add(1).max(TRAVELS);
            let (who, cause, waited) = (doom.who, doom.cause, doom.waited);
            DOOMED.lock().unwrap().push(doom);
            let hit = e.hurt(host, cause, f32::MAX, None, None) == Some(true);
            // A blow does not reach somebody who is still arriving.
            if hit || e.is_alive(host) != Some(true) || fallen(host, who) || waited >= LANDS {
                DOOMED.lock().unwrap().retain(|d| d.who != who);
            }
            continue;
        }
        DOOMED.lock().unwrap().push(doom);
    }
}

pub fn reset() {
    DOOMED.lock().unwrap().clear();
    WAITING.lock().unwrap().clear();
    LOGIN.lock().unwrap().clear();
}

pub fn reconnect(who: u128) {
    LOGIN.lock().unwrap().push(who);
}

pub fn returned(host: &mut dyn ServerHost, who: u128) {
    let _ = TICKET.set(host, Holder::Player(who), None);
}

pub fn admitted(host: &mut dyn ServerHost, entity: mod_api::EntityRef, id: &str) -> bool {
    let Some(owner) = realm::owner(id) else {
        return false;
    };
    host.player(owner)
        .is_some_and(|p| p.entity() == entity && read(host, p).is_some())
}

fn queue(arrival: Arrival) {
    let mut list = WAITING.lock().unwrap();
    list.retain(|a| a.who != arrival.who);
    list.push(arrival);
}

fn failed(host: &mut dyn ServerHost, p: PlayerRef, t: &Ticket) {
    let e = p.entity();
    if t.end.is_some() {
        e.reset_fall_distance(host);
        e.teleport_to_level(host, &t.dimension, t.home, None);
    }
    returned(host, p.uuid());
    let _ = p.tell(host, Text::translate("heknockstwice.unavailable", vec![]));
}

pub fn service(host: &mut dyn ServerHost) {
    finish(host);
    // After a restart a saved runtime level may not be open when the player joins.
    for who in std::mem::take(&mut *LOGIN.lock().unwrap()) {
        if let Some(p) = host.player(who)
            && let Some(ticket) = read(host, p)
            && let Some(id) = p.entity().level(host).and_then(|l| l.dimension().id(host))
            && !realm::is_realm(&id)
        {
            let pos = ticket.resume.unwrap_or_else(|| realm::mark("in_0"));
            queue(Arrival {
                who,
                ticket,
                pos,
                rot: [if pos[0] < 8704. { 180. } else { 90. }, 0.],
                waited: 0,
            });
        }
    }
    let pending = std::mem::take(&mut *WAITING.lock().unwrap());
    for mut job in pending {
        let Some(p) = host.player(job.who) else {
            continue;
        };
        let e = p.entity();
        if e.is_alive(host) != Some(true) {
            continue;
        }
        if job.ticket.end.is_none() && fallen(host, job.who) {
            continue;
        }
        // A first entry may be queued for several ticks. Do not pull a player
        // back from another world if they left the source in the meantime.
        if job.ticket.end.is_none()
            && e.level(host)
                .and_then(|l| l.dimension().id(host))
                .as_deref()
                != Some(&job.ticket.dimension)
        {
            continue;
        }
        let id = realm::personal(job.who);
        if !host.runtime_levels().is_open(&id) {
            if job.waited == 0 {
                let level = RuntimeLevel::new(
                    realm::DIM,
                    RuntimeGenerator::Mod(realm::DIM.into()),
                    (job.who ^ (job.who >> 64)) as i64,
                );
                if let Err(err) = host.runtime_levels().open(&id, level)
                    && err != RuntimeLevelError::AlreadyOpen
                {
                    eprintln!("He Knocks Twice: could not open valley: {err:?}");
                    failed(host, p, &job.ticket);
                    continue;
                }
            }
            if job.waited >= 40 {
                failed(host, p, &job.ticket);
                continue;
            }
            job.waited += 1;
            queue(job);
            continue;
        }
        let t = job.ticket;
        if TICKET
            .set(host, Holder::Player(job.who), Some(t.clone()))
            .is_err()
        {
            failed(host, p, &t);
            continue;
        }
        e.stop_riding(host);
        e.reset_fall_distance(host);
        if !e.teleport_to_level(host, &id, job.pos, Some(job.rot)) {
            failed(host, p, &t);
            continue;
        }
        if let Some(end) = t.end {
            crate::dread::moment(host, p, None, end);
        }
        if t.end.is_none() {
            let _ = p.tell(host, Text::translate("heknockstwice.hint", vec![]));
        }
    }
}

pub fn enter(host: &mut dyn ServerHost, p: PlayerRef, valley: bool, captured: Option<[f64; 3]>) {
    let e = p.entity();
    let Some(dimension) = e.level(host).and_then(|l| l.dimension().id(host)) else {
        return;
    };
    let Some(home) = captured.or_else(|| e.position(host)) else {
        return;
    };
    let pos = realm::mark(if valley { "arrival" } else { "in_0" });
    let rot = if valley { [180., -14.] } else { [90., 0.] };
    if realm::owner(&dimension) == Some(p.uuid()) {
        e.teleport_to(host, pos, Some(rot));
        return;
    }
    let ticket = if realm::is_realm(&dimension) {
        let Some(t) = read(host, p) else { return };
        t
    } else {
        Ticket {
            dimension: dimension.to_string(),
            home,
            end: None,
            resume: Some(pos),
            greeted: false,
            next_voice: 0,
        }
    };
    queue(Arrival {
        who: p.uuid(),
        ticket,
        pos,
        rot,
        waited: 0,
    });
}

/// Sends a player from the realm to where they were taken.
fn home(host: &mut dyn ServerHost, p: PlayerRef) -> bool {
    WAITING.lock().unwrap().retain(|a| a.who != p.uuid());
    let Some(t) = read(host, p) else { return false };
    let e = p.entity();
    if !e
        .level(host)
        .and_then(|l| l.dimension().id(host))
        .as_deref()
        .is_some_and(realm::is_realm)
    {
        return false;
    }
    e.reset_fall_distance(host);
    if !e.teleport_to_level(host, &t.dimension, t.home, None) {
        return false;
    }
    crate::dread::moment(host, p, None, 0);
    true
}

pub fn leave(host: &mut dyn ServerHost, p: PlayerRef) {
    if home(host, p) {
        crate::hunt::rest(host, p, 2);
        let _ = p.action_bar(host, Text::translate("heknockstwice.back", vec![]));
    }
}

fn island(host: &mut dyn ServerHost, p: PlayerRef, [x, y, z]: [f64; 3], now: i64) {
    let side = if (((now / 940) as u128 ^ p.uuid()) & 1) == 0 {
        1.
    } else {
        -1.
    };
    crate::visions::echo(host, p, now, [x + side * 11., y + 4., z - 3.]);
}

pub fn preview(host: &mut dyn ServerHost, p: PlayerRef, action: &str) -> bool {
    let Some(level) = p.entity().level(host) else {
        return false;
    };
    if level.dimension().id(host).as_deref().and_then(realm::owner) != Some(p.uuid()) {
        return false;
    }
    let Some(mut t) = read(host, p) else {
        return false;
    };
    let Some(now) = level.game_time(host) else {
        return false;
    };
    let Some(end) = t.end else {
        return false;
    };
    if action == "mimic" {
        if let Some(at) = p.entity().position(host).filter(|at| at[0] < 8704.) {
            island(host, p, at, now);
            return true;
        }
        return false;
    }
    if p.is_creative(host) != Some(true) {
        return false;
    }
    if action == "giant" {
        crate::dread::preview(host, p, end, now);
    } else {
        let left = match end - now {
            n if n > descent::FIVE => descent::FIVE,
            n if n > descent::THREE => descent::THREE,
            n if n > descent::ONE => descent::ONE,
            _ => LIMIT,
        };
        t.end = Some(now + left);
        if TICKET.set(host, Holder::Player(p.uuid()), Some(t)).is_ok() {
            crate::dread::moment(host, p, None, now + left);
        }
    }
    true
}

fn seconds(end: i64, now: i64) -> i64 {
    (end - now + 19).max(0) / 20
}
fn near([x, y, z]: [f64; 3], [a, b, c]: [f64; 3], r: f64) -> bool {
    (y - b).abs() < 2. && (x - a).hypot(z - c) < r
}

pub fn tick(host: &mut dyn ServerHost, l: LevelRef, id: &str) {
    let owner = realm::owner(id);
    let mut occupied = false;
    let Some(now) = l.game_time(host) else { return };
    for p in host.players().server_players() {
        let e = p.entity();
        if e.level(host) != Some(l) || e.is_alive(host) != Some(true) {
            continue;
        }
        occupied = true;
        if doomed(p.uuid()).is_some() {
            continue;
        }
        // Lifeline caught the fall first. Here nobody could help them up.
        if fallen(host, p.uuid()) {
            leave(host, p);
            continue;
        }
        let Some(mut t) = read(host, p) else {
            // A foreign login or respawn must never share the owner's level.
            recover(host, p);
            continue;
        };
        if owner != Some(p.uuid()) {
            if id == realm::DIM {
                // Migrate old saves at the next login, preserving their deadline.
                let at = e.position(host).unwrap_or_else(|| realm::mark("in_0"));
                let pos = if at[0] < 8704. && at[2] < 8704. {
                    realm::mark("arrival")
                } else {
                    at
                };
                if !WAITING.lock().unwrap().iter().any(|a| a.who == p.uuid()) {
                    queue(Arrival {
                        who: p.uuid(),
                        ticket: t,
                        pos,
                        rot: [180., 0.],
                        waited: 0,
                    });
                }
            } else {
                leave(host, p);
            }
            continue;
        }
        let end = if let Some(end) = t.end {
            end
        } else {
            t.end = Some(now + LIMIT);
            if TICKET
                .set(host, Holder::Player(p.uuid()), Some(t.clone()))
                .is_err()
            {
                leave(host, p);
                continue;
            }
            crate::dread::moment(host, p, None, now + LIMIT);
            now + LIMIT
        };
        let left = seconds(end, now);
        if left == 0 {
            if p.is_creative(host) == Some(true) || p.is_spectator(host) == Some(true) {
                leave(host, p);
            } else {
                e.hurt(host, "minecraft:generic_kill", f32::MAX, None, None);
            }
            continue;
        }
        let remaining = end - now;
        let elapsed = LIMIT - remaining;
        let Some(at) = e.position(host) else { continue };
        let [x, y, z] = [0, 1, 2].map(|i| at[i] - realm::VALLEY[i] as f64);
        let valley = x.abs() < 97. && z.abs() < 97. && y.abs() < 7.;
        let playing = p.is_spectator(host) == Some(false);
        let mut save = false;
        if playing && !crate::hunt::busy(p) {
            // Reserve the far end of the road for the encounter by the white door.
            if valley && !t.greeted && x.abs() < 18. && (-50. ..=-21.).contains(&z) {
                t.greeted = crate::hunt::start(host, p, "gate", false);
                save = t.greeted;
            } else if descent::pursuit(remaining) && p.is_creative(host) == Some(false) {
                let action = if remaining <= descent::ONE {
                    "rush"
                } else {
                    "pursuit"
                };
                crate::hunt::start(host, p, action, false);
            }
        }
        // Project the distant source into the positional mixer's audible range.
        if playing && valley && now >= t.next_voice {
            if t.next_voice != 0 {
                island(host, p, at, now);
            }
            t.next_voice = now + if t.next_voice == 0 { 80 } else { 940 };
            save = true;
        }
        if (end - now) % 20 == 0 {
            let time = Text::literal(format!("{}:{:02}", left / 60, left % 60));
            let _ = p.action_bar(host, Text::translate("heknockstwice.time", vec![time]));
        }
        if at[1] < 955. {
            e.reset_fall_distance(host);
            e.teleport_to(host, realm::mark("arrival"), Some([180., -14.]));
            continue;
        }
        if elapsed % 20 == 0 && t.resume != Some(at) {
            t.resume = Some(at);
            save = true;
        }
        if save {
            let _ = TICKET.set(host, Holder::Player(p.uuid()), Some(t));
        }
        if at[0] < 8704. {
            if near(at, realm::mark("way_home"), 2.3) {
                leave(host, p);
                earn(host, p, "heknockstwice:home");
                if remaining >= EARLY {
                    earn(host, p, "heknockstwice:early");
                }
            }
            continue;
        }
        if at[1] > 978. {
            e.reset_fall_distance(host);
        }
        let room = if at[0] < 9172. {
            0
        } else if at[0] < 9270. {
            1
        } else {
            2
        };
        const WAYS: [[&str; 3]; 3] = [
            ["way_0_0", "way_0_1", "way_0_2"],
            ["way_1_0", "way_1_1", "way_1_2"],
            ["way_2_0", "way_2_1", "way_2_2"],
        ];
        if WAYS[room].iter().any(|id| near(at, realm::mark(id), 1.1)) {
            let dest = ["in_1", "in_2", "arrival"][room];
            e.reset_fall_distance(host);
            e.teleport_to(
                host,
                realm::mark(dest),
                Some(if room == 2 { [180., -14.] } else { [-90., 0.] }),
            );
        }
    }
    if !occupied && owner.is_some() && now % 100 == 0 {
        let _ = host.runtime_levels().unload(id);
    }
}

fn recover(host: &mut dyn ServerHost, p: PlayerRef) {
    let Some(spawn) = host
        .level("minecraft:overworld")
        .and_then(|l| l.respawn_data(host))
    else {
        return;
    };
    let [x, y, z] = spawn.pos.map(f64::from);
    p.entity().reset_fall_distance(host);
    p.entity().teleport_to_level(
        host,
        "minecraft:overworld",
        [x + 0.5, y + 0.1, z + 0.5],
        Some([spawn.yaw, spawn.pitch]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_end_of_the_clock_is_past_help_at_home() {
        assert_eq!(cause_at_home("minecraft:generic_kill"), "minecraft:generic_kill");
        for cause in ["minecraft:mob_attack", "minecraft:fall", "minecraft:out_of_world"] {
            assert_eq!(cause_at_home(cause), "minecraft:generic");
        }
    }
    #[test]
    fn last_tick() {
        assert_eq!(seconds(LIMIT, 0), 420);
        assert_eq!(seconds(LIMIT, 8399), 1);
        assert_eq!(seconds(LIMIT, 8400), 0);
    }
    #[test]
    fn classic_save_without_checkpoint_retains_the_original_clock() {
        let codec = TICKET.codec.as_ref().unwrap();
        let data = Some(Ticket {
            dimension: "minecraft:overworld".into(),
            home: [2., 75., -4.],
            end: Some(9000),
            resume: None,
            greeted: false,
            next_voice: 0,
        });
        let saved = (codec.encode)(&data).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), data);
    }
    #[test]
    fn survives_reload() {
        let codec = TICKET.codec.as_ref().unwrap();
        let t = Some(Ticket {
            dimension: "minecraft:overworld".into(),
            home: [2.5, 72., -5.3],
            end: Some(87654),
            resume: Some([8192.5, 976., 9210.5]),
            greeted: true,
            next_voice: 8123,
        });
        assert_eq!((codec.decode)(&(codec.encode)(&t).unwrap()).unwrap(), t);
    }
}
