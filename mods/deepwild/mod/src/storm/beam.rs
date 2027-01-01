//! Beams: light on its way along the ground, over mirrors, to whatever it falls on. Daylight comes out of an open end of
//! glass and turns at the mirror under it. A sender makes a beam of its own, as far as its glass is long. Everything in
//! the way stops a beam, and only whole changes are written into the world, a few hundred blocks in a tick at most.
use super::{
    light::{self, LAMPS, SHAFT, SIDES, TUBE, beside, opposite, quiet},
    mirrors::{self, CATCHER, SENDER},
};
use crate::{Pos, achievements::earn, mobs, place::mix};
use mod_api::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Mutex, OnceLock},
};

pub const BEAM: &str = "deepwild:beam";
/// A signal that comes through so much air is worth an achievement, for everybody so near to either end.
const FAR: usize = 99;
const HEARD: f64 = 32.;
/// By the pairs of `SIDES`.
pub const AXES: [&str; 3] = ["y", "z", "x"];
/// How a beam looks: as the glass it comes from, or as what a sender throws.
pub const LOOKS: [&str; 9] = ["dark", "night", "low", "storm", "dusk", "high", "day", "flash", "signal"];
const SIGNAL: usize = 8;
/// What a light catcher makes of them. A sender says itself how strong its signal is.
const STRENGTHS: [u8; 8] = [0, 4, 7, 3, 10, 13, 15, 15];

/// So many mirrors turn one beam, and daylight gets so far over them.
const MIRRORS: usize = 8;
const DAYLIGHT: i32 = 64;
/// Blocks that a sender reaches for every block of glass on it, and how much glass counts.
const PER_GLASS: i32 = 10;
const GLASS: i32 = 16;
const FARTHEST: i32 = PER_GLASS * GLASS;
/// A beam stays in sight for so many ticks after its signal. A quick clock doesn't draw it again with every beat.
const FADES: i64 = 10;
/// So often, in ticks, a beam looks whether everything is as it was.
const CHECKS: u64 = 100;
/// Blocks that may change in one tick.
const WRITES: usize = 640;

/// What a beam finds in a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    Open,
    /// A window lets it through and has no beam inside.
    Window,
    /// Joins two sides.
    Mirror([usize; 2]),
    /// A light catcher looks out of this side.
    Eye(usize),
    Wall,
    /// The chunk isn't there.
    Away,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stop {
    #[default]
    Far,
    Eye(Pos),
    /// A block, and the side that the beam falls on.
    Wall(Pos, usize),
    Away,
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Path {
    /// Every block on the way, with the direction that the beam has there, and whether one sees it.
    cells: Vec<(Pos, usize, bool)>,
    stop: Stop,
}
fn trace(from: Pos, mut way: usize, reach: i32, look: impl Fn(Pos) -> Seen) -> Path {
    let mut path = Path::default();
    let (mut at, mut mirrors) = (from, 0);
    for _ in 0..reach {
        at = beside(at, SIDES[way].1);
        let back = opposite(way);
        match look(at) {
            Seen::Open => path.cells.push((at, way, true)),
            Seen::Window => path.cells.push((at, way, false)),
            Seen::Mirror(sides) if sides.contains(&back) && mirrors < MIRRORS => {
                path.cells.push((at, way, false));
                way = sides[usize::from(sides[0] == back)];
                mirrors += 1;
            }
            Seen::Eye(side) if side == back => {
                path.stop = Stop::Eye(at);
                break;
            }
            Seen::Away => {
                path.stop = Stop::Away;
                break;
            }
            _ => {
                path.stop = Stop::Wall(at, back);
                break;
            }
        }
    }
    path
}

/// What a beam does in a block that it touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Mark {
    /// Its axis, and whether it is a lamp there.
    Shown(usize, bool),
    /// Goes through a window or over a mirror.
    Passes,
    Ends,
}

struct States {
    seen: HashMap<BlockState, Seen>,
    /// Mirrors with every look of the light in them, by what they are now.
    mirrors: HashMap<BlockState, [BlockState; 9]>,
    /// By look and axis: a plain block, and one that is a lamp.
    beams: Vec<[[BlockState; 2]; 3]>,
    is_beam: HashSet<BlockState>,
    /// Free of anything.
    free: [BlockState; 2],
    /// Glass and falling light that isn't dark.
    lights: HashSet<BlockState>,
    /// Light catchers by the side they look out of and their signal.
    eyes: HashMap<BlockState, (usize, u8)>,
    /// Senders by where they aim, and whether they are lit.
    senders: HashMap<BlockState, (usize, bool)>,
}
/// Every beam, by look and axis, and as a lamp.
pub fn blocks(h: &dyn ServerHost) -> Option<Vec<BlockState>> {
    let all = LOOKS[1..].iter().flat_map(|look| AXES.iter().flat_map(move |axis| [false, true].map(|lamp| (look, axis, lamp))));
    all.map(|(look, axis, lamp)| h.block_state_id(&format!("{BEAM}[axis={axis},glow={look},lamp={lamp}]"))).collect()
}
impl States {
    fn read(h: &dyn ServerHost) -> Option<Self> {
        let state = |name: &str| h.block_state_id(name);
        let free = [state("minecraft:air")?, state("minecraft:cave_air")?];
        let all = blocks(h)?;
        let beams = all.chunks(6).map(|row| std::array::from_fn(|axis| [row[axis * 2], row[axis * 2 + 1]])).collect();
        let is_beam: HashSet<BlockState> = all.into_iter().collect();
        let (mut eyes, mut senders) = (HashMap::new(), HashMap::new());
        for (side, (name, _)) in SIDES.iter().enumerate() {
            for power in 0..=15 {
                eyes.insert(state(&format!("{CATCHER}[facing={name},power={power}]"))?, (side, power));
            }
            for lit in [false, true] {
                if side > 1 {
                    senders.insert(state(&format!("{SENDER}[facing={name},lit={lit}]"))?, (side, lit));
                }
            }
        }
        let falling = light::falling(h)?;
        let (mut seen, mut mirrors) = (HashMap::new(), HashMap::new());
        for (sides, all) in mirrors::states(h)? {
            seen.extend(all.map(|state| (state, Seen::Mirror(sides))));
            mirrors.extend(all.map(|state| (state, all)));
        }
        seen.extend(free.iter().chain(&is_beam).chain(&falling).map(|state| (*state, Seen::Open)));
        seen.extend(eyes.iter().map(|(state, (side, _))| (*state, Seen::Eye(*side))));
        Some(Self { seen, mirrors, beams, is_beam, free, lights: light::lit(h)?, eyes, senders })
    }
    fn look(&self, h: &dyn ServerHost, l: LevelRef, at: Pos) -> Seen {
        let Some(state) = l.block_state(h, at) else { return Seen::Away };
        self.seen.get(&state).copied().unwrap_or_else(|| if is_window(&state.block().id(h)) { Seen::Window } else { Seen::Wall })
    }
}
fn is_window(block: &str) -> bool {
    (block.ends_with("glass") || block.ends_with("glass_pane")) && block != "minecraft:tinted_glass"
}

struct Ray {
    from: Pos,
    way: usize,
    look: usize,
    signal: u8,
    path: Path,
    ends: Option<i64>,
}
impl Ray {
    fn eye(&self) -> Option<Pos> {
        if let Stop::Eye(at) = self.path.stop { Some(at) } else { None }
    }
    fn touched(&self) -> impl Iterator<Item = (Pos, Mark)> {
        let cells = self.path.cells.iter().enumerate();
        // One lamp in the middle of every few blocks. What a sender throws gives no light.
        let lamp = |i: usize| self.look != SIGNAL && i % LAMPS == LAMPS / 2;
        let cells = cells.map(move |(i, (at, way, shown))| (*at, if *shown { Mark::Shown(way / 2, lamp(i)) } else { Mark::Passes }));
        let end = match self.path.stop {
            Stop::Eye(at) | Stop::Wall(at, _) => Some((at, Mark::Ends)),
            _ => None,
        };
        cells.chain(end)
    }
}

#[derive(Default)]
struct Beams {
    /// By the open end of glass or the sender that they come from.
    rays: HashMap<Pos, Ray>,
    /// Which beams touch a block, and what they do there.
    over: HashMap<Pos, Vec<(Pos, Mark)>>,
    /// Blocks on the way of a beam that changed.
    changed: Vec<Pos>,
    /// Where light from an open end falls on something, and its glow.
    falls: Vec<(Pos, Option<Pos>, usize)>,
    /// Senders, where they aim, and their signal.
    sent: Vec<(Pos, usize, u8)>,
    /// Beams and light catchers that may have lost what they come from while nobody was here.
    lost: Vec<Pos>,
    /// Blocks that may have to look different.
    work: VecDeque<Pos>,
}
static STATES: OnceLock<Option<States>> = OnceLock::new();
static BEAMS: Mutex<Vec<(&'static str, Beams)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(BEAM);
    r.block_part(key, Beam);
}
pub fn clear() {
    BEAMS.lock().unwrap().clear();
}
fn with<T>(dimension: &'static str, tell: impl FnOnce(&mut Beams) -> T) -> T {
    let mut lock = BEAMS.lock().unwrap();
    let i = lock.iter().position(|(name, _)| *name == dimension).unwrap_or_else(|| {
        lock.push((dimension, Beams::default()));
        lock.len() - 1
    });
    tell(&mut lock[i].1)
}
pub fn changed(dimension: &'static str, at: Pos) {
    with(dimension, |beams| {
        // The game of a guest hears of changes too, and nobody works them off there.
        beams.changed.truncate(WRITES);
        beams.changed.push(at);
    });
}
/// The light of an open end falls on this block, or on nothing any more.
pub fn fall(tip: Pos, on: Option<Pos>, glow: usize) {
    with(super::DIMENSION, |beams| beams.falls.push((tip, on, glow)));
}
pub fn send(dimension: &'static str, from: Pos, way: usize, signal: u8) {
    with(dimension, |beams| beams.sent.push((from, way, signal)));
}
pub fn lost(dimension: &'static str, at: Pos) {
    with(dimension, |beams| beams.lost.push(at));
}
/// The direction of the beam in this block.
pub fn way(dimension: &'static str, at: Pos) -> Option<usize> {
    with(dimension, |beams| {
        let (key, _) = beams.over.get(&at)?.first()?;
        beams.rays[key].path.cells.iter().find(|(cell, ..)| *cell == at).map(|(_, way, _)| *way)
    })
}

impl Beams {
    fn is_idle(&self) -> bool {
        self.rays.is_empty() && self.changed.is_empty() && self.work.is_empty() && self.falls.is_empty() && self.sent.is_empty() && self.lost.is_empty()
    }
    fn forget(&mut self, key: Pos, ray: &Ray) {
        for (at, _) in ray.touched() {
            if let Some(all) = self.over.get_mut(&at) {
                all.retain(|(other, _)| *other != key);
                if all.is_empty() {
                    self.over.remove(&at);
                }
            }
            self.work.push_back(at);
        }
    }

    fn tick(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States) {
        let now = l.game_time(h).unwrap_or(0);
        let mut dirty: HashSet<Pos> = HashSet::new();
        // Light catchers that count their light again.
        let mut eyes: HashSet<Pos> = HashSet::new();
        for (tip, on, glow) in std::mem::take(&mut self.falls) {
            let falls_on = on.filter(|at| glow > 0 && matches!(states.look(h, l, *at), Seen::Mirror(_) | Seen::Eye(0)));
            let Some([x, y, z]) = falls_on else {
                if let Some(ray) = self.rays.get_mut(&tip) {
                    ray.look = 0;
                    dirty.insert(tip);
                }
                continue;
            };
            let ray = self.rays.entry(tip).or_insert_with(|| Ray { from: tip, way: 1, look: glow, signal: 0, path: Path::default(), ends: None });
            (ray.from, ray.look, ray.signal) = ([x, y + 1, z], glow, STRENGTHS[glow]);
            dirty.insert(tip);
        }
        for (from, way, signal) in std::mem::take(&mut self.sent) {
            if signal > 0 {
                let ray = self.rays.entry(from).or_insert_with(|| Ray { from, way, look: SIGNAL, signal, path: Path::default(), ends: None });
                (ray.way, ray.signal, ray.ends) = (way, signal, None);
                dirty.insert(from);
            } else if let Some(ray) = self.rays.get_mut(&from) {
                ray.signal = 0;
                ray.ends.get_or_insert(now + FADES);
                eyes.extend(ray.eye());
            } else {
                // It was lit when the world was left.
                aim(h, l, states, from, false);
            }
        }
        for at in std::mem::take(&mut self.changed) {
            dirty.extend(self.over.get(&at).into_iter().flatten().map(|(key, _)| *key));
        }
        for (key, ray) in &self.rays {
            if (now as u64).wrapping_add(u64::from(mix(*key))) % CHECKS == 0 || ray.ends.is_some_and(|end| end <= now) {
                dirty.insert(*key);
            }
        }
        for key in dirty {
            self.draw(h, l, states, key, now, &mut eyes);
        }
        for at in std::mem::take(&mut self.lost) {
            self.find(h, l, states, at, &mut eyes);
        }
        let mut left = WRITES;
        while left > 0
            && let Some(at) = self.work.pop_front()
        {
            left -= usize::from(self.paint(h, l, states, at));
        }
        for at in eyes {
            let Some((side, power)) = l.block_state(h, at).and_then(|state| states.eyes.get(&state)).copied() else { continue };
            let rays = self.over.get(&at).into_iter().flatten().map(|(key, _)| &self.rays[key]);
            let best = rays.filter(|ray| ray.eye() == Some(at)).max_by_key(|ray| ray.signal);
            let signal = best.map_or(0, |ray| ray.signal);
            if signal > power
                && let Some(ray) = best.filter(|ray| ray.look == SIGNAL && ray.path.cells.len() >= FAR)
            {
                let ends = [ray.from, at].map(|end| end.map(f64::from));
                for p in mobs::players(h, l).iter().filter(|p| ends.iter().any(|end| mobs::distance(p.pos, *end) < HEARD)) {
                    earn(h, p.who, "deepwild:signal");
                }
            }
            if signal != power
                && let Some(state) = h.block_state_id(&format!("{CATCHER}[facing={},power={signal}]", SIDES[side].0))
            {
                let _ = l.set_block(h, at, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
            }
        }
    }

    /// Follows a beam from where it begins.
    fn draw(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States, key: Pos, now: i64, eyes: &mut HashSet<Pos>) {
        let Some(mut ray) = self.rays.remove(&key) else { return };
        let Some(source) = l.block_state(h, ray.from) else {
            // Its chunk isn't there right now. It goes on as it was.
            self.rays.insert(key, ray);
            return;
        };
        self.forget(key, &ray);
        eyes.extend(ray.eye());
        let sends = ray.look == SIGNAL;
        let feeds = match states.senders.get(&source) {
            Some((way, _)) => sends && *way == ray.way,
            None => !sends && ray.look > 0 && states.lights.contains(&source),
        };
        if !feeds || ray.ends.is_some_and(|end| end <= now) {
            if sends {
                aim(h, l, states, key, false);
                if !ray.path.cells.is_empty() {
                    sound(h, l, "deepwild:block.light_sender.off", key);
                }
            }
            if let Stop::Wall(at, _) = ray.path.stop
                && !sends
            {
                light::warn(h, l, at, 0);
            }
            return;
        }
        let reach = if sends { glass(h, l, key) * PER_GLASS } else { DAYLIGHT };
        let path = trace(ray.from, ray.way, reach, |at| states.look(h, l, at));
        // What lies behind the edge of the world that is there stays as it was.
        let cut = path.stop == Stop::Away && ray.path.cells.starts_with(&path.cells);
        if !cut {
            if sends && ray.path.cells.is_empty() && !path.cells.is_empty() && !states.senders[&source].1 {
                sound(h, l, "deepwild:block.light_sender.on", key);
            }
            ray.path = path;
        }
        if sends {
            aim(h, l, states, key, reach > 0);
        } else if let Stop::Wall(at, _) = ray.path.stop {
            light::warn(h, l, at, ray.look);
        }
        for (at, look) in ray.touched() {
            self.over.entry(at).or_default().push((key, look));
            self.work.push_back(at);
        }
        eyes.extend(ray.eye());
        self.rays.insert(key, ray);
    }

    /// Makes a block look like the beams in it. Falling light goes before them.
    fn paint(&self, h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos) -> bool {
        let Some(have) = l.block_state(h, at) else { return false };
        let is_beam = states.is_beam.contains(&have);
        let all = self.over.get(&at).into_iter().flatten().map(|(key, mark)| (self.rays[key].look, *key, *mark));
        let want = if let Some(looks) = states.mirrors.get(&have) {
            looks[all.filter(|(.., mark)| *mark == Mark::Passes).min().map_or(0, |(look, ..)| look)]
        } else if is_beam || states.free.contains(&have) {
            let shown = all.filter_map(|(look, key, mark)| if let Mark::Shown(axis, lamp) = mark { Some((look, key, axis, lamp)) } else { None });
            match shown.min() {
                Some((look, _, axis, lamp)) => states.beams[look - 1][axis][usize::from(lamp)],
                None if is_beam => states.free[0],
                None => have,
            }
        } else {
            have
        };
        want != have && l.set_block(h, at, want, quiet()).is_ok()
    }

    /// Takes away what nothing shines on any more. What may still get its light from somewhere waits for it.
    fn find(&mut self, h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos, eyes: &mut HashSet<Pos>) {
        if self.over.contains_key(&at) {
            return;
        }
        let Some(state) = l.block_state(h, at) else { return };
        let fed = |way: usize| {
            let path = trace(at, way, FARTHEST, |at| states.look(h, l, at));
            match path.stop {
                Stop::Away => true,
                // Under an open end, or in front of a sender.
                Stop::Wall(at, side) => l.block_state(h, at).is_some_and(|state| {
                    (side == 1 && states.lights.contains(&state)) || states.senders.get(&state) == Some(&(side, true))
                }),
                _ => false,
            }
        };
        if let Some((side, _)) = states.eyes.get(&state) {
            if !fed(*side) {
                eyes.insert(at);
            }
        } else if let Some(Seen::Mirror(sides)) = states.seen.get(&state) {
            if !sides.iter().any(|side| fed(*side)) {
                self.work.push_back(at);
            }
        } else if states.is_beam.contains(&state) {
            let axis = states.beams.iter().find_map(|row| row.iter().position(|pair| pair.contains(&state))).unwrap_or(0);
            if !fed(axis * 2) && !fed(axis * 2 + 1) {
                self.work.push_back(at);
            }
        }
    }
}
/// The glass that stands on a sender.
fn glass(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Pos) -> i32 {
    let is_glass = |up: &i32| l.block_state(h, [x, y + up, z]).is_some_and(|state| state.block().id(h) == TUBE);
    (1..=GLASS).take_while(is_glass).count() as i32
}
fn aim(h: &mut dyn ServerHost, l: LevelRef, states: &States, at: Pos, lit: bool) {
    let Some((way, was)) = l.block_state(h, at).and_then(|state| states.senders.get(&state)).copied() else { return };
    if was != lit
        && let Some((state, _)) = states.senders.iter().find(|(_, all)| **all == (way, lit))
    {
        let _ = l.set_block(h, at, *state, quiet());
    }
}
fn sound(h: &mut dyn ServerHost, l: LevelRef, name: &str, at: Pos) {
    l.play_sound(h, name, at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 0.5, 1.);
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let dimension = l.dimension_id();
    // Changes come back into this module while it works, so what it works on isn't locked.
    let taken = {
        let mut lock = BEAMS.lock().unwrap();
        let beams = lock.iter_mut().find(|(name, _)| *name == dimension);
        beams.filter(|(_, beams)| !beams.is_idle()).map(|(_, beams)| std::mem::take(beams))
    };
    let Some(mut beams) = taken else { return };
    let Some(states) = STATES.get_or_init(|| States::read(h)) else { return };
    beams.tick(h, l, states);
    with(dimension, |new| {
        beams.changed.append(&mut new.changed);
        beams.falls.append(&mut new.falls);
        beams.sent.append(&mut new.sent);
        beams.lost.append(&mut new.lost);
        *new = beams;
    });
}

struct Beam;
#[mod_api::horizon_part]
impl BlockPart for Beam {
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        // Only what lies ahead of it or behind it can stop it.
        let along = match e.direction {
            Direction::Up | Direction::Down => "y",
            Direction::North | Direction::South => "z",
            Direction::East | Direction::West => "x",
        };
        if level.state_property(e.state, "axis") == Some(along) {
            changed(e.dimension.key().id(), [e.pos.x, e.pos.y, e.pos.z]);
        }
        None
    }
    fn random_tick(&self, _: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        lost(e.dimension.key().id(), [e.pos.x, e.pos.y, e.pos.z]);
        Flow::Continue
    }
}

/// Tells an open end of glass over this block that something changed under it.
pub fn under(level: &dyn LevelHost, [x, y, z]: Pos) {
    let block = |up: i32| level.block_state([x, y + up, z]).and_then(|state| level.state_block(state));
    if let Some(up) = (1..light::DEEPEST).find(|up| block(*up) != Some(SHAFT))
        && block(up) == Some(TUBE)
    {
        light::disturb([x, y + up, z]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const UP: usize = 0;
    const DOWN: usize = 1;
    const NORTH: usize = 2;
    const SOUTH: usize = 3;
    const EAST: usize = 4;
    const WEST: usize = 5;

    fn world<'a>(things: &'a [(Pos, Seen)]) -> impl Fn(Pos) -> Seen + 'a {
        |at| things.iter().find(|(place, _)| *place == at).map_or(Seen::Open, |(_, seen)| *seen)
    }

    #[test]
    fn mirrors_turn_a_beam_into_the_eye() {
        // Down onto a mirror, east, and north into the catcher.
        let things = [([0, 0, 0], Seen::Mirror([UP, EAST])), ([5, 0, 0], Seen::Mirror([NORTH, WEST])), ([5, 0, -3], Seen::Eye(SOUTH))];
        let path = trace([0, 1, 0], DOWN, 64, world(&things));
        assert_eq!(path.stop, Stop::Eye([5, 0, -3]));
        let shown: Vec<_> = path.cells.iter().filter(|cell| cell.2).map(|(at, way, _)| (*at, *way)).collect();
        assert_eq!(shown, [([1, 0, 0], EAST), ([2, 0, 0], EAST), ([3, 0, 0], EAST), ([4, 0, 0], EAST), ([5, 0, -1], NORTH), ([5, 0, -2], NORTH)]);
        // The way back leads to the same place.
        let back = trace([5, 0, -3], SOUTH, 64, world(&[things[0], things[1], ([0, 4, 0], Seen::Wall)]));
        assert_eq!(back.stop, Stop::Wall([0, 4, 0], DOWN));
    }

    #[test]
    fn a_beam_ends_where_it_has_to() {
        let stop = |things: &[(Pos, Seen)], reach| trace([0, 0, 0], EAST, reach, world(things));
        let eye = ([101, 0, 0], Seen::Eye(WEST));
        assert_eq!(stop(&[eye], 100).stop, Stop::Far);
        assert_eq!(stop(&[eye], 101).stop, Stop::Eye([101, 0, 0]));
        // The back of a mirror and the side of a catcher are walls, and a window isn't.
        for seen in [Seen::Wall, Seen::Mirror([NORTH, EAST]), Seen::Eye(EAST)] {
            assert_eq!(stop(&[([3, 0, 0], seen), eye], 200).stop, Stop::Wall([3, 0, 0], WEST));
        }
        let through = stop(&[([3, 0, 0], Seen::Window), eye], 200);
        assert_eq!((through.stop, through.cells[2]), (Stop::Eye([101, 0, 0]), ([3, 0, 0], EAST, false)));
        assert_eq!(stop(&[([3, 0, 0], Seen::Away)], 200).stop, Stop::Away);
    }

    #[test]
    fn a_ring_of_mirrors_ends() {
        let ring = [([2, 0, 0], Seen::Mirror([WEST, SOUTH])), ([2, 0, 2], Seen::Mirror([NORTH, WEST])), ([0, 0, 2], Seen::Mirror([EAST, NORTH])), ([0, 0, 0], Seen::Mirror([SOUTH, EAST]))];
        let path = trace([1, 0, 0], EAST, FARTHEST, world(&ring));
        assert!(matches!(path.stop, Stop::Wall(..)));
        assert_eq!(path.cells.iter().filter(|cell| !cell.2).count(), MIRRORS);
    }

    #[test]
    fn windows_are_glass_that_one_sees_through() {
        let all = ["minecraft:glass", "minecraft:red_stained_glass", "minecraft:white_stained_glass_pane", "minecraft:tinted_glass", "minecraft:ice"];
        assert_eq!(all.map(is_window), [true, true, true, false, false]);
    }
}
