//! Mold grows in the dark and dies in the light. A step on ripe mold lets its spores out: they poison and make dizzy,
//! but never kill. Whoever sneaks gets through, and so does whoever brings a light or a Pill Bug.
use super::{
    fungi::{name, open, roll},
    layout::{DIM, LIT},
    spores,
};
use crate::{
    Pos, capling, meals,
    mobs::{self, distance},
    pill_bug,
};
use mod_api::*;

pub const MOLD: &str = "deepwild:mold";
pub const FILM: &str = "deepwild:mold_film";
/// A mat, one with fuzz, and one with ripe heads that burst.
pub const AGES: [&str; 3] = ["0", "1", "2"];
/// What it has on a side: no mold, younger mold, or a wall and mold that is as old. Its mat frays towards the others.
pub const JOINS: [&str; 3] = ["none", "young", "same"];
const SIDES: [(&str, [i32; 2], BlockFace); 4] = [
    ("north", [0, -1], BlockFace::South),
    ("east", [1, 0], BlockFace::West),
    ("south", [0, 1], BlockFace::North),
    ("west", [-1, 0], BlockFace::East),
];
/// Only so many of the eight around ripe mold are ripe too.
const RIPE: usize = 4;
/// One random tick in so many ripens it, or lets it creep on over mycelium and podzol.
const RIPENS: i32 = 3;
const CREEPS: i32 = 10;
/// Ripe mold bursts together within this distance, and the spores reach a little farther.
const BURSTS: f64 = 2.5;
const REACHES: f64 = 3.5;
const POISON: i32 = 100;
const NAUSEA: i32 = 200;

pub fn register(r: &mut dyn Registrar) {
    let mold = r.block_key(MOLD);
    r.block_part(mold, Mold);
    let film = r.block_key(FILM);
    r.block_part(film, Film);
}

/// What the light does to it.
#[derive(Debug, PartialEq)]
enum Light {
    Withers,
    Rests,
    Grows,
}
fn under(light: i32) -> Light {
    match light {
        light if light >= LIT => Light::Withers,
        light if light <= DIM => Light::Grows,
        _ => Light::Rests,
    }
}
fn age(level: &dyn LevelHost, state: BlockState) -> Option<usize> {
    let age = level.state_property(state, "age")?;
    AGES.iter().position(|a| *a == age)
}

/// How old the mold on each side is. A wall counts as the oldest.
fn beside(level: &dyn LevelHost, [x, y, z]: Pos) -> [Option<usize>; 4] {
    SIDES.map(|(_, [dx, dz], back)| {
        let at = [x + dx, y, z + dz];
        let state = level.block_state(at)?;
        if level.state_block(state) == Some(MOLD) {
            return age(level, state);
        }
        (level.face_sturdy(at, back, SupportType::Full) == Some(true)).then_some(AGES.len() - 1)
    })
}
/// The state with the right looks for what is beside it.
fn knit(level: &dyn LevelHost, pos: Pos, mut state: BlockState) -> Option<BlockState> {
    let own = age(level, state)?;
    for ((side, ..), other) in SIDES.into_iter().zip(beside(level, pos)) {
        let join = other.map_or(0, |other| if other < own { 1 } else { 2 });
        state = level.state_with_property(state, side, JOINS[join])?;
    }
    Some(state)
}
fn turn(level: &mut dyn LevelWriteHost, pos: Pos, state: BlockState, age: usize) -> Option<()> {
    let state = level.state_with_property(state, "age", AGES[age])?;
    let state = knit(level, pos, state)?;
    level.set_block(pos, state, BlockUpdateFlags::CLIENTS);
    Some(())
}
/// The oldest it can get here. A patch is old in the middle and young at its edge.
fn oldest(level: &dyn LevelHost, at @ [x, y, z]: Pos) -> usize {
    let least = beside(level, at).into_iter().map(|age| age.map_or(0, |age| age + 1)).min().unwrap_or_default();
    let around = (-1..=1).flat_map(|a| (-1..=1).map(move |c| [x + a, y, z + c])).filter(|near| *near != at);
    let ripe = |near: &Pos| level.block_state(*near).is_some_and(|state| {
        level.state_block(state) == Some(MOLD) && age(level, state) == Some(2)
    });
    if least > 1 && around.filter(ripe).count() > RIPE { 1 } else { least.min(AGES.len() - 1) }
}

struct Mold;

fn grow(level: &mut dyn LevelWriteHost, pos: BlockPos, state: BlockState) -> Option<()> {
    let at @ [x, y, z] = [pos.x, pos.y, pos.z];
    let age = age(level, state)?;
    match under(level.raw_brightness(at, 0)) {
        Light::Rests => {}
        Light::Withers if age == 0 => {
            level.remove_block(at, false);
        }
        Light::Withers => {
            turn(level, at, state, age - 1)?;
        }
        Light::Grows => {
            let [ripens] = roll(level, RIPENS)?;
            if ripens == 0 && age < oldest(level, at) {
                turn(level, at, state, age + 1)?;
            }
            let [creeps] = roll(level, CREEPS)?;
            let [a, b, c] = roll(level, 3)?;
            let to = [x + a - 1, y + b - 1, z + c - 1];
            let soil = [to[0], to[1] - 1, to[2]];
            if creeps == 0
                && open(level, to)
                && under(level.raw_brightness(to, 0)) == Light::Grows
                && matches!(name(level, soil), Some("minecraft:mycelium" | "minecraft:podzol"))
            {
                let young = level.block_state_id(MOLD)?;
                let young = knit(level, to, young)?;
                level.set_block(to, young, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
            }
        }
    }
    Some(())
}
fn lies(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    level.face_sturdy([x, y - 1, z], BlockFace::Up, SupportType::Center)
}

#[mod_api::horizon_part]
impl BlockPart for Mold {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        lies(level, e.pos)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if !lies(level, e.pos)? {
            return level.block_state_id("minecraft:air");
        }
        knit(level, [e.pos.x, e.pos.y, e.pos.z], e.state).filter(|state| *state != e.state)
    }
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        e: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = e.context.pos;
        Some(knit(level, [x, y, z], e.state))
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        grow(level, e.pos, e.state);
        Flow::Cancel
    }
}

/// Mold on walls and ceilings. Its template holds it there.
struct Film;

#[mod_api::horizon_part]
impl BlockPart for Film {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let at = [e.pos.x, e.pos.y, e.pos.z];
        if under(level.raw_brightness(at, 0)) == Light::Withers {
            level.remove_block(at, false);
        }
        Flow::Cancel
    }
}

/// How old the mold at a place is.
pub fn at(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> Option<usize> {
    if mobs::name(h, l, pos)? != MOLD {
        return None;
    }
    let age = l.block_property(h, pos, "age")?;
    AGES.iter().position(|a| *a == age)
}
/// Takes mold away without a puff.
pub fn clear(h: &mut dyn ServerHost, l: LevelRef, pos: Pos) -> bool {
    at(h, l, pos).is_some()
        && h.block_state_id("minecraft:air").is_some_and(|air| {
            l.set_block(h, pos, air, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS) == Ok(true)
        })
}

/// Lets the spores out of all ripe mold around `pos`.
fn burst(h: &mut dyn ServerHost, l: LevelRef, pos: Pos) -> Option<()> {
    let middle = pos.map(|n| f64::from(n) + 0.5);
    let far = BURSTS.ceil() as i32;
    for (dx, dy, dz) in (-far..=far).flat_map(|x| (-1..=1).flat_map(move |y| (-far..=far).map(move |z| (x, y, z)))) {
        let near = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        if f64::from(dx).hypot(f64::from(dz)) > BURSTS || !l.is_loaded(h, near) || at(h, l, near) != Some(2) {
            continue;
        }
        // It keeps what it has on its sides, and the ones beside it look again.
        let ripe = l.block_state(h, near).and_then(|state| h.block_state_string(state));
        if let Some(spent) = ripe.and_then(|ripe| h.block_state_id(&ripe.replace("age=2", "age=1").replace("young", "same"))) {
            let _ = l.set_block(h, near, spent, BlockUpdateFlags::CLIENTS);
        }
        spores::cloud(h, l, near.map(|n| f64::from(n) + 0.5));
    }
    spores::cloud(h, l, middle);
    l.play_sound(h, "deepwild:block.mold.burst", middle, SoundSource::Blocks, 1., 1.);
    for e in l.entities_in(h, middle.map(|n| n - REACHES), middle.map(|n| n + REACHES))? {
        let Some(kind) = e.kind(h).map(|k| k.id(h).to_string()) else { continue };
        if kind == capling::ID {
            capling::sneeze(e.id());
            continue;
        }
        let safe = kind == pill_bug::ID
            || e.is_alive(h) != Some(true)
            || e.position(h).is_none_or(|at| distance(at, middle) > REACHES)
            || l.online_players(h).unwrap_or_default().into_iter().any(|p| {
                p.entity() == e
                    && (p.is_creative(h) != Some(false)
                        || p.is_spectator(h) != Some(false)
                        || p.has_item_cooldown(h, meals::FILTER) == Some(true))
            });
        if !safe {
            mobs::effect(h, e, "minecraft:poison", POISON);
            mobs::effect(h, e, "minecraft:nausea", NAUSEA);
            mobs::effect(h, e, spores::EFFECT, NAUSEA);
        }
    }
    Some(())
}

/// Belongs to `player_tick_post`.
pub fn step(h: &mut dyn ServerHost, p: PlayerRef) -> Option<()> {
    let e = p.entity();
    let l = e.level(h)?;
    if l.game_time(h)? % 2 != 0 || p.is_spectator(h)? || e.is_crouching(h)? || !e.on_ground(h)? {
        return None;
    }
    let feet = e.position(h)?.map(|n| (n + 0.01).floor() as i32);
    if at(h, l, feet)? == 2 {
        burst(h, l, feet);
    }
    Some(())
}

/// Belongs to `player_destroyed_block`.
pub fn broken(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) -> Option<()> {
    let state = h.block_state_string(e.state)?;
    if !state.starts_with(MOLD) || !state.contains("age=2") {
        return None;
    }
    let l = h.players().acting_player()?.entity().level(h)?;
    burst(h, l, e.pos)
}

#[test]
fn light_kills_mold_and_the_dark_feeds_it() {
    let all: Vec<_> = (0..16).map(under).collect();
    assert_eq!((&all[DIM as usize], &all[DIM as usize + 1]), (&Light::Grows, &Light::Rests));
    assert_eq!((&all[LIT as usize - 1], &all[LIT as usize]), (&Light::Rests, &Light::Withers));
}
