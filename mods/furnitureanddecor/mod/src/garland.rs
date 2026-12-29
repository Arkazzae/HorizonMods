//! A fir garland on a wall or over a railing. Pieces next to each other join,
//! and one click switches the lamps of all of them.
use crate::footprint::rotate;
use mod_api::*;

const BLOCK: &str = "furnitureanddecor:fir_garland";
/// The names of both ends with the way to the next piece, for a garland that looks south.
const ENDS: [(&str, [i32; 3]); 2] = [("left", [-1, 0, 0]), ("right", [1, 0, 0])];
/// How far a click reaches along a garland.
const LONGEST: usize = 128;

type Pos = [i32; 3];

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Garland);
}

fn next(pos: Pos, end: Pos, facing: &str) -> Pos {
    let step = rotate(end, facing);
    std::array::from_fn(|i| pos[i] + step[i])
}

/// Whether two garlands hang in one line.
fn join(a: BlockState, b: BlockState, states: &dyn BlockMetadata) -> bool {
    let same = |name| {
        let of = |state: BlockState| state.property(states, name).ok().flatten();
        of(a) == of(b)
    };
    a.block() == b.block() && same("facing") && same("mount")
}

/// A garland over a railing has two equal sides.
fn along(facing: &'static str) -> &'static str {
    match facing {
        "north" => "south",
        "west" => "east",
        other => other,
    }
}

struct Garland;

#[mod_api::horizon_part]
impl BlockPart for Garland {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let front = crate::ornaments::front(&event.context)?;
        let (mount, facing) = if event.context.face == Direction::Up {
            ("top", along(front))
        } else {
            ("wall", front)
        };
        let states = level.block_states();
        let mut state = event.state.with(&states, "mount", mount).ok()?;
        state = state.with(&states, "facing", facing).ok()?;
        let at = event.context.pos;
        for (name, end) in ENDS {
            let other = level.block_state(next([at.x, at.y, at.z], end, facing));
            if let Some(other) = other.filter(|&other| join(state, other, &states)) {
                state = state.with(&states, name, "true").ok()?;
                // A new piece burns like the garland that it makes longer.
                let lamps = other.property(&states, "alternate").ok().flatten()?;
                state = state.with(&states, "alternate", lamps).ok()?;
            }
        }
        Some(Some(state))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let states = level.block_states();
        let facing = event.state.property(&states, "facing").ok().flatten()?;
        let [pos, other] = [event.pos, event.neighbour_pos].map(|p| [p.x, p.y, p.z]);
        let (name, _) = ENDS
            .into_iter()
            .find(|&(_, end)| next(pos, end, facing) == other)?;
        let goes_on = join(event.state, event.neighbour, &states);
        let value = if goes_on { "true" } else { "false" };
        event.state.with(&states, name, value).ok()
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let level = host.player(click.player)?.entity().level(host)?;
        let states = host.block_states();
        let of = |name| event.state.property(&states, name).ok().flatten();
        let facing = of("facing")?;
        let lamps = if of("alternate")? == "true" {
            "false"
        } else {
            "true"
        };
        let mut run = vec![(click.pos, event.state)];
        for (_, end) in ENDS {
            let mut pos = click.pos;
            for _ in 0..LONGEST {
                pos = next(pos, end, facing);
                match level.block_state(host, pos) {
                    Some(state) if join(event.state, state, &states) => run.push((pos, state)),
                    _ => break,
                }
            }
        }
        let run: Vec<_> = run
            .into_iter()
            .filter_map(|(pos, state)| Some((pos, state.with(&states, "alternate", lamps).ok()?)))
            .collect();
        for (pos, state) in run {
            let _ = level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS);
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ends_lead_to_the_same_line() {
        for facing in ["south", "west", "north", "east"] {
            let [left, right] = ENDS.map(|(_, end)| next([4, 70, -9], end, facing));
            assert_eq!(next(left, ENDS[1].1, facing), [4, 70, -9], "{facing}");
            assert_eq!(next(right, ENDS[0].1, facing), [4, 70, -9], "{facing}");
        }
        // Somebody in front of a garland that looks south has the west on the left.
        assert_eq!(next([0; 3], ENDS[0].1, "south"), [-1, 0, 0]);
        assert_eq!(next([0; 3], ENDS[0].1, "west"), [0, 0, -1]);
    }

    #[test]
    fn a_railing_has_two_directions() {
        assert_eq!(along("north"), along("south"));
        assert_eq!(along("west"), along("east"));
        assert_ne!(along("north"), along("east"));
    }
}
