//! Keeps what the animals of the Storm Caves are doing, and lets them do it.
use crate::mobs::{Player, players};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

/// A kind of mob whose whole behaviour is in this mod.
pub trait Beast: Copy + Default + Send + 'static {
    const ID: &'static str;
    /// Whether it has something to do in every tick. Otherwise it thinks every few ticks.
    fn is_quick(&self) -> bool;
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, l: LevelRef, now: i64, players: &[Player]) -> Option<()>;
}
/// Ticks between two thoughts.
pub const THINKS: i64 = 5;

/// The players of a level, for whoever asks first.
pub struct Crowd(LevelRef, Option<Vec<Player>>);
impl Crowd {
    pub fn new(l: LevelRef) -> Self {
        Self(l, None)
    }
    pub fn get(&mut self, h: &mut dyn ServerHost) -> &[Player] {
        self.1.get_or_insert_with(|| players(h, self.0))
    }
}

/// All the mobs of one kind that are loaded.
pub struct Herd<B>(Mutex<BTreeMap<u32, B>>);
impl<B: Beast> Herd<B> {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }
    pub fn join(&self, id: u32, kind: &str) {
        if kind == B::ID {
            self.0.lock().unwrap().insert(id, B::default());
        }
    }
    pub fn leave(&self, id: u32) {
        self.0.lock().unwrap().remove(&id);
    }
    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }
    pub fn ids(&self) -> Vec<u32> {
        self.0.lock().unwrap().keys().copied().collect()
    }
    /// Reads or changes what one of them is doing. Nothing may be asked of the host inside.
    pub fn with<T>(&self, id: u32, tell: impl FnOnce(&mut B) -> T) -> Option<T> {
        self.0.lock().unwrap().get_mut(&id).map(tell)
    }
    pub fn tick(&self, h: &mut dyn ServerHost, l: LevelRef, now: i64, crowd: &mut Crowd) {
        let due = |(id, beast): &(&u32, &B)| beast.is_quick() || (now + i64::from(**id)) % THINKS == 0;
        let jobs: Vec<_> = self.0.lock().unwrap().iter().filter(due).map(|(&id, &beast)| (id, beast)).collect();
        // No lock spans a call into the host.
        for (id, mut beast) in jobs {
            let Some(e) = h.entity(id) else { continue };
            if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
                continue;
            }
            let players = crowd.get(h);
            beast.step(h, e, l, now, players);
            self.with(id, |kept| *kept = beast);
        }
    }
}
