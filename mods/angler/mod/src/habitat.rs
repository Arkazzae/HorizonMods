// Fishing samples the bobber. Live fish also need actual habitat and swimming space.
use crate::{
    rng::Rng,
    shoal::{Kind, SPECIES},
    waters,
};
use mod_api::*;
type Pos = [i32; 3];
type Point = [f64; 3];

struct Site<'a> {
    h: &'a dyn ServerHost,
    level: LevelRef,
    night: bool,
    peaceful: bool,
}
impl Site<'_> {
    fn water(&self, p: Pos) -> bool {
        self.level.is_loaded(self.h, p)
            && self.level.block(self.h, p) == self.h.block_key("minecraft:water")
    }
    fn dark(&self, p: Pos) -> bool {
        [LightLayer::Block, LightLayer::Sky]
            .into_iter()
            .all(|l| self.level.brightness(self.h, l, p) == Some(0))
    }
    fn fits(&self, k: Kind, [x, y, z]: Pos) -> bool {
        let r = if k.width > 1. { 1 } else { 0 };
        (-r..=r).all(|dx| {
            (-r..=r).all(|dz| {
                self.water([x + dx, y, z + dz])
                    && self.water([x + dx, y + k.height.ceil() as i32, z + dz])
            })
        })
    }
    fn seafloor(&self, [x, y, z]: Pos) -> bool {
        let Some(block) = self.level.block(self.h, [x, y - 1, z]) else {
            return false;
        };
        !matches!(
            block.id(self.h).to_string().as_str(),
            "minecraft:water" | "minecraft:air" | "minecraft:cave_air" | "minecraft:lava"
        )
    }
    fn valid(&self, k: Kind, p: Pos) -> bool {
        let [x, y, z] = p;
        if !self.fits(k, p) {
            return false;
        }
        let Some(biome) = self.level.biome_at(self.h, p) else {
            return false;
        };
        let cave = k.name() == "blind_fish"
            && self.dark(p)
            && self.level.can_see_sky(self.h, p) == Some(false);
        if waters::habitat(&biome, self.night, cave).is_none_or(|i| waters::species(i).id != k.id) {
            return false;
        }
        match k.name() {
            "greenland_shark" => {
                self.seafloor(p)
                    && [(-12, 0), (12, 0), (0, 12), (0, -12)]
                        .into_iter()
                        .all(|(dx, dz)| self.water([x + dx, 60, z + dz]))
            }
            "wolffish" => {
                self.seafloor(p)
                    && (-2..=2).any(|dx| {
                        (-2..=2).any(|dz| {
                            self.level
                                .block(self.h, [x + dx, y - 1, z + dz])
                                .is_some_and(|b| {
                                    let id = b.id(self.h).to_string();
                                    id == "minecraft:gravel" || id.ends_with("stone")
                                })
                        })
                    })
            }
            "anglerfish" => y < 30 && self.dark(p),
            "glow_fish" => [-6, 0, 6].into_iter().any(|dx| {
                [-6, 0, 6].into_iter().any(|dz| {
                    [-3, 0, 3].into_iter().any(|dy| {
                        self.level
                            .structures_at(self.h, [x + dx, y + dy, z + dz])
                            .is_some_and(|v| {
                                v.iter().any(|s| {
                                    s.structure.starts_with("minecraft:shipwreck")
                                        && (s.in_box || s.in_piece)
                                })
                            })
                    })
                })
            }),
            "blind_fish" => cave,
            _ => false,
        }
    }
    fn plan(&self, players: &[Point], center: Pos, rng: &mut Rng) -> Option<(Kind, Vec<Point>)> {
        let [x, y, z] = center;
        if !self.level.is_loaded(self.h, center) {
            return None;
        }
        let biome = self.level.biome_at(self.h, center)?;
        let cave = y < 63 && self.level.can_see_sky(self.h, center) == Some(false);
        let id = waters::habitat(&biome, self.night, cave)?;
        let k = SPECIES[id - waters::BASE];
        if self.peaceful && !k.peaceful {
            return None;
        }
        let (lo, hi, stride, min, max) = match k.name() {
            "greenland_shark" => (12, 60, 1, 1, 1),
            "wolffish" => (12, 60, 1, 1, 2),
            "anglerfish" => (12, 29, 1, 1, 1),
            "glow_fish" => (26, 61, 5, 5, 9),
            "blind_fish" => (y - 15, y + 16, 1, 2, 4),
            _ => return None,
        };
        let y = (lo..=hi)
            .rev()
            .step_by(stride)
            .find(|&y| self.valid(k, [x, y, z]))?;
        let at = |[x, y, z]: Pos| [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
        let first = at([x, y, z]);
        let safe = |q: Point| {
            players
                .iter()
                .all(|p| (p[0] - q[0]).hypot(p[2] - q[2]) > 24.)
        };
        if !safe(first) {
            return None;
        }
        let mut count = 0;
        for e in self
            .level
            .entities_in(self.h, first.map(|v| v - 48.), first.map(|v| v + 48.))?
        {
            let key = e.kind(self.h)?.id(self.h).to_string();
            if key == k.id {
                return None;
            }
            if key.starts_with("angler:") {
                count += 1;
            }
        }
        let size = min + rng.below(max - min + 1);
        if count + size > 15 {
            return None;
        }
        let mut group = vec![first];
        for (dx, dz) in [
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
            (2, 2),
            (-2, -2),
            (-2, 2),
            (2, -2),
            (3, 1),
            (-3, -1),
        ] {
            if group.len() >= size {
                break;
            }
            if let Some(q) = [0, -1, 1, -2, 2]
                .into_iter()
                .map(|dy| [x + dx, y + dy, z + dz])
                .find(|&q| {
                    safe(at(q))
                        && if k.name() == "glow_fish" {
                            self.fits(k, q)
                                && self.level.biome_at(self.h, q).as_deref()
                                    == Some("minecraft:lukewarm_ocean")
                        } else {
                            self.valid(k, q)
                        }
                })
            {
                group.push(at(q))
            }
        }
        (group.len() >= min).then_some((k, group))
    }
}
pub fn spawn(h: &mut dyn ServerHost, level: LevelRef, now: i64) {
    if level
        .dimension()
        .id(h)
        .is_none_or(|d| d.to_string() != "minecraft:overworld")
        || level.game_rule(h, "minecraft:spawn_mobs") == Ok(Some(GameRuleValue::Bool(false)))
    {
        return;
    }
    let players: Vec<_> = level
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.is_spectator(h) == Some(false) && p.entity().is_alive(h) == Some(true))
        .filter_map(|p| p.entity().position(h))
        .collect();
    let night = (13000..23000).contains(&level.day_time(h).unwrap_or(now).rem_euclid(24000));
    let peaceful = level.difficulty(h) == Some("peaceful");
    let rates = crate::mob_rates::Rates::read(h, "angler");
    for &[x, y, z] in &players {
        let mut rng = Rng::at(now as u64, x as i32, y as i32, z as i32);
        // A fish above its usual rate joins the extra rounds.
        for round in 0..rates.rounds() {
            for _ in 0..2 {
                let angle = rng.range(0., std::f32::consts::TAU) as f64;
                let r = rng.range(29., 47.) as f64;
                let center =
                    [x + r * angle.cos(), y, z + r * angle.sin()].map(|v| v.floor() as i32);
                let site = Site {
                    h,
                    level,
                    night,
                    peaceful,
                };
                if let Some((kind, group)) = site.plan(&players, center, &mut rng) {
                    if round >= rates.tries(kind.id, rng.next_u64()) {
                        break;
                    }
                    for point in group {
                        h.summon(
                            "minecraft:overworld",
                            kind.id,
                            point,
                            Compound::from([
                                ("NoAI".into(), Tag::Byte(1)),
                                ("NoGravity".into(), Tag::Byte(1)),
                            ]),
                        );
                    }
                    break;
                }
            }
        }
    }
}
