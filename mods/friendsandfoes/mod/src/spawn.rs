// Natural encounters are sampled only in already loaded columns in the three vanilla dimensions.
use crate::{
    mob_rates::Rates,
    rng::{Rng, hash_pos},
    species::{Kind, SPECIES},
    wildlife::{springback::HOME, whale},
};
use mod_api::*;

type Pos = [i32; 3];
type Point = [f64; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Realm {
    Overworld,
    Nether,
    End,
}

impl Realm {
    fn from_id(id: &str) -> Option<Self> {
        match id {
            "minecraft:overworld" => Some(Self::Overworld),
            "minecraft:the_nether" => Some(Self::Nether),
            "minecraft:the_end" => Some(Self::End),
            _ => None,
        }
    }

    fn terrain(self, name: &str, [x, y, z]: Pos, base: &str) -> bool {
        match (self, name) {
            (Self::Nether, "springback") => {
                y < 124
                    && matches!(
                        base,
                        "minecraft:netherrack"
                            | "minecraft:basalt"
                            | "minecraft:blackstone"
                            | "minecraft:smooth_basalt"
                    )
            }
            (Self::Nether, "scorpion") => {
                y < 124 && matches!(base, "minecraft:soul_sand" | "minecraft:soul_soil")
            }
            (Self::End, "quiet_one") => {
                base == "minecraft:end_stone"
                    && i64::from(x).pow(2) + i64::from(z).pow(2) > 1024 * 1024
            }
            _ => false,
        }
    }
}

struct Site<'a> {
    realm: Realm,
    h: &'a dyn ServerHost,
    level: LevelRef,
    time: i64,
    storm: bool,
}
fn shift([x, y, z]: Pos, dx: i32, dy: i32, dz: i32) -> Pos {
    [x + dx, y + dy, z + dz]
}
fn group(realm: Realm, k: Kind, biome: &str, time: i64, storm: bool) -> Option<(usize, usize)> {
    let day = time < 12000;
    let night = (13000..23000).contains(&time);
    if biome == HOME {
        return (realm == Realm::Overworld && k.name() == "springback").then_some((2, 3));
    }
    let biome = biome.strip_prefix("minecraft:")?;
    // The broad cave rules below apply only in the Overworld.
    match realm {
        Realm::Nether => {
            return match (k.name(), biome) {
                ("springback", "basalt_deltas" | "nether_wastes")
                | ("scorpion", "soul_sand_valley") => Some((1, 1)),
                _ => None,
            };
        }
        Realm::End => {
            return match (k.name(), biome) {
                ("quiet_one", "end_highlands" | "end_midlands") => Some((1, 1)),
                _ => None,
            };
        }
        Realm::Overworld => {}
    }
    Some(match (k.name(), biome) {
        ("giant_centipede", b) if !b.ends_with("ocean") && b != "deep_dark" => (1, 1),
        ("penguin", "frozen_ocean" | "deep_frozen_ocean") if day => (3, 6),
        ("wicked_snowman", "snowy_plains" | "snowy_slopes") if night => {
            (1, if storm { 2 } else { 1 })
        }
        ("candle_bee", "flower_forest" | "meadow" | "cherry_grove") => (2, 4),
        ("seal", "snowy_beach") => (2, 4),
        ("frostbite", "ice_spikes") if night => (1, 1),
        ("muskox", "snowy_plains" | "snowy_slopes") => (3, 5),
        ("ptarmigan", "grove" | "snowy_taiga") if day => (2, 4),
        ("glow_bud", "lush_caves") => (1, 1),
        ("echo_bat", "dripstone_caves") => (2, 4),
        ("quiet_one", "deep_dark") | ("springback", "dripstone_caves") => (1, 1),
        ("narwhal", "deep_frozen_ocean") => (1, 1),
        ("jellyfish", "warm_ocean") => (3, 6),
        (whale::NAME, "deep_ocean" | "deep_cold_ocean" | "deep_lukewarm_ocean") => (1, 3),
        ("fennec", "desert" | "eroded_badlands") if (11500..13500).contains(&time) => (2, 2),
        ("scorpion", "desert" | "badlands" | "eroded_badlands") if night => (1, 1),
        ("capybara", "mangrove_swamp" | "swamp") => (2, 4),
        ("thieving_monkey", "jungle" | "bamboo_jungle") if day => (2, 4),
        ("feathered_raptor", "sparse_jungle" | "jungle") if time < 1500 || time >= 23000 => (2, 3),
        _ => return None,
    })
}

impl Site<'_> {
    fn block(&self, p: Pos) -> String {
        self.level
            .block(self.h, p)
            .map(|k| k.id(self.h).to_string())
            .unwrap_or_default()
    }
    fn ice(&self, p: Pos) -> bool {
        crate::family::ice(self.h, self.level, p)
    }
    fn water(&self, p: Pos) -> bool {
        self.level.block(self.h, p) == self.h.block_key("minecraft:water")
            && self.level.is_loaded(self.h, p)
    }
    fn home(&self, p: Pos) -> bool {
        self.level.biome_at(self.h, p).as_deref() == Some(HOME)
    }
    fn sky(&self, p: Pos) -> bool {
        self.level.can_see_sky(self.h, p) == Some(true)
    }
    fn dark(&self, p: Pos) -> bool {
        [LightLayer::Block, LightLayer::Sky]
            .into_iter()
            .all(|l| self.level.brightness(self.h, l, p) == Some(0))
    }
    fn structure(&self, p: Pos, s: &str) -> bool {
        self.level.structures_at(self.h, p).is_some_and(|v| {
            v.iter()
                .any(|a| a.structure.starts_with(s) && (a.in_box || a.in_piece))
        })
    }
    fn nearby(
        &self,
        p: Pos,
        r: i32,
        dy: std::ops::RangeInclusive<i32>,
        check: impl Fn(&str, Pos) -> bool,
    ) -> bool {
        // Walk outwards so the blocks directly beside the candidate cost only a few reads.
        for d in 0..=r {
            for x in -d..=d {
                for z in -d..=d {
                    if x.abs().max(z.abs()) != d {
                        continue;
                    }
                    for y in dy.clone() {
                        let q = shift(p, x, y, z);
                        if self.level.is_loaded(self.h, q) && check(&self.block(q), q) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    fn away_from_village(&self, p: Pos, r: i32) -> bool {
        [-r, 0, r].into_iter().all(|x| {
            [-r, 0, r]
                .into_iter()
                .all(|z| !self.structure(shift(p, x, 0, z), "minecraft:village"))
        })
    }
    fn hive(&self, p: Pos) -> Option<Pos> {
        let hives =
            self.level
                .block_entities(self.h, shift(p, -10, -6, -10), shift(p, 11, 7, 11))?;
        hives
            .into_iter()
            .find(|b| {
                b.id == "minecraft:beehive"
                    && self.nearby(b.pos, 4, -3..=3, |id, q| {
                        (id.ends_with("_candle") || id == "minecraft:candle")
                            && self.level.block_property(self.h, q, "lit").as_deref()
                                == Some("true")
                    })
            })
            .map(|b| b.pos)
    }
    fn special(&self, k: Kind, p: Pos, base: &str) -> bool {
        let near = |what: &str| self.nearby(p, 4, -2..=2, |b, _| b == what);
        match k.name() {
            "seal" => near("minecraft:water"),
            "wicked_snowman" => self.away_from_village(p, 3),
            "muskox" => {
                self.away_from_village(p, 20)
                    && [-3, 3].iter().all(|&x| self.sky(shift(p, x, 1, 0)))
            }
            "frostbite" => self.nearby(p, 4, -1..=1, |b, q| {
                b == "minecraft:packed_ice" && self.block(shift(q, 0, 5, 0)) == b
            }),
            "ptarmigan" => near("minecraft:spruce_log"),
            "glow_bud" => self.nearby(p, 4, 0..=4, |b, _| b.starts_with("minecraft:cave_vines")),
            "quiet_one" if self.realm == Realm::End => near("minecraft:chorus_plant"),
            "quiet_one" => !self.structure(p, "minecraft:ancient_city"),
            "springback" if self.home(p) => near("minecraft:water"),
            "springback" => near("minecraft:lava"),
            "narwhal" => {
                (1..=6).any(|i| self.ice(shift(p, 0, i, 0)))
                    && self.nearby(p, 5, 1..=5, |b, q| {
                        b == "minecraft:water" && self.sky(shift(q, 0, 1, 0))
                    })
            }
            whale::NAME => whale::room(self.h, self.level, p.map(f64::from)),
            "jellyfish" => self.nearby(p, 4, -3..=2, |b, _| {
                b.contains("coral") && !b.contains("dead_")
            }),
            "fennec" => self.nearby(p, 4, 1..=2, |b, _| b == base),
            "scorpion" => self.realm == Realm::Nether || self.away_from_village(p, 4),
            "capybara" => {
                near("minecraft:water")
                    && (near("minecraft:mangrove_roots") || near("minecraft:lily_pad"))
            }
            "thieving_monkey" => self.nearby(p, 5, -12..=1, |b, _| {
                matches!(b, "minecraft:cocoa" | "minecraft:bamboo")
            }),
            "feathered_raptor" => self.nearby(p, 5, 0..=4, |b, _| {
                b == "minecraft:jungle_log" || b == "minecraft:jungle_leaves"
            }),
            _ => true,
        }
    }
    fn valid(&self, k: Kind, p: Pos, leader: bool) -> Option<Point> {
        let [x, y, z] = p;
        let biome = self.level.biome_at(self.h, p)?;
        group(self.realm, k, &biome, self.time, self.storm)?;
        let down = shift(p, 0, -1, 0);
        let base = self.block(down);
        let air = matches!(
            self.block(p).as_str(),
            "minecraft:air" | "minecraft:cave_air"
        );
        let ceil = k.height.ceil() as i32;
        let stone = matches!(
            base.as_str(),
            "minecraft:stone"
                | "minecraft:deepslate"
                | "minecraft:dripstone_block"
                | "minecraft:tuff"
                | "minecraft:andesite"
                | "minecraft:granite"
                | "minecraft:diorite"
        );
        let snow = matches!(base.as_str(), "minecraft:snow" | "minecraft:snow_block");
        let soil = matches!(
            base.as_str(),
            "minecraft:grass_block"
                | "minecraft:mud"
                | "minecraft:dirt"
                | "minecraft:podzol"
                | "minecraft:coarse_dirt"
                | "minecraft:sand"
                | "minecraft:gravel"
        );
        if k.swims() {
            if !(0..ceil).all(|dy| self.water(shift(p, 0, dy, 0))) {
                return None;
            }
        } else if !air {
            return None;
        }
        let fit = match k.name() {
            name if self.realm != Realm::Overworld => self.realm.terrain(name, p, &base),
            "penguin" => self.ice(if snow { shift(p, 0, -2, 0) } else { down }) && self.sky(p),
            "wicked_snowman" | "muskox" | "frostbite" => snow && self.sky(p),
            "ptarmigan" => base == "minecraft:snow",
            "seal" => snow || soil,
            "giant_centipede" => {
                y < 48 && crate::burrow::soft(&base) && !self.sky(p) && self.dark(p)
            }
            "glow_bud" => base == "minecraft:moss_block" && !self.sky(p),
            "echo_bat" => {
                let roof = self.block(shift(p, 0, ceil, 0));
                !matches!(
                    roof.as_str(),
                    "" | "minecraft:air"
                        | "minecraft:cave_air"
                        | "minecraft:water"
                        | "minecraft:lava"
                ) && !self.sky(p)
                    && self
                        .level
                        .collision_boxes(
                            self.h,
                            [
                                x as f64 + 0.4,
                                (y + ceil) as f64,
                                z as f64 + 0.4,
                                x as f64 + 0.6,
                                (y + ceil) as f64 + 0.15,
                                z as f64 + 0.6,
                            ],
                        )
                        .is_some_and(|b| !b.is_empty())
                    && self.dark(p)
            }
            "quiet_one" => base == "minecraft:sculk",
            "springback" if biome == HOME => stone || base.starts_with("deepwild:"),
            "springback" => stone && y < 0,
            "narwhal" => y >= 56,
            "fennec" | "scorpion" => {
                matches!(base.as_str(), "minecraft:sand" | "minecraft:red_sand") && self.sky(p)
            }
            "capybara" | "feathered_raptor" => soil,
            "thieving_monkey" => base == "minecraft:jungle_leaves",
            _ => true,
        };
        if !fit {
            return None;
        }
        let pos = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
        let [x, y, z] = pos;
        let r = k.width / 2.;
        let bbox = [x - r, y, z - r, x + r, y + k.height - 0.001, z + r];
        if !self.level.collision_boxes(self.h, bbox)?.is_empty() {
            return None;
        }
        if (leader || matches!(k.name(), "seal" | "wicked_snowman" | "muskox" | "capybara"))
            && !self.special(k, p, &base)
        {
            return None;
        }
        Some(pos)
    }
    fn column(&self, k: Kind, [x, y, z]: Pos, leader: bool) -> Option<Point> {
        if !self.level.is_loaded(self.h, [x, y, z]) {
            return None;
        }
        let (lo, hi) = if !leader {
            (y - 2, y + 2)
        } else {
            match k.name() {
                "narwhal" => (56, 62),
                "jellyfish" => (26, 61),
                whale::NAME => (42, 52),
                "candle_bee" => (y, y + 2),
                _ => (y - 15, y + 16),
            }
        };
        let water = self.h.block_key("minecraft:water");
        let air = self.h.block_key("minecraft:air");
        let cave = self.h.block_key("minecraft:cave_air");
        // Each reef probe already covers six vertical blocks, and a whale needs a lot of room.
        let stride = if leader && matches!(k.name(), "jellyfish" | whale::NAME) {
            5
        } else {
            1
        };
        for y in (lo..=hi).rev().step_by(stride) {
            let p = [x, y, z];
            let block = self.level.block(self.h, p);
            if block.is_none()
                || if k.swims() {
                    block != water
                } else {
                    block != air && block != cave
                }
            {
                continue;
            }
            // Avoid biome, light and structure queries high above the ground.
            if !k.swims() && !k.flies() {
                let below = self.level.block(self.h, shift(p, 0, -1, 0));
                if below == air || below == cave || below == water {
                    continue;
                }
            }
            if let Some(at) = self.valid(k, p, leader) {
                return Some(at);
            }
        }
        None
    }
}
fn squared(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}
fn plan(site: &Site, players: &[Point], center: Pos, rng: &mut Rng) -> Option<(Kind, Vec<Point>)> {
    let bi = site.level.biome_at(site.h, center)?;
    let peaceful = site.level.difficulty(site.h) == Some("peaceful");
    let mut candidates = Vec::new();
    for &k in &SPECIES {
        if peaceful && !k.peaceful {
            continue;
        }
        if k.name() == "giant_centipede" && (center[1] >= 63 || site.sky(center)) {
            continue;
        }
        if let Some(bounds) = group(site.realm, k, &bi, site.time, site.storm) {
            candidates.push((k, bounds))
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let (kind, (min, max)) = candidates[rng.below(candidates.len())];
    let mut anchor = center;
    if kind.name() == "candle_bee" {
        anchor = shift(site.hive(center)?, 1, 1, 0)
    }
    if kind.name() == whale::NAME {
        // Rare, and far enough away that nobody sees it appear.
        if !rng.chance(0.04) {
            return None;
        }
        let from = players.iter().min_by(|a, b| {
            let far = |p: &Point| squared(*p, center.map(f64::from));
            far(a).total_cmp(&far(b))
        })?;
        anchor = [0, 1, 2].map(|i| (from[i] + (f64::from(center[i]) - from[i]) * 2.) as i32);
    }
    let point = site.column(kind, anchor, true)?;
    let safe = |q| players.iter().all(|&p| squared(q, p) > 24. * 24.);
    if !safe(point) {
        return None;
    }
    let mut total = 0;
    for e in site
        .level
        .entities_in(site.h, point.map(|x| x - 48.), point.map(|x| x + 48.))?
    {
        let id = e.kind(site.h)?.id(site.h).to_string();
        if id == kind.id || (kind.name() == "quiet_one" && id == "minecraft:warden") {
            return None;
        }
        if id.starts_with("friendsandfoes:") {
            total += 1
        }
    }
    let size = min + rng.below(max + 1 - min);
    if total + size > 22 {
        return None;
    }
    let mut group = vec![point];
    let center = point.map(|i| i.floor() as i32);
    let offsets = [
        (2, 0),
        (-2, 0),
        (0, 2),
        (0, -2),
        (2, 2),
        (-2, 2),
        (-2, -2),
        (2, -2),
        (3, 1),
        (-3, -1),
        (1, -3),
        (-1, 3),
    ];
    let start = rng.below(offsets.len());
    for i in 0..offsets.len() {
        if group.len() >= size {
            break;
        }
        let (dx, dz) = offsets[(start + i) % offsets.len()];
        let (dx, dz) = if kind.name() == whale::NAME { (dx * 4, dz * 4) } else { (dx, dz) };
        if let Some(q) = site.column(kind, shift(center, dx, 0, dz), false)
            && safe(q)
        {
            group.push(q)
        }
    }
    (group.len() >= min).then_some((kind, group))
}

pub fn tick(h: &mut dyn ServerHost, level: LevelRef, now: i64) {
    if now % 60 != 0 {
        return;
    }
    let Some(dimension) = level.dimension().id(h).map(|key| key.to_string()) else {
        return;
    };
    let Some(realm) = Realm::from_id(&dimension) else {
        return;
    };
    if level.game_rule(h, "minecraft:spawn_mobs") == Ok(Some(GameRuleValue::Bool(false))) {
        return;
    }
    let time = level.day_time(h).unwrap_or(now).rem_euclid(24000);
    let storm = level.is_raining(h) == Some(true);
    let players: Vec<_> = level
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.is_spectator(h) == Some(false) && p.entity().is_alive(h) == Some(true))
        .filter_map(|p| p.entity().position(h))
        .collect();
    let rates = Rates::read(h, "friendsandfoes");
    for &[x, y, z] in &players {
        let mut rng = Rng::new(hash_pos(now as u64, x as i32, y as i32, z as i32));
        // A mob above its usual rate joins the extra rounds.
        for round in 0..rates.rounds() {
            for _ in 0..2 {
                let angle = rng.range(0., std::f32::consts::TAU) as f64;
                let r = rng.range(29., 47.) as f64;
                let pos = [x + r * angle.cos(), y, z + r * angle.sin()].map(|i| i.floor() as i32);
                if !level.is_loaded(h, pos) {
                    continue;
                }
                if let Some((kind, points)) = plan(
                    &Site {
                        realm,
                        h,
                        level,
                        time,
                        storm,
                    },
                    &players,
                    pos,
                    &mut rng,
                ) {
                    if round >= rates.tries(kind.id, rng.next_u64()) {
                        break;
                    }
                    if kind.name() == "feathered_raptor" {
                        crate::family::wild_nest(h, level, points[0]);
                    }
                    if kind.name() == "glow_bud" && !crate::wildlife::bud::grows(h, points[0], now)
                    {
                        break;
                    }
                    if kind.name() == whale::NAME && !whale::comes(h, points[0], now) {
                        break;
                    }
                    for (i, at) in points.into_iter().enumerate() {
                        let mut data = Compound::from([("NoAI".into(), Tag::Byte(1))]);
                        if kind.flies() || kind.swims() {
                            data.insert("NoGravity".into(), Tag::Byte(1));
                        }
                        if kind.name() == whale::NAME {
                            whale::born(&mut data, i, now);
                        }
                        h.summon(&dimension, kind.id, at, data);
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(name: &str, biome: &str, t: i64, storm: bool) -> Option<(usize, usize)> {
        group(
            Realm::Overworld,
            Kind::from(&format!("friendsandfoes:{name}"))?,
            &format!("minecraft:{biome}"),
            t,
            storm,
        )
    }
    #[test]
    fn dimensions_are_isolated() {
        use Realm::*;
        assert_eq!(Realm::from_id("other:the_end"), None);
        for (realm, biome, species) in [
            (Nether, "basalt_deltas", vec!["springback"]),
            (Nether, "nether_wastes", vec!["springback"]),
            (Nether, "soul_sand_valley", vec!["scorpion"]),
            (Nether, "warped_forest", vec![]),
            (End, "the_end", vec![]),
            (End, "end_highlands", vec!["quiet_one"]),
            (End, "end_midlands", vec!["quiet_one"]),
            (End, "small_end_islands", vec![]),
            (End, "deep_dark", vec![]),
        ] {
            for time in [500, 14000] {
                let found: Vec<_> = SPECIES
                    .into_iter()
                    .filter(|&k| {
                        group(realm, k, &format!("minecraft:{biome}"), time, false).is_some()
                    })
                    .map(|k| k.name())
                    .collect();
                assert_eq!(found, species, "{biome}");
            }
        }
        assert!(!End.terrain("quiet_one", [512, 65, 512], "minecraft:end_stone"));
        assert!(End.terrain("quiet_one", [-1025, 65, 0], "minecraft:end_stone"));
        assert!(!End.terrain("quiet_one", [1500, 65, 0], "minecraft:sculk"));
        assert!(Nether.terrain("scorpion", [0, 66, 0], "minecraft:soul_soil"));
        assert!(!Nether.terrain("scorpion", [0, 129, 0], "minecraft:soul_soil"));
        assert!(Nether.terrain("springback", [0, 32, 0], "minecraft:basalt"));
        assert!(!Nether.terrain("springback", [0, 32, 0], "minecraft:lava"));
    }
    #[test]
    fn only_springbacks_live_in_the_hot_springs() {
        for realm in [Realm::Overworld, Realm::Nether, Realm::End] {
            for k in SPECIES {
                let lives = realm == Realm::Overworld && k.name() == "springback";
                assert_eq!(
                    group(realm, k, HOME, 500, false),
                    lives.then_some((2, 3)),
                    "{}",
                    k.id
                );
            }
        }
    }
    #[test]
    fn neighbouring_habitats_keep_their_time_windows() {
        for (name, biome, t) in [
            ("penguin", "deep_frozen_ocean", 500),
            ("wicked_snowman", "snowy_slopes", 15000),
            ("ptarmigan", "snowy_taiga", 500),
            ("fennec", "eroded_badlands", 12000),
            ("scorpion", "badlands", 16000),
            ("thieving_monkey", "bamboo_jungle", 7000),
            ("feathered_raptor", "jungle", 400),
        ] {
            assert!(check(name, biome, t, false).is_some());
            assert!(check(name, biome, (t + 12000) % 24000, false).is_none());
        }
    }
    #[test]
    fn snowy_groups() {
        assert_eq!(check("penguin", "frozen_ocean", 1000, false), Some((3, 6)));
        assert_eq!(check("penguin", "frozen_ocean", 14000, false), None);
        assert_eq!(
            check("wicked_snowman", "snowy_plains", 14000, false),
            Some((1, 1))
        );
        assert_eq!(
            check("wicked_snowman", "snowy_plains", 14000, true),
            Some((1, 2))
        );
        assert_eq!(check("muskox", "snowy_plains", 1000, false), Some((3, 5)));
    }
    #[test]
    fn separates_twilight() {
        assert_eq!(check("fennec", "desert", 12000, false), Some((2, 2)));
        assert_eq!(check("scorpion", "desert", 12000, false), None);
        assert_eq!(
            check("feathered_raptor", "sparse_jungle", 23800, false),
            Some((2, 3))
        );
    }
}
#[cfg(test)]
#[test]
fn encounters_are_limited_to_their_realm_or_gift_interaction() {
    let biomes = [
        ("penguin", "frozen_ocean"),
        ("wicked_snowman", "snowy_plains"),
        ("candle_bee", "flower_forest"),
        ("seal", "snowy_beach"),
        ("frostbite", "ice_spikes"),
        ("muskox", "snowy_plains"),
        ("ptarmigan", "grove"),
        ("glow_bud", "lush_caves"),
        ("echo_bat", "dripstone_caves"),
        ("quiet_one", "deep_dark"),
        ("springback", "dripstone_caves"),
        ("narwhal", "deep_frozen_ocean"),
        ("jellyfish", "warm_ocean"),
        (whale::NAME, "deep_ocean"),
        ("fennec", "desert"),
        ("scorpion", "desert"),
        ("capybara", "mangrove_swamp"),
        ("thieving_monkey", "jungle"),
        ("feathered_raptor", "sparse_jungle"),
        ("giant_centipede", "dripstone_caves"),
    ];
    let present = Kind::from("friendsandfoes:biting_present").unwrap();
    for realm in [Realm::Overworld, Realm::End, Realm::Nether] {
        for b in biomes.iter().map(|(_, b)| *b).chain(["soul_sand_valley"]) {
            let spawn = group(realm, present, &format!("minecraft:{b}"), 15000, false);
            assert!(spawn.is_none());
        }
    }
    for (name, b) in biomes {
        let k = Kind::from(&format!("friendsandfoes:{name}")).unwrap();
        assert!(
            [300, 6000, 12000, 15000].into_iter().any(|t| group(
                Realm::Overworld,
                k,
                &format!("minecraft:{b}"),
                t,
                false
            )
            .is_some()),
            "{}",
            k.id
        );
    }
}
