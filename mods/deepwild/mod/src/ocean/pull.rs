//! The currents in the game. The server knows them from the map and tells each player those around, so that both sides
//! push in the same way. Bubbles show where the water runs.
use super::{
    chart::{CAVES, Chart},
    noise::Spot,
    realm,
    stream::{CAVE, DRIFT, OPEN, Push, TURN, Tide, Waters, pack, pushes, tides, unpack},
};
use crate::place::Dice;
use mod_api::*;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

const DIMENSION: &str = "minecraft:overworld";
const BUBBLE: &str = "deepwild:current";
/// How far around a player the currents are told, in chunks and in blocks.
const CHUNKS: i32 = 4;
const TOLD: f32 = 84.;
/// So close to a player, a current of the sea runs where the land is loaded, and doesn't wait for the rest.
const CLOSE: f32 = 32.;
/// Ticks between two looks at who needs to hear what.
const LOOKS: i64 = 10;
/// How far from the player the bubbles are made. They drift in threads along the current, so that one sees its way at a
/// glance: bubbles in a thread, and the blocks between two of them.
const SEEN: f32 = 16.;
const THREAD: i32 = 5;
const GAP: f64 = 0.42;
/// Water that is slower than this stands still.
const STILL: f64 = 0.02;

/// What the server knows, and what the player's game was told.
static SERVER: Mutex<Option<Waters>> = Mutex::new(None);
static CLIENT: Mutex<Option<Waters>> = Mutex::new(None);
/// Whether there is anything to look up at all.
static RUNS: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// What every player has been told: chunks and currents of the sea.
type Told = HashMap<u128, (u32, HashSet<[i32; 2]>, HashSet<i32>)>;
static TOLD_TO: Mutex<Option<Told>> = Mutex::new(None);
/// The turns of the seas whose currents are drawn.
static TURNS: Mutex<Option<HashSet<([i32; 2], i64)>>> = Mutex::new(None);
/// Currents of the sea that nobody has been near to yet.
static COMING: Mutex<Option<Vec<Tide>>> = Mutex::new(None);

fn lock<T>(of: &'static Mutex<Option<T>>) -> MutexGuard<'static, Option<T>> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Currents that a player's game should know. Those of a chunk have no `id` and never end.
#[derive(PayloadCodec)]
struct Currents {
    x: i32,
    z: i32,
    id: i32,
    from: i64,
    until: i64,
    data: Vec<u8>,
}
static CHANNEL: OnceLock<ToClient<Currents>> = OnceLock::new();
static KEY: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEY.set(r.particle_key(BUBBLE));
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Currents>(PayloadId("deepwild:currents".into()), |told, _| {
        let line = unpack(&told.data, [told.x, told.z]);
        let mut waters = lock(&CLIENT);
        let waters = waters.get_or_insert_default();
        if told.id == 0 {
            waters.runs.insert([told.x, told.z], line);
        } else if waters.tides.iter().all(|tide| tide.id != told.id) {
            waters.tides.push(Tide { id: told.id, from: told.from, until: told.until, line });
        }
        RUNS[1].store(true, Relaxed);
        Ok(())
    });
    let _ = CHANNEL.set(channel);
}
pub fn providers(providers: &mut dyn ParticleProviders) {
    providers.register(BUBBLE.into(), Arc::new(Bubble));
    super::whirl::providers(providers);
}
pub fn clear() {
    *lock(&SERVER) = None;
    *lock(&TOLD_TO) = None;
    *lock(&TURNS) = None;
    *lock(&COMING) = None;
    RUNS[0].store(false, Relaxed);
}
/// The player has left the world.
pub fn reset() {
    *lock(&CLIENT) = None;
    RUNS[1].store(false, Relaxed);
}

/// The current of a cave or of the sea at a place of the overworld, see `stream`. Belongs to the server.
pub fn flow(at: [f64; 3]) -> Option<Spot> {
    lock(&SERVER).as_ref()?.flow(at)
}

/// Lets the water of a loaded chunk run, if it has been carved. Chunks from before there was a sea stay as they are.
pub fn found(h: &dyn ServerHost, l: LevelRef, chunk: [i32; 2]) -> Option<()> {
    let sea = Chart::of(l.seed(h)?).near(chunk[0] * 16 + 8, chunk[1] * 16 + 8)?;
    if sea.inside(chunk[0] * 16 + 8, chunk[1] * 16 + 8) < -((CAVES + 16) as f32) {
        return None;
    }
    let line: Vec<Push> = pushes(sea.net(), chunk);
    let mut own = line.iter().map(|push| push.at.map(|v| v.floor() as i32)).filter(|at| [at[0] >> 4, at[2] >> 4] == chunk);
    let is_carved = own.next().is_none_or(|at| l.biome_at(h, at).is_some_and(|biome| biome == realm::SEA || biome == realm::FLOODED));
    if !line.is_empty() && is_carved {
        lock(&SERVER).get_or_insert_default().runs.insert(chunk, line);
        RUNS[0].store(true, Relaxed);
    }
    Some(())
}

/// Belongs to the tick of the overworld.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) -> Option<()> {
    let now = l.game_time(h)?;
    if let Some(waters) = lock(&SERVER).as_mut() {
        waters.now = now;
    }
    if now % LOOKS != 0 {
        return None;
    }
    let chart = Chart::of(l.seed(h)?);
    for who in l.online_players(h)? {
        let Some(at) = who.entity().position(h) else { continue };
        let [x, z] = [at[0], at[2]].map(|v| v.floor() as i32);
        let Some(sea) = chart.near(x, z).filter(|sea| sea.inside(x, z) > -(CAVES as f32) - 80.) else { continue };
        let turn = now.div_euclid(TURN);
        for turn in turn - 2..=turn {
            if lock(&TURNS).get_or_insert_default().insert((sea.middle, turn)) {
                lock(&COMING).get_or_insert_default().extend(tides(&sea, turn));
            }
        }
        settle(h, l, &chart, at);
        tell(h, who, at, now);
    }
    if now % TURN == 0 {
        if let Some(waters) = lock(&SERVER).as_mut() {
            waters.tides.retain(|tide| tide.until > now);
        }
        if let Some(coming) = lock(&COMING).as_mut() {
            coming.retain(|tide| tide.until > now);
        }
        if let Some(turns) = lock(&TURNS).as_mut() {
            turns.retain(|(_, turn)| *turn > now.div_euclid(TURN) - 4);
        }
    }
    Some(())
}
/// Lets the currents of the sea near a player run, but only in its own water: a valley above it can hold a lake, and land
/// from before there was a sea has none.
fn settle(h: &dyn Host, l: LevelRef, chart: &Chart, at: [f64; 3]) {
    let is_loaded = |at| l.is_loaded(h, at);
    let is_sea = |at: [i32; 3]| {
        let [x, _, z] = at;
        let bed = || l.chunk_ref(h, [x >> 4, z >> 4])?.heightmap(h, Heightmap::OceanFloor)?.get(((z & 15) * 16 + (x & 15)) as usize).copied();
        let is_roofed = |bed: i16| chart.near(x, z).is_some_and(|sea| sea.is_roofed(at, bed.into()));
        l.biome_at(h, at).is_some_and(|biome| biome == realm::SEA) && bed().is_some_and(is_roofed)
    };
    let mut new = Vec::new();
    if let Some(coming) = lock(&COMING).as_mut() {
        for tide in coming.iter_mut().filter(|tide| tide.is_near(at, TOLD)) {
            if tide.is_near(at, CLOSE) || tide.line.iter().all(|push| is_loaded(push.at.map(|v| v.floor() as i32))) {
                new.extend(tide.take(is_loaded, is_sea));
            }
        }
        coming.retain(|tide| !tide.line.is_empty());
    }
    if !new.is_empty() {
        lock(&SERVER).get_or_insert_default().tides.extend(new);
        RUNS[0].store(true, Relaxed);
    }
}
fn tell(h: &mut dyn ServerHost, who: PlayerRef, at: [f64; 3], now: i64) {
    let (Some(channel), id) = (CHANNEL.get(), who.entity().id()) else { return };
    let [x, z] = [at[0], at[2]].map(|v| v.floor() as i32 >> 4);
    let mut news = Vec::new();
    {
        let (waters, mut told) = (lock(&SERVER), lock(&TOLD_TO));
        let Some(waters) = waters.as_ref() else { return };
        // Somebody who has been away or dead has a new body, and hears all of it again.
        let told = told.get_or_insert_default().entry(who.uuid()).or_default();
        if told.0 != id {
            *told = (id, HashSet::new(), HashSet::new());
        }
        for chunk in (-CHUNKS..=CHUNKS).flat_map(|a| (-CHUNKS..=CHUNKS).map(move |b| [x + a, z + b])) {
            if let Some(line) = waters.runs.get(&chunk)
                && told.1.insert(chunk)
            {
                news.push(Currents { x: chunk[0], z: chunk[1], id: 0, from: 0, until: 0, data: pack(line, chunk) });
            }
        }
        for tide in waters.tides.iter().filter(|tide| tide.until > now && tide.from < now + 40 && tide.is_near(at, TOLD)) {
            if told.2.insert(tide.id) {
                news.push(Currents { x, z, id: tide.id, from: tide.from, until: tide.until, data: pack(&tide.line, [x, z]) });
            }
        }
    }
    for currents in news {
        let _ = channel.send(h, who, &currents);
    }
}

/// Belongs to `fluid_flow`: what the water does to swimmers and everything else in it. The engine adds this to their
/// speed, so nothing else has to move them. It comes after the listener of Hydroflow: where one of its rivers or falling
/// water already runs, the current of the cave adds nothing.
pub fn push(side: LoopSide, e: &mut FluidFlowEvent<'_>) {
    let (waters, runs) = match side {
        LoopSide::Client => (&CLIENT, &RUNS[1]),
        _ => (&SERVER, &RUNS[0]),
    };
    if !runs.load(Relaxed) || !e.fluid.ends_with("water") || e.flow.iter().any(|v| v.abs() > STILL) {
        return;
    }
    let at = [e.pos.x, e.pos.y, e.pos.z].map(|v| f64::from(v) + 0.5);
    if let Some(flow) = lock(waters).as_ref().and_then(|waters| waters.flow(at)) {
        *e.flow = flow.map(f64::from);
    }
}
/// Whether any water of the caves or the sea runs on the server.
pub fn runs() -> bool {
    RUNS[0].load(Relaxed)
}
/// The current at a place of the server's world if it is one of the caves or the sea, and not a river that goes before it.
pub fn own_flow(h: &dyn Host, l: LevelRef, at: [f64; 3]) -> Option<Spot> {
    let block = at.map(|v| v.floor());
    let flow = flow(block.map(|v| v + 0.5))?;
    let real = l.fluid_flow(h, block.map(|v| v as i32))?;
    let is_own = [real.x, real.y, real.z].iter().zip(flow).all(|(real, own)| (real - f64::from(own)).abs() < STILL);
    is_own.then_some(flow)
}
/// How far the water at a place carries things in a tick, whoever makes it run.
pub fn drift(h: &dyn Host, l: LevelRef, at: [f64; 3]) -> Option<[f64; 3]> {
    let flow = l.fluid_flow(h, at.map(|v| v.floor() as i32))?;
    let flow = [flow.x, flow.y, flow.z];
    flow.iter().any(|v| v.abs() > STILL).then(|| flow.map(|v| v * f64::from(DRIFT)))
}

/// Belongs to `client_tick_post`.
pub fn client_tick(h: &mut dyn ClientHost) {
    if !RUNS[1].load(Relaxed) {
        return;
    }
    let (Some(key), Some(me)) = (KEY.get(), h.local_player().map(PlayerRef::entity)) else { return };
    let (Some(level), Some(at)) = (me.level(h), me.position(h)) else { return };
    if level.dimension().id(h).is_none_or(|id| id != DIMENSION) {
        return;
    }
    let Some(now) = level.game_time(h) else { return };
    let mut threads = Vec::new();
    {
        let mut waters = lock(&CLIENT);
        let Some(waters) = waters.as_mut() else { return };
        waters.now = now;
        waters.tides.retain(|tide| tide.until > now);
        let mut dice = Dice(now as u64 ^ 0xB0B);
        let near = |push: &&Push| (0..3).all(|i| (push.at[i] - at[i] as f32).abs() < SEEN);
        let [x, z] = [at[0], at[2]].map(|v| v.floor() as i32 >> 4);
        let chunks = (-1..=1).flat_map(|a| (-1..=1).map(move |b| [x + a, z + b]));
        let all: Vec<&Push> = chunks.filter_map(|chunk| waters.runs.get(&chunk)).flatten().filter(near).collect();
        for _ in 0..all.len().div_ceil(6).min(4) {
            threads.push((*all[dice.roll(0, all.len() as i32 - 1) as usize], CAVE[0] * 0.7, 1.));
        }
        for tide in waters.tides.iter().filter(|tide| tide.is_near(at, SEEN + 4.)) {
            let line: Vec<&Push> = tide.line.iter().filter(near).collect();
            for _ in 0..line.len().div_ceil(4) {
                threads.push((*line[dice.roll(0, line.len() as i32 - 1) as usize], OPEN[0], tide.strength(now)));
            }
        }
    }
    let mut dice = Dice(now as u64 ^ 0xB1B);
    for (push, wide, strength) in threads {
        if dice.unit() > f64::from(strength) {
            continue;
        }
        let at: [f64; 3] = std::array::from_fn(|i| f64::from(push.at[i]) + (dice.unit() - 0.5) * 2. * f64::from(wide));
        let Some(drift) = drift(h, level, at) else { continue };
        let fast = drift.iter().map(|v| v * v).sum::<f64>().sqrt();
        for n in 0..THREAD {
            let behind = (f64::from(n) + dice.unit() * 0.5) * GAP / fast;
            let at: [f64; 3] = std::array::from_fn(|i| at[i] - drift[i] * behind + (dice.unit() - 0.5) * 0.16);
            if level.block(h, at.map(|v| v.floor() as i32)) == h.block_key("minecraft:water") {
                h.add_particle(&ParticleOptions::simple(*key), at, drift);
            }
        }
    }
}

/// Drifts with the water, and is gone before it could leave it.
struct Bubble;
impl ParticleProvider for Bubble {
    fn tick(&self, p: &mut ModParticle) {
        let part = f64::from(p.age) / f64::from(p.lifetime.max(1));
        (0..3).for_each(|i| p.position[i] += p.velocity[i]);
        p.rgba[3] = ((part * 5.).min(1.) * ((1. - part) * 4.).min(1.) * 0.9) as f32;
    }
}

#[test]
fn a_river_goes_before_the_current_of_a_cave() {
    let line = vec![Push { at: [8.5, 40.5, 8.5], flow: [0., -1., 2.] }];
    lock(&SERVER).get_or_insert_default().runs.insert([0, 0], line);
    RUNS[0].store(true, Relaxed);
    let pushed = |fluid: &str, mut flow: [f64; 3]| {
        push(LoopSide::Server, &mut FluidFlowEvent { fluid, pos: BlockPos::new(8, 40, 8), flow: &mut flow });
        flow
    };
    assert_eq!(pushed("minecraft:water", [0.; 3]), [0., -1., 2.]);
    assert_eq!(pushed("minecraft:water", [-0.9, 0., -0.6]), [-0.9, 0., -0.6]);
    assert_eq!(pushed("minecraft:lava", [0.; 3]), [0.; 3]);
    clear();
}
