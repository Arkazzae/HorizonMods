//! The Underground Ocean: a sea under the mountains, deep down to the bedrock and dark, and a net of flooded caves around
//! it with currents that run there. `chart` says where the seas are, `guests` what the game builds below them, and `net`
//! draws the caves. `carve` makes it all, `grow` lets plants grow there, and `realm` gives it its biomes.
mod basin;
mod carve;
mod chart;
mod climate;
mod grow;
mod guests;
mod murk;
mod net;
mod noise;
mod pull;
mod realm;
mod stream;
#[cfg(test)]
mod tests;

pub use murk::fog;
pub use pull::{moved, providers, push};
pub use realm::is_far;

use mod_api::*;

pub fn register(r: &mut dyn Registrar) {
    basin::register(r);
    pull::register(r);
    murk::register(r);
}
/// Whether everything about a chunk is known. A sea that was carved before the world was last opened has to be drawn
/// again, which takes longer than a tick.
pub fn is_ready(h: &dyn ServerHost, l: LevelRef, [x, z]: [i32; 2]) -> bool {
    let sea = l.seed(h).and_then(|seed| chart::Chart::of(seed).near(x * 16 + 8, z * 16 + 8));
    sea.is_none_or(|sea| sea.inside(x * 16 + 8, z * 16 + 8) < -((chart::CAVES + 16) as f32) || sea.is_drawn())
}
/// A chunk was loaded. It gets its biomes when it is `new`.
pub fn found(h: &mut dyn ServerHost, l: LevelRef, chunk: [i32; 2], new: bool) {
    if new {
        realm::found(h, l, chunk);
    }
    pull::found(h, l, chunk);
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if l.dimension().id(h).is_some_and(|id| id == "minecraft:overworld") {
        pull::tick(h, l);
    }
}
pub fn client_tick(h: &mut dyn ClientHost) {
    pull::client_tick(h);
    murk::client_tick(h);
}
pub fn clear() {
    chart::Chart::close();
    basin::clear();
    pull::clear();
}
/// The player has left the world.
pub fn reset() {
    pull::reset();
    murk::reset();
}
