include!("species_models.rs");

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS.into_iter()
}
pub fn swims(id: &str) -> bool {
    matches!(id, "narwhal" | "whale")
}
