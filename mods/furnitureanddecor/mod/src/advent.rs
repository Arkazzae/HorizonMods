//! An Advent calendar opens one window a day. Each hides a small gift.
use crate::achievements::step;
use crate::footprint::{center, segments};
use crate::interactive::WINDOWS;
use mod_api::*;

const BLOCK: &str = "furnitureanddecor:advent_calendar";
/// The day on which the last window was opened.
const DAY: &str = "day";
const TICKS: i64 = 24_000;

pub fn register(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type("advent_calendar")
        .blocks(&[BLOCK])
        .build();
    r.block_entity_part(&kind, Calendar)
        .expect("registered calendar");
}

#[derive(Debug, PartialEq)]
enum Answer {
    Open(usize),
    Tomorrow,
    Done,
}

fn answer(opened: usize, last: Option<i64>, today: i64) -> Answer {
    if opened >= WINDOWS.len() {
        Answer::Done
    } else if last == Some(today) {
        Answer::Tomorrow
    } else {
        Answer::Open(opened)
    }
}

fn today(host: &dyn Host, level: LevelRef) -> Option<i64> {
    Some(level.day_time(host)?.div_euclid(TICKS))
}

fn opened(host: &dyn Host, state: BlockState) -> Option<usize> {
    let states = host.block_states();
    state.property(&states, "opened").ok()??.parse().ok()
}

fn remember(host: &mut dyn ServerHost, entity: BlockEntityRef, day: i64) -> Option<()> {
    let day = Compound::from([(DAY.into(), Tag::Long(day))]);
    entity.merge_data_quiet(host, day).ok()?;
    Some(())
}

struct Calendar;

#[mod_api::horizon_part]
impl BlockPart for Calendar {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        if click.hand != Hand::Main || player.is_spectator(host) != Some(false) {
            return None;
        }
        let level = player.entity().level(host)?;
        let clicked = host.block_state_string(event.state)?;
        let root = center(&clicked, click.pos)?;
        let state = level.block_state(host, root)?;
        if state.block() != event.state.block() {
            return None;
        }
        let entity = host.block_entity(level, root)?;
        let last = match entity.data(host)?.get(&DAY.into()) {
            Some(Tag::Long(day)) => Some(*day),
            _ => None,
        };
        let day = today(host, level)?;
        let window = match answer(opened(host, state)?, last, day) {
            Answer::Open(window) => window,
            closed => {
                let why = if closed == Answer::Done {
                    "furnitureanddecor.advent.done"
                } else {
                    "furnitureanddecor.advent.tomorrow"
                };
                let _ = player.action_bar(host, Text::translate(why, vec![]));
                return Some(InteractionResult::SuccessServer);
            }
        };
        let states = host.block_states();
        let facing = state.property(&states, "facing").ok()??;
        let final_day = window + 1 == WINDOWS.len();
        let table = if final_day {
            "furnitureanddecor:advent_last"
        } else {
            "furnitureanddecor:advent"
        };
        let ([x, y, z], out) = front(WINDOWS[window], root, facing);
        let gifts = level
            .roll_loot(host, table, [x, y, z], None, Some(player.entity()))
            .ok()??;
        remember(host, entity, day)?;
        let count = (window + 1).to_string();
        for pos in segments(&clicked, click.pos)? {
            let part = level.block_state(host, pos)?;
            if part.block() == state.block() {
                let next = part.with(&host.block_states(), "opened", &count).ok()?;
                let _ = level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS);
            }
        }
        step(host, player, "furnitureanddecor:advent", &count);
        for gift in gifts {
            let _ = level.spawn_item_with_motion(host, x, y, z, gift, out, 10);
        }
        let mut play = |sound, volume, pitch| {
            level.play_sound(host, sound, [x, y, z], SoundSource::Blocks, volume, pitch);
        };
        play("minecraft:block.wooden_button.click_on", 0.6, 1.3);
        // The notes climb from the first window to the last.
        let pitch = 0.8 + 0.8 * window as f32 / WINDOWS.len() as f32;
        play("minecraft:block.note_block.bell", 0.7, pitch);
        if final_day {
            play("minecraft:entity.player.levelup", 0.5, 1.2);
        }
        Some(InteractionResult::SuccessServer)
    }

    // A calendar that was moved goes on tomorrow.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if opened(host, event.state).is_some_and(|count| count > 0)
            && let Some(day) = today(host, event.level)
            && let Some(entity) = host.block_entity(event.level, event.pos)
        {
            remember(host, entity, day);
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Calendar {}

/// A point just in front of a window, and the way its gift falls out.
fn front([x, y]: [f32; 2], root: [i32; 3], facing: &str) -> ([f64; 3], [f64; 3]) {
    let turn = |x: f64, z: f64| match facing {
        "west" => (-z, x),
        "north" => (-x, -z),
        "east" => (z, -x),
        _ => (x, z),
    };
    let [bx, by, bz] = root.map(f64::from);
    let (dx, dz) = turn(f64::from(x) - 0.5, -0.1);
    let (mx, mz) = turn(0., 0.08);
    (
        [bx + 0.5 + dx, by + f64::from(y) - 0.1, bz + 0.5 + dz],
        [mx, 0.12, mz],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_window_opens_each_day() {
        assert_eq!(answer(0, None, 7), Answer::Open(0));
        assert_eq!(answer(1, Some(7), 7), Answer::Tomorrow);
        assert_eq!(answer(1, Some(7), 8), Answer::Open(1));
        // Nobody has to click every day.
        assert_eq!(answer(5, Some(7), 30), Answer::Open(5));
        assert_eq!(answer(WINDOWS.len(), Some(7), 8), Answer::Done);
    }

    #[test]
    fn gifts_fall_out_in_front() {
        for (facing, [x, z]) in [
            ("south", [0., 1.]),
            ("west", [-1., 0.]),
            ("north", [0., -1.]),
            ("east", [1., 0.]),
        ] {
            let (_, out) = front(WINDOWS[0], [0; 3], facing);
            assert!(out[0] * x + out[2] * z > 0.05, "{facing}");
        }
        let ([x, _, z], _) = front([0.5, 1.], [0; 3], "south");
        assert!(x == 0.5 && z > 0.25 && z < 0.5);
    }
}
