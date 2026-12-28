use crate::{
    catalog::{FISH, POLES, STAGES},
    fight::{FightSetup, Rod},
    fish::{SizeClass, Style},
    rng::Rng,
    waters::{self, BASE, TOTAL},
};

pub struct Pole {
    pub id: &'static str,
    pub stage: u8,
    pub scene: u8,
    pub scope: u16,
    pub bonus: [i8; 3],
    pub wait: i8,
    pub strike: u16,
}
pub struct Species {
    pub id: &'static str,
    pub dim: u8,
    pub habitats: u16,
    pub weight: u8,
    pub bait: u8,
    pub mm: (u16, u16),
    pub style: Style,
}
pub const PARTS: [&str; 3] = ["angler:line", "angler:hook", "angler:reel"];
pub const BAITS: [&[&str]; 3] = [
    &["angler:bait", "minecraft:glow_berries", "minecraft:cod"],
    &[
        "minecraft:nether_wart",
        "minecraft:magma_cream",
        "minecraft:warped_fungus",
    ],
    &["minecraft:chorus_fruit", "minecraft:ender_pearl"],
];
// IDs 0..=2 remain the ordinary baits. Cave ingredients are species-specific.
const CAVE_BAITS: [(&str, &str); 3] = [
    ("deepwild:cryo_spores", "angler:blind_fish"),
    ("deepwild:mimosa_seeds", "angler:polar_grayling"),
    ("deepwild:echo_pollen", "angler:glow_fish"),
];
pub fn bait_for(item: &str, scene: u8, spot: u8, bonus: Option<usize>) -> Option<u8> {
    if let Some(i) = BAITS[scene.min(2) as usize].iter().position(|&b| b == item) {
        return Some(i as u8);
    }
    if scene != 0 {
        return None;
    }
    let i = CAVE_BAITS.iter().position(|&(id, _)| id == item)?;
    (0..BASE)
        .chain(bonus)
        .any(|n| {
            let s = waters::species(n);
            s.id == CAVE_BAITS[i].1 && s.habitats & (1 << spot) != 0
        })
        .then_some(i as u8 + 3)
}
fn attracted(bait: Option<u8>, s: &Species) -> bool {
    match bait {
        Some(i @ 3..) => CAVE_BAITS
            .get((i - 3) as usize)
            .is_some_and(|&(_, id)| s.id == id),
        _ => Some(s.bait) == bait,
    }
}
pub const LOOT: [[&str; 5]; 3] = [
    [
        "minecraft:kelp",
        "minecraft:iron_nugget",
        "minecraft:prismarine_shard",
        "minecraft:enchanted_book",
        "minecraft:nautilus_shell",
    ],
    [
        "minecraft:gold_nugget",
        "minecraft:quartz",
        "minecraft:magma_cream",
        "minecraft:enchanted_book",
        "minecraft:crying_obsidian",
    ],
    [
        "minecraft:end_stone",
        "minecraft:chorus_fruit",
        "minecraft:ender_pearl",
        "minecraft:enchanted_book",
        "minecraft:shulker_shell",
    ],
];

#[derive(Clone, Debug, PartialEq)]
pub struct Album {
    pub entries: [(u32, u16); TOTAL],
}
impl Default for Album {
    fn default() -> Self {
        Self {
            entries: [(0, 0); TOTAL],
        }
    }
}
impl Album {
    pub fn counts(&self) -> [u8; 3] {
        let mut counts = [0; 3];
        for (i, &(count, _)) in self.entries[..BASE].iter().enumerate() {
            if count > 0 {
                counts[FISH[i].dim as usize] += 1
            }
        }
        counts
    }
    pub fn stage(&self) -> usize {
        let mut counts = self.counts();
        // Only species found in End water count towards unlocking the void.
        counts[2] = FISH
            .iter()
            .zip(self.entries.iter())
            .filter(|(s, (n, _))| s.dim == 2 && s.habitats & 3 != 0 && *n > 0)
            .count() as u8;
        STAGES
            .iter()
            .rposition(|(req, _, _)| req.iter().zip(counts).all(|(&min, n)| n >= min))
            .unwrap_or(0)
    }
    pub fn add(&mut self, index: usize, mm: u16) -> bool {
        let (n, best) = &mut self.entries[index];
        *n = n.saturating_add(1);
        *best = (*best).max(mm);
        *n == 1
    }
}

pub fn legal(stage: usize, pole: usize, levels: [u8; 3]) -> bool {
    let Some(&(_, cap, max)) = STAGES.get(stage) else {
        return false;
    };
    POLES
        .get(pole)
        .is_some_and(|p| usize::from(p.stage) <= stage)
        && levels.iter().all(|n| *n <= max)
        && levels.iter().sum::<u8>() <= cap
}

pub fn habitat(scene: u8, id: &str) -> u8 {
    let key = id.strip_prefix("minecraft:").unwrap_or(id);
    match scene {
        0 => match key {
            "frozen_river" => 2,
            "deep_frozen_ocean" | "frozen_ocean" => 3,
            "swamp" => 4,
            "lush_caves" => 5,
            "deep_dark" => 6,
            "mangrove_swamp" => 7,
            "warm_ocean" | "lukewarm_ocean" => 8,
            "cherry_grove" => 9,
            x if x.starts_with("deep_") && x.ends_with("ocean") => 11,
            x if x.ends_with("ocean") => 10,
            x if x.contains("taiga") => 1,
            _ => 0,
        },
        1 => match key {
            "basalt_deltas" => 1,
            "soul_sand_valley" => 2,
            "crimson_forest" => 3,
            "warped_forest" => 4,
            _ => 0,
        },
        2 => match key {
            "small_end_islands" => 2,
            "end_barrens" => 3,
            _ => 4,
        },
        _ => {
            if key == "the_end" {
                0
            } else {
                1
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Magic {
    pub lure: u8,
    pub luck: u8,
    pub collector: bool,
    pub trophy: bool,
}
pub struct Prize {
    pub fish: Option<usize>,
    pub id: &'static str,
    pub mm: u16,
    pub setup: FightSetup,
}
pub struct Rig {
    pub pole: usize,
    pub levels: [u8; 3],
    pub spot: u8,
    pub bait: Option<u8>,
    pub magic: Magic,
}
impl Rig {
    fn local(&self) -> bool {
        POLES[self.pole].scope & (1 << self.spot) != 0
    }
    pub fn strike(&self) -> u16 {
        19 + if self.local() {
            POLES[self.pole].strike
        } else {
            0
        }
    }
    pub fn wait(&self, rng: &mut Rng) -> u16 {
        let base = rng.range(2.4, 6.4)
            * (if self.bait.is_some() { 0.55 } else { 1. })
            * (1. + f32::from(POLES[self.pole].wait) / 100.)
            * (1. - 0.08 * f32::from(self.magic.lure.min(3)));
        (20. * base.max(1.8)).round() as u16
    }
    #[cfg(test)]
    pub fn draw(&self, album: &Album, rng: &mut Rng, bonus: Option<usize>) -> Prize {
        self.draw_local(album, rng, bonus, false)
    }
    pub fn draw_local(
        &self,
        album: &Album,
        rng: &mut Rng,
        bonus: Option<usize>,
        deepwild: bool,
    ) -> Prize {
        let larva = (deepwild
            && bonus.is_some_and(|i| waters::species(i).id == "angler:blind_fish"))
        .then_some(waters::LARVA);
        let pole = &POLES[self.pole];
        let dim = pole.scene.min(2);
        let [line, hook, reel] = self.levels;
        let rod = Rod {
            line,
            hook,
            reel,
            bonus: if self.local() { pole.bonus } else { [0; 3] },
        };
        let mut setup = FightSetup {
            seed: rng.next_u64(),
            rod,
            strength: 1.,
            ..Default::default()
        };
        if rng.chance(0.20) {
            let l = f32::from(self.magic.luck.min(3));
            let i = rng
                .weighted(&[8. - l * 0.5, 6., 4., 1.5 + l * 0.4, 0.5 + l * 0.1])
                .unwrap();
            setup.class = SizeClass::Medium;
            setup.style = Style::DeadWeight;
            setup.glints = i >= 3;
            return Prize {
                id: LOOT[dim as usize][i],
                fish: None,
                mm: 0,
                setup,
            };
        }
        let mut weights = [0.; TOTAL];
        let mut target = self.magic.collector;
        for i in (0..BASE)
            .chain(bonus)
            .chain(waters::VANILLA_START..waters::LARVA)
            .chain(larva)
        {
            let s = waters::species(i);
            if s.dim != dim || s.habitats & (1 << self.spot) == 0 {
                continue;
            }
            weights[i] = s.weight as f32 * if attracted(self.bait, s) { 2. } else { 1. };
            if target && album.entries[i].0 == 0 {
                weights[i] *= 1.5;
                target = false
            }
        }
        let i = rng.weighted(&weights).expect("habitat has a species");
        let s = waters::species(i);
        let mut roll = rng.unit();
        if self.magic.trophy && !self.magic.collector && rng.chance(0.25) {
            roll = roll.max(rng.unit())
        }
        let size = roll.powf(if self.bait.is_some() { 1.05 } else { 1.7 });
        let mm = s.mm.0 + (size * f32::from(s.mm.1 - s.mm.0)).round() as u16;
        setup.class = SizeClass::of_cm(f64::from(mm) / 10.);
        setup.style = s.style;
        setup.strength = 0.94 + 0.12 * size;
        Prize {
            fish: Some(i),
            id: s.id,
            mm,
            setup,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_waters_and_baits_are_fishable() {
        let mut rng = Rng::new(27);
        let mut album = Album::default();
        for (pole, spots) in [(6, 0..12), (7, 0..5), (11, 0..2), (10, 2..5)] {
            assert!(legal(album.stage(), pole, [0; 3]));
            for spot in spots {
                let dim = POLES[pole].scene.min(2);
                let mut loot = 0;
                for n in 0..2000 {
                    let rig = Rig {
                        pole,
                        spot,
                        bait: Some((n % 3) as u8),
                        levels: [0; 3],
                        magic: Magic {
                            luck: 3,
                            lure: 3,
                            collector: true,
                            ..Default::default()
                        },
                    };
                    assert!(rig.wait(&mut rng) >= 36);
                    let prize = rig.draw(&album, &mut rng, None);
                    if let Some(i) = prize.fish {
                        let f = waters::species(i);
                        assert_eq!(f.dim, dim);
                        assert_ne!(f.habitats & (1 << spot), 0);
                        assert!((f.mm.0..=f.mm.1).contains(&prize.mm));
                        album.add(i, prize.mm);
                    } else {
                        loot += 1
                    }
                }
                assert!((320..480).contains(&loot));
            }
        }
        assert!(
            album.entries[waters::VANILLA_START..waters::LARVA]
                .iter()
                .all(|(n, _)| *n > 0)
        );
        assert_eq!(album.counts(), [15, 5, 4]);
        assert_eq!(album.stage(), 4);
    }
    #[test]
    fn void_needs_both_water_species() {
        let mut a = Album::default();
        for (i, s) in FISH.iter().enumerate() {
            if s.id != "angler:void_koi" {
                a.add(i, s.mm.0);
            }
        }
        assert_eq!(a.stage(), 3);
        a.add(
            FISH.iter().position(|s| s.id == "angler:void_koi").unwrap(),
            460,
        );
        assert_eq!(a.stage(), 4);
    }
    #[test]
    fn workshop_limits_are_cumulative() {
        assert!(!legal(1, 1, [1, 1, 1]));
        assert!(legal(1, 1, [1, 0, 1]));
        assert!(!legal(4, 10, [3, 3, 1]));
        assert!(!legal(4, 12, [0; 3]));
        assert!(!legal(4, 0, [255; 3]));
        let mut a = Album::default();
        for _ in 0..8 {
            a.add(1, 340);
        }
        assert_eq!(a.stage(), 0);
    }
}

#[test]
fn optional_baits_only_apply_to_available_species() {
    let cave = Some(BASE + 4);
    assert_eq!(bait_for("deepwild:cryo_spores", 0, 0, None), None);
    let bait = bait_for("deepwild:cryo_spores", 0, 0, cave);
    assert!(attracted(bait, waters::species(BASE + 4)));
    assert!(!attracted(bait, waters::species(waters::VANILLA_START)));
    assert_eq!(bait_for("deepwild:mimosa_seeds", 0, 1, None), Some(4));
    assert_eq!(bait_for("deepwild:mimosa_seeds", 0, 8, None), None);
    assert_eq!(
        bait_for("deepwild:echo_pollen", 0, 8, Some(BASE + 3)),
        Some(5)
    );
    assert_eq!(bait_for("deepwild:echo_pollen", 0, 8, None), None);
    assert_eq!(bait_for("deepwild:cryo_spores", 1, 0, cave), None);
}
