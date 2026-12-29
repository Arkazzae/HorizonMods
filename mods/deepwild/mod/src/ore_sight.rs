//! The bonus of a Geode Cookie: ores nearby shine through the walls. Only the client draws them.
use crate::Pos;
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock, PoisonError};

/// How long the sight lasts, in ticks.
const LASTS: u8 = 200;
/// How far the sight reaches, in blocks.
const REACH: i32 = 12;
/// The ores are looked up again after so many ticks, or once the player stands elsewhere.
const LOOK: i32 = 20;
/// The light runs out from the player by so many blocks a tick, and fades over the last ticks.
const RUNS: f32 = 0.6;
const FADES: f32 = 30.;
/// The game takes 4096 lines and quads a view from all mods together.
const MOST: usize = 2500;

/// Ores and the colours they shine in. The last tag holds the ones that the others leave out.
const ORES: [(&str, u32); 9] = [
    ("minecraft:coal_ores", 0x8b93a6),
    ("minecraft:copper_ores", 0xe88a5c),
    ("minecraft:iron_ores", 0xe0b99a),
    ("minecraft:gold_ores", 0xfcd84a),
    ("minecraft:redstone_ores", 0xf2453a),
    ("minecraft:lapis_ores", 0x4b78e8),
    ("minecraft:diamond_ores", 0x5fe8dc),
    ("minecraft:emerald_ores", 0x3fdc74),
    ("minecraft:ores", 0xece2d6),
];

/// Tells the player's game to show the ores for so many ticks.
#[derive(PayloadCodec)]
struct Sense {
    ticks: u8,
}
static SENSE: OnceLock<ToClient<Sense>> = OnceLock::new();

/// Something to draw: how far it is from the player, its corners and its colour.
type Drawn<const N: usize> = (f32, [Pos; N], u32);
#[derive(Default)]
struct Sight {
    /// Ticks left, and ticks since the ores were looked up at `at`.
    left: u8,
    since: i32,
    at: Option<Pos>,
    edges: Vec<Drawn<2>>,
    faces: Vec<Drawn<4>>,
}
static SEEN: Mutex<Option<Sight>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Sense>(PayloadId("deepwild:ore_sight".into()), |sense, _| {
        let sight = Sight { left: sense.ticks, ..Sight::default() };
        *SEEN.lock().unwrap_or_else(PoisonError::into_inner) = Some(sight);
        Ok(())
    });
    let _ = SENSE.set(channel);
}

/// Belongs to the server: the player has eaten a cookie.
pub fn give(h: &mut dyn ServerHost, player: PlayerRef) {
    if let Some(channel) = SENSE.get() {
        let _ = channel.send(h, player, &Sense { ticks: LASTS });
    }
}

/// The corner of a block that lies `u` and `v` across from `at`, looking along `axis`.
fn across(at: Pos, axis: usize, [u, v]: [i32; 2]) -> Pos {
    let mut to = at;
    to[(axis + 1) % 3] += u;
    to[(axis + 2) % 3] += v;
    to
}

fn along(mut at: Pos, axis: usize) -> Pos {
    at[axis] += 1;
    at
}

/// The outlines of the veins, without lines and faces between two blocks of the same ore.
fn outline(ores: &BTreeMap<Pos, u32>, eye: [f64; 3]) -> (Vec<Drawn<2>>, Vec<Drawn<4>>) {
    let far = |pos: Pos| {
        let gaps = [0, 1, 2].map(|i| f64::from(pos[i]) + 0.5 - eye[i]);
        gaps.iter().map(|gap| gap * gap).sum::<f64>().sqrt() as f32
    };
    let (mut edges, mut faces) = (Vec::new(), Vec::new());
    let mut done = BTreeSet::new();
    for (&pos, &colour) in ores {
        let same = |at: Pos| ores.get(&at) == Some(&colour);
        for axis in 0..3 {
            for [u, v] in [[0, 0], [1, 0], [1, 1], [0, 1]] {
                let from = across(pos, axis, [u, v]);
                let around = [[0, 0], [-1, 0], [-1, -1], [0, -1]].map(|by| same(across(from, axis, by)));
                let count = around.iter().filter(|ore| **ore).count();
                let sharp = count % 2 == 1 || count == 2 && around[0] == around[2];
                if sharp && done.insert((from, axis, colour)) {
                    edges.push((far(pos), [from, along(from, axis)], colour));
                }
            }
            for side in [0, 1] {
                let mut next = pos;
                next[axis] += side * 2 - 1;
                if !same(next) {
                    let mut foot = pos;
                    foot[axis] += side;
                    let corners = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|by| across(foot, axis, by));
                    faces.push((far(pos), corners, colour));
                }
            }
        }
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    edges.truncate(MOST);
    faces.truncate(MOST);
    (edges, faces)
}

/// Every ore that the player at `eye` can sense.
fn ores(host: &dyn ClientHost, level: LevelRef, eye: [f64; 3]) -> BTreeMap<Pos, u32> {
    let middle = eye.map(|n| n.floor() as i32);
    let mut known: Vec<(BlockKey, Option<u32>)> = Vec::new();
    let mut found = BTreeMap::new();
    for x in -REACH..=REACH {
        for y in -REACH..=REACH {
            for z in -REACH..=REACH {
                if x * x + y * y + z * z > REACH * REACH {
                    continue;
                }
                let pos = [middle[0] + x, middle[1] + y, middle[2] + z];
                let Some(block) = level.block(host, pos) else {
                    continue;
                };
                let colour = known.iter().find(|(key, _)| *key == block).map(|(_, colour)| *colour);
                let colour = colour.unwrap_or_else(|| {
                    let mut tags = ORES.iter();
                    let tag = tags.find(|(tag, _)| host.block_in_tag(block, tag) == Some(true));
                    let colour = tag.map(|(_, colour)| *colour);
                    known.push((block, colour));
                    colour
                });
                if let Some(colour) = colour {
                    found.insert(pos, colour);
                }
            }
        }
    }
    found
}

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &mut dyn ClientHost) {
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    *seen = look(host, seen.take());
}

fn look(host: &dyn ClientHost, old: Option<Sight>) -> Option<Sight> {
    let mut sight = old.filter(|sight| sight.left > 0)?;
    let me = host.local_player()?.entity();
    let eye = me.eye_position(host)?;
    let at = Some(eye.map(|n| n.floor() as i32));
    if sight.left == LASTS {
        host.play_local_sound(&SoundPlay::ui("minecraft:block.amethyst_block.resonate"), 0);
    }
    sight.left -= 1;
    sight.since += 1;
    if sight.since > LOOK || sight.at != at {
        let ores = ores(host, me.level(host)?, eye);
        (sight.edges, sight.faces) = outline(&ores, eye);
        (sight.since, sight.at) = (0, at);
    }
    Some(sight)
}

/// Belongs to `client_player_logging_out`.
pub fn reset() {
    *SEEN.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// How bright an ore is, from 0 to 1: the light has to reach it, and thins out with the distance.
fn bright(left: f32, far: f32) -> f32 {
    let reached = ((f32::from(LASTS) - left) * RUNS - far).clamp(0., 1.);
    reached * (left / FADES).clamp(0., 1.) * (1. - 0.5 * far / REACH as f32).max(0.)
}

/// Belongs to `render_level_stage`.
pub fn draw(e: &mut RenderLevelStageEvent<'_>) {
    if e.stage != RenderLevelStage::AfterLevel {
        return;
    }
    let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(sight) = seen.as_ref() else {
        return;
    };
    let left = f32::from(sight.left);
    let tint = |colour: u32, far: f32, most: f32| ((bright(left, far) * most) as u32) << 24 | colour;
    let place = |pos: Pos| pos.map(f64::from);
    let faces: Vec<_> = sight
        .faces
        .iter()
        .map(|&(far, corners, colour)| {
            WorldQuad::new(corners.map(place), tint(colour, far, 64.), WorldDepth::ThroughWalls)
        })
        .collect();
    let edges: Vec<_> = sight
        .edges
        .iter()
        .map(|&(far, [from, to], colour)| {
            WorldLine::new(place(from), place(to), tint(colour, far, 255.), 3., WorldDepth::ThroughWalls)
        })
        .collect();
    // Another mod may have filled the view. The ores then wait for the next frame.
    let _ = e.draw.quads(&faces);
    let _ = e.draw.lines(&edges);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EYE: [f64; 3] = [0.; 3];

    #[test]
    fn a_vein_has_one_outline() {
        let vein = |cells: &[(Pos, u32)]| {
            let (edges, faces) = outline(&cells.iter().copied().collect(), EYE);
            [edges.len(), faces.len()]
        };
        assert_eq!(vein(&[([3, 0, 0], 1)]), [12, 6]);
        // Two blocks of the same ore are one box, twice as long: four of its edges have two parts.
        assert_eq!(vein(&[([3, 0, 0], 1), ([4, 0, 0], 1)]), [16, 10]);
        // Two different ores keep their own.
        assert_eq!(vein(&[([3, 0, 0], 1), ([4, 0, 0], 2)]), [24, 12]);
    }

    #[test]
    fn a_huge_vein_fits_into_the_view() {
        let cells = (0..4000).map(|i| ([i % 20 * 2, i / 20 % 20 * 2, i / 400 * 2], 1)).collect();
        let (edges, faces) = outline(&cells, EYE);
        assert_eq!([edges.len(), faces.len()], [MOST; 2]);
        assert!(edges.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    }

    #[test]
    fn the_light_runs_out_and_fades() {
        assert_eq!(bright(f32::from(LASTS), 0.), 0.);
        assert_eq!(bright(190., 11.), 0.);
        assert!(bright(150., 11.) > 0.5);
        assert!(bright(5., 11.) < bright(100., 11.));
        assert_eq!(bright(0., 0.), 0.);
    }
}
