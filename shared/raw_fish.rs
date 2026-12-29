//! Raw fish from Angler, for mods whose animals eat fish. The ids need no
//! dependency: without Angler nobody can hold one. Angler's own tests compare
//! this list with its catalog.

pub fn raw_fish(item: &str) -> bool {
    RAW.contains(&item)
}

const RAW: [&str; 29] = [
    "angler:rainbow_trout",
    "angler:polar_grayling",
    "angler:vendace",
    "angler:ice_pike",
    "angler:burbot",
    "angler:christmas_carp",
    "angler:mossback",
    "angler:lanternling",
    "angler:vine_catfish",
    "angler:gummy_fish",
    "angler:iced_crucian",
    "angler:silver_herring",
    "angler:lightkeeper",
    "angler:glass_ray",
    "angler:deep_sea_shark",
    "angler:magma_carp",
    "angler:scalder",
    "angler:sulfur_roach",
    "angler:soul_ray",
    "angler:void_koi",
    "angler:gingerbread_eel",
    "angler:phantom_tuna",
    "angler:the_fish_that_remembers",
    "angler:greenland_shark",
    "angler:wolffish",
    "angler:anglerfish",
    "angler:glow_fish",
    "angler:blind_fish",
    "angler:spinefish",
];
