//! The Glow Bud: a harmless flower in the Lush Caves. It gives its pearl to whoever opens it by hand, and wilts without it
//! when it is hurt.
pub mod stalk;

use crate::{
    haunts, mob_models,
    mob_rates::Rates,
    mobs::{self, Home, Player, Point, Settler, animate, distance},
    models::MODELS,
    storm::herd::{Beast, Crowd, Herd},
};
use mod_api::*;

pub const ID: &str = "deepwild:glow_bud";
const SETTLER: Settler = Settler { id: ID, home: Home::Biome("minecraft:lush_caves"), size: [1.2, 2.], apart: 48., most: 1, above: 16 };
/// Ticks between two looks for a place.
const EVERY: i64 = 300;
/// Tags: the tick at which it was opened, and that its pearl is gone for good.
const OPENED: &str = "deepwild_bud_";
const PICKED: &str = "deepwild_picked";
/// It shuts again after a day, with new berries.
const DAY: i64 = 24000;
/// How far from the last one and how much later another may grow.
const APART: f64 = 96.;
const AGAIN: i64 = 3 * DAY;
/// Ticks that a sprout needs to stand up.
const GROWS: i64 = 65;

static MET: haunts::Store = haunts::store("glow_buds");
static BUDS: Herd<Bud> = Herd::new();

#[derive(Clone, Copy, Default)]
pub struct Bud {
    /// Where it took root.
    roots: Option<Point>,
    /// Until then it grows.
    grows: i64,
}
impl Beast for Bud {
    const ID: &'static str = ID;
    fn is_quick(&self) -> bool {
        self.roots.is_none()
    }
    fn step(&mut self, h: &mut dyn ServerHost, e: EntityRef, _: LevelRef, now: i64, _: &[Player]) -> Option<()> {
        let pos = e.position(h)?;
        match self.roots {
            None => self.take_root(h, e, pos, now)?,
            // Whoever bumps into it shifts it a little. A command takes it further, and there it stays.
            Some(roots) if roots != pos && distance(roots, pos) < 1. => {
                e.teleport_to(h, roots, None);
            }
            Some(_) => self.roots = Some(pos),
        }
        if now < self.grows {
            return Some(());
        }
        e.set_velocity(h, [0.; 3]);
        match opened(&e.tags(h)?) {
            Some(tick) if now - tick < DAY => animate(h, e, "open", tick),
            Some(tick) => {
                e.remove_tag(h, &format!("{OPENED}{tick}"));
                animate(h, e, "hide", now);
            }
            None => animate(h, e, "hide", now),
        }
        Some(())
    }
}
impl Bud {
    fn take_root(&mut self, h: &mut dyn ServerHost, e: EntityRef, pos: Point, now: i64) -> Option<()> {
        let mob = h.mob(e)?;
        mob.set_no_ai(h, true);
        mob.set_navigation_ticks(h, true);
        e.set_no_gravity(h, true);
        e.set_velocity(h, [0.; 3]);
        self.roots = Some(pos);
        let skins = MODELS.iter().find(|m| ID.ends_with(m.id))?.skins;
        let skin = skins[match e.uuid(h)? % 6 {
            0 => 1,
            1 => 2,
            _ => 0,
        }];
        let mut sprout = false;
        let _ = mob_models::look(h, e, |look| {
            sprout = !look.rooted;
            look.rooted = true;
            look.skin = skin.into();
            look.clip.clear();
        });
        if sprout {
            self.grows = now + GROWS;
            animate(h, e, "grow", now);
        }
        Some(())
    }
}

fn opened(tags: &[String]) -> Option<i64> {
    tags.iter().find_map(|tag| tag.strip_prefix(OPENED)?.parse().ok())
}

pub fn join(id: u32, kind: &str) {
    BUDS.join(id, kind);
}
pub fn leave(id: u32) {
    BUDS.leave(id);
}
pub fn clear() {
    BUDS.clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let mut crowd = Crowd::new(l);
    BUDS.tick(h, l, now, &mut crowd);
    if now % EVERY == 0 && l.dimension().id(h).is_some_and(|id| id == "minecraft:overworld") {
        let players = crowd.get(h);
        settle(h, l, now, players);
    }
}

/// Where one may take root: on moss with cave vines close by, and under a roof.
fn seat(h: &dyn ServerHost, l: LevelRef, [x, y, z]: [i32; 3], roof: i32) -> Option<Point> {
    let is = |at, id: &str| mobs::name(h, l, at).is_some_and(|name| name.starts_with(id));
    let vines = || (-4..=4).any(|i| (-4..=4).any(|j| (0..=4).any(|k| is([x + i, y + k, z + j], "minecraft:cave_vines"))));
    let fits = roof - y >= 2
        && mobs::name(h, l, [x, y - 1, z]).as_deref() == Some("minecraft:moss_block")
        && l.biome_at(h, [x, y, z]).as_deref() == Some("minecraft:lush_caves")
        && l.can_see_sky(h, [x, y, z]) == Some(false)
        && vines();
    fits.then(|| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
}
fn settle(h: &mut dyn ServerHost, l: LevelRef, now: i64, players: &[Player]) -> Option<()> {
    if !mobs::may_settle(h, l) {
        return None;
    }
    let dimension = l.dimension().id(h)?.to_string();
    for round in 0..i32::from(Rates::read(h, crate::ID).tries(ID, now)) {
        let Some(at) = mobs::find(h, l, now, players, &SETTLER, &|h, at, roof| seat(h, l, at, roof), round) else { continue };
        if haunts::claim(h, &MET, at, now, APART, AGAIN) {
            h.summon(&dimension, ID, at, Compound::from([("NoAI".into(), Tag::Byte(1))]));
        }
    }
    Some(())
}

pub fn drops(h: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    if event.kind != ID {
        return;
    }
    event.drops.clear();
    let Some(e) = h.entity(event.entity) else { return };
    let (Some(level), Some(pos)) = (e.level(h), e.position(h)) else { return };
    let loot = level.roll_loot(h, "deepwild:entities/glow_bud", pos, None, None).ok().flatten().unwrap_or_default();
    event.drops.extend(loot.into_iter().map(|stack| ItemDrop::new(stack, pos, [0., 0.15, 0.], 10)));
}

/// A hand on the bud.
pub fn interact(h: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != ID {
        return None;
    }
    let who = h.players().acting_player()?;
    let e = h.entity(event.entity as u32)?;
    if who.is_spectator(h)? || !e.is_alive(h)? || distance(e.position(h)?, who.entity().position(h)?) > 5. {
        return None;
    }
    let now = e.level(h)?.game_time(h)?;
    open(h, e, now).map(|()| InteractionResult::Consume)
}
fn open(h: &mut dyn ServerHost, bud: EntityRef, now: i64) -> Option<()> {
    let tags = bud.tags(h)?;
    if opened(&tags).is_some() {
        return None;
    }
    let picked = tags.iter().any(|tag| tag == PICKED);
    let table = if picked { "deepwild:gameplay/glow_bud_regrown" } else { "deepwild:gameplay/glow_bud" };
    let (level, [x, y, z]) = (bud.level(h)?, bud.position(h)?);
    let loot = level.roll_loot(h, table, [x, y, z], None, None).ok()??;
    bud.add_tag(h, PICKED);
    bud.add_tag(h, &format!("{OPENED}{now}"));
    animate(h, bud, "open", now);
    bud.play_sound(h, "minecraft:block.big_dripleaf.tilt_up", 1., 0.8);
    bud.play_sound(h, "minecraft:block.amethyst_block.chime", 1., 1.2);
    for stack in loot {
        let _ = level.spawn_item(h, x, y + 1.9, z, stack, 10);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tick_it_was_opened_at_survives_as_a_tag() {
        let tags = |all: &[&str]| all.iter().map(|tag| tag.to_string()).collect::<Vec<_>>();
        assert_eq!(opened(&tags(&["pet", "deepwild_picked", "deepwild_bud_812"])), Some(812));
        assert_eq!(opened(&tags(&["deepwild_picked", "deepwild_bud_x"])), None);
    }

    #[test]
    fn its_clips_are_there() {
        let model = MODELS.iter().find(|m| ID.ends_with(m.id)).unwrap();
        assert!(["grow", "hide", "open", "die"].iter().all(|clip| model.clip(clip).is_some()));
        assert_eq!(model.skins.len(), 3);
    }
}
