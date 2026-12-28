// Live fish and rod catches use the same item. Only the rod writes the album.
use crate::{habitat, mob_models, models, rng::Rng, server_activity::fallen};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub mod encounters;

type Point = [f64; 3];
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub id: &'static str,
    pub width: f64,
    pub height: f64,
    pub damage: f32,
    pub peaceful: bool,
}
include!("kinds.rs");
impl Kind {
    pub fn from(id: &str) -> Option<Self> {
        SPECIES.into_iter().find(|k| k.id == id)
    }
    pub fn name(self) -> &'static str {
        self.id.split_once(':').unwrap().1
    }
    fn model(self) -> &'static models::Model {
        models::MODELS
            .into_iter()
            .find(|m| m.id == self.name())
            .unwrap()
    }
}
#[derive(Clone, Copy, Default)]
struct Brain {
    home: Option<Point>,
    activity: encounters::Activity,
    destination: Point,
    turn: i64,
    cooldown: i64,
    finish: Option<i64>,
    bite: Option<(u32, i64)>,
}
static ACTIVE: Mutex<BTreeMap<u32, (Kind, Brain)>> = Mutex::new(BTreeMap::new());
pub fn join(id: u32, key: &str) {
    if let Some(kind) = Kind::from(key) {
        ACTIVE.lock().unwrap().insert(id, (kind, Brain::default()));
    }
}
pub fn leave(id: u32) {
    ACTIVE.lock().unwrap().remove(&id);
}
pub fn reset() {
    ACTIVE.lock().unwrap().clear();
}
pub fn drops(h: &mut dyn ServerHost, ev: &mut LivingDropsEvent<'_>) {
    let Some(k) = Kind::from(ev.kind) else { return };
    ev.drops.clear();
    if let Some(at) = h.entity(ev.entity).and_then(|e| e.position(h))
        && let Some(key) = h.item_key(&Identifier::parse(k.id).unwrap())
        && let Some(item) = ItemStack::new(key, 1)
    {
        ev.drops.push(ItemDrop::new(item, at, [0., 0.15, 0.], 10));
    }
}
fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
fn swim(
    h: &mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    pos: Point,
    to: Point,
    speed: f64,
) -> bool {
    let d = distance(pos, to).max(0.1);
    let old = e.velocity(h).unwrap_or_default();
    let v: Point = std::array::from_fn(|i| {
        old[i].clamp(-speed, speed) * 0.45 + (to[i] - pos[i]) * speed * 0.55 / d
    });
    let ahead = std::array::from_fn(|i| (pos[i] + 7. * v[i]).floor() as i32);
    if !l.is_loaded(h, ahead) || l.block(h, ahead) != h.block_key("minecraft:water") {
        return false;
    }
    e.set_rotation(h, (-v[0]).atan2(v[2]).to_degrees() as f32, 0.);
    e.set_velocity(h, v);
    true
}
impl Brain {
    fn step(
        &mut self,
        h: &mut dyn ServerHost,
        l: LevelRef,
        now: i64,
        e: EntityRef,
        k: Kind,
        players: &[(EntityRef, Point)],
    ) -> Option<()> {
        let pos = e.position(h)?;
        let mut rng = Rng::new(now as u64 ^ (e.id() as u64).rotate_left(29));
        let wet = e.is_in_water(h)?;
        if self.finish.is_some_and(|end| now >= end) {
            self.finish = None;
            let _ = mob_models::look(h, e, |look| look.clip.clear());
        }
        if self.home.is_none() {
            let mob = h.mob(e)?;
            mob.set_no_ai(h, true);
            // Horizon freezes fluid movement on a NoAI mob unless navigation ticks stay on.
            mob.set_navigation_ticks(h, true);
            let skin = k.model().skins[encounters::variant(h, e, k)];
            let _ = mob_models::look(h, e, |look| look.skin = skin.to_owned());
            self.home = Some(pos);
            self.activity = encounters::Activity::load(h, e, k, now);
        }
        e.set_no_gravity(h, wet);
        if !wet {
            self.bite = None;
            return None;
        }
        if self.special(h, l, now, e, k, pos) {
            self.bite = None;
            return Some(());
        }
        let reach = 1.25 + k.width * 0.5;
        if let Some((id, due)) = self.bite {
            if now < due {
                return None;
            }
            self.bite = None;
            if let Some(&(target, at)) = players.iter().find(|(t, _)| t.id() == id)
                && distance(pos, at) <= reach + 0.35
                && LivingRef::new(e).has_line_of_sight(h, target) == Some(true)
            {
                target.hurt(h, "minecraft:mob_attack", k.damage, Some(e), Some(e));
            }
        }
        if !k.peaceful
            && let Some((target, at, d)) = players
                .iter()
                .map(|&(t, at)| (t, at, distance(pos, at)))
                .filter(|(_, _, d)| *d < 16.)
                .min_by(|a, b| a.2.total_cmp(&b.2))
            && LivingRef::new(e).has_line_of_sight(h, target) == Some(true)
        {
            if d > reach {
                swim(h, l, e, pos, at, 0.21);
            } else if now >= self.cooldown {
                let m = k.model();
                let delay = (m.clips[m.clip("attack")?].seconds * 10.).round() as i64;
                self.bite = Some((target.id(), now + delay));
                self.cooldown = now + 30;
                self.finish = Some(now + delay * 2);
                let _ = mob_models::look(h, e, |look| {
                    look.clip = "attack".into();
                    look.since = now;
                });
            }
            return Some(());
        }
        if now >= self.turn || distance(pos, self.destination) < 0.6 {
            let home = self.home?;
            self.destination = std::array::from_fn(|i| {
                home[i]
                    + if i == 1 {
                        rng.range(-1., 1.8)
                    } else {
                        rng.range(-5., 5.)
                    } as f64
            });
            self.turn = now + 25 + rng.below(40) as i64;
        }
        if !swim(h, l, e, pos, self.destination, 0.1) {
            self.turn = now;
        }
        Some(())
    }
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    if now.rem_euclid(60) == 21 {
        habitat::spawn(h, l, now);
    }
    // Host callbacks may synchronously remove a fish.
    let jobs: Vec<_> = ACTIVE
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, (_, b))| {
            b.home.is_none()
                || b.bite.is_some_and(|(_, due)| now == due)
                || (now + i64::from(**id)) % 5 == 0
        })
        .map(|(&id, &pair)| (id, pair))
        .collect();
    if jobs.is_empty() {
        return;
    }
    let peaceful = l.difficulty(h) == Some("peaceful");
    let players: Vec<_> = l
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let e = p.entity();
            if p.is_creative(h)? || p.is_spectator(h)? || !e.is_alive(h)? || !e.is_in_water(h)? {
                return None;
            }
            // Lifeline shields the downed. A fish at their side would only miss the rescuer.
            if fallen(h, p.uuid()) {
                return None;
            }
            Some((e, e.position(h)?))
        })
        .collect();
    for (id, (kind, mut brain)) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        if peaceful && !kind.peaceful {
            e.discard(h);
            continue;
        }
        brain.step(h, l, now, e, kind, &players);
        if let Some((_, b)) = ACTIVE.lock().unwrap().get_mut(&id) {
            *b = brain
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_creature_has_a_complete_mesh_and_clips() {
        let mut names = std::collections::BTreeSet::new();
        for model in crate::models::all() {
            assert!(!model.skins.is_empty(), "{}", model.id);
            assert!(names.insert(model.id));
            assert_eq!(model.mesh().len(), model.quads as usize, "{}", model.id);
            assert!(model.clip("idle").is_some());
            let path = std::path::Path::new("assets/angler");
            for clip in model.clips {
                assert!(
                    path.join(format!(
                        "neoforge/animations/entity/{}/{}.json",
                        model.id, clip.name
                    ))
                    .exists()
                );
            }
            for (skin, _) in model.skins.iter().enumerate() {
                for glow in [false, true] {
                    if if glow {
                        model.glow_atlas.is_some()
                    } else {
                        model.paints.iter().any(|p| p.tile.is_some())
                    } {
                        let file = path.join(format!("textures/{}.png", model.texture(skin, glow)));
                        assert!(file.exists(), "{}", file.display());
                    }
                }
            }
        }
        assert_eq!(names.len(), SPECIES.len());
        for (i, k) in SPECIES.into_iter().enumerate() {
            assert_eq!(k.id, crate::waters::species(i + crate::waters::BASE).id);
            assert!(names.contains(k.name()));
            assert!(k.peaceful || k.model().clip("attack").is_some());
        }
    }
}
