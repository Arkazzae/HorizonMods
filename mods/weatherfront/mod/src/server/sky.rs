//! Sends fronts over warm lands and tells every player what is on its way to them.
use crate::achievements::earn;
use crate::storms::{CYCLONE, Cyclone, GIVEN};
use crate::warm::{
    DAY, Moment, Sky, Warm, almanac, devils,
    front::{Front, Kind, RADIUS},
    land::{self, Lands},
};
use mod_api::{
    AttachmentCodec, AttachmentError, BlockUpdateFlags, Command, Compound, Flow, Heightmap, Holder, LevelRef,
    OwnerAttachmentType, PlayerRef, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Tag, Text,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

/// How long after its hour a front may still set out, in ticks.
const LATE: i64 = 400;
/// Most of the land has to be right, or a beach would call a cyclone.
const ENOUGH: f32 = 0.55;
/// Wind mostly blows this way, like the clouds of Skyreach.
const PREVAILING: f32 = 0.4636;
/// A change of rain too small to send.
const UNSEEN: f32 = 0.015;
const AIR: &str = "minecraft:air";
const FIRES: [&str; 2] = ["minecraft:fire", "minecraft:soul_fire"];

#[derive(Default)]
struct State {
    fronts: Vec<Front>,
    wave_until: i64,
    lands: HashMap<u128, Lands>,
    /// Rain and thunder that a player sees instead of those of the level.
    given: HashMap<u128, [f32; 2]>,
    /// Places that had their wall of sand in this thunderstorm.
    served: Vec<[f64; 2]>,
    /// Somebody cleared the sky, so the calendar waits until this tick.
    quiet_until: i64,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn number(data: &Compound, key: &str) -> Result<f32, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::Float(bits)) if f32::from_bits(*bits).is_finite() => Ok(f32::from_bits(*bits)),
        _ => Err(AttachmentError::Decode),
    }
}
fn long(data: &Compound, key: &str) -> Result<i64, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::Long(n)) => Ok(*n),
        _ => Err(AttachmentError::Decode),
    }
}

static SKY: OwnerAttachmentType<Sky> = OwnerAttachmentType::new(
    super::ID,
    "sky",
    Sky::default,
    AttachmentCodec {
        encode: |sky| {
            let float = |v: f32| Tag::Float(v.to_bits());
            let mut data = Compound::from([
                ("salt".into(), Tag::Long(i64::from(sky.salt))),
                ("arid".into(), float(sky.lands.arid)),
                ("savanna".into(), float(sky.lands.savanna)),
                ("tropic".into(), float(sky.lands.tropic)),
                ("wave".into(), Tag::Long(sky.wave_until)),
            ]);
            if let Some(f) = sky.front {
                // World coordinates do not fit into a float.
                let place = |v: f64| Tag::Long((v * 16.).round() as i64);
                data.insert("kind".into(), Tag::Int(Kind::ALL.iter().position(|k| *k == f.kind).unwrap_or(0) as i32));
                data.insert("x".into(), place(f.from[0]));
                data.insert("z".into(), place(f.from[1]));
                data.insert("way".into(), float(f.way));
                data.insert("start".into(), Tag::Long(f.start));
                data.insert("lasts".into(), float(f.lasts));
            }
            Ok(data)
        },
        decode: |data| {
            let front = match data.get(&"kind".into()) {
                Some(Tag::Int(kind)) => Some(Front {
                    kind: *Kind::ALL.get(*kind as usize).ok_or(AttachmentError::Decode)?,
                    from: [long(data, "x")? as f64 / 16., long(data, "z")? as f64 / 16.],
                    way: number(data, "way")?,
                    start: long(data, "start")?,
                    lasts: number(data, "lasts")?,
                }),
                _ => None,
            };
            Ok(Sky {
                salt: long(data, "salt")? as u32,
                lands: Lands {
                    arid: number(data, "arid")?,
                    savanna: number(data, "savanna")?,
                    tropic: number(data, "tropic")?,
                },
                front,
                wave_until: long(data, "wave")?,
            })
        },
    },
);

/// What the host last told the player of this client.
pub fn told(host: &mut dyn mod_api::ClientHost) -> Option<Sky> {
    let uuid = host.local_player()?.uuid();
    SKY.get_existing(host, uuid).ok().flatten()
}

pub fn left(player: u128) {
    let mut s = state();
    s.lands.remove(&player);
    s.given.remove(&player);
}

pub fn stop() {
    *state() = State::default();
}

fn place(host: &dyn ServerHost, player: PlayerRef) -> Option<[f64; 3]> {
    player.entity().position(host)
}

fn around(host: &dyn ServerHost, level: LevelRef, [x, y, z]: [f64; 3]) -> Lands {
    let [x, y, z] = [x, y, z].map(|v| v.floor() as i32);
    // Caves have biomes of their own. The land is what lies above them.
    let high = y.max(72);
    Lands::around(land::places().filter_map(|[dx, dz]| Some(land::of(&level.biome_at(host, [x + dx, high, z + dz])?))))
}

struct Dice(u64);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        almanac::roll((self.0 >> 32) as u32, self.0 as u32, 0)
    }
    fn within(&mut self, reach: f32) -> f32 {
        (self.unit() * 2. - 1.) * reach
    }
}

fn launch(s: &mut State, kind: Kind, at: [f64; 2], now: i64, dice: &mut Dice) {
    let way = PREVAILING + dice.within(0.6);
    // The eye of a cyclone passes close by, but not always right over the head.
    let aside = if kind == Kind::Cyclone { dice.within(45.) } else { 0. };
    let target = [at[0] + f64::from(dice.within(1.) * aside), at[1] + f64::from(aside)];
    let lasts = kind.lasts(dice.unit());
    s.fronts.push(Front::towards(kind, target, way, now, lasts));
}

fn plan(s: &mut State, lands: Lands, at: [f64; 2], salt: u32, now: Moment, level: (f32, f32), dice: &mut Dice) {
    let game = now.game as i64;
    if game < s.quiet_until || s.fronts.iter().any(|f| f.matters(at, now.game)) {
        return;
    }
    let tick = now.sun.rem_euclid(DAY);
    let day = almanac::day(salt, now.sun.div_euclid(DAY));
    let due = |hour: Option<i64>| hour.is_some_and(|h| (h..h + LATE).contains(&tick));
    if lands.arid >= ENOUGH {
        let thunder = level.1 > 0.5
            && !s.served.iter().any(|[x, z]| (x - at[0]).hypot(z - at[1]) < 3000.);
        if thunder {
            s.served.push(at);
        }
        if thunder || due(day.sand) {
            launch(s, Kind::Sand, at, game, dice);
        }
    } else if lands.tropic >= ENOUGH {
        if due(day.cyclone) {
            launch(s, Kind::Cyclone, at, game, dice);
        } else if due(day.downpour) && level.0 < 0.1 {
            launch(s, Kind::Downpour, at, game, dice);
        }
    }
}

fn view(s: &State, player: u128, at: [f64; 2], salt: u32, now: Moment) -> Sky {
    Sky {
        salt,
        lands: s.lands.get(&player).copied().unwrap_or_default(),
        front: s.fronts.iter().find(|f| f.matters(at, now.game)).copied(),
        wave_until: s.wave_until,
    }
}

/// What the warm land adds to the weather at a player, for the rules of the host.
pub fn warm(host: &dyn ServerHost, level: LevelRef, player: PlayerRef, rain: f32) -> Warm {
    let s = state();
    let read = || {
        let [x, _, z] = place(host, player)?;
        let now = Moment { game: level.game_time(host)? as f64, sun: level.day_time(host)? };
        let salt = almanac::salt(level.seed(host)?);
        Some(view(&s, player.uuid(), [x, z], salt, now).at([x, z], now, rain))
    };
    read().unwrap_or_default()
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef, players: &[PlayerRef], game: i64) {
    let (Some(sun), Some(seed), Some(weather)) = (level.day_time(host), level.seed(host), level.weather(host)) else {
        return;
    };
    let now = Moment { game: game as f64, sun };
    let salt = almanac::salt(seed);
    let mut s = state();
    if weather.1 < 0.1 {
        s.served.clear();
    }
    // Another dimension takes the rain away from a player, so it has to be given again.
    s.given.retain(|id, _| {
        let here = players.iter().any(|p| p.uuid() == *id);
        if !here {
            let _ = GIVEN.remove(host, Holder::Player(*id));
        }
        here
    });
    let places: Vec<_> = players.iter().filter_map(|p| place(host, *p).map(|at| (*p, at))).collect();
    if game % 20 == 0 {
        s.fronts.retain(|f| places.iter().any(|(_, [x, _, z])| f.matters([*x, *z], now.game)));
    }
    for (player, at) in places {
        let id = player.uuid();
        let flat = [at[0], at[2]];
        let phase = game - (id % 20) as i64;
        let mut dice = Dice(game as u64 ^ id as u64);
        if phase % 20 == 0 {
            let found = around(host, level, at);
            s.lands.entry(id).and_modify(|l| l.ease(found, 0.125)).or_insert(found);
            let lands = s.lands[&id];
            plan(&mut s, lands, flat, salt, now, weather, &mut dice);
        }
        let sky = view(&s, id, flat, salt, now);
        if phase % 20 == 0 && SKY.get_existing(host, id).ok().flatten() != Some(rounded(sky)) {
            let _ = SKY.set(host, id, rounded(sky));
        }
        if phase % 20 == 0 {
            tell_others(host, id, sky.front);
        }
        let warm = sky.at(flat, now, weather.0);
        // Every tick, or the light would change in steps. It sends nothing while the rain stays the same.
        rain_on(host, &mut s.given, player, warm, weather);
        if phase % 20 == 0 && warm.rain > 0.5 {
            storm(host, level, at, warm, &mut dice);
        }
        if sky.lands.arid > 0. && phase % 2 == 0 {
            whirl(host, level, player, salt, at, now.game, warm, weather.0);
        }
    }
}

/// Lets other mods know of a cyclone. Hydroflow raises the sea under it.
fn tell_others(host: &mut dyn ServerHost, id: u128, front: Option<Front>) {
    let track = front.filter(|f| f.kind == Kind::Cyclone).map(|f| {
        let next = f.middle(f.start as f64 + 1.);
        let step = [next[0] - f.from[0], next[1] - f.from[1]];
        Cyclone { from: f.from, step, start: f.start, radius: RADIUS.into() }.pack()
    });
    let told = CYCLONE.get_existing(host, id).ok().flatten();
    if told == track {
        return;
    }
    let _ = match track {
        Some(track) => CYCLONE.set(host, id, track),
        None => CYCLONE.remove(host, id).map(drop),
    };
}

/// As it arrives on the other side, so that an unchanged sky is not sent again.
fn rounded(mut sky: Sky) -> Sky {
    if let Some(f) = &mut sky.front {
        f.from = f.from.map(|v| (v * 16.).round() / 16.);
    }
    sky
}

/// Only the players in a downpour see its rain. For everybody else the level stays as it is.
fn rain_on(host: &mut dyn ServerHost, given: &mut HashMap<u128, [f32; 2]>, player: PlayerRef, warm: Warm, level: (f32, f32)) {
    let id = player.uuid();
    if warm.rain <= 0.01 {
        if given.remove(&id).is_some() {
            player.reset_weather(host);
            let _ = GIVEN.remove(host, Holder::Player(id));
        }
        return;
    }
    let want = [level.0.max(warm.rain), level.1.max(warm.storm * warm.rain)];
    let same = given.get(&id).is_some_and(|had| had.iter().zip(want).all(|(a, b)| (a - b).abs() < UNSEEN));
    if !same && player.set_weather(host, want[0], want[1]) {
        let _ = GIVEN.set(host, Holder::Player(id), want);
        given.insert(id, want);
    }
}

/// Lightning that burns nothing, and rain that puts out fires.
fn storm(host: &mut dyn ServerHost, level: LevelRef, [x, y, z]: [f64; 3], warm: Warm, dice: &mut Dice) {
    if dice.unit() < 0.07 * warm.storm {
        let (turn, away) = (dice.unit() * std::f32::consts::TAU, 50. + 120. * dice.unit());
        let at = [x + f64::from(turn.cos() * away), y, z + f64::from(turn.sin() * away)].map(|v| v.floor() as i32);
        if let Some([x, y, z]) = level.lightning_target(host, at) {
            level.strike_lightning(host, [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5], true);
        }
    }
    let columns: Vec<_> = (0..32)
        .map(|_| ((x as i32) + dice.within(24.) as i32, (z as i32) + dice.within(24.) as i32))
        .collect();
    let Ok(tops) = host.surface_heights(super::OVERWORLD, &columns, Heightmap::MotionBlocking) else {
        return;
    };
    for ((x, z), top) in columns.into_iter().zip(tops) {
        let Some(top) = top else { continue };
        let pos = [x, top, z];
        let burns = level
            .block_state(host, pos)
            .and_then(|b| host.block_state_string(b))
            .is_some_and(|name| FIRES.contains(&name.split('[').next().unwrap_or_default()));
        if burns && let Some(air) = host.block_state_id(AIR) {
            let _ = level.set_block(host, pos, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }
}

/// Dust devils pick up what lies on the ground.
#[allow(clippy::too_many_arguments)]
fn whirl(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, salt: u32, at: [f64; 3], game: f64, warm: Warm, rain: f32) {
    let wind = warm.wind[0].hypot(warm.wind[1]);
    let busy = devils::busy(warm.sun, wind, rain.max(warm.rain));
    for devil in devils::near(salt, [at[0], at[2]], game, busy, 56.) {
        let column = devil.at.map(|v| v.floor() as i32);
        let Some(top) = host
            .surface_heights(super::OVERWORLD, &[(column[0], column[1])], Heightmap::MotionBlocking)
            .ok()
            .and_then(|v| v.into_iter().next().flatten())
        else {
            continue;
        };
        let foot = [devil.at[0], f64::from(top), devil.at[1]];
        // The client of the player does the tossing.
        if devils::swirl(&devil, std::array::from_fn(|i| at[i] - foot[i])).is_some() && player.is_spectator(host) == Some(false) {
            earn(host, player, "weatherfront:devil");
        }
        let wide = devils::RADIUS * 2.2;
        let low = [foot[0] - wide, foot[1] - 1.5, foot[2] - wide];
        let high = [foot[0] + wide, foot[1] + devil.height(), foot[2] + wide];
        for thing in level.entities_in(host, low, high).unwrap_or_default() {
            if !thing.kind(host).is_some_and(|k| k.id(host) == "minecraft:item") {
                continue;
            }
            let Some(p) = thing.position(host) else { continue };
            if let Some(push) = devils::swirl(&devil, std::array::from_fn(|i| p[i] - foot[i])) {
                thing.set_velocity(host, push);
            }
        }
    }
}

const WORDS: [&str; 5] = ["sandstorm", "downpour", "cyclone", "heatwave", "clear"];

pub fn commands(e: &mut RegisterCommandsEvent<'_>) {
    for word in WORDS {
        let mut command = Command::new(&format!("weatherfront {word}"));
        command.level = 2;
        e.commands.push(command);
    }
}

pub fn run(host: &mut dyn ServerHost, e: &RunModCommandEvent<'_>) -> Flow {
    let words = &e.command.literals;
    if words.first().is_none_or(|k| k != "weatherfront") {
        return Flow::Continue;
    }
    let word = words.get(1).map_or("", String::as_str);
    let answer = |key: &str| Text::translate(format!("command.weatherfront.{key}"), vec![]);
    match order(host, e, word) {
        Ok(player) => {
            let _ = player.tell(host, answer(word));
        }
        Err(key) => {
            let _ = host.mod_command_fail(answer(key));
        }
    }
    Flow::Cancel
}

fn order(host: &mut dyn ServerHost, e: &RunModCommandEvent<'_>, word: &str) -> Result<PlayerRef, &'static str> {
    let player = e.command.player().ok_or("player")?;
    let level = player.entity().level(host).ok_or("player")?;
    if level.dimension().id(host).as_deref() != Some(super::OVERWORLD) {
        return Err("overworld");
    }
    let at = place(host, player).ok_or("player")?;
    let now = level.game_time(host).ok_or("player")?;
    let lands = around(host, level, at);
    let flat = [at[0], at[2]];
    let mut s = state();
    let mut dice = Dice(now as u64 ^ player.uuid() as u64);
    let kind = match word {
        "sandstorm" if lands.arid + lands.savanna < 0.3 => return Err("dry"),
        "heatwave" if lands.arid + lands.savanna < 0.3 => return Err("dry"),
        "downpour" | "cyclone" if lands.tropic < 0.3 => return Err("tropic"),
        "sandstorm" => Kind::Sand,
        "downpour" => Kind::Downpour,
        "cyclone" => Kind::Cyclone,
        "heatwave" => {
            s.wave_until = now + 6000;
            return Ok(player);
        }
        _ => {
            s.fronts.clear();
            s.wave_until = 0;
            s.quiet_until = now + LATE;
            return Ok(player);
        }
    };
    s.fronts.retain(|f| !f.matters(flat, now as f64));
    launch(&mut s, kind, flat, now, &mut dice);
    Ok(player)
}
