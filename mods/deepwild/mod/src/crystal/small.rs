//! The small crystals of the geodes. A druse has three looks, and a tall crystal is a column whose parts get thinner towards
//! its point, like an icicle.
use super::names;
use mod_api::*;

/// The sides that crystals grow on, and the way back to what they hold on to.
fn back(facing: &str) -> Option<([i32; 3], BlockFace)> {
    Some(match facing {
        "up" => ([0, -1, 0], BlockFace::Up),
        "down" => ([0, 1, 0], BlockFace::Down),
        "north" => ([0, 0, 1], BlockFace::North),
        "south" => ([0, 0, -1], BlockFace::South),
        "west" => ([1, 0, 0], BlockFace::West),
        "east" => ([-1, 0, 0], BlockFace::East),
        _ => return None,
    })
}
fn facing(face: Direction) -> &'static str {
    match face {
        Direction::Up => "up",
        Direction::Down => "down",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}
fn held(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, facing: &str) -> Option<bool> {
    let ([a, b, c], face) = back(facing)?;
    level.face_sturdy([x + a, y + b, z + c], face, SupportType::Full)
}
fn gone(level: &dyn LevelHost) -> Option<BlockState> {
    level.block_state_id("minecraft:air")
}

pub fn register(r: &mut dyn Registrar) {
    for name in names::DRUSE.into_iter().chain([names::BLACK_DRUSE]) {
        let key = r.block_key(name);
        r.block_part(key, Druse);
    }
    for name in names::POINTED.into_iter().chain([names::BLACK_POINTED]) {
        let key = r.block_key(name);
        r.block_part(key, Pointed(name));
    }
}

/// It looks different from place to place.
struct Druse;

#[mod_api::horizon_part]
impl BlockPart for Druse {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = e.context.pos;
        let luck = [x, y, z].iter().fold(7_u32, |n, v| (n ^ *v as u32).wrapping_mul(0x9E37_79B9).rotate_left(11));
        let look = ["druse", "cluster", "bud", "cluster"][luck as usize >> 5 & 3];
        let state = level.state_with_property(e.state, "facing", facing(e.context.face))?;
        Some(level.state_with_property(state, "look", look))
    }
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        held(level, e.pos, level.state_property(e.state, "facing")?)
    }
}

/// How many more parts of a column follow in its direction, at most two, and whether one is before it.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Column {
    after: u8,
    before: bool,
}
impl Column {
    fn part(self) -> &'static str {
        match self {
            Self { after: 0, .. } => "tip",
            Self { after: 1, .. } => "frustum",
            Self { before: true, .. } => "middle",
            _ => "base",
        }
    }
}

struct Pointed(&'static str);

impl Pointed {
    /// Whether a part of the same column is some blocks further on.
    fn goes_on(&self, level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, facing: &str, steps: i32) -> bool {
        let step = if facing == "up" { steps } else { -steps };
        level.block_state([x, y + step, z]).is_some_and(|state| {
            level.state_block(state) == Some(self.0) && level.state_property(state, "facing") == Some(facing)
        })
    }
    fn stands(&self, level: &dyn LevelHost, pos: BlockPos, facing: &str) -> Option<bool> {
        Some(self.goes_on(level, pos, facing, -1) || held(level, pos, facing)?)
    }
    fn shaped(&self, level: &dyn LevelHost, state: BlockState, pos: BlockPos, facing: &str) -> Option<BlockState> {
        let after = (1..=2).take_while(|n| self.goes_on(level, pos, facing, *n)).count() as u8;
        let column = Column { after, before: self.goes_on(level, pos, facing, -1) };
        level.state_with_property(state, "thickness", column.part())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Pointed {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let pos = e.context.pos;
        // On the side of a block or of a column it goes where it can.
        let ways = match e.context.face {
            Direction::Up => ["up", "down"],
            _ => ["down", "up"],
        };
        let way = ways.into_iter().find(|way| self.stands(level, pos, way) == Some(true));
        let Some(way) = way else { return Some(None) };
        let state = level.state_with_property(e.state, "facing", way)?;
        Some(self.shaped(level, state, pos, way))
    }
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        self.stands(level, e.pos, level.state_property(e.state, "facing")?)
    }
    /// Always answers, because the rule of the template knows nothing of columns.
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        let facing = level.state_property(e.state, "facing")?.to_owned();
        if !self.stands(level, e.pos, &facing)? {
            return gone(level);
        }
        self.shaped(level, e.state, e.pos, &facing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_gets_thinner_towards_its_point() {
        let column = |long: u8| -> Vec<_> {
            (0..long).map(|i| Column { after: (long - i - 1).min(2), before: i > 0 }.part()).collect()
        };
        assert_eq!(column(1), ["tip"]);
        assert_eq!(column(2), ["frustum", "tip"]);
        assert_eq!(column(5), ["base", "middle", "middle", "frustum", "tip"]);
    }
}
