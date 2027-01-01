//! An ambush predator of the ice caves. A normal spawn hangs from an ice
//! ceiling. Eggs placed on the floor start the encounter on foot.
use crate::{Pos, achievements::earn, mob_models, mob_rates::Rates};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:icicle_lurker";
const HEIGHT: f64 = 1.55;
const SHELL: &str = "deepwild_shell_";
type Point = [f64; 3];

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Action {
    #[default]
    Start,
    Hang,
    Fall {
        cracked: bool,
    },
    Hunt,
    Strike {
        target: u32,
        at: i64,
    },
    Recover(i64),
    Regrow(i64),
}
static ACTIVE: Mutex<BTreeMap<u32, Action>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        ACTIVE.lock().unwrap().insert(id, Action::Start);
    }
}
pub fn leave(id: u32) {
    ACTIVE.lock().unwrap().remove(&id);
}
pub fn clear() {
    ACTIVE.lock().unwrap().clear();
}

fn block(h: &dyn ServerHost, l: LevelRef, p: Pos) -> Option<String> {
    Some(l.block(h, p)?.id(h).to_string())
}
fn ceiling_skin(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:ice" | "minecraft:packed_ice" | "deepwild:ice_crystal_lamp" => Some("packed"),
        "minecraft:blue_ice" => Some("blue"),
        crate::ICE => Some("echo"),
        _ => None,
    }
}
fn anchor(id: &str) -> bool {
    ceiling_skin(id).is_some()
}
fn dist(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2]).hypot(a[1] - b[1])
}
fn fits(h: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> bool {
    l.has_collisions(
        h,
        [
            x - 0.675,
            y,
            z - 0.675,
            x + 0.675,
            y + HEIGHT - 0.001,
            z + 0.675,
        ],
    ) == Some(false)
}

fn spawn(
    h: &mut dyn ServerHost,
    l: LevelRef,
    now: i64,
    players: &[(EntityRef, Point, bool)],
    round: i32,
) {
    if l.dimension()
        .id(h)
        .is_none_or(|id| id.to_string() != "minecraft:overworld")
        || l.game_rule(h, "minecraft:spawn_mobs") == Ok(Some(GameRuleValue::Bool(false)))
    {
        return;
    }
    for &(entity, center, _) in players {
        let [cx, cy, cz] = center;
        // A rotating set of probes across the cavern, never loading a chunk.
        for i in round * 10..round * 10 + 10 {
            let angle = ((now / 60) as f64 + f64::from(entity.id()) + i as f64 * 7.) * 2.399963;
            let radius = 26. + f64::from(i % 5) * 3.;
            let x = (cx + angle.cos() * radius).floor() as i32;
            let z = (cz + angle.sin() * radius).floor() as i32;
            let base = cy.floor() as i32;
            if !l.is_loaded(h, [x, base, z])
                || !l.is_loaded(h, [x - 1, base, z - 1])
                || !l.is_loaded(h, [x + 1, base, z + 1])
            {
                continue;
            }
            let mut gap = 0;
            for y in base - 6..=base + 12 {
                let Some(id) = block(h, l, [x, y, z]) else {
                    break;
                };
                if matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air") {
                    gap += 1;
                    continue;
                }
                let space = std::mem::take(&mut gap);
                if space < 4
                    || !anchor(&id)
                    || l.biome_at(h, [x, y - 1, z]).as_deref() != Some(crate::freeze::BIOME)
                {
                    continue;
                }
                let at = [x as f64 + 0.5, y as f64 - HEIGHT, z as f64 + 0.5];
                if players.iter().any(|(_, p, _)| dist(*p, at) < 24.) || !fits(h, l, at) {
                    continue;
                }
                let Some(near) = l.entities_in(h, at.map(|n| n - 40.), at.map(|n| n + 40.)) else {
                    continue;
                };
                if near
                    .iter()
                    .any(|e| e.kind(h).is_some_and(|k| k.id(h).to_string() == ID))
                {
                    continue;
                }
                let data = Compound::from([
                    ("NoAI".into(), Tag::Byte(1)),
                    ("NoGravity".into(), Tag::Byte(1)),
                ]);
                h.summon("minecraft:overworld", ID, at, data);
                return;
            }
        }
    }
}

// The saved look owns the shell. Only a new or legacy lurker needs a color.
fn initialize_skin(look: &mut mob_models::Look, ceiling: Option<&str>) {
    if !matches!(look.skin.as_str(), "packed" | "blue" | "echo") {
        look.skin = ceiling.unwrap_or("packed").into();
    }
}

/// `whole` is false while the shell grows back: the crystals on it are gone.
fn pose(look: &mut mob_models::Look, clip: &str, whole: bool, now: i64) {
    let hidden = clip == "hide";
    look.still = hidden.then_some(0.);
    // The eyes and the crystals are optional and show by default. Neither may show under a roof.
    look.wears = match (hidden, whole) {
        (true, _) => Some(vec![]),
        (false, false) => Some(vec!["eyes".into()]),
        (false, true) => None,
    };
    if look.clip != clip {
        look.clip = clip.into();
        look.since = now;
    }
}

fn animate(h: &mut dyn ServerHost, e: EntityRef, clip: &str, now: i64) {
    let _ = mob_models::look(h, e, |look| pose(look, clip, true, now));
}
fn ice(h: &dyn ServerHost, count: u32) -> Option<ItemStack> {
    ItemStack::new(
        h.item_key(&Identifier::parse("minecraft:ice").ok()?)?,
        count,
    )
}
pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    if let Some(pos) = h.entity(event.entity).and_then(|e| e.position(h))
        && let Some(stack) = ice(h, 1)
    {
        event
            .drops
            .push(ItemDrop::new(stack, pos, [0., 0.15, 0.], 10));
    }
}
pub fn is_around() -> bool {
    !ACTIVE.lock().unwrap().is_empty()
}
pub fn impact(h: &mut dyn ServerHost, event: &ProjectileImpactEvent<'_>) {
    if event.kind != "minecraft:snowball" || event.entity_kind != ID {
        return;
    }
    let Some(e) = event.entity.and_then(|id| h.entity(id)) else {
        return;
    };
    {
        let mut active = ACTIVE.lock().unwrap();
        let Some(state @ Action::Hang) = active.get_mut(&e.id()) else {
            return;
        };
        *state = Action::Fall { cracked: true };
    }
    e.set_no_gravity(h, false);
    e.set_velocity(h, [0., -0.42, 0.]);
    let now = e.level(h).and_then(|l| l.game_time(h)).unwrap_or_default();
    animate(h, e, "reveal", now);
    let thrower = h
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == event.owner);
    if let Some(p) = thrower {
        earn(h, p, "deepwild:lurker");
    }
}

fn below(at: Point, p: Point) -> bool {
    (0.0..=7.0).contains(&(at[1] - p[1])) && (at[0] - p[0]).hypot(at[2] - p[2]) < 1.85
}

fn step(
    h: &mut dyn ServerHost,
    l: LevelRef,
    e: EntityRef,
    now: i64,
    state: Action,
    players: &[(EntityRef, Point, bool)],
) -> Option<Action> {
    use Action::*;
    let at = e.position(h)?;
    let [x, y, z] = at.map(|n| n.floor() as i32);
    let roof = [x, (at[1] + HEIGHT + 0.05).floor() as i32, z];
    let mob = h.mob(e)?;
    let visible = |p| LivingRef::new(e).has_line_of_sight(h, p) == Some(true);
    let prey: Vec<_> = players
        .iter()
        .copied()
        .filter(|&(p, q, combat)| combat && dist(at, q) < 12. && visible(p))
        .collect();
    Some(match state {
        Start => {
            mob.set_no_ai(h, true);
            mob.set_navigation_ticks(h, true);
            let deadline = e
                .tags(h)?
                .iter()
                .find_map(|s| s.strip_prefix(SHELL)?.parse::<i64>().ok());
            let ceiling = block(h, l, roof).as_deref().and_then(ceiling_skin);
            let hanging = ceiling.is_some() && deadline.is_none();
            e.set_no_gravity(h, hanging);
            let _ = mob_models::look(h, e, |look| {
                initialize_skin(look, ceiling);
                let clip = if hanging { "hide" } else { "" };
                pose(look, clip, deadline.is_none(), now);
            });
            if hanging {
                Hang
            } else {
                deadline.map(Regrow).unwrap_or(Hunt)
            }
        }
        Hang => {
            e.set_velocity(h, [0.; 3]);
            if (now / 5 + i64::from(e.id())).rem_euclid(12) == 0 {
                e.play_sound(h, "deepwild:entity.icicle_lurker.drip", 0.7, 1.);
            }
            if !block(h, l, roof).as_deref().is_some_and(anchor)
                || prey
                    .into_iter()
                    .any(|(p, q, _)| below(at, q) && p.is_shift_key_down(h) != Some(true))
            {
                e.set_no_gravity(h, false);
                animate(h, e, "reveal", now);
                Fall { cracked: false }
            } else {
                state
            }
        }
        Fall { cracked } => {
            // A snowball also pushes. It has to fall straight to hit the dripstone below.
            if cracked && let Some([_, down, _]) = e.velocity(h) {
                e.set_velocity(h, [0., down, 0.]);
            }
            if cracked
                && [y, y - 1].iter().any(|&v| {
                    block(h, l, [x, v, z]).as_deref() == Some("minecraft:pointed_dripstone")
                })
            {
                let until = now + 600;
                e.add_tag(h, &format!("{SHELL}{until}"));
                if let Some(stack) = ice(h, 2 + e.id() % 2) {
                    let _ = l.spawn_item(h, at[0], at[1] + 0.25, at[2], stack, 5);
                }
                e.set_velocity(h, [0.25, 0.45, 0.25]);
                let _ = mob_models::look(h, e, |look| pose(look, "", false, now));
                Regrow(until)
            } else if e.on_ground(h) == Some(true) || e.is_in_water(h) == Some(true) {
                e.play_sound(h, "deepwild:entity.icicle_lurker.land", 1., 1.);
                animate(h, e, "land", now);
                Recover(now + 5)
            } else {
                state
            }
        }
        Regrow(until) => {
            if now >= until && l.brightness(h, LightLayer::Block, [x, y, z]) == Some(0) {
                for v in y + 2..=y + 7 {
                    let id = block(h, l, [x, v, z])?;
                    if matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air") {
                        continue;
                    }
                    let next = [at[0], v as f64 - HEIGHT, at[2]];
                    if anchor(&id) && fits(h, l, next) && e.teleport_to(h, next, None) {
                        mob.stop(h);
                        e.remove_tag(h, &format!("{SHELL}{until}"));
                        e.set_no_gravity(h, true);
                        animate(h, e, "hide", now);
                        return Some(Hang);
                    }
                    break;
                }
            }
            if now % 20 == 0
                && let Some((_, p, _)) = prey.into_iter().next()
            {
                mob.move_to(h, [2. * at[0] - p[0], at[1], 2. * at[2] - p[2]], 1.);
            }
            state
        }
        Strike { target, at: due } if now >= due => {
            if let Some((p, _, _)) = prey
                .into_iter()
                .find(|(p, q, _)| p.id() == target && dist(at, *q) < 2.3)
            {
                e.play_sound(h, "deepwild:entity.icicle_lurker.stab", 1., 1.);
                if p.hurt(h, "minecraft:mob_attack", 8., Some(e), Some(e)) == Some(true) {
                    p.set_ticks_frozen(h, 165);
                    if let Some(slow) = h.effect_key("minecraft:slowness") {
                        LivingRef::new(p)
                            .add_effect(h, &ActiveEffect::new(slow, 60, 0, false, true, true));
                    }
                }
            }
            Recover(now + 14)
        }
        Recover(until) if now >= until => {
            animate(h, e, "", now);
            Hunt
        }
        Hunt => {
            let Some((p, q, _)) = prey
                .into_iter()
                .min_by(|a, b| dist(at, a.1).total_cmp(&dist(at, b.1)))
            else {
                mob.stop(h);
                return Some(Hunt);
            };
            let yaw = (at[0] - q[0]).atan2(q[2] - at[2]).to_degrees() as f32;
            e.set_rotation(h, yaw, 0.);
            let _ = e.set_body_yaw(h, yaw);
            if dist(at, q) < 2.1 {
                mob.stop(h);
                animate(h, e, "attack", now);
                Strike {
                    target: p.id(),
                    at: now + 11,
                }
            } else {
                if now % 10 == 0 {
                    mob.move_to(h, q, 1.);
                }
                Hunt
            }
        }
        _ => state,
    })
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let peaceful = l.difficulty(h) == Some("peaceful");
    let sample = !peaceful && now % 60 == 0;
    let jobs: Vec<_> = ACTIVE
        .lock()
        .unwrap()
        .iter()
        .filter(|(_, s)| {
            matches!(
                s,
                Action::Start | Action::Fall { .. } | Action::Strike { .. }
            ) || now % 5 == 0
        })
        .map(|(&id, &s)| (id, s))
        .collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let players: Vec<_> = l
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let e = p.entity();
            if p.is_spectator(h)? || !e.is_alive(h)? {
                return None;
            }
            let prey = !p.is_creative(h)? && !crate::server_activity::fallen(h, p.uuid());
            Some((e, e.position(h)?, prey))
        })
        .collect();
    if sample {
        let tries = Rates::read(h, "deepwild").tries(ID, now);
        for round in 0..i32::from(tries) {
            spawn(h, l, now, &players, round);
        }
    }
    // No lock spans a host call. Damage and removal can re-enter hooks.
    for (id, state) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        if peaceful {
            e.discard(h);
            continue;
        }
        if let Some(next) = step(h, l, e, now, state, &players)
            && let Some(s) = ACTIVE.lock().unwrap().get_mut(&id)
            && *s == state
        {
            *s = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ice_supports_an_ambush() {
        assert!(anchor(crate::ICE));
        assert!(anchor("minecraft:packed_ice"));
        assert!(!anchor("minecraft:stone"));
        assert!(!anchor("minecraft:air"));
    }
    #[test]
    fn three_shells_match_the_initial_ceiling() {
        let model = crate::models::MODELS[0];
        assert_eq!(model.skins, ["packed", "blue", "echo"]);
        for (block, skin) in [
            ("minecraft:ice", "packed"),
            ("minecraft:packed_ice", "packed"),
            ("deepwild:ice_crystal_lamp", "packed"),
            ("minecraft:blue_ice", "blue"),
            (crate::ICE, "echo"),
        ] {
            let mut look = mob_models::Look::default();
            initialize_skin(&mut look, ceiling_skin(block));
            assert_eq!(look.skin, skin);
            assert!(model.skin(skin).is_some());
        }
        let mut look = mob_models::Look::default();
        initialize_skin(&mut look, None);
        assert_eq!(look.skin, "packed");
    }

    #[test]
    fn the_shell_keeps_its_colour_during_an_ambush() {
        let model = crate::models::MODELS[0];
        let shown = |look: &mob_models::Look, bone: &str| {
            let bits = look.wears.as_ref().map_or(model.default_options(), |wears| {
                wears.iter().filter_map(|w| model.option(w)).sum()
            });
            model.shown(bits)[model.bone(bone).unwrap()]
        };
        for &skin in model.skins {
            let mut look = mob_models::Look::default();
            initialize_skin(&mut look, Some(skin));
            for clip in ["hide", "reveal", "land", "", "attack", "hide"] {
                pose(&mut look, clip, true, 10);
                assert_eq!(look.skin, skin);
                assert_eq!(look.still, (clip == "hide").then_some(0.));
                for bone in ["eye_l", "eye_r", "crown", "tall"] {
                    assert_eq!(shown(&look, bone), clip != "hide", "{bone} in {clip}");
                }
            }
            // Dripstone broke the shell: only the crystals are missing.
            pose(&mut look, "", false, 10);
            assert!(shown(&look, "eye_l") && !shown(&look, "tall"));
            // Reloading on the ground or under another block keeps the saved skin.
            for ceiling in [None, Some("blue"), Some("echo"), Some("packed")] {
                initialize_skin(&mut look, ceiling);
                assert_eq!(look.skin, skin);
            }
        }
    }
    #[test]
    fn ambush_needs_a_player_directly_below() {
        let p = [2., 9., 2.];
        assert!(below(p, [2., 3., 3.]));
        assert!(!below(p, [2., 10., 2.]));
        assert!(!below(p, [2., 1., 2.]));
        assert!(!below(p, [4., 5., 2.]));
    }
}
