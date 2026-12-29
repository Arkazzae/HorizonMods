//! What the pantry looks like and how it moves: the doors of the ice box, the roll of
//! the bread box, the fillings of jars, bunches of herbs and a heap of vegetables.
use crate::household::{self, Piece};
use crate::pantry_parts::{
    FILLS, Fill, GRIP, HOOKS, JARS, PIECES, SLATS, SPICES, STORE_LIMIT, TRACK,
};
use crate::stores::{Stock, name_of};
use crate::swing;
use mod_api::*;
use std::sync::{Mutex, OnceLock};

type Pos = [i32; 3];

const ICE_BOX: &str = "foodandfestivities:ice_box";
/// Pieces that hang on a wall.
const HANGING: [&str; 2] = ["spice_rack", "herb_rack"];
static FLAKE: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let ice_box = r.block_key(ICE_BOX);
    r.block_part(ice_box, Tall);
    for name in HANGING {
        let block = r.block_key(&format!("foodandfestivities:{name}"));
        r.block_part(block, Hanging);
    }
    let _ = FLAKE.set(r.particle_key("minecraft:snowflake"));
}

// ---------------------------------------------------------------- how it is placed

const SIDES: [&str; 4] = ["south", "west", "north", "east"];

/// The side that looks at a player.
fn toward(yaw: f32) -> &'static str {
    let quarter = (yaw / 90.).round() as i32;
    SIDES[(quarter + 2).rem_euclid(4) as usize]
}

struct Hanging;

#[mod_api::horizon_part]
impl BlockPart for Hanging {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = match (event.context.face, event.context.source) {
            (Direction::North, _) => "north",
            (Direction::South, _) => "south",
            (Direction::West, _) => "west",
            (Direction::East, _) => "east",
            (_, PlacementSource::Player { yaw, .. }) => toward(yaw),
            _ => return None,
        };
        Some(level.state_with_property(event.state, "facing", facing))
    }
}

/// An ice box is two blocks tall. The lower one keeps the contents and draws them all.
struct Tall;

fn is_ice_box(state: &str) -> bool {
    state
        .strip_prefix(ICE_BOX)
        .is_some_and(|rest| rest.starts_with('['))
}
fn is_upper(state: &str) -> bool {
    state.contains("half=upper")
}

/// The block that keeps the contents of a store.
pub fn foot(state: &str, [x, y, z]: Pos) -> Pos {
    [x, y - i32::from(is_upper(state)), z]
}

#[mod_api::horizon_part]
impl BlockPart for Tall {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context.pos;
        let above = level.block_state([at.x, at.y + 1, at.z]);
        if !above.is_some_and(|s| level.block_states().is_air(s) == Some(true)) {
            return Some(None);
        }
        let PlacementSource::Player { yaw, .. } = event.context.source else {
            return None;
        };
        Some(level.state_with_property(event.state, "facing", toward(yaw)))
    }

    // Writes are not allowed inside this notification. The other half follows after the tick.
    fn on_block_state_change(&self, side: LevelSide, e: &mut OnBlockStateChangeEvent) {
        let LevelSide::Server(level) = side else {
            return;
        };
        let (Some(old), Some(new)) = (level.state_string(e.old), level.state_string(e.new)) else {
            return;
        };
        let gone = is_ice_box(&old);
        if gone == is_ice_box(&new) {
            return;
        }
        if let Ok(mut changes) = CHANGES.lock() {
            changes.push(Change {
                dimension: e.dimension.key().id(),
                pos: [e.pos.x, e.pos.y, e.pos.z],
                state: if gone { old } else { new },
                gone,
            });
        }
    }
}

struct Change {
    dimension: &'static str,
    pos: Pos,
    state: String,
    gone: bool,
}
static CHANGES: Mutex<Vec<Change>> = Mutex::new(Vec::new());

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
        .extract_if(.., |c| c.dimension == level.dimension_id())
        .collect();
    drop(changes);
    for change in batch {
        settle_half(host, level, &change);
    }
}

fn settle_half(host: &mut dyn ServerHost, level: LevelRef, change: &Change) -> Option<()> {
    let state_at = |host: &dyn Host, pos| host.block_state_string(level.block_state(host, pos)?);
    let [x, y, z] = change.pos;
    if is_ice_box(&state_at(host, change.pos)?) == change.gone {
        return None;
    }
    let upper = is_upper(&change.state);
    let other = [x, if upper { y - 1 } else { y + 1 }, z];
    let there = state_at(host, other)?;
    let pair = is_ice_box(&there) && is_upper(&there) != upper;
    let next = match (change.gone, upper) {
        // The lower half drops the ice box with everything inside.
        (true, true) if pair => {
            let _ = level.destroy_block(host, other, true, None, false);
            return Some(());
        }
        (true, false) if pair => "minecraft:air".to_string(),
        (false, false)
            if host
                .block_states()
                .is_air(level.block_state(host, other)?)? =>
        {
            change
                .state
                .replace("half=lower", "half=upper")
                .replace("alternate=true", "alternate=false")
        }
        _ => return None,
    };
    let next = host.block_state_id(&next)?;
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    level.set_block(host, other, next, flags).ok()?;
    Some(())
}

// ------------------------------------------------------------------- how it opens

/// What a store sounds like when somebody opens and shuts it, and how high.
fn sounds(name: &str) -> ([&'static str; 2], f32) {
    match name {
        "ice_box" => (["block.barrel.open", "block.barrel.close"], 0.8),
        "bread_box" => (
            [
                "block.bamboo_wood_trapdoor.open",
                "block.bamboo_wood_trapdoor.close",
            ],
            1.1,
        ),
        "storage_jars" => (["block.bubble_column.bubble_pop", "block.glass.step"], 0.8),
        "spice_rack" => (["block.barrel.open", "block.barrel.close"], 1.5),
        "herb_rack" => (["block.azalea_leaves.hit"; 2], 1.2),
        _ => (["block.wood.hit"; 2], 1.1),
    }
}

/// Opens a store with its menu, and shuts it after the last guest.
pub fn lid(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: Pos,
    player: u128,
    open: bool,
) -> Option<()> {
    let level = host.level(dimension)?;
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    let &(name, _) = name_of(&state)?;
    let pos = foot(&state, pos);
    let moved = household::follow(host, level, pos, player, open)?;
    // Racks and crates have no lid, but they can be heard.
    if moved || !state.contains("alternate=") {
        let ([opens, shuts], pitch) = sounds(name);
        let sound = format!("minecraft:{}", if open { opens } else { shuts });
        let at = pos.map(|v| f64::from(v) + 0.5);
        level.play_sound(host, &sound, at, SoundSource::Blocks, 0.5, pitch);
    }
    Some(())
}

// ---------------------------------------------------------------- what moves by itself

/// Where the herbs hang on a rack that looks south.
const BUNCHES: [f32; 6] = [0., 0.2, 0., 1., 0.9, 0.4];
/// The push that herbs get when somebody hangs up or takes a bunch, in degrees a tick.
const TOUCH: [f32; 2] = [-1.6, 1.2];

pub fn ticks(name: &str) -> bool {
    matches!(name, "herb_rack" | "ice_box")
}

/// A point in the block of a piece that looks south, turned with the piece.
fn turn([x, y, z]: [f32; 3], facing: &str) -> [f32; 3] {
    let (sin, cos) = household::angle(facing).to_radians().sin_cos();
    let (x, z) = (x - 0.5, z - 0.5);
    [x * cos + z * sin + 0.5, y, z * cos - x * sin + 0.5]
}

/// Evenly spread numbers from 0 to 1, always the same for the same seed.
fn scatter(seed: u64) -> [f32; 2] {
    let mut v = seed.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    v ^= v >> 27;
    [v >> 48, (v >> 32) & 0xffff].map(|part| part as f32 / 65536.)
}

/// A client tick: herbs sway, and an open ice box lets the cold out.
pub fn live(host: &mut dyn ClientHost, name: &str, event: &BlockEntityClientTickEvent<'_>) {
    let (pos, state) = (event.pos, event.state);
    let states = host.block_states();
    let property = |key| state.property(&states, key).ok().flatten();
    let facing = property("facing").unwrap_or_default();
    if name == "herb_rack" {
        let [x0, y0, z0, x1, y1, z1] = BUNCHES;
        let [a, b] = [turn([x0, y0, z0], facing), turn([x1, y1, z1], facing)];
        let area = std::array::from_fn(|i| {
            let i3 = i % 3;
            f64::from(if i < 3 {
                a[i3].min(b[i3])
            } else {
                a[i3].max(b[i3])
            })
        });
        swing::swing(host, pos, area);
        return;
    }
    if property("half") == Some("upper") || property("alternate") != Some("true") {
        return;
    }
    let time = host
        .local_player()
        .and_then(|player| player.entity().level(host)?.game_time(host));
    let (Some(time), Some(&flake)) = (time, FLAKE.get()) else {
        return;
    };
    if time % 8 != 0 {
        return;
    }
    let [across, up] = scatter(time as u64);
    let from = turn([0.15 + 0.7 * across, 0.25 + 1.45 * up, 0.85], facing);
    let [x, _, z] = turn([0.5, 0., 1.], facing).map(|v| f64::from(v - 0.5) * 0.05);
    let at = std::array::from_fn(|i| f64::from(pos[i]) + f64::from(from[i]));
    host.add_particle(&ParticleOptions::simple(flake), at, [x, -0.02, z]);
}

/// Somebody changed what is in a store.
pub fn touched(name: &str, pos: Pos) {
    if name == "herb_rack" {
        swing::nudge(pos, TOUCH);
    }
}

// ------------------------------------------------------------------ what it shows

/// The room that the doors of an ice box take around it.
pub fn bounds(name: &str, bounds: &mut [f32; 6]) {
    if name == "ice_box" {
        for (bound, more) in bounds.iter_mut().zip([-1., 0., -1., 1., 1., 1.]) {
            *bound += more;
        }
    }
}

fn piece(name: &str) -> Option<&'static Piece> {
    PIECES.iter().find(|piece| piece.name == name)
}

pub fn draw(
    host: &dyn ClientHost,
    event: &mut BlockEntitySubmitEvent<'_>,
    name: &str,
    stock: &Stock,
) {
    let states = host.block_states();
    if event.state.property(&states, "half").ok().flatten() == Some("upper") {
        event.draw.keep();
        return;
    }
    let (pos, state) = (event.pos, event.state);
    if let Some(piece) = piece(name) {
        let things: Vec<_> = stock
            .iter()
            .map(|held| Some((held.clone()?, held.as_ref()?.count())))
            .collect();
        let open = household::show(host, event, piece, &things);
        let draw = &mut *event.draw;
        draw.push();
        household::face(host, draw, state);
        match name {
            "bread_box" => roll(draw, open),
            "storage_jars" => fill(host, draw, JARS, 0.5, stock),
            // The glass of these is so small that the filling lies over it.
            "spice_rack" => fill(host, draw, SPICES, -0.02, stock),
            _ => {}
        }
        draw.pop();
        household::settle(draw, pos);
        return;
    }
    let facing = state.property(&states, "facing").ok().flatten();
    let turned = household::angle(facing.unwrap_or_default());
    let draw = &mut *event.draw;
    draw.push();
    household::face(host, draw, state);
    if name == "herb_rack" {
        let lean = sway(pos, draw.partial(), turned);
        herbs(draw, stock, lean);
        draw.pop();
        return;
    }
    heap(host, draw, stock);
    draw.pop();
    draw.keep();
}

/// How far the slats of the bread box go up, in sixteenths.
const ROLL: f32 = 6.4;

/// The point on the track of the bread box after so many sixteenths, as height and depth.
fn on_track(mut way: f32) -> [f32; 2] {
    let mut at = TRACK[0];
    for &next in &TRACK[1..] {
        let [up, back] = [next[0] - at[0], next[1] - at[1]];
        let length = up.hypot(back);
        if way <= length {
            return [at[0] + up * way / length, at[1] + back * way / length];
        }
        way -= length;
        at = next;
    }
    at
}

fn roll(draw: &mut dyn BlockEntityDrawContext, open: f32) {
    for (i, slat) in SLATS.iter().enumerate() {
        let [y, z] = on_track(i as f32 + ROLL * open);
        draw.push();
        draw.translate([0., y / 16., z / 16.]);
        household::part(draw, slat, 0xffffff);
        if i == 0 {
            household::part(draw, GRIP, 0xffffff);
        }
        draw.pop();
    }
}

/// How much of a jar a number of things fills. The first few already show.
fn share(count: u32) -> f32 {
    (count as f32 / STORE_LIMIT as f32).min(1.).powf(0.4)
}

fn filling(host: &dyn Host, stack: &ItemStack) -> Option<&'static Fill> {
    let id = stack.item().id(host);
    let known = FILLS.iter().find(|fill| fill.item == id);
    known.or(FILLS.last())
}

/// Fills glasses, each one drawn `inset` away from its corner.
fn fill(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    glasses: &[[f32; 5]],
    inset: f32,
    stock: &Stock,
) {
    for (&[x, y, z, wide, high], held) in glasses.iter().zip(stock) {
        let Some(stack) = held else {
            continue;
        };
        let Some(fill) = filling(host, stack) else {
            continue;
        };
        let level = (high * share(stack.count())).round().clamp(1., high);
        let across = (wide - 2. * inset).round();
        let face = |(sprite, [u, v, ..]): (&'static str, [f32; 4]), tall: f32| {
            Some(CubeFace::new(sprite).with_uv([u, v, u + across, v + tall]))
        };
        let side = || face(fill.side, level);
        draw.cube(
            [x + inset, y, z + inset],
            [x + wide - inset, y + level, z + wide - inset],
            [None, face(fill.top, across), side(), side(), side(), side()],
            0xffffff,
        );
    }
}

/// The angles at which herbs hang, about the axes of their own rack. The wall stops them.
fn sway(pos: Pos, partial: f32, turned: f32) -> [f32; 2] {
    let [x, z] = swing::lean(pos, partial);
    let (sin, cos) = turned.to_radians().sin_cos();
    [(x * cos - z * sin).min(4.), x * sin + z * cos]
}

/// The size of a sprig, and how far it hangs under its hook.
const SPRIG: f32 = 0.45;
const STRING: f32 = 0.06;

fn herbs(draw: &mut dyn BlockEntityDrawContext, stock: &Stock, sway: [f32; 2]) {
    for (i, (&hook, held)) in HOOKS.iter().zip(stock).enumerate() {
        let Some(stack) = held else {
            continue;
        };
        let count = stack.count();
        let sprigs = 1 + i32::from(count > 16) + i32::from(count > 64);
        // No two bunches swing quite alike.
        let own = [1., 0.8, 1.15][i % 3];
        draw.push();
        draw.rotate_about([1., 0., 0.], sway[0] * own, hook);
        draw.rotate_about([0., 0., 1.], sway[1] * own, hook);
        for sprig in 0..sprigs {
            let aside = [0., -0.075, 0.075][sprig as usize % 3];
            let low = 0.03 * sprig as f32;
            for quarter in [45., -45.] {
                draw.push();
                draw.translate([
                    hook[0] + aside,
                    hook[1] - STRING - low - SPRIG / 2.,
                    hook[2] + 0.2 * aside.abs(),
                ]);
                draw.rotate_about([0., 1., 0.], quarter + 20. * sprig as f32, [0.; 3]);
                draw.rotate_about([0., 0., 1.], 180. + 60. * aside, [0.; 3]);
                draw.scale([SPRIG; 3]);
                draw.item(stack, ItemDisplayContext::Fixed, None, sprig);
                draw.pop();
            }
        }
        draw.pop();
    }
}

/// From how many on one more thing lies in the crate.
const HEAP: [u32; 6] = [1, 8, 32, 128, 384, 768];
/// Things that keep their shape instead of lying flat.
const ROUND: [&str; 3] = [
    "minecraft:pumpkin",
    "minecraft:melon",
    "foodandfestivities:barrel_cactus",
];

fn heap(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext, stock: &Stock) {
    for (i, held) in stock.iter().enumerate() {
        let Some(stack) = held else {
            continue;
        };
        // Three to a row, the front one first, and close enough that nothing sticks through a wall.
        let [across, back] = [(i % 3) as f32, (i / 3) as f32];
        let round = ROUND.contains(&stack.item().id(host).as_str());
        let [x, z] = if round {
            [4. + 4. * across, 10. - 4. * back]
        } else {
            [4.8 + 3.2 * across, 9.1 - 2.2 * back]
        };
        let lying = HEAP.iter().filter(|&&from| stack.count() >= from).count();
        let block = host.item_block(stack.item()).filter(|_| round);
        if let Some(block) = block {
            for k in 0..lying.div_ceil(3) {
                let size = 0.26;
                draw.push();
                draw.translate([x / 16., (1. + 16. * size * k as f32) / 16., z / 16.]);
                draw.rotate_about([0., 1., 0.], 12. - 24. * k as f32, [0.; 3]);
                draw.scale([size; 3]);
                draw.translate([-0.5, 0., -0.5]);
                draw.block(block, &[]);
                draw.pop();
            }
            continue;
        }
        for k in 0..lying {
            let step = k as f32;
            let [dx, dz] = scatter((i * 7 + k) as u64).map(|v| v - 0.5);
            draw.push();
            draw.translate([(x + dx) / 16., (1.4 + 1.2 * step) / 16., (z + dz) / 16.]);
            draw.rotate_about([0., 1., 0.], 180. + 70. * step + 25. * i as f32, [0.; 3]);
            draw.rotate_about([1., 0., 0.], 90. + 30. * dx, [0.; 3]);
            draw.scale([0.36; 3]);
            draw.item(stack, ItemDisplayContext::Fixed, None, k as i32);
            draw.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_upper_half_leads_to_the_lower() {
        let state = |half: &str| format!("{ICE_BOX}[alternate=false,facing=south,half={half}]");
        assert_eq!(foot(&state("upper"), [1, 5, 2]), [1, 4, 2]);
        assert_eq!(foot(&state("lower"), [1, 5, 2]), [1, 5, 2]);
        assert!(is_ice_box(&state("lower")) && !is_ice_box("foodandfestivities:ice_box_lamp"));
    }

    #[test]
    fn the_roll_stays_on_its_track() {
        let end = TRACK.last().copied().unwrap();
        for i in 0..=100 {
            let open = i as f32 / 100.;
            let slats: Vec<_> = (0..SLATS.len())
                .map(|slat| on_track(slat as f32 + ROLL * open))
                .collect();
            for pair in slats.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let apart = (a[0] - b[0]).hypot(a[1] - b[1]);
                assert!((0.7..1.01).contains(&apart), "{open}: {apart}");
                assert!(b[1] >= end[1]);
            }
        }
        assert_eq!(on_track(1000.), end);
    }

    #[test]
    fn a_fuller_jar_never_shows_less() {
        assert!(share(1) > 0. && share(STORE_LIMIT) == 1. && share(STORE_LIMIT * 2) == 1.);
        assert!((1..STORE_LIMIT).all(|count| share(count) < share(count + 1)));
    }

    #[test]
    fn a_piece_turns_with_its_block() {
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
        let front = [0.5, 0.2, 1.];
        assert!(near(turn(front, "south"), front));
        assert!(near(turn(front, "north"), [0.5, 0.2, 0.]));
        assert!(near(turn(front, "east"), [1., 0.2, 0.5]));
        assert!(near(turn(front, "west"), [0., 0.2, 0.5]));
        // The wall is behind the herbs, whichever way they look.
        for (facing, turned) in [
            ("south", 0.),
            ("east", 90.),
            ("north", 180.),
            ("west", -90.),
        ] {
            assert_eq!(household::angle(facing), turned);
        }
        assert!(toward(0.) == "north" && toward(90.) == "east" && toward(-90.) == "west");
    }
}
