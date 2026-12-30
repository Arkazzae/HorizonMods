use super::*;
use crate::place::Dice;

pub(super) struct Plan {
    pub rooms: Vec<Room>,
    pub ways: Vec<Way>,
}

impl Plan {
    pub fn new(seed: u64, version: Version) -> Self {
        if version == Version::Original {
            return Self {
                rooms: ROOMS.into(),
                ways: WAYS.into(),
            };
        }
        let mut dice = Dice(seed);
        let mut rooms = ROOMS.to_vec();
        // Keep the crack and the mother's fighting space as anchors. The
        // gate has a straight run on either side for a two-block-wide keeper.
        for (index, x, z) in [
            (FIRST, (28, 35), (82, 86)),
            (EGGS, (51, 60), (82, 86)),
            (LAKE, (82, 87), (57, 65)),
            (LARDER, (81, 91), (25, 38)),
            (HALL, (41, 46), (34, 38)),
        ] {
            let room = &mut rooms[index];
            room.at[0] = dice.roll(x.0, x.1);
            room.at[2] = dice.roll(z.0, z.1);
            for size in &mut room.size {
                *size *= 0.94 + dice.unit() * 0.18;
            }
        }
        let mut ways = Vec::new();
        let mut connect = |a, b, by, wide| {
            ways.push(Way {
                ends: [a, b],
                by,
                wide,
                door: false,
            });
        };
        connect(0, FIRST, [20, 25, dice.roll(84, 89)], 2.8);
        // Approach the nursery on the dry side of the first pool.
        let z = rooms[FIRST].at[2].min(rooms[EGGS].at[2]) - dice.roll(0, 1);
        connect(FIRST, EGGS, [43, 20, z], 3.);
        connect(EGGS, LAKE, [dice.roll(70, 76), 16, dice.roll(76, 86)], 3.);
        connect(LAKE, LARDER, [dice.roll(86, 96), 13, 46], 3.2);
        // Sometimes the larder is a dead end off the acid lake. Elsewhere
        // it is the only way around the keeper, or a second loop.
        let branch = dice.roll(0, 2);
        if branch != 0 {
            connect(
                LARDER,
                HALL,
                [dice.roll(69, 77), 11, dice.roll(18, 30)],
                3.2,
            );
        }
        if branch != 1 {
            connect(LAKE, HALL, [dice.roll(66, 72), 10, dice.roll(30, 39)], 3.);
        }
        // Side nurseries can join up around the far wall of the arena.
        let count = dice.roll(0, 3);
        if count > 0 {
            let west = rooms.len();
            rooms.push(room(
                [dice.roll(9, 14), 17, dice.roll(48, 57)],
                [8., 10., 9.],
                0.65,
            ));
            connect(FIRST, west, [dice.roll(11, 18), 20, 68], 2.9);
            if count > 1 {
                let north = rooms.len();
                rooms.push(room([dice.roll(13, 27), 12, 10], [10., 8., 7.], 0.85));
                connect(west, north, [dice.roll(6, 12), 14, 28], 3.);
                if dice.roll(0, 1) == 1 {
                    connect(north, HALL, [32, 10, 14], 3.);
                }
                if count > 2 {
                    let east = rooms.len();
                    rooms.push(room([dice.roll(68, 76), 12, 10], [9., 7., 7.], 0.85));
                    connect(LARDER, east, [85, 13, 13], 3.);
                    if dice.roll(0, 1) == 1 {
                        connect(north, east, [46, 12, 6], 2.8);
                    }
                }
            }
        }
        let (source, x, y) = if dice.roll(0, 1) == 1 {
            (EGGS, dice.roll(43, 46), 14)
        } else {
            (FIRST, dice.roll(37, 40), 16)
        };
        ways.push(Way {
            ends: [source, HALL],
            by: [x, y, dice.roll(63, 66)],
            wide: 2.2,
            door: true,
        });
        Self { rooms, ways }
    }
}
