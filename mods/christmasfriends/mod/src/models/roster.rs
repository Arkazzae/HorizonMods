#[rustfmt::skip]
mod penguin;
#[rustfmt::skip]
mod wicked_snowman;
#[rustfmt::skip]
mod candle_bee;
#[rustfmt::skip]
mod seal;
#[rustfmt::skip]
mod frostbite;
#[rustfmt::skip]
mod muskox;
#[rustfmt::skip]
mod ptarmigan;
#[rustfmt::skip]
mod icicle_lurker;
#[rustfmt::skip]
mod vine_snatcher;
#[rustfmt::skip]
mod echo_bat;
#[rustfmt::skip]
mod quiet_one;
#[rustfmt::skip]
mod sulfur_salamander;
#[rustfmt::skip]
mod narwhal;
#[rustfmt::skip]
mod jellyfish;
#[rustfmt::skip]
mod fennec;
#[rustfmt::skip]
mod scorpion;
#[rustfmt::skip]
mod capybara;
#[rustfmt::skip]
mod thieving_monkey;
#[rustfmt::skip]
mod feathered_raptor;
#[rustfmt::skip]
mod giant_centipede;
#[rustfmt::skip]
mod biting_present;
#[rustfmt::skip]
mod vine_snatcher_ground;
pub use vine_snatcher_ground::VINE_SNATCHER_GROUND;
pub static MODELS: [&Model; 21] = [
    &penguin::PENGUIN,
    &wicked_snowman::WICKED_SNOWMAN,
    &candle_bee::CANDLE_BEE,
    &seal::SEAL,
    &frostbite::FROSTBITE,
    &muskox::MUSKOX,
    &ptarmigan::PTARMIGAN,
    &icicle_lurker::ICICLE_LURKER,
    &vine_snatcher::VINE_SNATCHER,
    &echo_bat::ECHO_BAT,
    &quiet_one::QUIET_ONE,
    &sulfur_salamander::SULFUR_SALAMANDER,
    &narwhal::NARWHAL,
    &jellyfish::JELLYFISH,
    &fennec::FENNEC,
    &scorpion::SCORPION,
    &capybara::CAPYBARA,
    &thieving_monkey::THIEVING_MONKEY,
    &feathered_raptor::FEATHERED_RAPTOR,
    &giant_centipede::GIANT_CENTIPEDE,
    &biting_present::BITING_PRESENT,
];

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS.into_iter().chain([&VINE_SNATCHER_GROUND])
}
pub fn swims(id: &str) -> bool {
    id == "narwhal"
}
