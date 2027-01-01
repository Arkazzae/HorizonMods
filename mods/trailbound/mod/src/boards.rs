//! Signposts and trail markers that change their look where they stand, and
//! the mirrored recipes of the wall arrows.
use crate::{Deed, Pos, chalk, distance, picker, queue, sound};
use mod_api::*;
use std::sync::OnceLock;

pub const SIGNPOST: &str = "trailbound:trail_sign";
const MARKER: &str = "trailbound:trail_marker";
/// What a signpost can show, in the order of the picker. Blank comes first.
pub const PICTURES: [&str; 12] = [
    "blank",
    "village",
    "house",
    "mine",
    "cave",
    "well",
    "harbour",
    "wreck",
    "lake",
    "pines",
    "glacier",
    "observatory",
];
const DYES: [&str; 16] = [
    "white",
    "light_gray",
    "gray",
    "black",
    "brown",
    "red",
    "orange",
    "yellow",
    "lime",
    "green",
    "cyan",
    "light_blue",
    "blue",
    "purple",
    "magenta",
    "pink",
];

pub fn register(r: &mut dyn Registrar) {
    let sign = r.block_key(SIGNPOST);
    r.block_part(sign, Signpost);
    let marker = r.block_key(MARKER);
    r.block_part(marker, Marker);
    let _ = ARROW.set(r.item_key("minecraft:arrow"));
}

struct Signpost;
#[mod_api::horizon_part]
impl BlockPart for Signpost {
    fn use_without_item(
        &self,
        h: &mut dyn ServerHost,
        e: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = e.click;
        if c.stack.is_some() || c.hand != Hand::Main {
            return None;
        }
        let p = h.player(c.player)?;
        let l = p.entity().level(h)?;
        if !within_reach(h, p, c.pos)? {
            return None;
        }
        let shown = l.block_property(h, c.pos, "picture")?;
        let shown = PICTURES.iter().position(|name| *name == shown)?;
        let left = l.block_property(h, c.pos, "points")? == "left";
        let drawn = chalk::drawn_on(h, c.pos);
        picker::offer(h, p, c.pos, shown as u8, left, drawn);
        Some(InteractionResult::SuccessServer)
    }
}

struct Marker;
#[mod_api::horizon_part]
impl BlockPart for Marker {
    fn use_item_on(
        &self,
        h: &mut dyn ServerHost,
        e: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = e.click;
        let color = dye(&c.stack?.item().id(h).to_string())?;
        let p = h.player(c.player)?;
        let l = p.entity().level(h)?;
        if !within_reach(h, p, c.pos)? || l.block_property(h, c.pos, "color")? == color {
            return None;
        }
        queue(c.player, Deed::Dye(c.hand, c.pos));
        Some(InteractionResult::SuccessServer)
    }
}

fn dye(item: &str) -> Option<&'static str> {
    let name = item.strip_prefix("minecraft:")?.strip_suffix("_dye")?;
    DYES.into_iter().find(|color| *color == name)
}

fn within_reach(h: &dyn ServerHost, p: PlayerRef, pos: Pos) -> Option<bool> {
    let eye = p.entity().eye_position(h)?;
    let near = distance(eye, pos.map(|n| f64::from(n) + 0.5)) <= 6.;
    Some(near && p.may_build(h)? && p.may_interact(h, pos)?)
}

// Changes one property and keeps the others.
fn repaint(
    h: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    pos: Pos,
    block: &str,
    look: [&str; 2],
    noise: &str,
) -> Option<()> {
    if !within_reach(h, p, pos)? || l.block(h, pos)?.id(h) != block {
        return None;
    }
    let [property, value] = look;
    let old = l.block_property(h, pos, property)?;
    if old == value {
        return None;
    }
    let state = l.block_state(h, pos)?;
    let state = h
        .block_state_string(state)?
        .replace(&format!("{property}={old}"), &format!("{property}={value}"));
    let state = h.block_state_id(&state)?;
    l.set_block(h, pos, state, BlockUpdateFlags::CLIENTS).ok()?;
    sound(h, l, pos.map(|n| f64::from(n) + 0.5), noise);
    Some(())
}

const PAINT: &str = "minecraft:item.dye.use";
const TURN: &str = "minecraft:entity.item_frame.rotate_item";

/// The server's side of a choice in the picker: the side that the signpost points to and, if
/// one was chosen, a picture. A drawing turns with the board, a picture takes its place.
pub fn show(
    h: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    pos: Pos,
    picture: Option<u8>,
    left: bool,
) {
    if within_reach(h, p, pos) != Some(true)
        || l.block(h, pos).is_none_or(|block| block.id(h) != SIGNPOST)
    {
        return;
    }
    let side = if left { "left" } else { "right" };
    if repaint(h, l, p, pos, SIGNPOST, ["points", side], TURN).is_some() {
        chalk::turn(h, pos, left);
    }
    let Some(name) = picture.and_then(|index| PICTURES.get(usize::from(index))) else {
        return;
    };
    let wiped = chalk::wipe(h, pos);
    if repaint(h, l, p, pos, SIGNPOST, ["picture", name], PAINT).is_none() && wiped {
        sound(h, l, pos.map(|n| f64::from(n) + 0.5), PAINT);
    }
}

/// Dyes a marker with what the hand still holds and uses one dye up.
pub fn dye_marker(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, hand: Hand, pos: Pos) {
    let living = LivingRef::new(p.entity());
    let Some(stack) = living.hand_item(h, hand) else {
        return;
    };
    let Some(color) = dye(&stack.item().id(h).to_string()) else {
        return;
    };
    if repaint(h, l, p, pos, MARKER, ["color", color], PAINT).is_some()
        && p.has_infinite_materials(h) == Some(false)
    {
        let _ = living.set_hand_item(h, hand, stack.shrink(1));
    }
}

static ARROW: OnceLock<ItemKey> = OnceLock::new();
const RIGHT: &str = "trailbound:mine_sign";
const LEFT: &str = "trailbound:mine_sign_left";

/// The game takes a shaped recipe in reverse as well, so either order of an arrow and a sign
/// matches both wall arrows. Make the one that points to the side the arrow lies on.
pub fn arrow_recipe(e: &mut CraftingRecipeChoiceEvent<'_>) {
    let Some(arrow) = ARROW.get() else { return };
    let cells: Vec<_> = e
        .grid
        .iter()
        .map(|cell| cell.as_ref().map(|stack| stack.item() == *arrow))
        .collect();
    if let Some(wanted) = arrow_side(&cells)
        && let Some(index) = e.recipes.iter().position(|id| id == wanted)
        && e.recipes.iter().any(|id| id == LEFT)
        && e.recipes.iter().any(|id| id == RIGHT)
    {
        e.choice = index as u32;
    }
}

// Each filled cell says whether it holds the arrow. The two lie in one row.
fn arrow_side(cells: &[Option<bool>]) -> Option<&'static str> {
    let mut filled = cells.iter().flatten();
    match (filled.next()?, filled.next()?, filled.next()) {
        (true, false, None) => Some(LEFT),
        (false, true, None) => Some(RIGHT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_points_to_the_side_it_lies_on() {
        let (arrow, sign) = (Some(true), Some(false));
        assert_eq!(arrow_side(&[arrow, sign, None, None]), Some(LEFT));
        assert_eq!(arrow_side(&[sign, arrow, None, None]), Some(RIGHT));
        let mut table = [None; 9];
        (table[4], table[5]) = (sign, arrow);
        assert_eq!(arrow_side(&table), Some(RIGHT));
        (table[4], table[5]) = (arrow, sign);
        assert_eq!(arrow_side(&table), Some(LEFT));
        table[0] = sign;
        assert_eq!(arrow_side(&table), None);
        assert_eq!(arrow_side(&[arrow, None, None, None]), None);
    }

    #[test]
    fn only_the_sixteen_dyes_color_a_marker() {
        for color in DYES {
            assert_eq!(dye(&format!("minecraft:{color}_dye")), Some(color));
        }
        for other in ["minecraft:bone_meal", "minecraft:red_wool", "other:red_dye"] {
            assert_eq!(dye(other), None);
        }
    }
}
