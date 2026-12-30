//! How often mobs appear on their own. Eggs, commands, breeding, raids and trial
//! spawners always keep working, and mobs already in the world stay.
use crate::*;
use mob_rates::{MAX, NORMAL, RATES, roll};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap as Map;
use std::sync::OnceLock;

/// Vanilla mobs share one rate per spawn category. Every other mod is a group of
/// its own, as its animals borrow the category of the vanilla mob they build on.
const GROUPS: [(&str, MobCategory); 7] = [
    ("monster", MobCategory::Monster),
    ("creature", MobCategory::Creature),
    ("ambient", MobCategory::Ambient),
    ("axolotls", MobCategory::Axolotls),
    (
        "underground_water_creature",
        MobCategory::UndergroundWaterCreature,
    ),
    ("water_creature", MobCategory::WaterCreature),
    ("water_ambient", MobCategory::WaterAmbient),
];
/// Built, summoned, bred, placed with a structure or brought by an event only.
const NEVER_WILD: &[&str] = &[
    "minecraft:allay",
    "minecraft:bee",
    "minecraft:breeze",
    "minecraft:creaking",
    "minecraft:elder_guardian",
    "minecraft:ender_dragon",
    "minecraft:endermite",
    "minecraft:evoker",
    "minecraft:giant",
    "minecraft:happy_ghast",
    "minecraft:illusioner",
    "minecraft:mule",
    "minecraft:piglin_brute",
    "minecraft:ravager",
    "minecraft:shulker",
    "minecraft:skeleton_horse",
    "minecraft:sniffer",
    "minecraft:tadpole",
    "minecraft:vex",
    "minecraft:vindicator",
    "minecraft:warden",
    "minecraft:wither",
    "minecraft:zoglin",
    "deepwild:brood_keeper",
    "deepwild:brood_mother",
    "deepwild:brood_pet",
    "friendsandfoes:biting_present",
    "heknockstwice:intruder",
    "heknockstwice:krampus",
    "lifeline:body",
    "snowbound:dog_sled",
    "snowbound:sled",
];
/// A raid counts on every raider it sends.
const RAIDERS: &[&str] = &[
    "minecraft:evoker",
    "minecraft:illusioner",
    "minecraft:pillager",
    "minecraft:ravager",
    "minecraft:vindicator",
    "minecraft:witch",
];
const PHANTOM: &str = "minecraft:phantom";
/// The game places these outside the category limits, with the reason `Natural`.
const UNLIMITED: &[&str] = &["minecraft:cat", PHANTOM];

const UNKNOWN: Bad = Bad(
    "No such mob or group, or it never appears on its own.",
    "Nie ma takiego moba ani grupy albo nie pojawia się samodzielnie.",
);

/// Every mob that can appear on its own, with its group.
fn catalog(h: &dyn Host) -> &'static Map<String, String> {
    static KINDS: OnceLock<Map<String, String>> = OnceLock::new();
    static EMPTY: Map<String, String> = Map::new();
    if let Some(kinds) = KINDS.get() {
        return kinds;
    }
    let kinds: Map<_, _> = h
        .entity_type_keys()
        .into_iter()
        .filter_map(|key| Some((key.id(h), key.category(h)?)))
        .filter_map(|(id, category)| Some((group_of(&id, category)?, id)))
        .map(|(group, id)| (id, group))
        .collect();
    // The registry loads with the first world and stays until the game exits.
    if kinds.is_empty() {
        &EMPTY
    } else {
        KINDS.get_or_init(|| kinds)
    }
}
fn group_of(id: &str, category: MobCategory) -> Option<String> {
    let (name, _) = GROUPS.iter().find(|(_, c)| *c == category)?;
    if NEVER_WILD.contains(&id) {
        return None;
    }
    Some(match foreign(id) {
        Some(namespace) => namespace.into(),
        None => (*name).into(),
    })
}
/// The namespace of a mob from another mod.
fn foreign(id: &str) -> Option<&str> {
    let (namespace, _) = id.split_once(':')?;
    (namespace != "minecraft").then_some(namespace)
}
/// Vanilla mobs go by their bare name.
pub fn short(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}
pub fn rate_label(rate: u16) -> String {
    if rate == 0 {
        "off".into()
    } else {
        format!("{rate}%")
    }
}
pub fn parse_rate(value: &str) -> Result<u16> {
    match value {
        "off" => Ok(0),
        "on" => Ok(NORMAL),
        _ => value
            .strip_suffix('%')
            .unwrap_or(value)
            .parse()
            .ok()
            .filter(|n| *n <= MAX)
            .ok_or(Bad(
                "Use off, on or 0% to 400%.",
                "Użyj off, on lub 0% do 400%.",
            )),
    }
}

/// Finds a mob by its full ID, its vanilla name or a name only one mod uses.
fn resolve(kinds: &Map<String, String>, name: &str) -> Result<String> {
    let name = name.to_ascii_lowercase();
    if kinds.contains_key(&name) {
        return Ok(name);
    }
    let vanilla = format!("minecraft:{name}");
    if kinds.contains_key(&vanilla) {
        return Ok(vanilla);
    }
    let mut same = kinds
        .keys()
        .filter(|id| id.split_once(':').is_some_and(|(_, path)| path == name));
    match (same.next(), same.next()) {
        (Some(id), None) => Ok(id.clone()),
        _ => Err(UNKNOWN),
    }
}
/// The settings key a player means: `mob.zombie` or `mobs.monster`.
pub fn key(h: &dyn Host, key: &str) -> Result<String> {
    match key.split_once('.') {
        Some(("mob" | "mobs", _)) => canonical(catalog(h), key),
        _ => Ok(key.into()),
    }
}
fn canonical(kinds: &Map<String, String>, key: &str) -> Result<String> {
    if let Some(name) = key.strip_prefix("mob.") {
        return Ok(format!("mob.{}", resolve(kinds, name)?));
    }
    if let Some(group) = key.strip_prefix("mobs.")
        && !kinds.values().any(|g| g == group)
    {
        return Err(UNKNOWN);
    }
    Ok(key.into())
}

/// Percent of the usual number, without the entries left at 100.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Mobs {
    groups: Map<String, u16>,
    kinds: Map<String, u16>,
}
impl Mobs {
    pub fn changed(&self) -> usize {
        self.groups.len() + self.kinds.len()
    }
    pub fn valid(&self) -> bool {
        self.groups
            .values()
            .chain(self.kinds.values())
            .all(|n| *n <= MAX)
    }
    pub fn group(&self, name: &str) -> u16 {
        self.groups.get(name).copied().unwrap_or(NORMAL)
    }
    pub fn kind(&self, id: &str) -> u16 {
        self.kinds.get(id).copied().unwrap_or(NORMAL)
    }
    pub fn set_group(&mut self, name: &str, rate: u16) {
        set(&mut self.groups, name, rate);
    }
    pub fn set_kind(&mut self, id: &str, rate: u16) {
        set(&mut self.kinds, id, rate);
    }
    /// The mob's own rate and its group's together.
    fn total(&self, id: &str, group: &str) -> u16 {
        let product = u32::from(self.kind(id)) * u32::from(self.group(group));
        product.div_ceil(u32::from(NORMAL)).min(u32::from(MAX)) as u16
    }
    /// The rate on the game's own spawn lists. There the category limit already
    /// scales a vanilla group.
    fn listed(&self, id: &str) -> u16 {
        match foreign(id) {
            Some(namespace) => self.total(id, namespace),
            None => self.kind(id),
        }
    }
    /// Whether a new mob may join, with `roll` from 0 to 99.
    fn keeps(&self, id: &str, group: Option<&str>, reason: SpawnReason, roll: u16) -> bool {
        let rate = match reason {
            SpawnReason::Spawner => return self.kind(id) != 0,
            SpawnReason::Event if RAIDERS.contains(&id) => return true,
            SpawnReason::Natural if !UNLIMITED.contains(&id) => self.listed(id),
            SpawnReason::Natural
            | SpawnReason::ChunkGeneration
            | SpawnReason::Reinforcement
            | SpawnReason::Patrol
            | SpawnReason::Structure
            | SpawnReason::Event
            | SpawnReason::Jockey => group.map_or(NORMAL, |g| self.total(id, g)),
            _ => return true,
        };
        roll < rate
    }
    /// Takes disabled mobs off a spawn list and gives frequent ones a larger share.
    /// Rarer mobs keep their share here and are thinned out as they appear.
    fn weigh(&self, entries: &mut Vec<SpawnEntry>) {
        entries.retain_mut(|entry| {
            let rate = self.listed(&entry.entity);
            if rate > NORMAL {
                let weight = u64::from(entry.weight) * u64::from(rate);
                entry.weight = weight.div_ceil(u64::from(NORMAL)).min(u64::from(u32::MAX)) as u32;
            }
            rate != 0
        });
    }
    fn limits(&self) -> SpawnLimits {
        let usual = SpawnLimits::VANILLA;
        let scale = |limit: u32, name| (limit * u32::from(self.group(name))).div_ceil(100);
        SpawnLimits {
            monster: scale(usual.monster, "monster"),
            creature: scale(usual.creature, "creature"),
            ambient: scale(usual.ambient, "ambient"),
            axolotls: scale(usual.axolotls, "axolotls"),
            underground_water_creature: scale(
                usual.underground_water_creature,
                "underground_water_creature",
            ),
            water_creature: scale(usual.water_creature, "water_creature"),
            water_ambient: scale(usual.water_ambient, "water_ambient"),
        }
    }
}
fn set(rates: &mut Map<String, u16>, name: &str, rate: u16) {
    if rate == NORMAL {
        rates.remove(name);
    } else {
        rates.insert(name.into(), rate);
    }
}

pub fn finalize(h: &dyn Host, mobs: &Mobs, e: &mut FinalizeSpawnEvent<'_>) {
    if mobs.changed() == 0 || e.reason == SpawnReason::ChunkGeneration {
        return;
    }
    // The hook also runs on replayed ticks, so the same spawn must get the same answer.
    let time = h.level(e.dimension).and_then(|l| l.game_time(h));
    let roll = roll((e.kind, time, e.pos.map(f64::to_bits)));
    let group = catalog(h).get(e.kind).map(String::as_str);
    if !mobs.keeps(e.kind, group, e.reason, roll) {
        e.spawn_cancelled = true;
    }
}
/// The animals of a new chunk. In the pinned Horizon they never reach
/// `finalize_spawn`. The game tries up to four places for each animal, so one roll
/// decides for the whole herd.
pub fn generated(h: &dyn Host, mobs: &Mobs, e: &mut MobSpawnPositionCheckEvent<'_>) {
    if mobs.changed() == 0 || e.reason != SpawnReason::ChunkGeneration {
        return;
    }
    let chunk = [e.pos[0], e.pos[2]].map(|n| (n.floor() as i32) >> 4);
    let group = catalog(h).get(e.kind).map(String::as_str);
    if !mobs.keeps(e.kind, group, e.reason, roll((e.kind, chunk))) {
        *e.result = SpawnCheck::Fail;
    }
}
pub fn potential(mobs: &Mobs, e: &mut PotentialSpawnsEvent<'_>) {
    if mobs.changed() != 0 {
        mobs.weigh(e.entries);
    }
}
/// Fewer phantoms are thinned out as they appear. More of them need a larger group.
pub fn phantoms(
    h: &dyn ServerHost,
    mobs: &Mobs,
    e: &mut PlayerSpawnPhantomsEvent<'_>,
) -> Option<PhantomSpawnResult> {
    let rate = mobs.total(PHANTOM, "monster");
    if rate == 0 {
        return Some(PhantomSpawnResult::Deny);
    }
    if rate > NORMAL
        && let Some(count) = e.phantoms
    {
        let time = h.level(h.dimension()).and_then(|l| l.game_time(h));
        *count = (*count * i32::from(rate) + i32::from(roll((e.player, time)))) / 100;
    }
    None
}

/// What each level was last told.
#[derive(Default)]
pub struct Levels {
    revisions: HashMap<String, u64>,
    // A level keeps its limits while it is closed, so this outlives an unload.
    limited: HashSet<String>,
}
impl Levels {
    pub fn unload(&mut self, dimension: &str) {
        self.revisions.remove(dimension);
    }
}
impl Session {
    /// Publish level-local rules once per settings revision, before Breakfall runs.
    pub fn share_settings(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        let dimension = h.dimension();
        let revision = self.store.revision();
        if self.levels.revisions.get(dimension) == Some(&revision) {
            return;
        }
        let mobs = &self.store.settings().mobs;
        let limits = mobs.limits();
        // Leave the limits alone until someone changes a group here.
        if (limits != SpawnLimits::VANILLA || self.levels.limited.contains(dimension))
            && level.set_spawn_limits(h, limits)
        {
            self.levels.limited.insert(dimension.into());
        }
        let rates: Map<_, _> = catalog(h)
            .iter()
            .filter(|(id, _)| foreign(id).is_some())
            .map(|(id, group)| (id.clone(), mobs.total(id, group)))
            .filter(|(_, rate)| *rate != NORMAL)
            .collect();
        let shared = if rates.is_empty() {
            RATES.remove(h, Holder::Level).map(|_| ())
        } else {
            RATES.set(h, Holder::Level, rates)
        };
        if h.is_loaded("breakfall")
            && harvest_access::ACCESS
                .set(h, Holder::Level, self.cfg().harvest_access())
                .is_err()
        {
            let _ = harvest_access::ACCESS.remove(h, Holder::Level);
            return;
        }
        if shared.is_ok() {
            self.levels.revisions.insert(dimension.into(), revision);
        }
    }
    /// The main page, a group or a single mob.
    pub fn mobs_panel(&self, h: &dyn ServerHost, l: Lang, name: &str) -> Result<panel::Panel> {
        let kinds = catalog(h);
        let mobs = &self.cfg().mobs;
        let title = l.t("Mobs", "Moby");
        let shown = |rate: u16| match rate {
            0 => l.t("off", "wył.").to_owned(),
            _ => rate_label(rate),
        };
        if name.is_empty() {
            let mut panel = panel::Panel::new(
                title,
                l.t(
                    "How often mobs appear on their own. 100% is normal. Mobs already in the world stay.",
                    "Jak często moby pojawiają się same. 100% to norma. Moby obecne w świecie zostają.",
                ),
            );
            panel.field(l.t("Mob or group", "Mob lub grupa"), "");
            panel.add(l.t("Open", "Otwórz"), "admin mobs $(value)");
            let vanilla = GROUPS.iter().map(|(name, _)| *name);
            let mods: std::collections::BTreeSet<_> =
                kinds.keys().filter_map(|id| foreign(id)).collect();
            for group in vanilla.chain(mods) {
                panel.add(
                    format!("{} · {}", group_label(l, group), shown(mobs.group(group))),
                    format!("admin mobs {group}"),
                );
            }
            // A mod that is gone keeps its rates for its return.
            for (id, rate) in mobs.kinds.iter().filter(|(id, _)| kinds.contains_key(*id)) {
                panel.add(
                    format!("{} · {}", short(id), shown(*rate)),
                    format!("admin mobs {id}"),
                );
            }
            return Ok(panel);
        }
        let group = kinds.values().any(|g| g == name);
        let (key, heading, rate) = if group {
            (
                format!("mobs.{name}"),
                group_label(l, name).to_owned(),
                mobs.group(name),
            )
        } else {
            let id = resolve(kinds, name)?;
            let rate = mobs.kind(&id);
            (format!("mob.{id}"), short(&id).to_owned(), rate)
        };
        let mut panel = panel::Panel::new(
            &format!("{title} · {heading}"),
            format!("{heading} · {}", shown(rate)),
        );
        panel.field(
            l.t("Rate, up to 400%", "Częstość, do 400%"),
            &rate_label(rate),
        );
        panel.add(l.t("Review", "Podgląd"), format!("config {key} $(value)"));
        for (preset, label) in [
            ("off", l.t("Off", "Wył.")),
            ("on", l.t("On · 100%", "Wł. · 100%")),
            ("50%", "50%"),
            ("200%", "200%"),
        ] {
            panel.add(label, format!("config {key} {preset}"));
        }
        if group {
            for (id, _) in kinds.iter().filter(|(_, g)| *g == name) {
                panel.add(
                    format!("{} · {}", short(id), shown(mobs.kind(id))),
                    format!("admin mobs {id}"),
                );
            }
        } else {
            panel.add(title, "admin mobs");
        }
        Ok(panel)
    }
}
fn group_label(l: Lang, group: &str) -> &str {
    match group {
        "monster" => l.t("Monsters", "Potwory"),
        "creature" => l.t("Animals", "Zwierzęta"),
        "ambient" => l.t("Bats", "Nietoperze"),
        "axolotls" => l.t("Axolotls", "Aksolotle"),
        "underground_water_creature" => l.t("Glow squid", "Świecące kałamarnice"),
        "water_creature" => l.t("Sea animals", "Zwierzęta morskie"),
        "water_ambient" => l.t("Fish", "Ryby"),
        _ => group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds() -> Map<String, String> {
        [
            ("minecraft:zombie", MobCategory::Monster),
            ("minecraft:warden", MobCategory::Monster),
            ("minecraft:item", MobCategory::Misc),
            ("friendsandfoes:penguin", MobCategory::Creature),
            ("friendsandfoes:scorpion", MobCategory::Monster),
            ("other:scorpion", MobCategory::Monster),
        ]
        .into_iter()
        .filter_map(|(id, category)| Some((id.to_owned(), group_of(id, category)?)))
        .collect()
    }
    fn entry(id: &str) -> SpawnEntry {
        SpawnEntry {
            entity: id.into(),
            weight: 10,
            min: 1,
            max: 4,
            constant: false,
        }
    }

    #[test]
    fn names_resolve_only_when_the_mob_is_wild_and_clear() {
        let kinds = kinds();
        let key = |k| canonical(&kinds, k);
        assert_eq!(key("mob.Zombie").unwrap(), "mob.minecraft:zombie");
        assert_eq!(key("mob.penguin").unwrap(), "mob.friendsandfoes:penguin");
        assert_eq!(key("mob.other:scorpion").unwrap(), "mob.other:scorpion");
        for wrong in [
            "mob.scorpion",
            "mob.warden",
            "mob.item",
            "mobs.zombie",
            "mobs.",
        ] {
            assert_eq!(key(wrong), Err(UNKNOWN), "{wrong}");
        }
        assert_eq!(key("mobs.monster").unwrap(), "mobs.monster");
        assert_eq!(key("mobs.friendsandfoes").unwrap(), "mobs.friendsandfoes");
    }

    #[test]
    fn a_disabled_mob_stays_away_but_can_still_be_made() {
        let mut mobs = Mobs::default();
        mobs.set_kind("minecraft:zombie", 0);
        let keeps = |reason| mobs.keeps("minecraft:zombie", Some("monster"), reason, 0);
        for reason in [
            SpawnReason::Natural,
            SpawnReason::ChunkGeneration,
            SpawnReason::Event,
            SpawnReason::Reinforcement,
            SpawnReason::Jockey,
            SpawnReason::Spawner,
        ] {
            assert!(!keeps(reason), "{reason:?}");
        }
        for reason in [
            SpawnReason::Command,
            SpawnReason::SpawnItemUse,
            SpawnReason::Breeding,
            SpawnReason::Conversion,
            SpawnReason::TrialSpawner,
        ] {
            assert!(keeps(reason), "{reason:?}");
        }
        assert!(mobs.keeps("minecraft:husk", Some("monster"), SpawnReason::Natural, 99));
    }

    #[test]
    fn raids_stay_complete_and_patrols_do_not() {
        let mut mobs = Mobs::default();
        mobs.set_group("monster", 0);
        let keeps = |reason| mobs.keeps("minecraft:pillager", Some("monster"), reason, 0);
        assert!(keeps(SpawnReason::Event));
        assert!(!keeps(SpawnReason::Patrol));
    }

    #[test]
    fn the_category_limit_and_the_roll_never_count_a_group_twice() {
        let mut mobs = Mobs::default();
        mobs.set_group("monster", 50);
        let keeps = |id, reason| mobs.keeps(id, Some("monster"), reason, 60);
        assert_eq!(mobs.limits().monster, 35);
        assert_eq!(mobs.limits().creature, SpawnLimits::VANILLA.creature);
        assert!(keeps("minecraft:zombie", SpawnReason::Natural));
        assert!(!keeps("minecraft:zombie", SpawnReason::Patrol));
        assert!(!keeps(PHANTOM, SpawnReason::Natural));
        mobs.set_group("axolotls", 1);
        assert_eq!(mobs.limits().axolotls, 1);
        mobs.set_group("axolotls", 0);
        assert_eq!(mobs.limits().axolotls, 0);
    }

    #[test]
    fn spawn_lists_drop_disabled_mobs_and_favor_frequent_ones() {
        let mut mobs = Mobs::default();
        mobs.set_kind("minecraft:creeper", 0);
        mobs.set_kind("minecraft:zombie", 250);
        mobs.set_kind("minecraft:spider", 50);
        mobs.set_group("wild", 200);
        let mut list = ["creeper", "zombie", "spider", "witch"]
            .map(|name| entry(&format!("minecraft:{name}")))
            .to_vec();
        list.push(entry("wild:boar"));
        mobs.weigh(&mut list);
        let weights: Vec<_> = list.iter().map(|e| (short(&e.entity), e.weight)).collect();
        assert_eq!(
            weights,
            [
                ("zombie", 25),
                ("spider", 10),
                ("witch", 10),
                ("wild:boar", 20)
            ]
        );
    }

    #[test]
    fn rates_multiply_within_bounds_and_normal_leaves_no_trace() {
        let mut mobs = Mobs::default();
        mobs.set_group("friendsandfoes", 50);
        mobs.set_kind("friendsandfoes:penguin", 50);
        assert_eq!(mobs.total("friendsandfoes:penguin", "friendsandfoes"), 25);
        mobs.set_group("friendsandfoes", 400);
        mobs.set_kind("friendsandfoes:penguin", 400);
        assert_eq!(mobs.total("friendsandfoes:penguin", "friendsandfoes"), MAX);
        mobs.set_group("friendsandfoes", 100);
        mobs.set_kind("friendsandfoes:penguin", 100);
        assert_eq!(mobs, Mobs::default());
        assert_eq!(parse_rate("off"), Ok(0));
        assert_eq!(parse_rate("on"), Ok(100));
        assert_eq!(parse_rate("35"), Ok(35));
        assert!(parse_rate("401%").is_err());
        assert!(parse_rate("-5%").is_err());
    }
}
