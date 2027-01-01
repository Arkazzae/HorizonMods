//! Fulgurite: sand that lightning melted into tubes of glass. Tubes that touch the open sky pass the light of the hour on
//! to all the glass they are joined with, however far it is, and it falls out of every open end. Where the glass runs
//! through rock, a beat of light goes along it, away from the sky.
use super::{
    Property, beam,
    flash::{CHARGED, Cell, Charge, Spark, Wave},
    lamps,
};
use crate::{
    Pos,
    achievements::earn,
    mobs::{Point, stack},
    place::{Dice, mix},
};
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    sync::{Mutex, OnceLock},
};

const BOTTLE: &str = "deepwild:bottled_lightning";
const FLUFF: &str = "deepwild:static_fluff";
pub const TUBE: &str = "deepwild:fulgurite";
/// The light that falls from an open end to the ground, block by block, as bubbles rise over soul sand.
pub const SHAFT: &str = "deepwild:shaft";
/// What fulgurite lies in: the block, and the same block with glass inside. These only have a beat, which is the same at
/// every hour, so they stay as they are when the hour changes.
pub const HOSTS: [(&str, &str); 16] = [
    ("minecraft:sand", "deepwild:fulgurite_sand"),
    ("minecraft:red_sand", "deepwild:fulgurite_red_sand"),
    ("minecraft:sandstone", "deepwild:fulgurite_sandstone"),
    ("minecraft:smooth_sandstone", "deepwild:fulgurite_smooth_sandstone"),
    ("minecraft:red_sandstone", "deepwild:fulgurite_red_sandstone"),
    ("minecraft:smooth_red_sandstone", "deepwild:fulgurite_smooth_red_sandstone"),
    ("minecraft:terracotta", "deepwild:fulgurite_terracotta"),
    ("minecraft:orange_terracotta", "deepwild:fulgurite_orange_terracotta"),
    ("minecraft:white_terracotta", "deepwild:fulgurite_white_terracotta"),
    ("minecraft:yellow_terracotta", "deepwild:fulgurite_yellow_terracotta"),
    ("minecraft:stone", "deepwild:fulgurite_stone"),
    ("minecraft:andesite", "deepwild:fulgurite_andesite"),
    ("minecraft:diorite", "deepwild:fulgurite_diorite"),
    ("minecraft:granite", "deepwild:fulgurite_granite"),
    ("minecraft:tuff", "deepwild:fulgurite_tuff"),
    ("minecraft:deepslate", "deepwild:fulgurite_deepslate"),
];
/// The block with glass that fits best into a block of the world.
pub fn host(name: &str) -> &'static str {
    let short = name.strip_prefix("minecraft:").unwrap_or(name);
    let like = HOSTS.iter().find(|(rock, _)| *rock == name).map(|(_, host)| *host);
    like.unwrap_or(match short {
        _ if short.ends_with("terracotta") => "deepwild:fulgurite_terracotta",
        _ if short.starts_with("deepslate") => "deepwild:fulgurite_deepslate",
        _ => "deepwild:fulgurite_stone",
    })
}

pub const SIDES: [(&str, Pos); 6] = [
    ("up", [0, 1, 0]),
    ("down", [0, -1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("east", [1, 0, 0]),
    ("west", [-1, 0, 0]),
];
/// How many ways there are to join six sides.
const JOINS: usize = 64;
/// A tube that only goes up: an open end that hangs.
const TIP: usize = 1;
const GLOW: [&str; 8] = ["dark", "night", "low", "storm", "dusk", "high", "day", "flash"];
const FLASH: usize = 7;
/// How far the beat in the rock is ahead of the glass before it. The pictures have the same names. Lightning stops it.
const BEAT: [&str; 6] = ["still", "a", "b", "c", "d", "flash"];
const BEATS: i32 = 4;
const STRUCK: usize = 5;
/// So many blocks of glass have the same beat.
const STRIDE: i32 = 2;

/// Lightning flashes through glass that is so near, but only through so many networks, for their blocks change twice.
const STRIKES: i32 = 96;
const FLASHES: usize = 6;
/// The flash gets so much later with every block from the strike, in ticks.
const LATER: i32 = 24;
/// Glass that a spark has lit shines like this, and the spark goes so far along it.
const KINDLED: usize = 5;
const KINDLES: i32 = 48;
/// Ticks between two sparks of charged glass, and between two crackles.
const SPARKS: i64 = 3;
const CRACKLES: i64 = 50;
/// How far light falls out of an end. It reaches 15 blocks, so a few lamps on the way are enough.
pub const DEEPEST: i32 = 64;
pub const LAMPS: usize = 6;
/// A network longer than this stops there.
const LONGEST: usize = 4096;
/// Something may have been built over an inlet. So often, in ticks, they are looked at.
const LOOKS: i64 = 40;

pub fn beside([x, y, z]: Pos, [a, b, c]: Pos) -> Pos {
    [x + a, y + b, z + c]
}
pub fn opposite(side: usize) -> usize {
    side ^ 1
}
/// The beat of glass that is so many blocks away from the sky. Glass on the way up to it has a distance below zero.
pub fn beat(far: i32) -> &'static str {
    BEAT[phase(far)]
}
fn phase(far: i32) -> usize {
    far.div_euclid(STRIDE).rem_euclid(BEATS) as usize + 1
}
/// The six sides as a block state has them, with the bits of `joins` in the order of `SIDES`.
pub fn sides(joins: usize) -> [Property; 6] {
    std::array::from_fn(|i| (SIDES[i].0, super::flag(joins >> i & 1 == 1)))
}
fn written(joins: usize) -> String {
    sides(joins).map(|(name, on)| format!("{name}={on}")).join(",")
}
fn is_glass(block: Option<&str>) -> bool {
    block.is_some_and(|b| b == TUBE || HOSTS.iter().any(|(_, host)| *host == b))
}
/// The light of the sky as the game darkens it, 4 to 15, as one of the steps of `GLOW`.
fn hour(day_time: i64, rain: f32, thunder: f32) -> usize {
    let day = (day_time.rem_euclid(24000) as f64 / 24000. - 0.25).rem_euclid(1.);
    let angle = (day * 2. + 0.5 - (day * std::f64::consts::PI).cos() / 2.) / 3.;
    let bright = ((angle * std::f64::consts::TAU).cos() * 2. + 0.5).clamp(0., 1.);
    let bright = bright * (1. - f64::from(rain) * 5. / 16.) * (1. - f64::from(thunder) * 5. / 16.);
    match 15 - ((1. - bright) * 11.) as i32 {
        ..=5 => 1,
        7..=13 if rain > 0.5 => 3,
        6..=8 => 2,
        9..=11 => 4,
        12..=13 => 5,
        _ => 6,
    }
}

/// What a state says: the sides it joins, its glow or its beat, and the rock it lies in, 0 for none.
#[derive(Clone, Copy)]
struct Glass {
    joins: usize,
    glow: usize,
    host: usize,
}
/// All the states there are.
struct States {
    tubes: Vec<[BlockState; 8]>,
    /// By rock and sides.
    veins: Vec<Vec<[BlockState; 6]>>,
    /// What glass may lie in, as numbers of `HOSTS`.
    rocks: HashMap<BlockState, usize>,
    read: HashMap<BlockState, Glass>,
    /// By glow: a plain block of light, and one that is a lamp.
    shafts: Vec<[BlockState; 2]>,
    /// Day lamps by charge, dark and lit.
    lamps: Vec<[BlockState; 2]>,
    air: BlockState,
    /// Free for the light to fall through.
    empty: HashSet<BlockState>,
}
impl States {
    fn read(h: &dyn ServerHost) -> Option<Self> {
        let state = |name: &str| h.block_state_id(name);
        let (mut tubes, mut read) = (Vec::new(), HashMap::new());
        let mut veins = vec![Vec::new(); HOSTS.len()];
        for joins in 0..JOINS {
            let sides = written(joins);
            let mut row = Vec::new();
            for (glow, name) in GLOW.iter().enumerate() {
                let state = state(&format!("{TUBE}[glow={name},{sides}]"))?;
                read.insert(state, Glass { joins, glow, host: 0 });
                row.push(state);
            }
            tubes.push(row.try_into().ok()?);
            for (i, (_, host)) in HOSTS.iter().enumerate() {
                let mut row = Vec::new();
                for (glow, name) in BEAT.iter().enumerate() {
                    let state = state(&format!("{host}[beat={name},{sides}]"))?;
                    read.insert(state, Glass { joins, glow, host: i + 1 });
                    row.push(state);
                }
                veins[i].push(row.try_into().ok()?);
            }
        }
        let shafts = GLOW.iter().map(|glow| {
            let shaft = |lamp: bool| state(&format!("{SHAFT}[glow={glow},lamp={lamp}]"));
            Some([shaft(false)?, shaft(true)?])
        });
        let shafts = shafts.collect::<Option<Vec<_>>>()?;
        let rocks = HOSTS.iter().enumerate().filter_map(|(i, (rock, _))| Some((state(rock)?, i))).collect();
        let air = state("minecraft:air")?;
        let empty = shafts.iter().flatten().copied().chain([air, state("minecraft:cave_air")?]).chain(beam::blocks(h)?).collect();
        Some(Self { tubes, veins, rocks, read, shafts, lamps: lamps::states(h)?, air, empty })
    }
    fn of(&self, Glass { joins, glow, host }: Glass) -> BlockState {
        if host == 0 { self.tubes[joins][glow] } else { self.veins[host - 1][joins][glow] }
    }
}

#[derive(Default)]
struct Net {
    /// Glass whose network has to be looked at.
    dirty: Vec<Pos>,
    /// The same for later: light takes a moment to arrive in a chunk that was loaded.
    later: Vec<(Pos, i64)>,
    /// Tubes that touch the open sky.
    inlets: HashSet<Pos>,
    now: usize,
    /// Where lightning struck, and whether it leaves a charge.
    strikes: Vec<(Pos, bool)>,
    waves: Vec<Wave>,
    charges: Vec<Charge>,
    /// Glass that somebody touched who was full of static, and the glass that is lit by that.
    touched: Vec<Pos>,
    sparks: Vec<Spark>,
}
static STATES: OnceLock<Option<States>> = OnceLock::new();
static SPARK: OnceLock<ParticleKey> = OnceLock::new();
static NET: Mutex<Option<Net>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(TUBE);
    r.block_part(key, Tube);
    for (_, host) in HOSTS {
        let key = r.block_key(host);
        r.block_part(key, Vein(host));
    }
    let key = r.block_key(SHAFT);
    r.block_part(key, Shaft);
    let _ = SPARK.set(r.particle_key("minecraft:electric_spark"));
}
pub fn clear() {
    *NET.lock().unwrap() = None;
}
pub fn disturb(at: Pos) {
    NET.lock().unwrap().get_or_insert_default().dirty.push(at);
}
/// Glass in a chunk that was just loaded.
pub fn loaded(glass: impl Iterator<Item = Pos>, now: i64) {
    let mut lock = NET.lock().unwrap();
    let net = lock.get_or_insert_default();
    net.later.extend(glass.flat_map(|at| [20, 200].map(|wait| (at, now + wait))));
}

/// Changes that the neighbours need not hear of, for they are changed here too.
pub fn quiet() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE | BlockUpdateFlags::SKIP_ON_PLACE
}

/// Glass that is joined together, and where it meets the sky.
struct Web {
    members: Vec<(Pos, Glass)>,
    inlets: Vec<Pos>,
    /// Some of it lies in chunks that are not there.
    partial: bool,
}

impl Net {
    fn glass(h: &dyn ServerHost, l: LevelRef, states: &States, at: Pos) -> Option<Glass> {
        states.read.get(&l.block_state(h, at)?).copied()
    }
    fn web(h: &dyn ServerHost, l: LevelRef, states: &States, from: Pos, first: Glass, seen: &mut HashSet<Pos>) -> Web {
        let mut web = Web { members: vec![(from, first)], inlets: Vec::new(), partial: false };
        seen.insert(from);
        let mut i = 0;
        while i < web.members.len() && web.members.len() < LONGEST {
            let (at, Glass { joins, host, .. }) = web.members[i];
            i += 1;
            let mut sky = false;
            for (side, (_, by)) in SIDES.iter().enumerate() {
                let next = beside(at, *by);
                if joins >> side & 1 == 1 {
                    if seen.contains(&next) {
                        continue;
                    }
                    match l.block_state(h, next) {
                        None => web.partial = true,
                        Some(state) => {
                            if let Some(glass) = states.read.get(&state) {
                                seen.insert(next);
                                web.members.push((next, *glass));
                            }
                        }
                    }
                } else if Self::lets_in(joins, host, side) {
                    sky = sky || l.brightness(h, LightLayer::Sky, next) == Some(15);
                }
            }
            if sky {
                web.inlets.push(at);
            }
        }
        web
    }

    /// Whether light can come in through a side that joins nothing. In rock only the mouth lets it in, across from the one
    /// side that the glass goes on to.
    fn lets_in(joins: usize, host: usize, side: usize) -> bool {
        host == 0 || joins == 1 << opposite(side)
    }
    /// Whether an inlet still sees the sky. Cheap, unlike a walk through all the glass behind it.
    fn is_open(h: &dyn ServerHost, l: LevelRef, states: &States, at: Pos) -> bool {
        let Some(Glass { joins, host, .. }) = Self::glass(h, l, states, at) else { return false };
        (0..6).any(|side| {
            let free = joins >> side & 1 == 0 && Self::lets_in(joins, host, side);
            free && l.brightness(h, LightLayer::Sky, beside(at, SIDES[side].1)) == Some(15)
        })
    }
    /// How far every block of glass is from these, along the glass.
    fn distances(web: &Web, from: &[Pos]) -> HashMap<Pos, i32> {
        let joins: HashMap<Pos, usize> = web.members.iter().map(|(at, glass)| (*at, glass.joins)).collect();
        let mut far: HashMap<Pos, i32> = from.iter().map(|at| (*at, 0)).collect();
        let mut queue: VecDeque<Pos> = from.iter().copied().collect();
        while let Some(at) = queue.pop_front() {
            for (side, (_, by)) in SIDES.iter().enumerate() {
                let next = beside(at, *by);
                if joins[&at] >> side & 1 == 1 && joins.contains_key(&next) && !far.contains_key(&next) {
                    far.insert(next, far[&at] + 1);
                    queue.push_back(next);
                }
            }
        }
        far
    }

    /// A day lamp lights up before its glass gets darker, or the crops around it would not survive that.
    fn warn(h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos, state: BlockState, glow: usize) {
        let lamp = states.lamps.iter().position(|lamp| lamp.contains(&state));
        if let Some(charge) = lamp.filter(|_| glow != FLASH) {
            let next = states.lamps[charge][usize::from(lamps::shines(charge as u8, GLOW[glow]))];
            if state != next {
                let _ = l.set_block(h, at, next, quiet());
            }
        }
    }
    /// The light under an open end.
    fn pour(h: &mut dyn ServerHost, l: LevelRef, states: &States, [x, y, z]: Pos, glow: usize) {
        let mut column = Vec::new();
        let mut ground = None;
        for down in 1..DEEPEST {
            let below = [x, y - down, z];
            match l.block_state(h, below) {
                Some(state) if states.empty.contains(&state) => column.push((below, state)),
                Some(state) => {
                    Self::warn(h, l, states, below, state, glow);
                    ground = Some(below);
                    break;
                }
                None => break,
            }
        }
        beam::fall([x, y, z], ground, glow);
        let last = column.len().saturating_sub(1);
        for (i, (below, state)) in column.into_iter().enumerate() {
            // One lamp in the middle of every few blocks, and one at the ground if the last is far.
            let lamp = i % LAMPS == LAMPS / 2 || (i == last && i % LAMPS < LAMPS / 2);
            let next = if glow == 0 { states.air } else { states.shafts[glow][usize::from(lamp)] };
            if state != next {
                let _ = l.set_block(h, below, next, quiet());
            }
        }
    }

    fn tick(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States) {
        let now = l.game_time(h).unwrap_or(0);
        let (rain, thunder) = l.weather(h).unwrap_or((0., 0.));
        let glow = hour(l.day_time(h).unwrap_or(6000), rain, thunder);
        if glow != self.now {
            self.now = glow;
            self.dirty.extend(self.inlets.iter().copied());
        } else if now % LOOKS == 0 {
            self.dirty.extend(self.inlets.iter().copied().filter(|at| !Self::is_open(h, l, states, *at)));
        }
        let dirty = &mut self.dirty;
        self.later.retain(|(at, due)| {
            if *due <= now {
                dirty.push(*at);
            }
            *due > now
        });
        self.charges.retain(|charge| {
            if charge.end <= now {
                dirty.extend(&charge.tips);
            }
            charge.end > now
        });
        let mut faded = HashSet::new();
        self.sparks.retain(|spark| {
            // Glass that was saved while it was lit goes out when its chunk is back.
            let over = spark.end <= now && l.is_loaded(h, spark.from);
            if over {
                faded.extend(spark.glass.keys().copied());
            }
            !over
        });
        dirty.extend(&faded);
        // Glass that a flash is in right now. It has to stay bright until the flash has passed.
        let held: HashSet<Pos> = if dirty.is_empty() { HashSet::new() } else { self.waves.iter().flat_map(Wave::held).collect() };
        let mut seen = HashSet::new();
        for from in std::mem::take(&mut self.dirty) {
            if seen.contains(&from) {
                continue;
            }
            let Some(first) = Self::glass(h, l, states, from) else {
                self.inlets.remove(&from);
                continue;
            };
            let web = Self::web(h, l, states, from, first, &mut seen);
            // What is missing may be the way to the sky. It is looked at again when its chunk comes back.
            if web.partial && web.inlets.is_empty() {
                for (at, glass) in web.members.into_iter().filter(|(at, glass)| glass.host == 0 && faded.contains(at)) {
                    let _ = l.set_block(h, at, states.of(Glass { glow: self.now, ..glass }), quiet());
                    if glass.joins == TIP {
                        Self::pour(h, l, states, at, self.now);
                    }
                }
                continue;
            }
            let open = !web.inlets.is_empty();
            let want = if open { self.now } else { 0 };
            // Glass that beats already keeps its place in the beat, so only new glass is counted, and glass that was saved
            // in the middle of a flash.
            let is_new = |at: &Pos, glass: &Glass| glass.host > 0 && (glass.glow == 0 || (glass.glow == STRUCK && !held.contains(at)));
            let fresh = open && web.members.iter().any(|(at, glass)| is_new(at, glass));
            let far = if fresh { Self::distances(&web, &web.inlets) } else { HashMap::new() };
            for (at, glass) in web.members {
                self.inlets.remove(&at);
                let spark = self.sparks.iter().find_map(|spark| spark.glass.get(&at).copied());
                let lit = if spark.is_some() { want.max(KINDLED) } else { want };
                let glow = match glass.host {
                    _ if !open && spark.is_none() => 0,
                    0 if held.contains(&at) || (glass.joins == TIP && self.is_charged(at)) => FLASH,
                    0 => lit,
                    _ if !is_new(&at, &glass) => glass.glow,
                    _ => phase(far.get(&at).copied().or(spark).unwrap_or(0)),
                };
                if glass.glow != glow {
                    let _ = l.set_block(h, at, states.of(Glass { glow, ..glass }), quiet());
                }
                if glass.host == 0 && glass.joins == TIP {
                    Self::pour(h, l, states, at, if lit > 0 && held.contains(&at) { FLASH } else { lit });
                }
            }
            self.inlets.extend(web.inlets);
        }
        for (at, charges) in std::mem::take(&mut self.strikes) {
            self.struck(h, l, states, at, charges, now);
        }
        for at in std::mem::take(&mut self.touched) {
            self.kindle(h, l, states, at, now);
        }
        self.run(h, l, states, now);
        if now % SPARKS == 0 && !self.charges.is_empty() {
            self.sparkle(h, l, states, now);
        }
    }

    fn is_charged(&self, tip: Pos) -> bool {
        self.charges.iter().any(|charge| charge.tips.contains(&tip))
    }
    /// Lightning struck: a flash sets off in the glass around it.
    fn struck(&mut self, h: &dyn ServerHost, l: LevelRef, states: &States, from: Pos, charges: bool, now: i64) {
        let mut seen = HashSet::new();
        let mut left = FLASHES;
        for (far, inlet) in near(&self.inlets, from, STRIKES) {
            if left == 0 {
                break;
            }
            if seen.contains(&inlet) {
                continue;
            }
            let Some(first) = Self::glass(h, l, states, inlet) else { continue };
            let web = Self::web(h, l, states, inlet, first, &mut seen);
            left -= 1;
            if charges {
                let glass: Vec<Pos> = web.members.iter().map(|(at, _)| *at).collect();
                let tips = web.members.iter().filter(|(_, glass)| glass.host == 0 && glass.joins == TIP).map(|(at, _)| *at).collect();
                self.charges.retain(|charge| !charge.glass.contains(&inlet));
                self.charges.push(Charge { glass, tips, end: now + CHARGED });
            }
            if !self.waves.iter().any(|wave| wave.runs_in(inlet)) {
                let way = Self::distances(&web, &web.inlets);
                let cells = web.members.iter().filter_map(|(at, glass)| Some(Cell { at: *at, far: *way.get(at)?, was: glass.glow }));
                self.waves.push(Wave::new(cells.collect(), now + i64::from(far.isqrt() / LATER)));
            }
        }
    }
    /// A spark runs through the glass from where it was touched, and the glass stays lit for a while. There is too little of
    /// it for a bottle.
    fn kindle(&mut self, h: &dyn ServerHost, l: LevelRef, states: &States, from: Pos, now: i64) -> Option<()> {
        let web = Self::web(h, l, states, from, Self::glass(h, l, states, from)?, &mut HashSet::new());
        let mut glass = Self::distances(&web, &[from]);
        glass.retain(|_, far| *far <= KINDLES);
        if !self.waves.iter().any(|wave| wave.runs_in(from)) {
            let cells = web.members.iter().filter_map(|(at, old)| Some(Cell { at: *at, far: *glass.get(at)?, was: old.glow }));
            self.waves.push(Wave::new(cells.collect(), now));
        }
        self.sparks.retain(|spark| !spark.glass.contains_key(&from));
        self.sparks.push(Spark { from, glass, end: now + CHARGED });
        Some(())
    }
    /// What a tube goes back to after a flash.
    fn rest(&self, at: Pos) -> usize {
        if self.sparks.iter().any(|spark| spark.glass.contains_key(&at)) { self.now.max(KINDLED) } else { self.now }
    }
    /// The flashes move on.
    fn run(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States, now: i64) {
        let mut waves = std::mem::take(&mut self.waves);
        for wave in &mut waves {
            let [lit, dark] = wave.step(now);
            for (i, flash) in lit.map(|i| (i, true)).chain(dark.map(|i| (i, false))) {
                let Cell { at, far, was } = wave.cells()[i];
                let Some(glass) = Self::glass(h, l, states, at) else { continue };
                let is_tip = glass.host == 0 && glass.joins == TIP;
                let glow = match (glass.host, flash) {
                    (0, true) => FLASH,
                    (0, false) if is_tip && self.is_charged(at) => FLASH,
                    (0, false) => self.rest(at),
                    (_, true) => STRUCK,
                    (_, false) if (1..STRUCK).contains(&was) => was,
                    (_, false) => phase(far),
                };
                if glass.glow != glow {
                    let _ = l.set_block(h, at, states.of(Glass { glow, ..glass }), quiet());
                }
                if is_tip {
                    Self::pour(h, l, states, at, if flash { FLASH } else { self.rest(at) });
                    if flash {
                        let at = at.map(|v| f64::from(v) + 0.5);
                        l.play_sound(h, "deepwild:block.fulgurite.strike", at, SoundSource::Blocks, 1.6, 1.);
                    }
                }
            }
            if wave.is_over() {
                // The glass may have been broken or covered in the meantime.
                self.dirty.extend(wave.cells().first().into_iter().chain(wave.cells().last()).map(|cell| cell.at));
            }
        }
        waves.retain(|wave| !wave.is_over());
        self.waves = waves;
    }
    /// Sparks jump out of charged glass, mostly out of its ends.
    fn sparkle(&self, h: &mut dyn ServerHost, l: LevelRef, states: &States, now: i64) {
        let Some(spark) = SPARK.get().map(|key| ParticleOptions::simple(*key)) else { return };
        for Charge { glass, tips, .. } in &self.charges {
            let mut dice = Dice(now as u64 ^ u64::from(mix(glass[0])) << 20);
            let mut pick = |all: &[Pos]| (!all.is_empty()).then(|| all[dice.roll(0, all.len() as i32 - 1) as usize]);
            if let Some(tip) = pick(tips) {
                let [x, y, z] = tip.map(|v| f64::from(v) + 0.5);
                l.send_particles(h, &spark, None, [x, y - 0.5, z], [0.16, 0.22, 0.16], 0.04, 2);
                if now % CRACKLES < SPARKS {
                    l.play_sound(h, "deepwild:block.fulgurite.crackle", [x, y, z], SoundSource::Blocks, 0.5, 1.);
                }
            }
            for at in [pick(glass), pick(glass), pick(glass)].into_iter().flatten() {
                let bare = SIDES.iter().filter(|(_, by)| l.block_state(h, beside(at, *by)).is_some_and(|state| states.empty.contains(&state)));
                if let Some((_, by)) = bare.min_by_key(|(_, by)| mix(beside(at, *by)) ^ now as u32) {
                    let spot = std::array::from_fn(|i| f64::from(at[i]) + 0.5 + f64::from(by[i]) * 0.56);
                    let spread = by.map(|v| if v == 0 { 0.2 } else { 0.01 });
                    l.send_particles(h, &spark, None, spot, spread, 0.03, 2);
                }
            }
        }
    }
}
/// The inlets around a place, the nearest first, with the square of how far they are on the map.
fn near(inlets: &HashSet<Pos>, [x, _, z]: Pos, reach: i32) -> Vec<(i32, Pos)> {
    let far = |at: &Pos| (at[0] - x).saturating_pow(2).saturating_add((at[2] - z).saturating_pow(2));
    let mut near: Vec<_> = inlets.iter().map(|at| (far(at), *at)).filter(|(far, _)| *far < reach * reach).collect();
    near.sort_unstable();
    near
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if h.level("minecraft:overworld") != Some(l) {
        return;
    }
    // Nothing the host is asked for here comes back into this module: every change is quiet.
    let Some(states) = states(h) else { return };
    let mut net = NET.lock().unwrap().take().unwrap_or_default();
    net.tick(h, l, states);
    let mut lock = NET.lock().unwrap();
    if let Some(new) = lock.take() {
        net.dirty.extend(new.dirty);
        net.later.extend(new.later);
        net.strikes.extend(new.strikes);
        net.touched.extend(new.touched);
    }
    *lock = Some(net);
}
/// Lightning flashes through the glass around it, in the next tick.
pub fn strike(at: Pos, charges: bool) {
    NET.lock().unwrap().get_or_insert_default().strikes.push((at, charges));
}
/// Somebody full of static touches this glass, and a spark jumps over to it.
pub fn touch(h: &mut dyn ServerHost, l: LevelRef, from: Point, at: Pos) {
    NET.lock().unwrap().get_or_insert_default().touched.push(at);
    let to = at.map(|v| f64::from(v) + 0.5);
    if let Some(spark) = SPARK.get().map(|key| ParticleOptions::simple(*key)) {
        // A crooked line.
        for step in 0..=10 {
            let bend = |salt: i32| f64::from(mix([step, salt, at[0] ^ at[2]]) % 100) / 400. - 0.125;
            let on = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * f64::from(step) / 10. + bend(i as i32));
            l.send_particles(h, &spark, None, on, [0.02; 3], 0.01, 2);
        }
    }
    l.play_sound(h, "deepwild:entity.frizzle.spark", to, SoundSource::Blocks, 1., 1.);
}
/// The nearest glass around a place that gives little light now, and shows on some side.
pub fn dark(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos, reach: i32) -> Option<Pos> {
    let states = states(h)?;
    let is_dark = |at: Pos| {
        let glass = Net::glass(h, l, states, at)?;
        let bare = || SIDES.iter().any(|(_, by)| l.block_state(h, beside(at, *by)).is_some_and(|state| states.empty.contains(&state)));
        (glass.glow < if glass.host == 0 { KINDLED - 1 } else { 1 } && bare()).then_some(at)
    };
    let around = (-2..=reach).flat_map(|up| (-reach..=reach).flat_map(move |a| (-reach..=reach).map(move |b| [a, up, b])));
    let near = around.filter_map(|[a, up, b]| Some((a * a + up * up + b * b, is_dark([x + a, y + up, z + b])?)));
    near.min().map(|(_, at)| at)
}
/// Tubes near a place that touch the open sky.
pub fn inlets(at: Pos, reach: i32) -> Vec<Pos> {
    let lock = NET.lock().unwrap();
    lock.as_ref().map_or_else(Vec::new, |net| near(&net.inlets, at, reach).into_iter().map(|(_, at)| at).collect())
}
/// What time it is over the glass, as one of the steps of `GLOW`.
pub fn now() -> &'static str {
    GLOW[NET.lock().unwrap().as_ref().map_or(0, |net| net.now)]
}

fn states(h: &dyn ServerHost) -> Option<&'static States> {
    STATES.get_or_init(|| States::read(h)).as_ref()
}
/// Light that falls from an open end, at every hour.
pub fn falling(h: &dyn ServerHost) -> Option<Vec<BlockState>> {
    Some(states(h)?.shafts.iter().flatten().copied().collect())
}
/// Tubes and falling light that aren't dark.
pub fn lit(h: &dyn ServerHost) -> Option<HashSet<BlockState>> {
    let states = states(h)?;
    Some(states.tubes.iter().flat_map(|row| &row[1..]).chain(states.shafts[1..].iter().flatten()).copied().collect())
}
/// A beam with this glow falls on a block that may be a day lamp.
pub fn warn(h: &mut dyn ServerHost, l: LevelRef, at: Pos, glow: usize) {
    if let (Some(states), Some(state)) = (states(h), l.block_state(h, at)) {
        Net::warn(h, l, states, at, state, glow);
    }
}
pub fn is_empty(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    states(h).zip(l.block_state(h, at)).is_some_and(|(states, state)| states.empty.contains(&state))
}
/// Whether glass may lie in this block.
pub fn is_rock(h: &dyn ServerHost, l: LevelRef, at: Pos) -> bool {
    states(h).zip(l.block_state(h, at)).is_some_and(|(states, state)| states.rocks.contains_key(&state))
}
/// Puts new glass into rock, and a tube on top of it.
pub fn melt(h: &mut dyn ServerHost, l: LevelRef, glass: &BTreeMap<Pos, usize>, stub: Option<Pos>) {
    let Some(states) = states(h) else { return };
    for (at, joins) in glass {
        if let Some(host) = l.block_state(h, *at).and_then(|state| states.rocks.get(&state)) {
            let _ = l.set_block(h, *at, states.veins[*host][*joins][0], quiet());
            disturb(*at);
        }
    }
    if let Some(at) = stub {
        let _ = l.set_block(h, at, states.tubes[1 << 1][0], quiet());
        disturb(at);
    }
}

/// Puts the lightning that is left in this glass into a bottle.
fn fill(h: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    if click.stack?.item().id(h) != "minecraft:glass_bottle" {
        return None;
    }
    let who = h.player(click.player)?;
    let living = LivingRef::new(who.entity());
    let held = living.hand_item(h, click.hand)?;
    let full = stack(h, BOTTLE, 1)?;
    {
        let mut lock = NET.lock().unwrap();
        let net = lock.as_mut()?;
        let i = net.charges.iter().position(|charge| charge.glass.contains(&click.pos))?;
        let charge = net.charges.swap_remove(i);
        net.dirty.extend(charge.tips);
    }
    if who.is_creative(h) == Some(true) {
        who.give_stack(h, full).ok()?;
    } else if let Some(rest) = held.shrink(1) {
        living.set_hand_item(h, click.hand, Some(rest)).ok()?;
        who.give_stack(h, full).ok()?;
    } else {
        living.set_hand_item(h, click.hand, Some(full)).ok()?;
    }
    who.entity().play_sound(h, "deepwild:item.bottled_lightning.fill", 1., 1.);
    earn(h, who, "deepwild:bottle");
    Some(InteractionResult::SuccessServer)
}
/// Static fluff gives its spark to the glass.
fn rub(h: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    if click.stack?.item().id(h) != FLUFF {
        return None;
    }
    let who = h.player(click.player)?;
    let living = LivingRef::new(who.entity());
    let held = living.hand_item(h, click.hand)?;
    if who.is_creative(h) != Some(true) {
        living.set_hand_item(h, click.hand, held.shrink(1)).ok()?;
    }
    let l = who.entity().level(h)?;
    let [x, y, z] = who.entity().position(h)?;
    touch(h, l, [x, y + 1.1, z], click.pos);
    Some(InteractionResult::SuccessServer)
}

/// The glass around a place, as the sides that a new block of glass joins there.
fn around(level: &dyn LevelHost, at: Pos) -> usize {
    let glass = |by: Pos| is_glass(level.block_state(beside(at, by)).and_then(|s| level.state_block(s)));
    SIDES.iter().enumerate().map(|(side, (_, by))| usize::from(glass(*by)) << side).sum()
}
/// Joins or loses the side that changed. The other sides wait for their own turn: a block that was just put between two
/// tubes is known to one of them first.
fn mended(level: &dyn LevelHost, e: &UpdateShapeEvent) -> Option<String> {
    let is = |state, key: &str| level.state_property(state, key) == Some("true");
    let own = SIDES.iter().enumerate().map(|(side, (name, _))| usize::from(is(e.state, name)) << side).sum();
    let (at, next) = (spot(e.pos), spot(e.neighbour_pos));
    let side = SIDES.iter().position(|(_, by)| beside(at, *by) == next)?;
    let there = is_glass(level.state_block(e.neighbour)) && is(e.neighbour, SIDES[opposite(side)].0);
    Some(written(changed(own, side, there)))
}
fn changed(own: usize, side: usize, there: bool) -> usize {
    if there { own | 1 << side } else { own & !(1 << side) }
}
fn spot(BlockPos { x, y, z }: BlockPos) -> Pos {
    [x, y, z]
}
/// Glass in the open.
struct Tube;
#[mod_api::horizon_part]
impl BlockPart for Tube {
    fn use_item_on(&self, h: &mut dyn ServerHost, e: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        fill(h, e.click).or_else(|| rub(h, e.click))
    }
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let joins = around(level, spot(e.context.pos));
        Some(level.block_state_id(&format!("{TUBE}[glow=dark,{}]", written(joins))))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        disturb(spot(e.pos));
        let glow = level.state_property(e.state, "glow")?.to_owned();
        let sides = mended(level, e)?;
        level.block_state_id(&format!("{TUBE}[glow={glow},{sides}]")).filter(|state| *state != e.state)
    }
    fn on_place(&self, _: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        disturb(spot(e.pos));
        Flow::Continue
    }
    fn random_tick(&self, _: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        // Glass that a player joined isn't known after its chunk was loaded.
        disturb(spot(e.pos));
        Flow::Continue
    }
}

/// Glass in sand or rock.
struct Vein(&'static str);
#[mod_api::horizon_part]
impl BlockPart for Vein {
    fn use_item_on(&self, h: &mut dyn ServerHost, e: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        fill(h, e.click).or_else(|| rub(h, e.click))
    }
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let joins = around(level, spot(e.context.pos));
        Some(level.block_state_id(&format!("{}[beat=still,{}]", self.0, written(joins))))
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        disturb(spot(e.pos));
        let beat = level.state_property(e.state, "beat")?.to_owned();
        let sides = mended(level, e)?;
        level.block_state_id(&format!("{}[beat={beat},{sides}]", self.0)).filter(|state| *state != e.state)
    }
    fn on_place(&self, _: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        disturb(spot(e.pos));
        Flow::Continue
    }
}

/// Hangs on the end above it.
struct Shaft;
#[mod_api::horizon_part]
impl BlockPart for Shaft {
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        let [x, y, z] = spot(e.pos);
        let block = |up: i32| level.block_state([x, y + up, z]).and_then(|s| level.state_block(s));
        if !matches!(block(1), Some(TUBE | SHAFT)) {
            return level.block_state_id("minecraft:air");
        }
        // Something under it went away, so the light may fall further.
        if matches!(block(-1), Some("minecraft:air" | "minecraft:cave_air"))
            && let Some(up) = (1..DEEPEST).find(|up| block(*up) == Some(TUBE))
        {
            disturb([x, y + up, z]);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_follows_the_hour() {
        let at = |time, rain, thunder| GLOW[hour(time, rain, thunder)];
        assert_eq!([at(6000, 0., 0.), at(18000, 0., 0.), at(24000 * 7 + 6000, 0., 0.)], ["day", "night", "day"]);
        assert_eq!([at(6000, 1., 1.), at(18000, 1., 1.)], ["storm", "night"]);
        // Every step is reached on the way from noon to midnight.
        let mut steps: Vec<_> = (6000..18000).step_by(20).map(|time| at(time, 0., 0.)).collect();
        steps.dedup();
        assert_eq!(steps, ["day", "high", "dusk", "low", "night"]);
    }

    #[test]
    fn glass_joins_and_loses_one_side_at_a_time() {
        let (up, down) = (1, 2);
        assert_eq!(changed(up | down, 0, false), down);
        assert_eq!(changed(up, 1, true), up | down);
        // Glass between two ends keeps the side that has not heard of it yet.
        assert_eq!(changed(up | down, 1, true), up | down);
        assert_eq!(written(up | down), "up=true,down=true,north=false,south=false,east=false,west=false");
    }

    #[test]
    fn the_beat_runs_away_from_the_sky() {
        assert_eq!([0, 1, 2, 3, 4, 6, 8].map(beat), ["a", "a", "b", "b", "c", "d", "a"]);
        assert_eq!([-1, -2, -3, -9].map(beat), ["d", "d", "c", "d"]);
    }

    #[test]
    fn distance_is_counted_along_the_glass() {
        let glass = |joins| Glass { joins, glow: 0, host: 1 };
        // Down two, then east. The block beside the second one touches it without a joint.
        let members = vec![([0, 9, 0], glass(2)), ([0, 8, 0], glass(1 | 2)), ([0, 7, 0], glass(1 | 16)), ([1, 7, 0], glass(32)), ([1, 8, 0], glass(0))];
        let far = Net::distances(&Web { members, inlets: vec![[0, 9, 0]], partial: false }, &[[0, 9, 0]]);
        assert_eq!([[0, 9, 0], [0, 7, 0], [1, 7, 0]].map(|at| far[&at]), [0, 2, 3]);
        assert!(!far.contains_key(&[1, 8, 0]));
    }

    #[test]
    fn glass_knows_what_it_lies_in() {
        for (name, block) in [
            ("minecraft:sand", "sand"),
            ("minecraft:deepslate_iron_ore", "deepslate"),
            ("minecraft:brown_terracotta", "terracotta"),
            ("minecraft:orange_terracotta", "orange_terracotta"),
            ("minecraft:gravel", "stone"),
            ("minecraft:tuff", "tuff"),
        ] {
            assert_eq!(host(name), format!("deepwild:fulgurite_{block}"));
        }
    }

    #[test]
    fn sides_face_each_other() {
        for (side, (_, by)) in SIDES.iter().enumerate() {
            assert_eq!(SIDES[opposite(side)].1, by.map(|v| -v));
        }
    }
}
