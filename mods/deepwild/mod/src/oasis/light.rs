//! Fulgurite: sand that lightning melted into tubes of glass. Tubes that touch the open sky pass the light of the hour on
//! to all the glass they are joined with, however far it is, and it falls out of every open end. Broken glass grows back.
use super::Property;
use crate::Pos;
use mod_api::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Mutex, OnceLock},
};

pub const TUBE: &str = "deepwild:fulgurite";
/// The light that falls from an open end to the ground, block by block, as bubbles rise over soul sand.
const SHAFT: &str = "deepwild:shaft";
/// What fulgurite lies in: the block, and the same block with tubes inside. Nothing of the light shows there, so these
/// have no glow and stay as they are when the hour changes.
pub const HOSTS: [(&str, &str); 13] = [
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
    ("minecraft:granite", "deepwild:fulgurite_granite"),
    ("minecraft:deepslate", "deepwild:fulgurite_deepslate"),
];
/// The block with glass that fits best into a block of the world.
pub fn host(name: &str) -> &'static str {
    let short = name.strip_prefix("minecraft:").unwrap_or(name);
    let like = HOSTS.iter().find(|(rock, _)| *rock == name).map(|(_, host)| *host);
    like.unwrap_or(match short {
        _ if short.ends_with("terracotta") => "deepwild:fulgurite_terracotta",
        _ if short.starts_with("deepslate") || short == "tuff" => "deepwild:fulgurite_deepslate",
        _ => "deepwild:fulgurite_stone",
    })
}

const SIDES: [(&str, Pos); 6] = [
    ("up", [0, 1, 0]),
    ("down", [0, -1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("east", [1, 0, 0]),
    ("west", [-1, 0, 0]),
];
/// The bits of the six sides, and after them: this end lost its neighbour and looks for glass to grow to.
const JOINS: usize = 63;
const TORN: usize = 64;
/// A tube that only goes up: an open end that hangs.
const TIP: usize = 1;
const GLOW: [&str; 8] = ["dark", "night", "low", "storm", "dusk", "high", "day", "flash"];
const FLASH: usize = 7;

/// How far apart torn ends find each other, in blocks along the way.
const REACH: usize = 8;
/// Ticks for one block of new glass, by itself and for a moment after lightning struck close by.
const GROWTH: i64 = 600;
const MELTING: i64 = 2;
const MOLTEN: i64 = 80;
const STRIKES: i32 = 96;
/// How far light falls out of an end. It reaches 15 blocks, so a few lamps on the way are enough.
const DEEPEST: i32 = 64;
const LAMPS: usize = 6;
/// A network longer than this stops there.
const LONGEST: usize = 4096;
/// Something may have been built over an inlet. So often, in ticks, they are looked at.
const LOOKS: i64 = 40;

fn beside([x, y, z]: Pos, [a, b, c]: Pos) -> Pos {
    [x + a, y + b, z + c]
}
fn opposite(side: usize) -> usize {
    side ^ 1
}
pub fn properties(joins: [bool; 6]) -> impl Iterator<Item = Property> {
    let sides = SIDES.into_iter().zip(joins).map(|((name, _), on)| (name, super::flag(on)));
    sides.chain([("torn", "false")])
}
fn written(key: usize) -> String {
    let sides = SIDES.iter().enumerate().map(|(i, (name, _))| format!("{name}={},", key >> i & 1 == 1));
    format!("{}torn={}", sides.collect::<String>(), key & TORN != 0)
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

/// What a state says: its sides with `TORN`, its glow, and the rock it lies in, 0 for none.
#[derive(Clone, Copy)]
struct Glass {
    key: usize,
    glow: usize,
    host: usize,
}
/// All the states there are.
struct States {
    tubes: Vec<[BlockState; 8]>,
    veins: Vec<Vec<BlockState>>,
    read: HashMap<BlockState, Glass>,
    /// What new glass can grow through, and which host it makes there.
    soft: HashMap<BlockState, usize>,
    /// By glow: a plain block of light, and one that is a lamp.
    shafts: Vec<[BlockState; 2]>,
    air: BlockState,
    /// Free for the light to fall through.
    empty: HashSet<BlockState>,
}
impl States {
    fn read(h: &dyn ServerHost) -> Option<Self> {
        let state = |name: &str| h.block_state_id(name);
        let (mut tubes, mut read) = (Vec::new(), HashMap::new());
        let mut veins = vec![Vec::new(); HOSTS.len()];
        for key in 0..2 * TORN {
            let sides = written(key);
            let mut row = Vec::new();
            for (glow, name) in GLOW.iter().enumerate() {
                let state = state(&format!("{TUBE}[glow={name},{sides}]"))?;
                read.insert(state, Glass { key, glow, host: 0 });
                row.push(state);
            }
            tubes.push(row.try_into().ok()?);
            for (i, (_, host)) in HOSTS.iter().enumerate() {
                let state = state(&format!("{host}[{sides}]"))?;
                read.insert(state, Glass { key, glow: 0, host: i + 1 });
                veins[i].push(state);
            }
        }
        let shafts = GLOW.iter().map(|glow| {
            let shaft = |lamp: bool| state(&format!("{SHAFT}[glow={glow},lamp={lamp}]"));
            Some([shaft(false)?, shaft(true)?])
        });
        let shafts = shafts.collect::<Option<Vec<_>>>()?;
        let air = state("minecraft:air")?;
        let empty: HashSet<_> = shafts.iter().flatten().copied().chain([air, state("minecraft:cave_air")?]).collect();
        let mut soft: HashMap<_, _> = empty.iter().map(|state| (*state, 0)).collect();
        for (i, (rock, _)) in HOSTS.iter().enumerate() {
            soft.insert(state(rock)?, i + 1);
        }
        Some(Self { tubes, veins, read, soft, shafts, air, empty })
    }
    fn of(&self, Glass { key, glow, host }: Glass) -> BlockState {
        if host == 0 { self.tubes[key][glow] } else { self.veins[host - 1][key] }
    }
}

#[derive(Default)]
struct Net {
    /// Glass whose network has to be looked at.
    dirty: Vec<Pos>,
    /// The same for later: light takes a moment to arrive in a chunk that was loaded.
    later: Vec<(Pos, i64)>,
    /// Torn ends: when they grow, and whether daylight still reaches them.
    growing: HashMap<Pos, (i64, bool)>,
    /// Glass is soft until then.
    molten: i64,
    /// Tubes that touch the open sky.
    inlets: HashSet<Pos>,
    now: usize,
    flash: Vec<(Pos, i64)>,
}
static STATES: OnceLock<Option<States>> = OnceLock::new();
static NET: Mutex<Option<Net>> = Mutex::new(None);
static SPARK: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(TUBE);
    r.block_part(key, Tube);
    for (_, host) in HOSTS {
        let key = r.block_key(host);
        r.block_part(key, Vein);
    }
    let key = r.block_key(SHAFT);
    r.block_part(key, Shaft);
    let _ = SPARK.set(r.particle_key("minecraft:wax_on"));
}
pub fn clear() {
    *NET.lock().unwrap() = None;
}
fn disturb(at: Pos) {
    NET.lock().unwrap().get_or_insert_default().dirty.push(at);
}
/// Glass in a chunk that was just loaded.
pub fn loaded(glass: impl Iterator<Item = Pos>, now: i64) {
    let mut lock = NET.lock().unwrap();
    let net = lock.get_or_insert_default();
    net.later.extend(glass.flat_map(|at| [20, 200].map(|wait| (at, now + wait))));
}

/// Changes that the neighbours need not hear of, for they are changed here too.
fn quiet() -> BlockUpdateFlags {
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
    /// Joins one more side. An end that has two again is whole.
    fn join(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos, mut glass: Glass, side: usize) {
        glass.key |= 1 << side;
        if (glass.key & JOINS).count_ones() > 1 {
            glass.key &= !TORN;
        }
        let _ = l.set_block(h, at, states.of(glass), quiet());
        self.dirty.push(at);
    }
    /// The way from a torn end to the glass it belongs to: the glass, the first step and its side.
    fn way(&self, h: &dyn ServerHost, l: LevelRef, states: &States, at: Pos, lit: bool, now: i64) -> Option<(Pos, Glass, Pos, usize)> {
        let own = Self::glass(h, l, states, at)?;
        let mut came: HashMap<Pos, (Pos, usize)> = HashMap::new();
        let mut queue = VecDeque::from([(at, 0)]);
        while let Some((p, far)) = queue.pop_front() {
            // Another order of the sides every time, so that the way has corners as lightning does.
            let turn = (p[0] * 7 + p[1] * 3 + p[2] * 5).unsigned_abs() as usize + now as usize;
            for side in (0..6).map(|i| (i + turn) % 6) {
                let next = beside(p, SIDES[side].1);
                if next == at || came.contains_key(&next) || (p == at && own.key >> side & 1 == 1) {
                    continue;
                }
                let Some(state) = l.block_state(h, next) else { continue };
                if let Some(other) = states.read.get(&state) {
                    // An end with light grows to glass that went dark or was torn too, one without only to glass that
                    // shines. So two dark ends never close the way for the light.
                    let shines = other.glow > 0 || self.growing.get(&next).is_some_and(|(_, lit)| *lit);
                    let wanted = if lit { other.key & TORN != 0 || (other.host == 0 && !shines) } else { shines };
                    if wanted {
                        came.insert(next, (p, side));
                        let mut first = next;
                        while came[&first].0 != at {
                            first = came[&first].0;
                        }
                        return Some((next, *other, first, came[&first].1));
                    }
                } else if far < REACH && states.soft.contains_key(&state) {
                    came.insert(next, (p, side));
                    queue.push_back((next, far + 1));
                }
            }
        }
        None
    }
    /// One block of new glass from a torn end. Gives the new end.
    fn grow(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos, lit: bool, now: i64) -> Option<Pos> {
        let own = Self::glass(h, l, states, at).filter(|glass| glass.key & TORN != 0)?;
        let (target, other, first, side) = self.way(h, l, states, at, lit, now)?;
        self.join(h, l, states, at, own, side);
        let middle = first.map(|v| f64::from(v) + 0.5);
        if let Some(spark) = SPARK.get() {
            l.send_particles(h, &ParticleOptions::simple(*spark), None, middle, [0.25; 3], 0.02, 8);
        }
        if first == target {
            self.join(h, l, states, target, other, opposite(side));
            self.growing.remove(&target);
            l.play_sound(h, "minecraft:block.amethyst_block.resonate", middle, SoundSource::Blocks, 1., 1.2);
            return None;
        }
        let host = *states.soft.get(&l.block_state(h, first)?)?;
        let end = Glass { key: 1 << opposite(side) | TORN, glow: 0, host };
        let _ = l.set_block(h, first, states.of(end), quiet());
        self.dirty.push(first);
        l.play_sound(h, "minecraft:block.amethyst_cluster.place", middle, SoundSource::Blocks, 0.7, 1.1);
        Some(first)
    }

    fn web(h: &dyn ServerHost, l: LevelRef, states: &States, from: Pos, first: Glass, seen: &mut HashSet<Pos>) -> Web {
        let mut web = Web { members: vec![(from, first)], inlets: Vec::new(), partial: false };
        seen.insert(from);
        let mut i = 0;
        while i < web.members.len() && web.members.len() < LONGEST {
            let (at, Glass { key, host, .. }) = web.members[i];
            i += 1;
            let mut sky = false;
            for (side, (_, by)) in SIDES.iter().enumerate() {
                let next = beside(at, *by);
                if key >> side & 1 == 1 {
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
                } else if host == 0 || key & JOINS == 1 << opposite(side) {
                    // In rock only the mouth lets light in, across from the one side it goes on.
                    sky = sky || l.brightness(h, LightLayer::Sky, next) == Some(15);
                }
            }
            if sky {
                web.inlets.push(at);
            }
        }
        web
    }

    /// The light under an open end.
    fn pour(h: &mut dyn ServerHost, l: LevelRef, states: &States, [x, y, z]: Pos, glow: usize) {
        let mut column = Vec::new();
        for down in 1..DEEPEST {
            let below = [x, y - down, z];
            match l.block_state(h, below) {
                Some(state) if states.empty.contains(&state) => column.push((below, state)),
                _ => break,
            }
        }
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
        if glow != self.now || now % LOOKS == 0 {
            self.now = glow;
            self.dirty.extend(self.inlets.iter().copied());
        }
        let dirty = &mut self.dirty;
        self.later.retain(|(at, due)| {
            if *due <= now {
                dirty.push(*at);
            }
            *due > now
        });
        self.flash.retain(|(at, end)| {
            if *end <= now {
                dirty.push(*at);
            }
            *end > now
        });
        let pace = if now < self.molten { MELTING } else { GROWTH };
        let due: Vec<_> = self.growing.iter().filter(|(_, (due, _))| *due <= now).map(|(at, (_, lit))| (*at, *lit)).collect();
        for (at, lit) in due {
            self.growing.remove(&at);
            if let Some(end) = self.grow(h, l, states, at, lit, now) {
                self.growing.insert(end, (now + pace, lit));
            }
        }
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
            if web.partial {
                continue;
            }
            let open = !web.inlets.is_empty();
            let flashing = self.flash.iter().any(|(at, _)| web.inlets.contains(at));
            let want = match open {
                false => 0,
                true if flashing => FLASH,
                true => self.now,
            };
            for (at, glass) in web.members {
                self.inlets.remove(&at);
                if glass.key & TORN == 0 {
                    self.growing.remove(&at);
                } else {
                    let due = self.growing.get(&at).map_or(now + pace, |(due, _)| (*due).min(now + pace));
                    self.growing.insert(at, (due, open));
                }
                if glass.host > 0 {
                    continue;
                }
                if glass.glow != want {
                    let _ = l.set_block(h, at, states.of(Glass { glow: want, ..glass }), quiet());
                }
                if glass.key & JOINS == TIP {
                    Self::pour(h, l, states, at, want);
                }
            }
            self.inlets.extend(web.inlets);
        }
    }
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if h.level("minecraft:overworld") != Some(l) {
        return;
    }
    // Nothing the host is asked for here comes back into this module: every change is quiet.
    let Some(states) = STATES.get_or_init(|| States::read(h)) else { return };
    let mut net = NET.lock().unwrap().take().unwrap_or_default();
    net.tick(h, l, states);
    let mut lock = NET.lock().unwrap();
    if let Some(new) = lock.take() {
        net.dirty.extend(new.dirty);
        net.later.extend(new.later);
    }
    *lock = Some(net);
}
/// Lightning flashes through the glass around it and melts its torn ends together.
pub fn strike(h: &dyn ServerHost, at: Pos) {
    let Some(now) = h.level("minecraft:overworld").and_then(|l| l.game_time(h)) else { return };
    let mut lock = NET.lock().unwrap();
    let Some(net) = lock.as_mut() else { return };
    let near: Vec<_> =
        net.inlets.iter().copied().filter(|[x, _, z]| (x - at[0]).pow(2) + (z - at[2]).pow(2) < STRIKES * STRIKES).collect();
    if !near.is_empty() {
        net.molten = now + MOLTEN;
        for (due, _) in net.growing.values_mut() {
            *due = (*due).min(now + MELTING);
        }
    }
    net.flash.extend(near.iter().map(|at| (*at, now + 5)));
    net.dirty.extend(near);
}

/// Joins or loses the side that changed. An end that lost one is torn. The other sides wait for their own turn: a block
/// that was just put between two tubes is known to one of them first.
fn mended(level: &dyn LevelHost, e: &UpdateShapeEvent) -> Option<String> {
    let is = |state, key: &str| level.state_property(state, key) == Some("true");
    let own = SIDES.iter().enumerate().map(|(side, (name, _))| usize::from(is(e.state, name)) << side).sum();
    let (at, next) = (spot(e.pos), spot(e.neighbour_pos));
    let side = SIDES.iter().position(|(_, by)| beside(at, *by) == next)?;
    let there = is_glass(level.state_block(e.neighbour)) && is(e.neighbour, SIDES[opposite(side)].0);
    Some(written(changed(own, side, there, is(e.state, "torn"))))
}
fn changed(own: usize, side: usize, there: bool, torn: bool) -> usize {
    let bit = 1 << side;
    let key = if there { own | bit } else { own & !bit };
    let lost = key < own;
    key | if lost || (torn && key.count_ones() < 2) { TORN } else { 0 }
}
fn spot(BlockPos { x, y, z }: BlockPos) -> Pos {
    [x, y, z]
}
/// Wax closes a torn end for good.
fn seal(h: &mut dyn ServerHost, e: &UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let click = &e.click;
    if !click.stack.is_some_and(|stack| stack.item().id(h) == "minecraft:honeycomb") {
        return None;
    }
    let who = h.player(click.player)?;
    let level = who.entity().level(h)?;
    let sealed = h.block_state_string(e.state).filter(|state| state.contains("torn=true"))?.replace("torn=true", "torn=false");
    let sealed = h.block_state_id(&sealed)?;
    level.set_block(h, click.pos, sealed, quiet()).ok()?;
    disturb(click.pos);
    let middle = click.pos.map(|v| f64::from(v) + 0.5);
    if let Some(spark) = SPARK.get() {
        level.send_particles(h, &ParticleOptions::simple(*spark), None, middle, [0.35; 3], 0.02, 14);
    }
    level.play_sound(h, "minecraft:item.honeycomb.wax_on", middle, SoundSource::Blocks, 1., 1.);
    if who.is_creative(h) == Some(false) {
        let living = LivingRef::new(who.entity());
        let left = living.hand_item(h, click.hand).and_then(|stack| stack.shrink(1));
        let _ = living.set_hand_item(h, click.hand, left);
    }
    Some(InteractionResult::Success)
}

/// Glass in the open.
struct Tube;
#[mod_api::horizon_part]
impl BlockPart for Tube {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let at = spot(e.context.pos);
        let glass = |by: Pos| is_glass(level.block_state(beside(at, by)).and_then(|s| level.state_block(s)));
        let key = SIDES.iter().enumerate().map(|(side, (_, by))| usize::from(glass(*by)) << side).sum();
        Some(level.block_state_id(&format!("{TUBE}[glow=dark,{}]", written(key))))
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
    fn use_item_on(&self, h: &mut dyn ServerHost, e: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        seal(h, e)
    }
}

/// Glass in sand or rock.
struct Vein;
#[mod_api::horizon_part]
impl BlockPart for Vein {
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        disturb(spot(e.pos));
        let block = level.state_block(e.state)?.to_owned();
        let sides = mended(level, e)?;
        level.block_state_id(&format!("{block}[{sides}]")).filter(|state| *state != e.state)
    }
    fn on_place(&self, _: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        disturb(spot(e.pos));
        Flow::Continue
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        if level.state_property(e.state, "torn") == Some("true") {
            disturb(spot(e.pos));
        }
        Flow::Continue
    }
    fn use_item_on(&self, h: &mut dyn ServerHost, e: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        seal(h, e)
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
    fn glass_tears_where_it_lost_a_side() {
        let (up, down) = (1, 2);
        assert_eq!(changed(up | down, 0, false, false), down | TORN);
        assert_eq!(changed(up, 1, false, false), up, "an end that hangs stays whole");
        assert_eq!(changed(up, 1, false, true), up | TORN);
        assert_eq!(changed(up, 1, true, true), up | down);
        // Glass between two ends keeps the side that has not heard of it yet.
        assert_eq!(changed(up | down, 1, true, false), up | down);
    }

    #[test]
    fn glass_knows_what_it_lies_in() {
        for (name, block) in [
            ("minecraft:sand", "sand"),
            ("minecraft:deepslate_iron_ore", "deepslate"),
            ("minecraft:brown_terracotta", "terracotta"),
            ("minecraft:orange_terracotta", "orange_terracotta"),
            ("minecraft:gravel", "stone"),
        ] {
            assert_eq!(host(name), format!("deepwild:fulgurite_{block}"));
        }
    }

    #[test]
    fn sides_face_each_other() {
        for (side, (_, by)) in SIDES.iter().enumerate() {
            assert_eq!(SIDES[opposite(side)].1, by.map(|v| -v));
        }
        assert_eq!(SIDES.map(|(_, by)| by), super::super::layout::SIDES);
    }
}
