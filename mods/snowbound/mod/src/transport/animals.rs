use super::team::DOGS;
use crate::animals::state;
use mod_api::{EntityRef, PlayerRef, ServerHost};

pub fn rideable(host: &mut dyn ServerHost, animal: EntityRef, rider: PlayerRef) -> bool {
    let Some(now) = animal.level(host).and_then(|l| l.game_time(host)) else {
        return false;
    };
    state(host, animal).is_some_and(|s| s.rideable(rider.uuid(), now))
}
pub fn pace(host: &mut dyn ServerHost, animal: EntityRef) -> f32 {
    state(host, animal).map_or(1.0, |s| s.genes.pace)
}
pub fn team_pace(host: &mut dyn ServerHost, dogs: &[u32; DOGS]) -> u32 {
    let sum: f32 = dogs
        .iter()
        .filter_map(|&id| host.entity(id).map(|d| pace(host, d)))
        .sum();
    (sum / DOGS as f32).to_bits()
}
