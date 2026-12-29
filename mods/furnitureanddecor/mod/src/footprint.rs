//! A single rendered model, with a pickable block in every occupied cell.
use crate::interactive::{DISPLAYS, WALL_PIECES, WIDE};
use mod_api::*;
use std::sync::Mutex;

type Pos = [i32; 3];
type Layout = &'static [(&'static str, Pos)];

pub fn rotate([x, y, z]: Pos, facing: &str) -> Pos {
    match facing {
        "west" => [-z, y, x],
        "north" => [-x, y, -z],
        "east" => [z, y, -x],
        _ => [x, y, z],
    }
}

fn shift(pos: Pos, offset: Pos, sign: i32) -> Pos {
    std::array::from_fn(|i| pos[i] + sign * offset[i])
}

fn prop<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    state
        .split_once('[')?
        .1
        .trim_end_matches(']')
        .split(',')
        .find_map(|s| s.strip_prefix(key))
}

struct Piece<'a> {
    layout: Layout,
    id: &'a str,
    facing: &'a str,
    center: Pos,
}

fn piece(state: &str, pos: Pos) -> Option<Piece<'_>> {
    let id = state.split_once('[')?.0;
    let layout = WIDE.iter().find(|p| p.0 == id)?.1;
    let facing = prop(state, "facing=")?;
    let segment = prop(state, "segment=")?;
    let offset = layout.iter().find(|p| p.0 == segment)?.1;
    Some(Piece {
        layout,
        id,
        facing,
        center: shift(pos, rotate(offset, facing), -1),
    })
}

impl Piece<'_> {
    fn owns(&self, other: &str, pos: Pos) -> bool {
        piece(other, pos)
            .is_some_and(|p| p.id == self.id && p.facing == self.facing && p.center == self.center)
    }
}

pub fn center(state: &str, pos: Pos) -> Option<Pos> {
    Some(piece(state, pos)?.center)
}

/// Every block of the piece that has one of its parts here.
pub fn segments(state: &str, pos: Pos) -> Option<Vec<Pos>> {
    let p = piece(state, pos)?;
    let of = |&(_, offset): &(&str, Pos)| shift(p.center, rotate(offset, p.facing), 1);
    Some(p.layout.iter().map(of).collect())
}

pub fn sofa_seat(state: &str, pos: Pos) -> Option<(Pos, i32)> {
    let p = piece(state, pos)?;
    if p.id != "furnitureanddecor:spruce_sofa" {
        return None;
    }
    let place = match prop(state, "segment=")? {
        "left" => -13,
        "right" => 13,
        _ => 0,
    };
    Some((p.center, place))
}

pub fn register(r: &mut dyn Registrar) {
    for &(id, layout) in WIDE {
        let key = r.block_key(id);
        let wall = WALL_PIECES.contains(&id);
        // The doors of a cabinet open with its menu.
        let menu = DISPLAYS.iter().any(|d| id.ends_with(d.0));
        r.block_part(key, Wide { layout, wall, menu });
    }
}

struct Wide {
    layout: Layout,
    wall: bool,
    menu: bool,
}

#[mod_api::horizon_part]
impl BlockPart for Wide {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context.pos;
        let pos = [at.x, at.y, at.z];
        let facing = match event.context.source {
            _ if self.wall => crate::ornaments::front(&event.context)?,
            PlacementSource::Player { yaw, .. } => crate::hearth::opposite(yaw),
            _ => level.state_property(event.state, "facing")?,
        };
        for &(_, offset) in &self.layout[1..] {
            let target = shift(pos, rotate(offset, facing), 1);
            if !level
                .block_state(target)
                .is_some_and(|s| level.block_states().is_air(s) == Some(true))
            {
                return Some(None);
            }
        }
        // The campfire placement hook also checks for water.
        if level.state_property(event.state, "lit").is_some() {
            return None;
        }
        Some(level.state_with_property(event.state, "facing", facing))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if self.menu || click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let level = host.player(click.player)?.entity().level(host)?;
        let state = host.block_state_string(event.state)?;
        if !state.contains("alternate=") {
            return None;
        }
        let p = piece(&state, click.pos)?;
        let root = host.block_state_string(level.block_state(host, p.center)?)?;
        if !p.owns(&root, p.center) {
            return None;
        }
        let turned = crate::toggle(&root)?;
        let next = host.block_state_id(&turned)?;
        level
            .set_block(
                host,
                p.center,
                next,
                BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
            )
            .ok()?;
        crate::trophy::voice(host, level, click.pos, &turned);
        Some(InteractionResult::SuccessServer)
    }

    // Writes are not allowed inside this notification. Finish them after the
    // level tick. Only changes of identity matter, not drawing the curtains.
    fn on_block_state_change(&self, side: LevelSide, e: &mut OnBlockStateChangeEvent) {
        let LevelSide::Server(level) = side else {
            return;
        };
        let pos = [e.pos.x, e.pos.y, e.pos.z];
        let Some(state) = level.state_string(e.state) else {
            return;
        };
        let Some(p) = piece(&state, pos) else { return };
        let remove = e.state == e.old;
        if !remove && p.center != pos {
            return;
        }
        let other = if remove { e.new } else { e.old };
        if level.state_string(other).is_some_and(|s| p.owns(&s, pos)) {
            return;
        }
        queue(Change {
            dimension: e.dimension.key().id(),
            pos,
            state,
            remove,
        });
    }
}

struct Change {
    dimension: &'static str,
    pos: Pos,
    state: String,
    remove: bool,
}
static CHANGES: Mutex<Vec<Change>> = Mutex::new(Vec::new());
fn queue(change: Change) {
    if let Ok(mut changes) = CHANGES.lock() {
        changes.push(change);
    }
}

pub fn close() {
    if let Ok(mut changes) = CHANGES.lock() {
        changes.clear();
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let Ok(mut changes) = CHANGES.lock() else {
        return;
    };
    let batch: Vec<_> = changes
        .extract_if(.., |e| e.dimension == level.dimension_id())
        .collect();
    drop(changes);
    for e in batch {
        let Some(p) = piece(&e.state, e.pos) else {
            continue;
        };
        let Some(actual) = level
            .block_state(host, e.pos)
            .and_then(|s| host.block_state_string(s))
        else {
            continue;
        };
        if p.owns(&actual, e.pos) == e.remove {
            continue;
        }
        for &(name, offset) in p.layout {
            let pos = shift(p.center, rotate(offset, p.facing), 1);
            if pos == e.pos {
                continue;
            }
            let Some(state) = level.block_state(host, pos) else {
                continue;
            };
            let next = if e.remove {
                if !host
                    .block_state_string(state)
                    .is_some_and(|s| p.owns(&s, pos))
                {
                    continue;
                }
                host.block_state_id("minecraft:air")
            } else {
                if host.block_states().is_air(state) != Some(true) {
                    continue;
                }
                let part = actual.replace("segment=center", &format!("segment={name}"));
                // Only the center carries the live campfire.
                host.block_state_id(&part.replace("lit=true", "lit=false"))
            };
            if let Some(next) = next {
                let _ = level.set_block(
                    host,
                    pos,
                    next,
                    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
                );
            }
        }
    }
}

// Older saves contain just the visible center. Inspect only chunks whose
// palettes include a wide piece, and only fill empty cells around it.
pub fn loaded(host: &dyn ServerHost, event: &ChunkLoadEvent<'_>) {
    if event.new {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let Some(chunk) = level.chunk_ref(host, event.chunk) else {
        return;
    };
    if !WIDE.iter().any(|&(id, _)| {
        host.block_key(id)
            .and_then(|k| chunk.sections_with_block(host, k))
            .is_some_and(|v| !v.is_empty())
    }) {
        return;
    }
    let [x, z] = event.chunk;
    for section in chunk.sections(host).unwrap_or_default() {
        for (index, state) in section.block_palette.iter().enumerate() {
            if prop(state, "segment=") != Some("center") || piece(state, [0; 3]).is_none() {
                continue;
            }
            for (i, &id) in section.blocks.iter().enumerate() {
                if id as usize != index {
                    continue;
                }
                let i = i as i32;
                let pos = [
                    x * 16 + (i & 15),
                    section.y * 16 + (i >> 8),
                    z * 16 + ((i >> 4) & 15),
                ];
                queue(Change {
                    dimension: level.dimension_id(),
                    pos,
                    state: state.clone(),
                    remove: false,
                });
            }
        }
    }
}

// A chair facing the center row of a feast table may already overlap
// the tabletop in an old save. Return the missing segment for its cell.
pub fn table_edge(state: &str, at: Pos, chair: Pos) -> Option<String> {
    let p = piece(state, at)?;
    if !matches!(
        p.id,
        "furnitureanddecor:table_feast" | "furnitureanddecor:table_dining"
    ) {
        return None;
    }
    let &(segment, _) = p
        .layout
        .iter()
        .find(|(_, offset)| shift(p.center, rotate(*offset, p.facing), 1) == chair)?;
    if segment == "center" {
        return None;
    }
    let current = prop(state, "segment=")?;
    Some(state.replace(&format!("segment={current}"), &format!("segment={segment}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_segment_points_to_its_own_center() {
        let center = [-16, 95, 31];
        for &(id, layout) in WIDE {
            assert_eq!(layout[0], ("center", [0; 3]));
            for facing in ["south", "west", "north", "east"] {
                let root = format!("{id}[alternate=true,facing={facing},segment=center]");
                for &(part, offset) in layout {
                    let pos = shift(center, rotate(offset, facing), 1);
                    let state = format!("{id}[alternate=false,facing={facing},segment={part}]");
                    let p = piece(&state, pos).unwrap();
                    assert!(p.owns(&root, center));
                    assert!(!p.owns(&root, pos.map(|v| v + 1)));
                }
            }
        }
    }

    #[test]
    fn restore_only_a_missing_table_edge() {
        let state = "furnitureanddecor:table_feast[facing=south,segment=left]";
        assert_eq!(
            table_edge(state, [0, 100, 4], [0, 100, 5]),
            Some(state.replace("=left", "=front_left"))
        );
        assert!(table_edge(state, [0, 100, 4], [0, 100, 6]).is_none());
        assert!(table_edge(state, [0, 100, 4], [1, 100, 4]).is_none());
    }
}
