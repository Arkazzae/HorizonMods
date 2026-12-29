//! The Moss Snail. It creeps over the moss, grazes, and carries mushrooms that can be picked.
use crate::{
    mob_models,
    mobs::{self, Player, Point, Settler, animate, distance, players, stack},
};
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

pub const ID: &str = "deepwild:moss_snail";
const SETTLER: Settler = Settler {
    id: ID,
    size: [0.9, 0.95],
    apart: 14.,
};
/// Followed by the game time at which the mushrooms are back.
const BARE: &str = "deepwild_bare_";
const REGROWS: i64 = 6000;
/// Ticks: into the shell, the least time inside and the way out.
const HIDES: i64 = 16;
const INSIDE: i64 = 70;
const PEEKS: i64 = 68;
/// Somebody who runs scares it from here, and everybody keeps it inside from here.
const SCARES: f64 = 4.5;
const LURKS: f64 = 3.;
/// What the shell lets through.
const SHELL: f32 = 0.2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Start,
    /// Creeps or rests until this tick.
    Roam(i64),
    Graze(i64),
    /// Inside the shell since this tick.
    Hide(i64),
    Peek(i64),
}
#[derive(Clone, Copy, Default)]
struct State {
    act: Act,
    health: f32,
}
static SNAILS: Mutex<BTreeMap<u32, State>> = Mutex::new(BTreeMap::new());

pub fn join(id: u32, kind: &str) {
    if kind == ID {
        SNAILS.lock().unwrap().insert(id, State::default());
    }
}
pub fn leave(id: u32) {
    SNAILS.lock().unwrap().remove(&id);
}
pub fn clear() {
    SNAILS.lock().unwrap().clear();
}

pub fn damage(e: &mut LivingIncomingDamageEvent<'_>) {
    let state = SNAILS.lock().unwrap().get(&(e.entity as u32)).copied();
    if e.kind == ID
        && matches!(
            state,
            Some(State {
                act: Act::Hide(_),
                ..
            })
        )
    {
        e.container.set_new_damage(e.container.new_damage() * SHELL);
    }
}

fn mushroom(skin: &str) -> &'static str {
    match skin {
        "red" => "minecraft:red_mushroom",
        "brown" => "minecraft:brown_mushroom",
        _ => "deepwild:glowcap",
    }
}
/// Which mushrooms grow on it, or nothing after a harvest.
fn crop(h: &mut dyn ServerHost, e: EntityRef) -> Option<&'static str> {
    let mut crop = None;
    let _ = mob_models::look(h, e, |look| {
        crop = look.wears.is_none().then(|| mushroom(&look.skin));
    });
    crop
}
fn grow(h: &mut dyn ServerHost, e: EntityRef, back: bool) {
    let _ = mob_models::look(h, e, |look| look.wears = (!back).then(Vec::new));
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else {
        return;
    };
    let mut loot = level
        .roll_loot(h, "deepwild:entities/moss_snail", pos, None, None)
        .ok()
        .flatten()
        .unwrap_or_default();
    if let Some(id) = crop(h, e) {
        loot.extend(stack(h, id, 2));
    }
    let drop = |stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10);
    event.drops.extend(loot.into_iter().map(drop));
}

/// Shears take all mushrooms gently. A bare hand gets one and scares the snail.
pub fn interact(
    h: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != ID {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    let pos = e.position(h)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(pos, who.entity().position(h)?) > 6. {
        return None;
    }
    let shears = match event.stack.map(|s| s.item().id(h).to_string()).as_deref() {
        Some("minecraft:shears") => true,
        None => false,
        _ => return None,
    };
    let id = crop(h, e)?;
    let level = e.level(h)?;
    let now = level.game_time(h)?;
    let mushrooms = stack(h, id, if shears { 2 + e.id() % 2 } else { 1 })?;
    let _ = level.spawn_item(h, pos[0], pos[1] + 0.9, pos[2], mushrooms, 5);
    e.play_sound(h, "deepwild:entity.moss_snail.harvest", 1., 1.);
    grow(h, e, false);
    e.add_tag(h, &format!("{BARE}{}", now + REGROWS));
    h.mob(e)?.stop(h);
    let act = if shears {
        mobs::wear(h, who, event.hand);
        animate(h, e, "harvest", now);
        Act::Peek(now + HIDES)
    } else {
        hide(h, e, now)
    };
    SNAILS.lock().unwrap().get_mut(&e.id())?.act = act;
    Some(InteractionResult::Consume)
}

fn hide(h: &mut dyn ServerHost, e: EntityRef, now: i64) -> Act {
    if let Some(mob) = h.mob(e) {
        mob.stop(h);
    }
    animate(h, e, "hide", now);
    e.play_sound(h, "deepwild:entity.moss_snail.hide", 1., 1.);
    Act::Hide(now)
}

fn regrow(h: &mut dyn ServerHost, e: EntityRef, now: i64) {
    for tag in e.tags(h).unwrap_or_default() {
        if let Some(due) = tag.strip_prefix(BARE).and_then(|n| n.parse::<i64>().ok())
            && now >= due
        {
            e.remove_tag(h, &tag);
            grow(h, e, true);
        }
    }
}

impl State {
    fn step(
        &mut self,
        h: &mut dyn ServerHost,
        e: EntityRef,
        now: i64,
        players: &[Player],
    ) -> Option<()> {
        let pos = e.position(h)?;
        let mob = h.mob(e)?;
        let health = LivingRef::new(e).health(h)?;
        let hit = health < std::mem::replace(&mut self.health, health);
        // Different for every snail and every step, and the same on a second look.
        let mix = (now as u32 ^ e.id().rotate_left(11))
            .wrapping_mul(0x9E37_79B9)
            .rotate_left(9);
        let scared = hit
            || players.iter().any(|p| {
                distance(p.pos, pos) < SCARES && !p.quiet && p.entity.is_sprinting(h) == Some(true)
            });
        if now % 100 < 5 {
            regrow(h, e, now);
        }
        self.act = match self.act {
            Act::Start => {
                mob.set_no_ai(h, true);
                mob.set_navigation_ticks(h, true);
                let skins = crate::models::all().find(|m| ID.ends_with(m.id))?.skins;
                let skin = skins[match e.uuid(h).unwrap_or_default() % 8 {
                    0 => 1,
                    1 => 2,
                    _ => 0,
                }];
                let _ = mob_models::look(h, e, |look| {
                    look.skin = skin.into();
                    look.clip.clear();
                });
                Act::Roam(now + 20)
            }
            Act::Hide(since) => {
                let alone = !players
                    .iter()
                    .any(|p| distance(p.pos, pos) < LURKS && !p.quiet);
                if scared {
                    Act::Hide(now.max(since))
                } else if now >= since + HIDES + INSIDE && alone {
                    animate(h, e, "peek", now);
                    Act::Peek(now + PEEKS)
                } else {
                    self.act
                }
            }
            _ if scared => hide(h, e, now),
            Act::Roam(until) | Act::Graze(until) | Act::Peek(until) if now < until => self.act,
            Act::Roam(_) if mix % 5 < 2 => {
                mob.stop(h);
                animate(h, e, "graze", now);
                Act::Graze(now + 96)
            }
            _ => {
                animate(h, e, "", now);
                let way = f64::from(mix >> 8 & 1023) / 1024. * std::f64::consts::TAU;
                let far = 2. + f64::from(mix >> 18 & 3);
                mob.move_to(
                    h,
                    [pos[0] + way.cos() * far, pos[1], pos[2] + way.sin() * far],
                    1.,
                );
                if mix % 3 == 0 {
                    e.play_sound(h, "deepwild:entity.moss_snail.creep", 0.4, 1.);
                }
                Act::Roam(now + 80 + i64::from(mix >> 20 & 63))
            }
        };
        Some(())
    }
}

pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let sample = now % 80 == 40;
    let jobs: Vec<_> = SNAILS
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, state)| state.act == Act::Start || (now + i64::from(**id)) % 5 == 0)
        .map(|(&id, &state)| (id, state))
        .collect();
    if jobs.is_empty() && !sample {
        return;
    }
    let players = players(h, l);
    if sample {
        mobs::settle(h, l, now, &players, &SETTLER, |h, [x, y, z], _| {
            let moss = mobs::name(h, l, [x, y - 1, z])? == "minecraft:moss_block";
            moss.then_some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5] as Point)
        });
    }
    // No lock spans a call into the host.
    for (id, mut state) in jobs {
        let Some(e) = h.entity(id) else { continue };
        if e.level(h) != Some(l) || e.is_alive(h) != Some(true) {
            continue;
        }
        state.step(h, e, now, &players);
        if let Some(kept) = SNAILS.lock().unwrap().get_mut(&id) {
            *kept = state;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_has_its_mushrooms() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let mushrooms: Vec<_> = model.skins.iter().map(|skin| mushroom(skin)).collect();
        assert_eq!(
            mushrooms,
            [
                "deepwild:glowcap",
                "minecraft:red_mushroom",
                "minecraft:brown_mushroom"
            ]
        );
        assert!(model.shown(model.default_options()) != model.shown(0));
    }

    #[test]
    fn clips_last_as_long_as_the_snail_waits() {
        let model = crate::models::all().find(|m| ID.ends_with(m.id)).unwrap();
        let ticks = |name| (model.clips[model.clip(name).unwrap()].seconds * 20.).round() as i64;
        assert_eq!(
            [ticks("hide"), ticks("peek"), ticks("harvest")],
            [HIDES, PEEKS, HIDES]
        );
    }
}
