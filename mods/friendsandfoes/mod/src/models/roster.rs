include!("species_models.rs");

#[rustfmt::skip]
mod vine_snatcher_ground;
pub use vine_snatcher_ground::VINE_SNATCHER_GROUND;

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS.into_iter().chain([&VINE_SNATCHER_GROUND])
}
pub fn swims(id: &str) -> bool {
    id == "narwhal"
}
