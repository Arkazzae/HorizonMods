// Live fish in Angler. The base catalog's order is the on-disk save format.
use crate::{
    catalog::FISH,
    fish::Style,
    rules::{ACID_GROUND, Species},
};
use mod_api::{LevelRef, LightLayer, ServerHost};
pub const BASE: usize = FISH.len();
pub const VANILLA_START: usize = BASE + WILD.len();
pub const LARVA: usize = VANILLA_START + VANILLA.len();
pub const ACID_START: usize = LARVA + 1;
pub const TOTAL: usize = ACID_START + ACID.len();
const CRYO: Species = Species {
    id: "deepwild:cryo_larva",
    dim: 0,
    habitats: u16::MAX,
    weight: 2,
    bait: 0,
    mm: (25, 89),
    style: Style::Jerky,
};
// The acid of a brood nest in Deepwild. The leech lives only in the lakes of the mother.
const ACID: [Species; 3] = [
    Species {
        id: "angler:pickled_carp",
        dim: ACID_GROUND,
        habitats: 0b11,
        weight: 24,
        bait: 0,
        mm: (280, 740),
        style: Style::Shamming,
    },
    Species {
        id: "angler:spinefish",
        dim: ACID_GROUND,
        habitats: 0b11,
        weight: 14,
        bait: 1,
        mm: (120, 460),
        style: Style::Jerky,
    },
    Species {
        id: "angler:mothers_leech",
        dim: ACID_GROUND,
        habitats: 0b10,
        weight: 3,
        bait: 2,
        mm: (900, 2400),
        style: Style::Diving,
    },
];
fn exists(h: &dyn mod_api::Host, id: &str) -> bool {
    h.item_key(&mod_api::Identifier::parse(id).unwrap())
        .is_some()
}
pub fn larva_available(h: &dyn mod_api::Host) -> bool {
    exists(h, CRYO.id)
}
/// How many entries the album shows. The last ones need Deepwild.
pub fn shown(h: &dyn mod_api::Host) -> usize {
    if exists(h, "deepwild:acid_bucket") {
        TOTAL
    } else if larva_available(h) {
        ACID_START
    } else {
        LARVA
    }
}
pub fn legacy_length(n: usize) -> bool {
    [BASE, VANILLA_START, LARVA, ACID_START].contains(&n)
}
/// Whether acid belongs to the lakes of a brood mother. Her sinews hang in the middle of the hall and nowhere else.
pub fn by_the_mother(h: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    const REACH: i32 = 26;
    let Some(sinew) = h.block_key("deepwild:brood_sinew") else {
        return false;
    };
    let [x, y, z] = at.map(|n| n.floor() as i32);
    [9, 11, 13].into_iter().any(|up| {
        (-REACH..=REACH).any(|dx| {
            (-REACH..=REACH).any(|dz| level.block(h, [x + dx, y + up, z + dz]) == Some(sinew))
        })
    })
}

// Append only. Existing albums and world records contain indices, not names.
const VANILLA: [Species; 4] = [
    Species {
        id: "minecraft:cod",
        dim: 0,
        habitats: (1 << 3) | (1 << 10) | (1 << 11),
        weight: 16,
        bait: 0,
        mm: (280, 1050),
        style: Style::Jerky,
    },
    Species {
        id: "minecraft:salmon",
        dim: 0,
        habitats: 0b1111,
        weight: 14,
        bait: 0,
        mm: (380, 1300),
        style: Style::Diving,
    },
    Species {
        id: "minecraft:tropical_fish",
        dim: 0,
        habitats: 1 << 8,
        weight: 14,
        bait: 1,
        mm: (60, 240),
        style: Style::Jerky,
    },
    Species {
        id: "minecraft:pufferfish",
        dim: 0,
        habitats: (1 << 8) | (1 << 10),
        weight: 7,
        bait: 0,
        mm: (110, 380),
        style: Style::Shamming,
    },
];

const WILD: [Species; 5] = [
    Species {
        id: "angler:greenland_shark",
        dim: 0,
        habitats: 1 << 11,
        weight: 3,
        bait: 2,
        mm: (2200, 5250),
        style: Style::Diving,
    },
    Species {
        id: "angler:wolffish",
        dim: 0,
        habitats: 1 << 10,
        weight: 16,
        bait: 2,
        mm: (420, 1210),
        style: Style::Jerky,
    },
    Species {
        id: "angler:anglerfish",
        dim: 0,
        habitats: 1 << 11,
        weight: 6,
        bait: 1,
        mm: (330, 1050),
        style: Style::Shamming,
    },
    Species {
        id: "angler:glow_fish",
        dim: 0,
        habitats: 1 << 8,
        weight: 26,
        bait: 1,
        mm: (90, 240),
        style: Style::Jerky,
    },
    Species {
        id: "angler:blind_fish",
        dim: 0,
        habitats: u16::MAX,
        weight: 20,
        bait: 0,
        mm: (80, 190),
        style: Style::Shamming,
    },
];

pub fn species(i: usize) -> &'static Species {
    if i < BASE {
        &FISH[i]
    } else if i < VANILLA_START {
        &WILD[i - BASE]
    } else if i < LARVA {
        &VANILLA[i - VANILLA_START]
    } else if i == LARVA {
        &CRYO
    } else {
        &ACID[i - ACID_START]
    }
}
pub(super) fn habitat(biome: &str, night: bool, cave: bool) -> Option<usize> {
    let index = match biome {
        "minecraft:deep_cold_ocean" => 0,
        "minecraft:cold_ocean" => 1,
        "minecraft:deep_ocean" => 2,
        "minecraft:lukewarm_ocean" if night => 3,
        b if cave && !b.ends_with("ocean") => 4,
        _ => return None,
    };
    Some(BASE + index)
}
pub fn at(h: &dyn ServerHost, level: LevelRef, pos: [f64; 3], biome: &str) -> Option<usize> {
    if level.dimension().id(h)?.to_string() != "minecraft:overworld" {
        return None;
    }
    let at = pos.map(|n| n.floor() as i32);
    let night = (13000..23000).contains(&level.day_time(h)?.rem_euclid(24000));
    let cave = level.can_see_sky(h, at) == Some(false)
        && [LightLayer::Block, LightLayer::Sky]
            .into_iter()
            .all(|layer| level.brightness(h, layer, at) == Some(0));
    habitat(biome, night, cave)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        rng::Rng,
        rules::{Album, Magic, Rig, habitat as spot},
    };
    #[test]
    fn wild_fish_only_appear_in_their_habitat_and_do_not_unlock_gear() {
        let mut album = Album::default();
        for (i, b) in [
            "deep_cold_ocean",
            "cold_ocean",
            "deep_ocean",
            "lukewarm_ocean",
            "dripstone_caves",
        ]
        .iter()
        .enumerate()
        {
            let biome = format!("minecraft:{b}");
            let bonus = habitat(&biome, true, i == 4);
            assert_eq!(bonus, Some(BASE + i));
            let mut rng = Rng::new(i as u64);
            let rig = Rig {
                pole: 6,
                levels: [0; 3],
                bait: None,
                magic: Magic::default(),
                spot: spot(0, &biome),
            };
            let mut found = false;
            for _ in 0..2500 {
                let prize = rig.draw(&album, &mut rng, bonus);
                if let Some(j) = prize.fish
                    && (BASE..VANILLA_START).contains(&j)
                {
                    assert_eq!(j, i + BASE);
                    assert_eq!(prize.id, WILD[i].id);
                    album.add(j, prize.mm);
                    found = true
                }
                assert!(
                    rig.draw(&album, &mut rng, None)
                        .fish
                        .is_none_or(|n| !(BASE..VANILLA_START).contains(&n))
                );
            }
            assert!(found);
        }
        assert_eq!(album.stage(), 0);
        assert_eq!(album.counts(), [0, 0, 0]);
        assert_eq!(habitat("minecraft:lukewarm_ocean", false, false), None);
        assert_eq!(habitat("minecraft:plains", false, false), None);
    }
    #[test]
    fn the_album_achievement_asks_for_each_fish_anyone_can_catch() {
        let file = include_str!("../data/angler/advancement/album.json");
        for i in 0..LARVA {
            assert!(file.contains(&format!("\"{}\":{{", species(i).id)));
        }
        assert_eq!(file.matches("minecraft:impossible").count(), LARVA);
    }
}
