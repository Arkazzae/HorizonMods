//! A whole whale in the ice. One block in the middle of it draws it all, and blocks that nobody sees stop whoever walks
//! into its body. Whoever breaks the one in the middle takes the whole whale apart.
use super::bed::{BEDS, Bed, HEART};
use crate::{Pos, cave::Block, mob_models::Statue, models::FROZEN_WHALE, place::Place};
use mod_api::*;
use std::sync::LazyLock;

pub const WHALE: &str = "deepwild:frozen_whale";
pub const HIDE: &str = "deepwild:frozen_whale_hide";
const TURNS: [&str; 8] = ["0", "1", "2", "3", "4", "5", "6", "7"];
/// How far somebody sees it, in blocks.
const SEEN: f64 = 128.;
/// No part of it is further from its block than this, to the sides, down and up.
const REACH: [f32; 3] = [12., 6., 8.];
/// Where the light around it is looked up: along it, up and across, from the middle of its block.
const LIT: [Pos; 11] = [
    [-7, 3, 0], [-4, 4, 0], [0, 4, 0], [4, 3, 0], [-6, 1, -4], [-2, 1, -4], [3, 1, -4], [-6, 1, 4], [-2, 1, 4], [3, 1, 4],
    [7, 2, 0],
];

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type("frozen_whale").blocks(&[WHALE]).build();
    r.block_entity_part(&kind, Frozen).expect("frozen whale renderer");
}

pub fn block(bed: Bed, place: Place) -> Block {
    (WHALE, vec![("bed", bed.name()), ("turn", TURNS[usize::from(place.turn & 7)])])
}
pub fn saved() -> Compound {
    Compound::from([("id".into(), Tag::String(WHALE.into()))])
}

/// How a whale lies, read from the name of its block state.
fn read(state: &str) -> Option<(Bed, Place)> {
    let rest = state.strip_prefix(WHALE)?;
    let get = |key: &str| rest.split(['[', ',', ']']).find_map(|part| part.strip_prefix(key)?.strip_prefix('='));
    let bed = BEDS.into_iter().find(|bed| Some(bed.name()) == get("bed"))?;
    let turn = TURNS.iter().position(|turn| Some(*turn) == get("turn"))?;
    Some((bed, Place { seed: 0, origin: [0; 3], turn: turn as u8 }))
}

/// From the middle of its block to the middle of the whale, and its yaw, pitch and roll in the world.
fn lies(bed: Bed, place: Place) -> ([f32; 3], [f32; 3]) {
    let [east, south] = [[1, 0], [0, 1]].map(|side| place.flat(side).map(f64::from));
    let flat = |[x, z]: [f64; 2]| [0, 1].map(|i| x * east[i] + z * south[i]);
    let [pitch, yaw, roll] = bed.turn();
    let (sin, cos) = yaw.to_radians().sin_cos();
    let [x, z] = flat([sin, cos]);
    // In a mirrored crevasse it leans to its other side.
    let mirrored = east[0] * south[1] - east[1] * south[0];
    let [a, up, b] = bed.off();
    let [a, b] = flat([a, b]);
    ([a, up, b].map(|v| v as f32), [x.atan2(z).to_degrees(), pitch, roll * mirrored].map(|v| v as f32))
}

/// Takes the body away once its middle is broken.
pub fn broken(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) -> Option<()> {
    let (bed, place) = read(&h.block_state_string(e.state)?)?;
    let l = h.players().acting_player()?.entity().level(h)?;
    let air = h.block_state_id("minecraft:air")?;
    for (i, off) in bed.body().keys().enumerate() {
        let [x, y, z] = place.world(*off);
        let at = [e.pos[0] + x, e.pos[1] + y, e.pos[2] + z];
        if l.block(h, at).is_none_or(|block| block.id(h).to_string() != HIDE) {
            continue;
        }
        // Some of them burst, so that it falls to pieces and doesn't just vanish.
        if i % 5 == 0 {
            let _ = l.destroy_block(h, at, false, None, false);
        } else {
            let _ = l.set_block(h, at, air, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS);
        }
    }
    Some(())
}

struct Frozen;
#[mod_api::horizon_part]
impl BlockPart for Frozen {}
#[mod_api::horizon_part]
impl BlockEntityPart for Frozen {
    fn block_entity_view_distance(&self, _: &dyn ClientHost, e: &mut BlockEntityViewDistanceEvent<'_>) {
        e.distance = SEEN;
    }
    fn block_entity_render_bounding_box(&self, _: &dyn ClientHost, e: &mut BlockEntityRenderBoundingBoxEvent<'_>) {
        let [side, down, up] = REACH;
        *e.bounds = [-side, -down, -side, 1. + side, 1. + up, 1. + side];
    }
    fn block_entity_submit(&self, h: &dyn ClientHost, e: &mut BlockEntitySubmitEvent<'_>) {
        static STATUE: LazyLock<Statue> = LazyLock::new(|| Statue::new(&FROZEN_WHALE));
        let Some((bed, place)) = h.block_state_string(e.state).and_then(|state| read(&state)) else { return };
        let Some(level) = h.client_session().client_level() else { return };
        // Its own block is dark, so it takes the light of the brightest place around it.
        let light = |layer: LightLayer| {
            let spots = LIT.iter().filter_map(|off| {
                let [x, y, z] = place.world(*off);
                level.brightness(h, layer, [e.pos[0] + x, e.pos[1] + y, e.pos[2] + z])
            });
            spots.max().unwrap_or(0) as u32 * 16
        };
        let light = light(LightLayer::Sky) | light(LightLayer::Block) << 8;
        let ([x, y, z], [yaw, pitch, roll]) = lies(bed, place);
        let draw = &mut *e.draw;
        draw.push();
        draw.set_light(light);
        draw.translate([x + 0.5, y + 0.5, z + 0.5]);
        draw.rotate_about([0., 1., 0.], yaw, [0.; 3]);
        draw.rotate_about([1., 0., 0.], pitch, [0.; 3]);
        draw.rotate_about([0., 0., 1.], roll, [0.; 3]);
        draw.translate([0., -(HEART as f32) * FROZEN_WHALE.scale / 16., 0.]);
        if let Err(error) = STATUE.draw(draw) {
            eprintln!("deepwild: a frozen whale could not be drawn: {error}");
        }
        draw.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Place = Place { seed: 0, origin: [0; 3], turn: 0 };

    fn named((name, properties): Block) -> String {
        let list: Vec<_> = properties.iter().map(|(key, value)| format!("{key}={value}")).collect();
        format!("{name}[{}]", list.join(","))
    }

    #[test]
    fn a_state_says_how_it_lies() {
        for (bed, turn) in BEDS.into_iter().flat_map(|bed| (0..8).map(move |turn| (bed, turn))) {
            let place = Place { turn, ..HERE };
            assert_eq!(read(&named(block(bed, place))), Some((bed, place)));
        }
        assert_eq!(read("deepwild:frozen_whale_hide[high=4]"), None);
        assert_eq!(read("minecraft:packed_ice"), None);
    }

    /// The model and the blocks that stop somebody turn together.
    #[test]
    fn it_lies_where_its_body_is() {
        for (bed, turn) in BEDS.into_iter().flat_map(|bed| (0..8).map(move |turn| (bed, turn))) {
            let place = Place { turn, ..HERE };
            let (off, [yaw, pitch, roll]) = lies(bed, place);
            // A point along the back, on the middle line of the whale.
            let spot = |[x, y, z]: [f32; 3]| {
                let (s, c) = roll.to_radians().sin_cos();
                let [x, y] = [x * c - y * s, x * s + y * c];
                let (s, c) = pitch.to_radians().sin_cos();
                let [y, z] = [y * c - z * s, y * s + z * c];
                let (s, c) = yaw.to_radians().sin_cos();
                let [z, x] = [z * c - x * s, z * s + x * c];
                [x + off[0], y + off[1], z + off[2]].map(|v| (v + 0.5).floor() as i32)
            };
            for point in [[0., 0., 0.], [0., 0., 3.5], [0., 0., -3.], [0., 1., 1.], [0., -0.8, 1.], [0., 0., -5.]] {
                let at = spot(point);
                assert!(bed.body().contains_key(&place.local(at)), "{bed:?} {turn}: {point:?} is at {at:?}");
            }
            // One fin reaches further up than the other, so a mirrored whale has to lean to its other side.
            let tips = [-1., 1.].map(|side| spot([side * 2.6, 0., 1.5]));
            for at in tips {
                let local = place.local(at);
                let near = bed.body().keys().any(|[x, y, z]| (x - local[0]).abs() + (y - local[1]).abs() + (z - local[2]).abs() < 2);
                assert!(near, "{bed:?} {turn}: {at:?}");
            }
        }
    }
}
