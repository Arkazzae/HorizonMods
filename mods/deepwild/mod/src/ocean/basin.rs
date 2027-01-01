//! The two features of the sea: the first lets it be carved, see `carve`, and the last lets things grow there, see `grow`.
use super::{
    carve::{BLOCKS, Den, World, carve, old},
    grow,
};
use crate::Pos;
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Mutex, PoisonError},
};

const DIMENSION: &str = "minecraft:overworld";

/// The cracks of the chunks that were carved since the start, until an eel moves in.
static DENS: Mutex<BTreeMap<[i32; 2], Den>> = Mutex::new(BTreeMap::new());
pub fn den(chunk: [i32; 2]) -> Option<Den> {
    DENS.lock().unwrap_or_else(PoisonError::into_inner).remove(&chunk)
}
pub fn clear() {
    DENS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

#[derive(Clone, Copy)]
enum Work {
    Carve,
    Grow,
}
type Look = (&'static str, BlockKey, Vec<(&'static str, &'static str)>);
struct Basin(Work, Vec<Look>);
pub fn register(r: &mut dyn Registrar) {
    let mut keys = |names: &mut dyn Iterator<Item = &'static str>| -> Vec<Look> {
        names
            .map(|name| {
                let (block, more) = name.split_once('[').unwrap_or((name, ""));
                (name, r.block_key(block), more.trim_end_matches(']').split(',').filter_map(|pair| pair.split_once('=')).collect())
            })
            .collect()
    };
    let carves = Basin(Work::Carve, keys(&mut BLOCKS.into_iter()));
    let grows = Basin(Work::Grow, keys(&mut grow::blocks()));
    r.register_feature_type("underground_ocean", vec![], carves);
    r.register_feature_type("underground_ocean_growth", vec![], grows);
}
impl FeatureType for Basin {
    fn place(&self, context: &mut dyn FeatureContext, origin: Pos) -> Result<bool, FeatureError> {
        if context.dimension() != Some(DIMENSION) {
            return Ok(false);
        }
        let Some(seed) = context.seed() else { return Ok(false) };
        let states = self.1.iter().map(|(name, key, properties)| (*name, if properties.is_empty() { context.state(*key) } else { context.state_with(*key, properties) })).collect();
        let started = std::time::Instant::now();
        let chunk = [origin[0] >> 4, origin[2] >> 4];
        let mut region = Region { context, states, known: HashMap::new() };
        let done = match self.0 {
            Work::Carve => carve(&mut region, seed, chunk).map(|plan| {
                if let Some(den) = plan.den {
                    DENS.lock().unwrap_or_else(PoisonError::into_inner).insert(chunk, den);
                }
            }).is_some(),
            Work::Grow => grow::grow(&mut region, seed, chunk) == Some(true),
        };
        if done && std::env::var_os("DEEPWILD_TIMES").is_some() {
            let work = match self.0 {
                Work::Carve => "carved",
                Work::Grow => "grown",
            };
            eprintln!("Deepwild: {} {} {work} in {} us", chunk[0], chunk[1], started.elapsed().as_micros());
        }
        Ok(done)
    }
}
struct Region<'a> {
    context: &'a mut dyn FeatureContext,
    states: HashMap<&'static str, BlockState>,
    known: HashMap<BlockState, &'static str>,
}
impl World for Region<'_> {
    fn height(&mut self, x: i32, z: i32) -> Option<i32> {
        self.context.height(HeightmapType::OceanFloorWg, x, z)
    }
    fn name(&mut self, at: Pos) -> &'static str {
        let Some(state) = self.context.block(at) else { return "minecraft:bedrock" };
        *self.known.entry(state).or_insert_with(|| {
            let name = self.context.metadata().name(state.block()).unwrap_or_default();
            // Only the few names that `old` tells apart matter.
            ["minecraft:air", "minecraft:water", "minecraft:bubble_column", "minecraft:magma_block", "minecraft:glow_lichen", "minecraft:lava", "minecraft:bedrock", "minecraft:sand", "minecraft:dirt", "minecraft:stone"]
                .into_iter()
                .find(|known| old(known) == old(name))
                .unwrap_or("other")
        })
    }
    fn put(&mut self, at: Pos, name: &'static str) {
        if let Some(state) = self.states.get(name) {
            self.context.set_block(at, *state, BlockUpdateFlags::CLIENTS);
        }
    }
}
