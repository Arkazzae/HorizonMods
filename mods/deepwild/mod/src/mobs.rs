//! What the mobs of the caves share.
use crate::{Pos, meals, mob_models, mob_rates::Rates, storm};
use mod_api::*;
use std::borrow::Borrow;

pub type Point = [f64; 3];

pub struct Player {
    pub who: PlayerRef,
    pub entity: EntityRef,
    pub pos: Point,
    /// Whether a mob may hunt them.
    pub prey: bool,
    /// Whether they sneak, or walk as if they did.
    pub quiet: bool,
}

pub fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

pub fn players(h: &mut dyn ServerHost, l: LevelRef) -> Vec<Player> {
    let peaceful = l.difficulty(h) == Some("peaceful");
    let mut players = Vec::new();
    for who in l.online_players(h).unwrap_or_default() {
        let entity = who.entity();
        let gone = who.is_spectator(h) != Some(false) || entity.is_alive(h) != Some(true);
        let (false, Some(pos), Some(creative)) = (gone, entity.position(h), who.is_creative(h))
        else {
            continue;
        };
        let prey = !peaceful && !creative && !crate::server_activity::fallen(h, who.uuid());
        let quiet = entity.is_crouching(h) == Some(true)
            || who.has_item_cooldown(h, meals::QUIET) == Some(true);
        players.push(Player {
            who,
            entity,
            pos,
            prey,
            quiet,
        });
    }
    players
}

/// Dice for a mob: different for every one and every step, and the same on a second look.
pub fn mix(e: EntityRef, now: i64) -> u32 {
    (now as u32 ^ e.id().rotate_left(11)).wrapping_mul(0x9E37_79B9).rotate_left(9)
}

/// Starts a clip. An empty name leaves the choice to the model.
pub fn animate(h: &mut dyn ServerHost, e: EntityRef, clip: &str, now: i64) {
    let _ = mob_models::look(h, e, |look| {
        if look.clip != clip || clip == "grab" {
            look.clip = clip.into();
            look.since = now;
        }
    });
}

pub fn face(h: &mut dyn ServerHost, e: EntityRef, pos: Point, to: Point) {
    let yaw = (pos[0] - to[0]).atan2(to[2] - pos[2]).to_degrees() as f32;
    e.set_rotation(h, yaw, 0.);
    let _ = e.set_body_yaw(h, yaw);
}

pub fn effect(h: &mut dyn ServerHost, e: EntityRef, id: &str, ticks: i32) {
    if let Some(key) = h.effect_key(id) {
        let effect = ActiveEffect::new(key, ticks, 0, false, true, true);
        LivingRef::new(e).add_effect(h, &effect);
    }
}

/// Whether the target holds a shield towards a mob.
pub fn shielded(h: &dyn ServerHost, mob: EntityRef, target: EntityRef) -> bool {
    if LivingRef::new(target).is_blocking(h) != Some(true) {
        return false;
    }
    let (Some(a), Some(b), Some(look)) =
        (mob.position(h), target.position(h), target.view_vector(h))
    else {
        return false;
    };
    (a[0] - b[0]) * look[0] + (a[2] - b[2]) * look[2] > 0.
}

pub fn stack(h: &dyn ServerHost, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?, count)
}

/// The number that a tag with this beginning keeps for a mob, or 0.
pub fn read(tags: &[String], key: &str) -> i64 {
    tags.iter().find_map(|tag| tag.strip_prefix(key)?.parse().ok()).unwrap_or(0)
}
/// Keeps a number in a tag, or takes the tag away for 0.
pub fn write(h: &mut dyn ServerHost, e: EntityRef, key: &str, n: i64) {
    for tag in e.tags(h).unwrap_or_default().iter().filter(|tag| tag.starts_with(key)) {
        e.remove_tag(h, tag);
    }
    if n > 0 {
        e.add_tag(h, &format!("{key}{n}"));
    }
}

/// Uses up shears.
pub fn wear(h: &mut dyn ServerHost, who: PlayerRef, hand: Hand) {
    let living = LivingRef::new(who.entity());
    if who.is_creative(h) == Some(false)
        && let Some(level) = who.entity().level(h)
        && let Some(stack) = living.hand_item(h, hand)
        && let Ok(next) = stack.hurt_and_break(h, level, 1, Some(who))
    {
        let _ = living.set_hand_item(h, hand, next);
    }
}

pub fn free(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> bool {
    matches!(
        name(h, l, pos).as_deref(),
        Some("minecraft:air" | "minecraft:cave_air")
    )
}
pub fn name(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> Option<String> {
    Some(l.block(h, pos)?.id(h).to_string())
}

/// Where a kind of mob lives.
pub enum Home {
    Biome(&'static str),
    /// Around a passage of the Storm Caves, which have no biome of their own.
    StormCaves,
}

/// How a kind of mob settles at its home.
pub struct Settler {
    pub id: &'static str,
    pub home: Home,
    /// Width and height.
    pub size: [f64; 2],
    /// So many of them live within this distance.
    pub apart: f64,
    pub most: usize,
    /// How far above the players it settles.
    pub above: i32,
}

/// Looks for a place at its home around the players but out of their sight, never loading a chunk.
/// `seat` says where in the open part of a column, from its floor to its ceiling, the mob belongs.
pub fn settle(
    h: &mut dyn ServerHost,
    l: LevelRef,
    now: i64,
    players: &[impl Borrow<Player>],
    settler: &Settler,
    seat: impl Fn(&dyn ServerHost, Pos, i32) -> Option<Point>,
) {
    if !may_settle(h, l) {
        return;
    }
    let Some(dimension) = l.dimension().id(h).map(|id| id.to_string()) else { return };
    let tries = Rates::read(h, "deepwild").tries(settler.id, now);
    for round in 0..i32::from(tries) {
        if let Some(at) = find(h, l, now, players, settler, &seat, round) {
            h.summon(&dimension, settler.id, at, Compound::new());
        }
    }
}
/// Whether the world lets mobs appear by themselves.
pub fn may_settle(h: &dyn ServerHost, l: LevelRef) -> bool {
    l.game_rule(h, "minecraft:spawn_mobs") != Ok(Some(GameRuleValue::Bool(false)))
}

/// The blocks a body reaches into. Fluids are no obstacle to it, so lava beside a wide one has to be looked for.
fn cells(body: [f64; 6]) -> impl Iterator<Item = Pos> {
    let [x, y, z] = [0, 1, 2].map(|i| body[i].floor() as i32..=body[i + 3].floor() as i32);
    x.flat_map(move |i| {
        let z = z.clone();
        y.clone().flat_map(move |j| z.clone().map(move |k| [i, j, k]))
    })
}

/// One round of looking for a place, without putting anything there. See [`settle`].
pub fn find(
    h: &dyn ServerHost,
    l: LevelRef,
    now: i64,
    players: &[impl Borrow<Player>],
    settler: &Settler,
    seat: &impl Fn(&dyn ServerHost, Pos, i32) -> Option<Point>,
    round: i32,
) -> Option<Point> {
    for player in players.iter().map(Borrow::borrow) {
        let [cx, cy, cz] = player.pos;
        for i in round * 10..round * 10 + 10 {
            // The golden angle spreads the probes evenly, others every time.
            let angle =
                ((now / 20) as f64 + f64::from(player.entity.id()) + f64::from(i) * 7.) * 2.399963;
            let away = 25. + f64::from(i % 5) * 4.;
            let [x, z] =
                [cx + angle.cos() * away, cz + angle.sin() * away].map(|n| n.floor() as i32);
            let base = cy.floor() as i32;
            if !l.is_loaded(h, [x, base, z]) {
                continue;
            }
            let is_home = match settler.home {
                Home::Biome(id) => l.biome_at(h, [x, base, z]).as_deref() == Some(id),
                Home::StormCaves => storm::runs_under(h, l, [x, base, z]),
            };
            if !is_home {
                continue;
            }
            let mut floor = None;
            for y in base - 12..=base + settler.above {
                if free(h, l, [x, y, z]) {
                    floor = floor.or(Some(y));
                    continue;
                }
                let Some(open) = floor.take() else { continue };
                let Some(at) = seat(h, [x, open, z], y) else {
                    continue;
                };
                let crowded = |range: f64, kind: Option<&str>, most: usize| {
                    let near = l.entities_in(h, at.map(|n| n - range), at.map(|n| n + range));
                    // What carries the drawing of a scolopendra is no body.
                    let own = |e: &&EntityRef| {
                        e.kind(h).is_some_and(|k| match kind {
                            Some(id) => k.id(h) == id,
                            None => k.id(h) != crate::scolopendra::BODY,
                        })
                    };
                    near.is_none_or(|near| near.iter().filter(own).count() >= most)
                };
                let [half, high] = [settler.size[0] / 2., settler.size[1] - 0.001];
                let body = [
                    at[0] - half,
                    at[1] + 0.001,
                    at[2] - half,
                    at[0] + half,
                    at[1] + high,
                    at[2] + half,
                ];
                if l.has_collisions(h, body) != Some(false)
                    || cells(body).any(|at| name(h, l, at).as_deref() == Some("minecraft:lava"))
                    || players.iter().any(|p| distance(p.borrow().pos, at) < 22.)
                    || crowded(settler.apart, Some(settler.id), settler.most)
                    || crowded(1.5, None, 1)
                {
                    continue;
                }
                return Some(at);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_body_reaches_into_the_blocks_beside_it() {
        let body = |half: f64| [0.5 - half, -40.999, 0.5 - half, 0.5 + half, -39.001, 0.5 + half];
        assert_eq!(cells(body(0.45)).collect::<Vec<_>>(), [[0, -41, 0], [0, -40, 0]]);
        let wide: Vec<_> = cells(body(0.6)).collect();
        assert_eq!(wide.len(), 18);
        assert!(wide.contains(&[0, -41, 1]) && wide.contains(&[-1, -40, -1]));
    }
}
