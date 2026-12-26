pub const LAYERS: u8 = 3;

/// The sides of a block in the order of its properties.
const SIDES: [&str; 4] = ["north", "east", "south", "west"];

/// What a block that isn't full offers to the snow, seen from above. Directions go north, east, south, west.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bed {
    /// The lower half of a block.
    Slab,
    /// A trapdoor that is shut and lies on the floor.
    Lid,
    /// Which quarters are high: north-west, north-east, south-west, south-east. The others are half as high.
    Stairs([bool; 4]),
    /// The sides on which it goes on.
    Fence([bool; 4]),
    Wall {
        post: bool,
        sides: [Arm; 4],
    },
    Gate {
        /// It bars the way from north to south, so its bar goes from west to east.
        along_x: bool,
        open: bool,
        /// Between walls it hangs a bit lower.
        low: bool,
    },
}

/// How high a wall goes on to one of its sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Arm {
    #[default]
    None,
    Low,
    Tall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Bare,
    Floor,
    Plant(u8),
    Partial(Bed),
    Snow(u8),
}

fn property<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    state
        .split_once('[')?
        .1
        .trim_end_matches(']')
        .split(',')
        .filter_map(|s| s.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}

pub fn surface(state: &str, solid: bool) -> Surface {
    let name = state
        .split('[')
        .next()
        .unwrap_or_default()
        .trim_start_matches("minecraft:");
    if name.contains("glass")
        || name == "ice"
        || name.ends_with("_ice")
        || property(state, "waterlogged") == Some("true")
    {
        return Surface::Bare;
    }
    if name == "snow" {
        return Surface::Snow(
            property(state, "layers")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1),
        );
    }
    if let Some(bed) = bed(state, name) {
        return Surface::Partial(bed);
    }
    if solid
        || name.ends_with("_leaves")
        || name.ends_with("_slab")
        || name.ends_with("_stairs")
        || (name.ends_with("_trapdoor") && property(state, "open") == Some("false"))
    {
        return Surface::Floor;
    }
    match name {
        "brown_mushroom" | "red_mushroom" => Surface::Plant(2),
        "allium" | "azure_bluet" | "blue_orchid" | "bush" | "cornflower" | "dandelion"
        | "dead_bush" | "fern" | "firefly_bush" | "large_fern" | "lilac" | "lily_of_the_valley"
        | "oxeye_daisy" | "peony" | "poppy" | "rose_bush" | "short_dry_grass" | "short_grass"
        | "sunflower" | "sweet_berry_bush" | "tall_dry_grass" | "tall_grass" | "wither_rose" => {
            Surface::Plant(LAYERS)
        }
        _ if name.ends_with("_sapling") || name.ends_with("_tulip") => Surface::Plant(LAYERS),
        _ => Surface::Bare,
    }
}

fn bed(state: &str, name: &str) -> Option<Bed> {
    let is = |key, value| property(state, key) == Some(value);
    match () {
        () if name.ends_with("_slab") => property(state, "type")
            .is_none_or(|t| t == "bottom")
            .then_some(Bed::Slab),
        () if name.ends_with("_trapdoor") => {
            (!is("half", "top") && !is("open", "true")).then_some(Bed::Lid)
        }
        () if name.ends_with("_stairs") => (!is("half", "top")).then(|| Bed::Stairs(steps(state))),
        () if name.ends_with("_fence_gate") => Some(Bed::Gate {
            along_x: matches!(property(state, "facing"), None | Some("north" | "south")),
            open: is("open", "true"),
            low: is("in_wall", "true"),
        }),
        () if name.ends_with("_fence") => Some(Bed::Fence(SIDES.map(|side| is(side, "true")))),
        () if name.ends_with("_wall") => Some(Bed::Wall {
            post: !is("up", "false"),
            sides: SIDES.map(|side| match property(state, side) {
                Some("low") => Arm::Low,
                Some("tall") => Arm::Tall,
                _ => Arm::None,
            }),
        }),
        () => None,
    }
}

/// The high quarters of stairs whose steps look up.
fn steps(state: &str) -> [bool; 4] {
    let facing = property(state, "facing").unwrap_or("north");
    let front = SIDES.iter().position(|side| *side == facing).unwrap_or(0);
    let (left, right) = ((front + 3) % 4, (front + 1) % 4);
    // The two sides of the block at which each quarter lies.
    [[0, 3], [0, 1], [2, 3], [2, 1]].map(|quarter| {
        let at = |side| quarter.contains(&side);
        match property(state, "shape").unwrap_or("straight") {
            "outer_left" => at(front) && at(left),
            "outer_right" => at(front) && at(right),
            "inner_left" => at(front) || at(left),
            "inner_right" => at(front) || at(right),
            _ => at(front),
        }
    })
}

/// A box from corner to corner.
pub type Pixels = [[i32; 3]; 2];

/// A layer of snow on a surface, as in the game.
const LAYER: i32 = 2;

/// One box of snow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heap {
    pub at: Pixels,
    /// It hangs over its edge, so one can see it from below.
    pub hangs: bool,
}

const fn lies(from: [i32; 3], to: [i32; 3]) -> Heap {
    Heap {
        at: [from, to],
        hangs: false,
    }
}

const fn hangs(from: [i32; 3], to: [i32; 3]) -> Heap {
    Heap {
        at: [from, to],
        hangs: true,
    }
}

/// Snow on a block that stands in the position below.
pub fn heaps(bed: Bed, layers: u8) -> Vec<Heap> {
    let n = i32::from(layers.clamp(1, LAYERS));
    let flat =
        |[x0, z0, x1, z1]: [i32; 4], foot: i32| lies([x0, foot, z0], [x1, foot + LAYER * n, z1]);
    match bed {
        Bed::Slab => vec![flat([0, 0, 16, 16], -8)],
        Bed::Lid => vec![flat([0, 0, 16, 16], -13)],
        Bed::Stairs(high) => {
            let low = high.map(|high| !high);
            let up = quarters(high).into_iter().map(|area| flat(area, 0));
            up.chain(quarters(low).into_iter().map(|area| flat(area, -8)))
                .collect()
        }
        // On a thin top it stays a thin ridge, a pixel wider than the wood.
        Bed::Fence(sides) => {
            let post = hangs([5, 0, 5], [11, n, 11]);
            let arms = (0..4)
                .filter(|side| sides[*side])
                .map(|side| arm(side, [6, 10], 5, [-1, n - 1], true));
            std::iter::once(post).chain(arms).collect()
        }
        Bed::Wall { post, sides } => {
            let arms = (0..4).filter_map(|side| {
                let foot = match sides[side] {
                    Arm::None => return None,
                    Arm::Low => -2,
                    Arm::Tall => 0,
                };
                Some(arm(
                    side,
                    [5, 11],
                    if post { 4 } else { 8 },
                    [foot, foot + n + 1],
                    false,
                ))
            });
            let post = post.then(|| lies([4, 0, 4], [12, n + 1, 12]));
            post.into_iter().chain(arms).collect()
        }
        Bed::Gate { along_x, open, low } => {
            let foot = if low { -3 } else { 0 };
            let across = |[a0, y0, b0]: [i32; 3], [a1, y1, b1]: [i32; 3]| {
                if along_x {
                    hangs([a0, y0, b0], [a1, y1, b1])
                } else {
                    hangs([b0, y0, a0], [b1, y1, a1])
                }
            };
            let posts = [
                across([0, foot, 6], [3, foot + n, 10]),
                across([13, foot, 6], [16, foot + n, 10]),
            ];
            let bar = across([3, foot - 1, 6], [13, foot + n - 1, 10]);
            posts.into_iter().chain((!open).then_some(bar)).collect()
        }
    }
}

/// From the edge of the block to the post: `wide` across, `long` along, `high` up. Sides go north, east, south, west.
fn arm(side: usize, wide: [i32; 2], long: i32, high: [i32; 2], over: bool) -> Heap {
    let along = if matches!(side, 0 | 3) {
        [0, long]
    } else {
        [16 - long, 16]
    };
    let (x, z) = if side % 2 == 0 {
        (wide, along)
    } else {
        (along, wide)
    };
    Heap {
        at: [[x[0], high[0], z[0]], [x[1], high[1], z[1]]],
        hangs: over,
    }
}

/// Quarters of a block, north-west, north-east, south-west and south-east, in as few rectangles as it takes.
fn quarters(mut set: [bool; 4]) -> Vec<[i32; 4]> {
    const PAIRS: [([usize; 2], [i32; 4]); 4] = [
        ([0, 1], [0, 0, 16, 8]),
        ([2, 3], [0, 8, 16, 16]),
        ([0, 2], [0, 0, 8, 16]),
        ([1, 3], [8, 0, 16, 16]),
    ];
    const SINGLE: [[i32; 4]; 4] = [[0, 0, 8, 8], [8, 0, 16, 8], [0, 8, 8, 16], [8, 8, 16, 16]];
    if set == [true; 4] {
        return vec![[0, 0, 16, 16]];
    }
    let mut out = Vec::new();
    for (pair, area) in PAIRS {
        if pair.iter().all(|i| set[*i]) {
            pair.iter().for_each(|i| set[*i] = false);
            out.push(area);
        }
    }
    out.extend((0..4).filter(|i| set[*i]).map(|i| SINGLE[i]));
    out
}

/// Snow on level ground or around a plant.
pub const fn bank(layers: u8) -> Heap {
    lies([0, 0, 0], [16, LAYER * layers as i32, 16])
}

/// The sides of a box: down, up, north, south, west, east.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Side {
    pub const ALL: [Self; 6] = [
        Self::Down,
        Self::Up,
        Self::North,
        Self::South,
        Self::West,
        Self::East,
    ];

    pub const fn step(self) -> [i32; 3] {
        match self {
            Self::Down => [0, -1, 0],
            Self::Up => [0, 1, 0],
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }

    /// The axis it looks along, and whether towards its upper end.
    const fn axis(self) -> (usize, bool) {
        match self {
            Self::Down => (1, false),
            Self::Up => (1, true),
            Self::North => (2, false),
            Self::South => (2, true),
            Self::West => (0, false),
            Self::East => (0, true),
        }
    }
}

/// One side of a heap that can be seen: its corners counter-clockwise from outside, and where they are on the texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub side: Side,
    pub corners: [[i32; 3]; 4],
    pub on_texture: [[i32; 2]; 4],
}

/// The sides of a heap between two heights. `hidden` says whether something else covers a side, given the box it bounds.
pub fn faces(
    heap: &Heap,
    [from, to]: [i32; 2],
    hidden: &dyn Fn(Side, Pixels) -> bool,
) -> Vec<Face> {
    let [low, high] = heap.at;
    let cut = [
        [low[0], low[1].max(from), low[2]],
        [high[0], high[1].min(to), high[2]],
    ];
    let seen = |side: &Side| match side {
        Side::Down => heap.hangs && (from..to).contains(&low[1]),
        Side::Up => high[1] > from && high[1] <= to,
        _ => cut[0][1] < cut[1][1],
    };
    let face = |side: Side| {
        let ([x0, y0, z0], [x1, y1, z1]) = (cut[0], cut[1]);
        let corners = match side {
            Side::Down => [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            Side::Up => [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            Side::North => [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
            Side::South => [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
            Side::West => [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
            Side::East => [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
        };
        // The texture lies on the world, so that it goes on from one heap to the next.
        let top = (16 - y1).rem_euclid(16).min(16 - (y1 - y0));
        let on_texture = corners.map(|[x, y, z]| match side {
            Side::Down | Side::Up => [x, z],
            Side::North | Side::South => [x, top + y1 - y],
            Side::West | Side::East => [z, top + y1 - y],
        });
        Face {
            side,
            corners,
            on_texture,
        }
    };
    Side::ALL
        .into_iter()
        .filter(seen)
        .filter(|side| !hidden(*side, heap.at))
        .map(face)
        .collect()
}

/// Whether one side of a box lies on this box, whole. The other one may be of the position beside it.
pub fn covers(other: Pixels, side: Side, own: Pixels) -> bool {
    let (axis, up) = side.axis();
    let touches = if up {
        other[0][axis] == own[1][axis]
    } else {
        other[1][axis] == own[0][axis]
    };
    touches
        && (0..3)
            .filter(|i| *i != axis)
            .all(|i| other[0][i] <= own[0][i] && other[1][i] >= own[1][i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dry_surfaces_with_room_get_snow() {
        for s in [
            "minecraft:ice",
            "minecraft:packed_ice",
            "minecraft:glass",
            "minecraft:stone_slab[type=bottom,waterlogged=true]",
        ] {
            assert_eq!(surface(s, true), Surface::Bare);
        }
        assert_eq!(
            surface("minecraft:oak_trapdoor[open=true]", false),
            Surface::Bare
        );
        assert_eq!(
            surface("minecraft:oak_stairs[facing=north,shape=outer_left]", false),
            Surface::Partial(Bed::Stairs([true, false, false, false]))
        );
        assert_eq!(
            surface("minecraft:oak_slab[type=top]", false),
            Surface::Floor
        );
        assert_eq!(surface("minecraft:snow[layers=5]", false), Surface::Snow(5));
        assert_eq!(surface("minecraft:fern", false), Surface::Plant(3));
    }

    fn area(heaps: &[Heap]) -> i32 {
        heaps
            .iter()
            .map(|Heap { at: [a, b], .. }| (b[0] - a[0]) * (b[2] - a[2]))
            .sum()
    }

    #[test]
    fn stairs_are_covered_whole_whatever_their_shape() {
        for bits in 0..16 {
            let high = [0, 1, 2, 3].map(|i| bits >> i & 1 == 1);
            let heaps = heaps(Bed::Stairs(high), 2);
            assert_eq!(area(&heaps), 256, "{high:?}");
            assert!(heaps.len() <= 4);
            for (i, heap) in heaps.iter().enumerate() {
                assert!(heap.at[0][1] == 0 || heap.at[0][1] == -8);
                for other in &heaps[i + 1..] {
                    let apart = [0, 2].iter().any(|a| {
                        heap.at[1][*a] <= other.at[0][*a] || other.at[1][*a] <= heap.at[0][*a]
                    });
                    assert!(apart, "{high:?}: {heap:?} {other:?}");
                }
            }
        }
    }

    #[test]
    fn heaps_grow_with_every_layer_and_stay_in_their_place() {
        let walls = Bed::Wall {
            post: true,
            sides: [Arm::Low, Arm::Tall, Arm::None, Arm::Low],
        };
        let gate = Bed::Gate {
            along_x: true,
            open: false,
            low: true,
        };
        for bed in [
            Bed::Slab,
            Bed::Lid,
            Bed::Stairs([true, true, false, false]),
            Bed::Fence([true; 4]),
            walls,
            gate,
        ] {
            let tops = [1, 2, 3].map(|n| heaps(bed, n).iter().map(|h| h.at[1][1]).max());
            assert!(tops[0] < tops[1] && tops[1] < tops[2], "{bed:?} {tops:?}");
            // What the settings of a snowfall can't give doesn't grow into the sky.
            assert_eq!(heaps(bed, 8), heaps(bed, 3));
            for Heap { at: [a, b], .. } in heaps(bed, 3) {
                assert!(
                    (0..3).all(|i| a[i] < b[i]) && a[1] >= -16 && b[1] <= 6,
                    "{bed:?}"
                );
                assert!(
                    [a[0], a[2], b[0], b[2]]
                        .iter()
                        .all(|v| (0..=16).contains(v)),
                    "{bed:?}"
                );
            }
        }
    }

    #[test]
    fn an_open_gate_lets_people_through_the_snow_too() {
        let gate = |open| {
            heaps(
                Bed::Gate {
                    along_x: true,
                    open,
                    low: false,
                },
                3,
            )
            .len()
        };
        assert_eq!([gate(false), gate(true)], [3, 2]);
    }

    #[test]
    fn faces_look_outwards_and_end_at_the_edge_of_the_section() {
        let fence = heaps(Bed::Fence([true, false, true, false]), 3);
        for heap in &fence {
            let whole = faces(heap, [-16, 16], &|_, _| false);
            assert_eq!(whole.len(), 6);
            for face in &whole {
                let [a, b, c, _] = face.corners;
                let along = |p: [i32; 3], q: [i32; 3]| [0, 1, 2].map(|i| q[i] - p[i]);
                let (u, v) = (along(a, b), along(b, c));
                let cross = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let step = face.side.step();
                assert_eq!(cross.map(i32::signum), step, "{:?}", face.side);
                assert!(
                    face.on_texture
                        .iter()
                        .flatten()
                        .all(|v| (0..=16).contains(v)),
                    "{face:?}"
                );
            }
            // The two halves show as much of the sides as the whole, and every top and bottom once.
            let halves = [[-16, 0], [0, 16]].map(|cut| faces(heap, cut, &|_, _| false));
            let count = |side: Side| halves.iter().flatten().filter(|f| f.side == side).count();
            assert_eq!([count(Side::Up), count(Side::Down)], [1, 1], "{heap:?}");
            for face in &halves[0] {
                assert!(face.corners.iter().all(|c| c[1] <= 0));
            }
        }
    }

    #[test]
    fn a_side_is_hidden_only_where_the_neighbour_is_as_high() {
        let [own] = heaps(Bed::Slab, 2)[..] else {
            panic!()
        };
        let beside = |n: u8| {
            let [a, b] = heaps(Bed::Slab, n)[0].at;
            [[a[0] + 16, a[1], a[2]], [b[0] + 16, b[1], b[2]]]
        };
        assert!(covers(beside(2), Side::East, own.at) && covers(beside(3), Side::East, own.at));
        assert!(!covers(beside(1), Side::East, own.at) && !covers(beside(2), Side::West, own.at));
    }
}
