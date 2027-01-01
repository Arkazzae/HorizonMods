//! What one does with a beam: mirrors turn it, a light catcher makes a redstone signal of it, and a sender makes a beam
//! of a redstone signal.
use super::{
    beam::{self, LOOKS as GLOWS},
    light::{SHAFT, SIDES, TUBE, beside, opposite},
};
use crate::Pos;
use mod_api::*;

const MIRROR: &str = "deepwild:mirror";
pub const CATCHER: &str = "deepwild:light_catcher";
pub const SENDER: &str = "deepwild:light_sender";
/// Where a mirror looks, in the order in which a click turns it: aslant between a way and the light from above, then
/// upright between two ways. One that hangs has the light from below.
const AIMS: [(&str, [usize; 2]); 8] = [
    ("north", [0, 2]),
    ("east", [0, 4]),
    ("south", [0, 3]),
    ("west", [0, 5]),
    ("north_east", [2, 4]),
    ("south_east", [3, 4]),
    ("south_west", [3, 5]),
    ("north_west", [2, 5]),
];
/// A catcher in the light looks this often, in ticks, whether the light still has a source, and a sender looks at its glass.
const LOOKS: i32 = 40;
const COUNTS: i32 = 20;

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(MIRROR);
    r.block_part(key, Mirror);
    let key = r.block_key(CATCHER);
    r.block_part(key, Catcher);
    let key = r.block_key(SENDER);
    r.block_part(key, Sender);
}

fn sides(aim: usize, hangs: bool) -> [usize; 2] {
    AIMS[aim].1.map(|side| if side == 0 { usize::from(hangs) } else { side })
}
fn mirror(aim: usize, hangs: bool, glow: &str) -> String {
    format!("{MIRROR}[aim={},glow={glow},hangs={hangs}]", AIMS[aim].0)
}
/// The two sides that a mirror joins, and its states by the light that is in it.
pub fn states(h: &dyn ServerHost) -> Option<Vec<([usize; 2], [BlockState; 9])>> {
    let all = (0..AIMS.len()).flat_map(|aim| [false, true].map(|hangs| (aim, hangs)));
    let row = |(aim, hangs)| {
        let glows = GLOWS.iter().map(|glow| h.block_state_id(&mirror(aim, hangs, glow)));
        Some((sides(aim, hangs), glows.collect::<Option<Vec<_>>>()?.try_into().ok()?))
    };
    all.map(row).collect()
}

fn spot(at: BlockPos) -> Pos {
    [at.x, at.y, at.z]
}
/// The direction somebody looks in, as a vector.
fn gaze(source: &PlacementSource) -> [f32; 3] {
    match source {
        PlacementSource::Player { yaw, pitch, .. } => {
            let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
            [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()]
        }
        PlacementSource::Directional { direction } => direction.normal().map(|v| v as f32),
        _ => [0., 0., 1.],
    }
}
/// The one of these sides that lies most in this direction.
fn towards(gaze: [f32; 3], sides: impl Iterator<Item = usize>) -> usize {
    let along = |side: &usize| SIDES[*side].1.iter().zip(gaze).map(|(by, v)| *by as f32 * v).sum::<f32>();
    sides.max_by(|a, b| along(a).total_cmp(&along(b))).unwrap_or(2)
}
/// How a new mirror stands: it turns the beam that is there already to where one looks. Without a beam it waits for light
/// from above, or from below when it hangs.
fn turned(beam: Option<usize>, gaze: [f32; 3], hangs: bool) -> (usize, bool) {
    let (from, hangs) = match beam.map(opposite) {
        Some(from) if from > 1 => (from, hangs),
        Some(from) => (0, from == 1),
        None => (0, hangs),
    };
    let to = towards(gaze, (2..6).filter(|side| from == 0 || side / 2 != from / 2));
    let aim = AIMS.iter().position(|(_, sides)| sides.contains(&from) && sides.contains(&to));
    (aim.unwrap_or(0), hangs)
}

struct Mirror;
#[mod_api::horizon_part]
impl BlockPart for Mirror {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let at = spot(e.context.pos);
        let hangs = match e.context.face {
            Direction::Down => true,
            Direction::Up => false,
            _ => e.context.hit[1] - f64::from(at[1]) > 0.5,
        };
        let falls = [at, beside(at, [0, 1, 0])].into_iter().any(|at| {
            let block = level.block_state(at).and_then(|state| level.state_block(state));
            matches!(block, Some(SHAFT | TUBE))
        });
        let beam = if falls { Some(1) } else { beam::way(e.dimension.key().id(), at) };
        let (aim, hangs) = turned(beam, gaze(&e.context.source), hangs);
        Some(level.block_state_id(&mirror(aim, hangs, GLOWS[0])))
    }
    fn use_without_item(&self, h: &mut dyn ServerHost, e: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let who = h.player(e.click.player)?.entity();
        let l = who.level(h)?;
        let at = e.click.pos;
        let (aim, hangs) = {
            let states = h.block_states();
            let is = |key| e.state.property(&states, key).ok()?;
            let aim = is("aim")?;
            (AIMS.iter().position(|(name, _)| *name == aim)?, is("hangs") == Some("true"))
        };
        // Somebody who sneaks turns it back.
        let by = if who.is_shift_key_down(h) == Some(true) { AIMS.len() - 1 } else { 1 };
        let state = h.block_state_id(&mirror((aim + by) % AIMS.len(), hangs, GLOWS[0]))?;
        l.set_block(h, at, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS).ok()?;
        beam::changed(l.dimension_id(), at);
        l.play_sound(h, "deepwild:block.mirror.turn", at.map(|v| f64::from(v) + 0.5), SoundSource::Blocks, 0.7, 1.);
        Some(InteractionResult::SuccessServer)
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        beam::under(level, spot(e.pos));
        Flow::Continue
    }
    fn update_shape(&self, _: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        beam::changed(e.dimension.key().id(), spot(e.pos));
        None
    }
    fn random_tick(&self, _: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        beam::lost(e.dimension.key().id(), spot(e.pos));
        Flow::Continue
    }
}

/// Gives a signal as strong as the light that falls into its eye.
struct Catcher;
#[mod_api::horizon_part]
impl BlockPart for Catcher {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let eye = opposite(towards(gaze(&e.context.source), 0..6));
        Some(level.block_state_id(&format!("{CATCHER}[facing={},power=0]", SIDES[eye].0)))
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        let at = spot(e.pos);
        if level.state_property(e.state, "power") != Some("0") {
            level.schedule_block_tick(at, e.state.block(), LOOKS);
        } else if e.old.block() != e.state.block() {
            beam::under(level, at);
        }
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        if level.state_property(e.state, "power") != Some("0") {
            level.schedule_block_tick(spot(e.pos), e.state.block(), LOOKS);
            beam::lost(e.dimension.key().id(), spot(e.pos));
        }
        Flow::Continue
    }
    fn is_signal_source(&self, _: &dyn LevelHost, e: &mut IsSignalSourceEvent) {
        e.source = true;
    }
    fn block_signal(&self, level: &dyn LevelHost, e: &mut BlockSignalEvent) {
        if !e.direct
            && let Some(power) = level.state_property(e.state, "power").and_then(|power| power.parse().ok())
        {
            e.signal = power;
        }
    }
}

struct Sender;
impl Sender {
    fn look(level: &dyn LevelTicksHost, dimension: &'static str, at: Pos, state: BlockState) {
        let way = level.state_property(state, "facing").and_then(|name| SIDES.iter().position(|(side, _)| *side == name));
        beam::send(dimension, at, way.unwrap_or(2), level.best_neighbor_signal(at).clamp(0, 15) as u8);
    }
}
#[mod_api::horizon_part]
impl BlockPart for Sender {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let way = towards(gaze(&e.context.source), 2..6);
        Some(level.block_state_id(&format!("{SENDER}[facing={},lit=false]", SIDES[way].0)))
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        level.schedule_block_tick(spot(e.pos), e.state.block(), 1);
        Flow::Continue
    }
    /// The glass may have grown, and after a restart nobody else says that it sends.
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        level.schedule_block_tick(spot(e.pos), e.state.block(), COUNTS);
        Self::look(level, e.dimension.key().id(), spot(e.pos), e.state);
        Flow::Continue
    }
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, e: &mut NeighborChangedEvent) {
        Self::look(level, e.dimension.key().id(), spot(e.pos), e.state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirror_joins_two_sides_that_meet() {
        for hangs in [false, true] {
            let all: Vec<_> = (0..AIMS.len()).map(|aim| sides(aim, hangs)).collect();
            assert!(all.iter().all(|[a, b]| a / 2 != b / 2));
            assert!(all.iter().enumerate().all(|(i, pair)| !all[..i].contains(pair)));
        }
        assert_eq!([sides(0, false), sides(0, true), sides(4, true)], [[0, 2], [1, 2], [2, 4]]);
    }

    #[test]
    fn a_new_mirror_turns_the_beam_to_where_one_looks() {
        let look = |yaw, pitch| gaze(&PlacementSource::Player { yaw, pitch, sneaking: false });
        let name = |(aim, hangs): (usize, bool)| (AIMS[aim].0, hangs);
        // Yaw 0 is south and -90 is east, and one looks down at what one places.
        assert_eq!(name(turned(None, look(0., 40.), false)), ("south", false));
        assert_eq!(name(turned(Some(1), look(-90., 60.), true)), ("east", false));
        assert_eq!(name(turned(Some(0), look(-90., 60.), false)), ("east", true));
        // A beam on its way east comes in from the west. Looking along it, one still has to choose a side.
        assert_eq!(name(turned(Some(4), look(-70., 30.), false)), ("south_west", false));
        assert_eq!(name(turned(Some(4), look(-120., 30.), false)), ("north_west", false));
        assert_eq!(towards(look(0., 80.), 0..6), 1);
    }
}
