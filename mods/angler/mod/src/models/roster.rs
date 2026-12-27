#[rustfmt::skip]
mod greenland_shark;
#[rustfmt::skip]
mod wolffish;
#[rustfmt::skip]
mod anglerfish;
#[rustfmt::skip]
mod glow_fish;
#[rustfmt::skip]
mod blind_fish;
pub static MODELS: [&Model; 5] = [
    &greenland_shark::GREENLAND_SHARK,
    &wolffish::WOLFFISH,
    &anglerfish::ANGLERFISH,
    &glow_fish::GLOW_FISH,
    &blind_fish::BLIND_FISH,
];

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS.into_iter()
}
pub fn swims(id: &str) -> bool {
    MODELS.iter().any(|m| m.id == id)
}
