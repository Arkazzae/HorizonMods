//! What furniture and kitchens have in common: leaves that ease open with their
//! menu, and things on a shelf.
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, RwLock};

type Pos = [i32; 3];
type Models = HashMap<&'static str, ModelRef>;

/// A part that moves when its piece opens. Points and lengths are in blocks, seen
/// from the south.
pub struct Leaf {
    pub model: &'static str,
    pub hinge: [f32; 3],
    pub axis: [f32; 3],
    pub degrees: f32,
    pub slide: [f32; 3],
}

/// A point on which a thing stands or lies, and the size of a dish there.
pub struct Spot {
    pub at: [f32; 3],
    pub scale: f32,
    pub lies: bool,
    /// The leaf that carries it.
    pub leaf: Option<usize>,
}

/// A piece with its moving leaves and the things that it shows.
pub struct Piece {
    pub name: &'static str,
    pub leaves: &'static [Leaf],
    pub spots: &'static [Spot],
    /// Whether the things stay out of sight until it opens.
    pub hides: bool,
}

static MODELS: LazyLock<RwLock<Models>> = LazyLock::new(Default::default);

/// Finds the models of the moving parts, again after each change of resources.
pub fn load(host: &dyn ClientHost, names: &[&'static str]) {
    let assets = host.render_assets();
    let found = names.iter().filter_map(|&name| {
        let model = assets.model(&Identifier::parse(name).ok()?);
        let model = model.map_err(|why| eprintln!("{name}: {why:?}")).ok()?;
        Some((name, model))
    });
    let found = found.collect();
    if let Ok(mut models) = MODELS.write() {
        *models = found;
    }
}

/// Draws one of the moving parts under the current pose.
pub fn part(draw: &mut dyn BlockEntityDrawContext, name: &str, tint: u32) {
    let model = MODELS.read().ok().and_then(|m| m.get(name).copied());
    if let Some(model) = model {
        let mut options = TerrainModelOptions::default();
        options.tint = tint;
        let _ = draw.terrain_model(model, options);
    }
}

/// How far a piece has turned from the south, in degrees.
pub fn angle(facing: &str) -> f32 {
    match facing {
        "west" => -90.,
        "north" => 180.,
        "east" => 90.,
        _ => 0.,
    }
}

/// Turns what is drawn next with its block.
pub fn face(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext, state: BlockState) {
    let states = host.block_states();
    let facing = state.property(&states, "facing").ok().flatten();
    draw.rotate_about(
        [0., 1., 0.],
        angle(facing.unwrap_or_default()),
        [0.5, 0., 0.5],
    );
}

/// Asks a tag of items. Any mod may add its own things to it.
pub fn is_in(host: &dyn Host, stack: &ItemStack, tag: &str) -> bool {
    let tag = Identifier::parse(tag)
        .ok()
        .and_then(|id| host.tags().key(&id));
    tag.and_then(|tag| host.tags().is_in_tag(stack.item(), tag)) == Some(true)
}

/// The items that stand on their base, as any mod may list them.
const UPRIGHT: &str = "c:stands_upright";
/// The height at which such a dish stands, for a dish of its full size.
const DISH: f32 = 0.342;
/// The pictures of items fill more of a shelf than the models of dishes.
const FLAT: f32 = 0.7;

/// Puts a few of the same thing on a shelf, one behind the other or in a pile.
pub fn put(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    spot: &Spot,
    stack: &ItemStack,
    count: u32,
) {
    let dish = is_in(host, stack, UPRIGHT);
    let (scale, rise) = if dish {
        (spot.scale, DISH)
    } else {
        (FLAT * spot.scale, 0.5)
    };
    // One of a kind, half a stack, more than a stack.
    let row = if dish {
        1
    } else {
        1 + (count > 16) as i32 + (count > 64) as i32
    };
    for i in 0..row {
        let ([x, y, z], step) = (spot.at, i as f32);
        draw.push();
        // The front of an item looks north in this view, as in an item frame.
        if spot.lies && !dish {
            draw.translate([x, y + scale / 32. * (1. + 2. * step), z]);
            draw.rotate_about([0., 1., 0.], 180. + 25. * step, [0.; 3]);
            draw.rotate_about([1., 0., 0.], 90., [0.; 3]);
        } else {
            draw.translate([x, y + rise * scale, z - 0.09 * step]);
            draw.rotate_about([0., 1., 0.], 180., [0.; 3]);
        }
        draw.scale([scale; 3]);
        draw.item(stack, ItemDisplayContext::Fixed, None, i);
        draw.pop();
    }
}

struct Motion {
    open: bool,
    from: f32,
    since: f64,
    ticks: f64,
}

impl Motion {
    /// Quick at first and gentle at the end, like the lid of a chest.
    fn at(&self, now: f64) -> f32 {
        let left = 1. - ((now - self.since) / self.ticks).clamp(0., 1.) as f32;
        let goal = f32::from(self.open);
        goal + (self.from - goal) * left.powi(3)
    }
}

static MOTIONS: LazyLock<Mutex<HashMap<Pos, Motion>>> = LazyLock::new(Default::default);

/// How far a piece is open, from 0 to 1. A change of `open` takes this many ticks. A piece
/// that comes into view stands still.
pub fn openness(pos: Pos, open: bool, now: f64, ticks: f64) -> f32 {
    let Ok(mut motions) = MOTIONS.lock() else {
        return f32::from(open);
    };
    let motion = motions.entry(pos).or_insert(Motion {
        open,
        from: f32::from(open),
        since: f64::NEG_INFINITY,
        ticks,
    });
    if motion.open != open {
        let from = motion.at(now);
        *motion = Motion {
            open,
            from,
            since: now,
            ticks,
        };
    }
    motion.at(now)
}

/// The ticks that a door takes.
const SWING: f64 = 10.;

/// Draws the leaves of a piece and the things in its places, each with its number.
/// Tells how far it is open.
pub fn show(
    host: &dyn ClientHost,
    event: &mut BlockEntitySubmitEvent<'_>,
    piece: &Piece,
    things: &[Option<(ItemStack, u32)>],
) -> f32 {
    let states = host.block_states();
    let open = event.state.property(&states, "alternate").ok().flatten() == Some("true");
    let (pos, state) = (event.pos, event.state);
    let draw = &mut *event.draw;
    let open = openness(pos, open, draw.animation_time(), SWING);
    draw.push();
    face(host, draw, state);
    for leaf in piece.leaves {
        draw.push();
        draw.translate(leaf.slide.map(|v| v * open));
        draw.rotate_about(leaf.axis, leaf.degrees * open, leaf.hinge);
        part(draw, leaf.model, 0xffffff);
        draw.pop();
    }
    if open > 0. || !piece.hides {
        for (spot, thing) in piece.spots.iter().zip(things) {
            let Some((stack, count)) = thing else {
                continue;
            };
            draw.push();
            if let Some(leaf) = spot.leaf.and_then(|leaf| piece.leaves.get(leaf)) {
                draw.translate(leaf.slide.map(|v| v * open));
            }
            put(host, draw, spot, stack, *count);
            draw.pop();
        }
    }
    draw.pop();
    open
}

/// Whether nothing at this place moves any more. The first moment of a motion looks like
/// the end of the last one, so the picture alone does not tell.
fn is_still(pos: Pos, now: f64) -> bool {
    MOTIONS.lock().is_ok_and(|motions| {
        let motion = motions.get(&pos);
        motion.is_none_or(|motion| now >= motion.since + motion.ticks)
    })
}

/// Lets the game keep the picture of a piece once it stands still.
pub fn settle(draw: &mut dyn BlockEntityDrawContext, pos: Pos) {
    if is_still(pos, draw.animation_time()) {
        draw.keep();
    }
}

/// Opens a piece with its menu, and shuts it once nobody looks inside. Tells whether it
/// moved, or nothing while somebody else still has it open.
pub fn follow(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    player: u128,
    open: bool,
) -> Option<bool> {
    let others = || {
        let viewers = host.block_entity(level, pos)?.viewers(host)?;
        let gone = host.player(player);
        Some(viewers.into_iter().any(|p| Some(p) != gone))
    };
    if !open && others() == Some(true) {
        return None;
    }
    let value = if open { "true" } else { "false" };
    let state = level.block_state(host, pos)?;
    let next = state.with(&host.block_states(), "alternate", value);
    Some(next.is_ok_and(|next| {
        next != state && level.set_block(host, pos, next, BlockUpdateFlags::CLIENTS) == Ok(true)
    }))
}

/// Forgets the world that the client leaves.
pub fn reset() {
    if let Ok(mut motions) = MOTIONS.lock() {
        motions.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_eases_open_and_turns_back_halfway() {
        let pos = [1, -2, 3];
        assert_eq!(openness(pos, false, 100., 10.), 0.);
        assert!(is_still(pos, 100.));
        // The door still looks shut in the first moment, but it is on its way.
        assert_eq!(openness(pos, true, 100., 10.), 0.);
        assert!(!is_still(pos, 100.) && is_still(pos, 110.));
        let half = openness(pos, true, 105., 10.);
        assert!(half > 0.5 && half < 1.);
        // Shutting starts where the door is.
        assert_eq!(openness(pos, false, 105., 10.), half);
        assert!(openness(pos, false, 107., 10.) < half);
        assert_eq!(openness(pos, false, 115., 10.), 0.);
        // An open door that comes into view does not swing.
        assert_eq!(openness([9; 3], true, 0., 10.), 1.);
    }
}
