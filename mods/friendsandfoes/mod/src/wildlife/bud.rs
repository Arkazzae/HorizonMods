//! The Glow Bud: a harmless flower. It gives its pearl to whoever opens it by hand, and wilts without it when it is hurt.
use super::Point;
use crate::{field, mob_models, places};
use mod_api::*;

/// Tags: the tick at which it was opened, and that its pearl is gone for good.
const OPENED: &str = "cff_bud_";
const PICKED: &str = "cff_picked";
/// It shuts again after a day, with new berries.
const DAY: i64 = 24000;
/// How far from the last one and how much later another may grow.
const APART: f64 = 96.;
const GROWS: i64 = 3 * DAY;

static GROWN: places::Store = places::store("glow_buds");

/// Whether nature may put one here, which it then remembers.
pub fn grows(h: &mut dyn ServerHost, at: Point, now: i64) -> bool {
    places::claim(h, &GROWN, at, now, APART, GROWS)
}

fn opened(tags: &[String]) -> Option<i64> {
    tags.iter().find_map(|tag| tag.strip_prefix(OPENED)?.parse().ok())
}

fn show(h: &mut dyn ServerHost, bud: EntityRef, clip: &str, since: i64) {
    let _ = mob_models::look(h, bud, |look| {
        if look.clip != clip {
            (look.clip, look.since) = (clip.to_owned(), since);
        }
    });
}

pub fn step(h: &mut dyn ServerHost, bud: EntityRef, now: i64) -> Option<()> {
    bud.set_velocity(h, [0.; 3]);
    match opened(&bud.tags(h)?) {
        Some(tick) if now - tick < DAY => show(h, bud, "open", tick),
        Some(_) => {
            field::write(h, bud, OPENED, 0);
            show(h, bud, "hide", now);
        }
        None => show(h, bud, "hide", now),
    }
    Some(())
}

/// A hand on the bud.
pub fn open(h: &mut dyn ServerHost, bud: EntityRef, now: i64) -> Option<()> {
    let tags = bud.tags(h)?;
    if opened(&tags).is_some() {
        return None;
    }
    let picked = tags.iter().any(|tag| tag == PICKED);
    let table = if picked { "friendsandfoes:gameplay/glow_bud_regrown" } else { "friendsandfoes:gameplay/glow_bud" };
    let (level, [x, y, z]) = (bud.level(h)?, bud.position(h)?);
    let loot = level.roll_loot(h, table, [x, y, z], None, None).ok()??;
    bud.add_tag(h, PICKED);
    field::write(h, bud, OPENED, now);
    show(h, bud, "open", now);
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
        assert_eq!(opened(&tags(&["pet", "cff_picked", "cff_bud_812"])), Some(812));
        assert_eq!(opened(&tags(&["cff_picked", "cff_bud_x"])), None);
    }
}
