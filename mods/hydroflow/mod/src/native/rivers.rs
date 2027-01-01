//! The land as the world's own generator makes it, for the plans of the streams.
use super::*;
use horizon_client::vanillagen::VanillaTerrain;
use horizon_client::streaming::ChunkGenerator;
use horizon_world::worldgen::generator::GeneratorWorker;
use horizon_world::worldgen::overrides::WorldgenOverrides;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Condvar, Mutex, PoisonError};

use horizon_world::worldgen::generator::SurfaceSample;
use hydroflow::rivers::Spot;

const DENSITY: &str = "minecraft:overworld/final_density";

/// Puts the streams into the terrain of a world that has them.
pub fn add(mut overrides: WorldgenOverrides, world: &std::path::Path, resources: &std::path::Path) -> WorldgenOverrides {
    if !hydroflow::rivers::belongs(world) {
        return overrides;
    }
    let changed = overrides.entries("densities").find(|(id, _)| *id == DENSITY).map(|(_, json)| json.to_owned());
    let base = changed.or_else(|| {
        let all = std::fs::read(resources.join("worldgen").join("densities.json")).ok()?;
        let all: std::collections::BTreeMap<String, String> = serde_json::from_slice(&all).ok()?;
        all.get(DENSITY).cloned()
    });
    match base {
        Some(base) => overrides.set("densities", DENSITY, hydroflow::valleys::carved(&base)),
        None => log::warn!("Hydroflow: the terrain of the Overworld was not found, so this world gets no rivers"),
    }
    overrides
}

/// Plans that can be made at the same time.
const SURVEYORS: usize = 4;

#[derive(Default)]
struct Pool {
    idle: Mutex<Vec<GeneratorWorker>>,
    back: Condvar,
}

struct Ground {
    worker: RefCell<Option<GeneratorWorker>>,
    pool: Arc<Pool>,
    /// How much rain each biome gets.
    rain: Arc<Vec<f32>>,
    seen: RefCell<HashMap<(i32, i32), Spot>>,
}

impl Drop for Ground {
    fn drop(&mut self) {
        self.pool.idle.lock().unwrap_or_else(PoisonError::into_inner).extend(self.worker.take());
        self.pool.back.notify_one();
    }
}

impl Ground {
    fn read(&self, sample: Option<SurfaceSample>) -> Spot {
        sample.map_or(Spot { ground: -64., water: None, rain: 0. }, |sample| Spot {
            ground: (sample.height - 1) as f32,
            water: sample.water.map(|(top, _)| top - 1),
            rain: self.rain.get(sample.biome.0 as usize).copied().unwrap_or(1.),
        })
    }

    fn spot(&self, x: i32, z: i32) -> Spot {
        if let Some(&spot) = self.seen.borrow().get(&(x, z)) {
            return spot;
        }
        let sample = self.worker.borrow_mut().as_mut().and_then(|worker| worker.surface_sample(x, z));
        let spot = self.read(sample);
        self.seen.borrow_mut().insert((x, z), spot);
        spot
    }
}

impl hydroflow::rivers::Land for Ground {
    fn ground(&self, x: i32, z: i32) -> f32 {
        self.spot(x, z).ground
    }
    fn water(&self, x: i32, z: i32) -> Option<i32> {
        self.spot(x, z).water
    }
    fn rain(&self, x: i32, z: i32) -> f32 {
        self.spot(x, z).rain
    }
    fn grid(&self, [x, z]: [i32; 2], step: i32, side: usize) -> Vec<Spot> {
        // The sampler of distant land, which skips the sky and the deep.
        let columns = self.worker.borrow_mut().as_mut().and_then(|worker| worker.lod_grid(x, z, step, side, true).ok());
        match columns {
            Some(columns) => columns.into_iter().map(|(sample, _)| self.read(sample)).collect(),
            None => vec![Spot { ground: -64., water: None, rain: 0. }; side * side],
        }
    }
}

/// Lets the plans read the land of the world that opens.
pub fn open(terrain: &VanillaTerrain, dim: Dim, world: &std::path::Path) {
    if dim != Dim::Overworld || !hydroflow::rivers::belongs(world) {
        return;
    }
    let pool = Arc::new(Pool::default());
    pool.idle.lock().unwrap_or_else(PoisonError::into_inner).extend((0..SURVEYORS).map(|_| terrain.worker()));
    let rain = Arc::new(terrain.generator_data().biome_names().iter().map(|name| hydroflow::rivers::rain_in(name)).collect::<Vec<_>>());
    hydroflow::rivers::open(Box::new(move || {
        let mut idle = pool.idle.lock().unwrap_or_else(PoisonError::into_inner);
        let worker = loop {
            match idle.pop() {
                Some(worker) => break worker,
                None => idle = pool.back.wait(idle).unwrap_or_else(PoisonError::into_inner),
            }
        };
        let (worker, pool, rain) = (RefCell::new(Some(worker)), pool.clone(), rain.clone());
        Some(Box::new(Ground { worker, pool, rain, seen: RefCell::default() }) as Box<dyn hydroflow::rivers::Land>)
    }));
}
