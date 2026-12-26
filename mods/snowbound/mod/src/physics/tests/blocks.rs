//! The hill made of blocks, ridden the way the glue does it: a patch of columns in, two moves of the player out.

use super::hill::{Hill, OBSTACLES, trail};
use crate::physics::{
    Block, Blocks, Keys, Patch, Ride, RideEvent, RideGuard, RideInput, Saddle, Seat, Surface, TICK,
    Terrain, Vehicle,
};

type Vec3 = [f64; 3];
const HALF: f64 = 0.3;
const TALL: f64 = 1.8;
/// Step height of a player, as `max_step` in Horizon's movement.
const STEP: f64 = 0.6;

/// The hill as the prototype draws it: full blocks and on top a layer of snow in eighths.
pub struct BlockHill {
    /// Ground, the top of a trunk or a wall on it, and the surface, by column.
    columns: Vec<(f64, f64, Surface)>,
}

const WIDE: i32 = 88;
const LONG: i32 = 430;

impl BlockHill {
    /// With `layers` the ground goes by eighths of a block, without them by whole ones.
    pub fn new(layers: bool) -> Self {
        let hill = Hill::new();
        let steps = if layers { 8.0 } else { 1.0 };
        let mut columns = Vec::new();
        for z in 0..LONG {
            for x in 0..WIDE {
                let at = (f64::from(x) + 0.5, f64::from(z) + 0.5);
                let ground = (hill.height(at.0, at.1) * steps).floor() / steps;
                columns.push((ground, ground, hill.surface(at.0, at.1)));
            }
        }
        for [x, z, radius, high] in OBSTACLES {
            let wide = if *radius > 1.0 { 1 } else { 0 };
            let top = hill.height(*x, *z).floor() + high;
            for dx in -wide..=wide {
                for dz in -wide..=wide {
                    let column =
                        &mut columns[Self::index(x.floor() as i32 + dx, z.floor() as i32 + dz)];
                    column.1 = column.1.max(top);
                }
            }
        }
        Self { columns }
    }

    fn index(x: i32, z: i32) -> usize {
        (z.clamp(0, LONG - 1) * WIDE + x.clamp(0, WIDE - 1)) as usize
    }

    pub fn ground(&self, x: f64, z: f64) -> f64 {
        self.columns[Self::index(x.floor() as i32, z.floor() as i32)].0
    }
}

impl Blocks for BlockHill {
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        // the prototype's hill ends here, and so does the ride
        let wall = if (0..WIDE).contains(&x) && (0..LONG).contains(&z) {
            0.0
        } else {
            200.0
        };
        let (_, top, surface) = self.columns[Self::index(x, z)];
        Block {
            top: (top.max(wall) - f64::from(y)).clamp(0.0, 1.0),
            surface,
        }
    }
}

/// How far a box may go along one axis before it touches a block, as `Entity.collide` does it.
fn sweep(blocks: &impl Blocks, feet: Vec3, axis: usize, way: f64) -> f64 {
    let low = [feet[0] - HALF, feet[1], feet[2] - HALF];
    let high = [feet[0] + HALF, feet[1] + TALL, feet[2] + HALF];
    let (mut from, mut to) = (low, high);
    if way > 0.0 {
        to[axis] += way
    } else {
        from[axis] += way
    }
    let mut left = way;
    let e = 1e-7;
    for x in (from[0] + e).floor() as i32..=(to[0] - e).floor() as i32 {
        for y in (from[1] + e).floor() as i32 - 1..=(to[1] - e).floor() as i32 {
            for z in (from[2] + e).floor() as i32..=(to[2] - e).floor() as i32 {
                let top = blocks.block(x, y, z).top;
                let at = [x, y, z].map(f64::from);
                let end = [at[0] + 1.0, at[1] + top, at[2] + 1.0];
                let beside =
                    (0..3).all(|i| i == axis || (low[i] < end[i] - e && at[i] < high[i] - e));
                if top <= 0.0 || !beside {
                    continue;
                }
                if way > 0.0 && at[axis] >= high[axis] - e {
                    left = left.min(at[axis] - high[axis]);
                } else if way < 0.0 && end[axis] <= low[axis] + e {
                    left = left.max(end[axis] - low[axis]);
                }
            }
        }
    }
    if left * way <= 0.0 { 0.0 } else { left }
}

/// Whether a player can stand there without a block inside them.
pub fn fits(blocks: &impl Blocks, feet: Vec3) -> bool {
    let e = 1e-7;
    let cells = |from: f64, to: f64| (from + e).floor() as i32..=(to - e).floor() as i32;
    cells(feet[0] - HALF, feet[0] + HALF).all(|x| {
        cells(feet[2] - HALF, feet[2] + HALF).all(|z| {
            cells(feet[1] - 1.0, feet[1] + TALL).all(|y| {
                let top = blocks.block(x, y, z).top;
                top <= 0.0 || f64::from(y) + top <= feet[1] + e
            })
        })
    })
}

/// The game's own move of a player: up or down first, then sideways, then once more a step higher.
pub fn move_player(blocks: &impl Blocks, feet: &mut Vec3, way: Vec3) -> Vec3 {
    let slide = |mut at: Vec3, way: Vec3| {
        let order = if way[0].abs() >= way[2].abs() {
            [1, 0, 2]
        } else {
            [1, 2, 0]
        };
        for axis in order {
            at[axis] += sweep(blocks, at, axis, way[axis]);
        }
        at
    };
    let start = *feet;
    let mut to = slide(start, way);
    let far = |p: Vec3| (p[0] - start[0]).hypot(p[2] - start[2]);
    if far(to) + 1e-6 < way[0].hypot(way[2]) {
        let mut up = start;
        up[1] += sweep(blocks, start, 1, STEP);
        let mut stepped = slide(up, [way[0], 0.0, way[2]]);
        stepped[1] += sweep(blocks, stepped, 1, start[1] - stepped[1]);
        if far(stepped) > far(to) + 1e-6 {
            to = stepped;
        }
    }
    *feet = to;
    [to[0] - start[0], to[1] - start[1], to[2] - start[2]]
}

/// The two moves that take the driver along.
fn carry(blocks: &impl Blocks, ride: &Ride, body: &mut Vec3, patch: &Patch) {
    let over = ride.body_over(*body, patch);
    move_player(blocks, body, over);
    let down = ride.body_down(*body, patch);
    move_player(blocks, body, down);
}

/// What the glue does every tick on the driver's client.
pub fn drive(
    ride: &mut Ride,
    body: &mut Vec3,
    input: &RideInput,
    blocks: &impl Blocks,
) -> Vec<RideEvent> {
    let patch = Patch::read(blocks, ride.pos, ride.reach());
    let mut events = ride.step(input, &patch, None);
    carry(blocks, ride, body, &patch);
    events.extend(ride.settle(*body));
    events
}

/// Someone who follows the trail down: a rider looks along it, a sled driver steers with the keys.
pub fn follow(ride: &Ride) -> RideInput {
    let look = (trail(ride.pos[2] + 9.0) - ride.pos[0]).atan2(9.0);
    let off = if ride.vehicle.astride() {
        0.0
    } else {
        look - ride.heading
    };
    RideInput::from_keys(
        Keys {
            forward: true,
            left: off > 0.06,
            right: off < -0.06,
            ..Keys::default()
        },
        look,
        ride,
    )
}

/// Someone gets on at the given place, standing on the blocks.
pub fn mount(
    blocks: &BlockHill,
    vehicle: Vehicle,
    saddle: Saddle,
    x: f64,
    z: f64,
    heading: f64,
) -> (Ride, Vec3) {
    let patch = Patch::read(blocks, [x, blocks.ground(x, z), z], 5);
    let ride = Ride::mount(
        vehicle,
        saddle,
        [x, blocks.ground(x, z), z],
        heading,
        &patch,
    );
    let body = ride.body_target(&patch);
    (ride, body)
}

#[test]
fn blocks_ride_like_the_smooth_hill() {
    let smooth = Hill::new();
    for vehicle in Vehicle::ALL {
        // seconds down to the village on the smooth hill, then on snow layers, then on bare blocks
        let mut times = Vec::new();
        for kind in 0..3 {
            let blocks = BlockHill::new(kind == 1);
            let (mut ride, mut body) =
                mount(&blocks, vehicle, Saddle::Trapper, trail(24.0), 24.0, 0.0);
            let mut ticks = 0;
            while ride.pos[2] < 356.0 {
                ticks += 1;
                assert!(
                    ticks < 2000,
                    "{vehicle:?} kind {kind} is stuck at {:?}",
                    ride.pos
                );
                let input = follow(&ride);
                if kind == 0 {
                    ride.step(&input, &smooth, None);
                    continue;
                }
                drive(&mut ride, &mut body, &input, &blocks);
                let seat = ride.seat(Seat::Driver);
                let off = (body[0] - seat[0]).hypot(body[2] - seat[2]);
                assert!(
                    off < 0.05,
                    "{vehicle:?} kind {kind}: the driver is {off} beside the seat at {:?}",
                    ride.pos
                );
                // at the end of a ramp, 2.7 blocks high, the player still stands on its last block
                let high = body[1] - ride.pos[1];
                assert!(
                    (-1.0..2.8).contains(&high),
                    "{vehicle:?} kind {kind}: the driver is {high} above the ride"
                );
            }
            times.push(f64::from(ticks) / 20.0);
        }
        println!("{vehicle:?}: {times:?} s");
        assert!(
            (times[1] / times[0] - 1.0).abs() < 0.12,
            "{vehicle:?} on layers: {times:?}"
        );
        assert!(
            (times[2] / times[0] - 1.0).abs() < 0.25,
            "{vehicle:?} on blocks: {times:?}"
        );
    }
}

fn bumps(events: &[RideEvent]) -> bool {
    events.iter().any(|e| matches!(e, RideEvent::Bumped { .. }))
}

/// A flat field with a wall across it, two blocks high from z 20 on, and a lone post.
fn field(x: i32, y: i32, z: i32) -> Block {
    let high = if z >= 20 || (x == 8 && z == 10) { 3 } else { 1 };
    Block {
        top: if y < high { 1.0 } else { 0.0 },
        surface: Surface::Packed,
    }
}

#[test]
fn a_wall_stops_the_ride_and_the_player() {
    let mut ride = Ride::new(Vehicle::DogSled, Saddle::Trapper, [0.5, 1.0, 0.5], 0.0);
    let mut body = ride.body_target(&Patch::read(&field, ride.pos, 5));
    let forward = RideInput {
        throttle: 1.0,
        ..RideInput::default()
    };
    let mut bumped = false;
    for _ in 0..100 {
        bumped |= bumps(&drive(&mut ride, &mut body, &forward, &field));
        assert!(
            ride.pos[2] + 0.5 < 20.0 && body[2] + HALF <= 20.0,
            "{:?} {body:?}",
            ride.pos
        );
        assert!((ride.pos[1] - 1.0).abs() < 1e-9, "a wall is no ramp");
    }
    assert!(bumped, "14 blocks a second into a wall");
    assert!(
        ride.speed() < 1.0,
        "and nothing is left of them: {}",
        ride.speed()
    );
}

#[test]
fn a_reindeer_jumps_over_a_low_wall_and_a_sled_does_not() {
    let fence = |_: i32, y: i32, z: i32| Block {
        top: if y < 1 {
            1.0
        } else if y == 1 && z == 12 {
            1.5
        } else {
            0.0
        },
        surface: Surface::Packed,
    };
    for (vehicle, passes) in [(Vehicle::Reindeer, true), (Vehicle::Sled, false)] {
        let mut ride = Ride::new(vehicle, Saddle::Trapper, [0.5, 1.0, 0.5], 0.0);
        let mut body = ride.pos;
        for _ in 0..100 {
            // the jump is held on the way there and let go in front of it
            let near = ride.pos[2] < 9.0 && vehicle == Vehicle::Reindeer;
            let input = RideInput::from_keys(
                Keys {
                    forward: true,
                    action: near,
                    ..Keys::default()
                },
                0.0,
                &ride,
            );
            drive(&mut ride, &mut body, &input, &fence);
        }
        assert_eq!(body[2] > 14.0, passes, "{vehicle:?} ended at {body:?}");
    }
}

#[test]
fn something_the_ride_did_not_see_stops_it_too() {
    let flat = |_: i32, y: i32, _: i32| Block {
        top: if y < 1 { 1.0 } else { 0.0 },
        surface: Surface::Ice,
    };
    let patch = Patch::read(&flat, [0.0, 1.0, 0.0], 5);
    let mut ride = Ride::new(Vehicle::Sled, Saddle::Trapper, [0.0, 1.0, 0.0], 0.0);
    ride.vel = [0.0, 0.0, 12.0];
    ride.step(&RideInput::default(), &patch, None);
    // a boat in the way: the game moved the player only half as far
    let half = ride.pos[2] / 2.0;
    assert!(
        matches!(ride.settle([0.0, 1.0, half]), Some(RideEvent::Bumped { speed }) if speed > 11.0)
    );
    assert_eq!(ride.pos[2], half);
    assert!(ride.vel[2] <= 0.0);

    ride.vel = [0.0, 0.0, 12.0];
    assert_eq!(
        ride.settle([100.0, 50.0, 3.0]),
        None,
        "a teleport is no bump"
    );
    assert_eq!((ride.pos, ride.speed()), ([100.0, 50.0, 3.0], 0.0));
}

#[test]
fn riding_off_a_cliff_is_a_flight() {
    let cliff = |_: i32, y: i32, z: i32| Block {
        top: if y < if z < 15 { 30 } else { 10 } {
            1.0
        } else {
            0.0
        },
        surface: Surface::Packed,
    };
    let mut ride = Ride::new(Vehicle::DogSled, Saddle::Trapper, [0.5, 30.0, 0.5], 0.0);
    let mut body = ride.body_target(&Patch::read(&cliff, ride.pos, 5));
    let forward = RideInput {
        throttle: 1.0,
        ..RideInput::default()
    };
    let mut events = Vec::new();
    for _ in 0..80 {
        events.extend(drive(&mut ride, &mut body, &forward, &cliff));
        let below = cliff(0, body[1].floor() as i32, body[2].floor() as i32).top;
        assert!(
            body[1] >= body[1].floor() + below - 1e-6,
            "the driver is in the rock at {body:?}"
        );
    }
    assert!(events.contains(&RideEvent::TookOff));
    let hard = |e: &RideEvent| matches!(e, RideEvent::Landed { impact, .. } if *impact > 20.0);
    assert!(
        events.iter().any(hard),
        "20 blocks down is a hard landing: {events:?}"
    );
    assert!((ride.pos[1] - 10.0).abs() < 1e-9);
}

#[test]
fn crawling_over_a_cliff_is_a_fall_too() {
    let cliff = |_: i32, y: i32, z: i32| Block {
        top: if y < if z < 15 { 30 } else { 10 } {
            1.0
        } else {
            0.0
        },
        surface: Surface::Ice,
    };
    for vehicle in Vehicle::ALL {
        let mut ride = Ride::new(vehicle, Saddle::Trapper, [0.5, 30.0, 13.5], 0.0);
        let mut body = ride.body_target(&Patch::read(&cliff, ride.pos, 5));
        let mut fell = false;
        for _ in 0..120 {
            ride.vel[2] = ride.vel[2].clamp(1.5, 2.0);
            let before = ride.pos;
            fell |= drive(&mut ride, &mut body, &RideInput::default(), &cliff)
                .contains(&RideEvent::TookOff);
            let step = [ride.pos[1] - before[1], ride.pos[2] - before[2]];
            assert!(
                step[1] > -0.01,
                "{vehicle:?} was thrown back by {} at {:?}",
                step[1],
                ride.pos
            );
            assert!(
                step[0] > -1.6,
                "{vehicle:?} dropped {} in one tick",
                step[0]
            );
            assert!(
                ride.pos[2] >= 15.0 || ride.pos[1] > 29.99,
                "{vehicle:?} sank into the edge at {:?}",
                ride.pos
            );
        }
        assert!(
            fell && (ride.pos[1] - 10.0).abs() < 1e-9,
            "{vehicle:?} is at {:?}",
            ride.pos
        );
    }
}

#[test]
fn a_block_beside_a_diagonal_way_does_not_hold_the_driver() {
    let step = |x: i32, y: i32, z: i32| Block {
        top: if y < if x == 3 && z == 1 { 2 } else { 1 } {
            1.0
        } else {
            0.0
        },
        surface: Surface::Packed,
    };
    // the game goes along X first and meets the corner of the higher block, which the straight way misses
    let ride = Ride::new(Vehicle::Reindeer, Saddle::Trapper, [3.11, 1.0, 2.57], 0.8);
    let mut body = [2.698, 1.0, 2.162];
    let patch = Patch::read(&step, ride.pos, 5);
    carry(&step, &ride, &mut body, &patch);
    assert!(
        (body[0] - 3.11).abs() < 1e-9 && (body[2] - 2.57).abs() < 1e-9,
        "{body:?}"
    );
}

#[test]
fn a_driver_held_by_a_trunk_stands_on_the_ground() {
    // a trunk at x 1, z 5, and beside it ground one block higher than in front of it
    let trunk = |x: i32, y: i32, z: i32| Block {
        top: if y < if x == 1 && z == 5 {
            9
        } else if z == 5 {
            2
        } else {
            1
        } {
            1.0
        } else {
            0.0
        },
        surface: Surface::Packed,
    };
    let ride = Ride::new(Vehicle::Reindeer, Saddle::Trapper, [1.1, 2.0, 6.2], 0.0);
    let mut body = [1.1, 1.0, 6.6];
    let patch = Patch::read(&trunk, ride.pos, 5);
    carry(&trunk, &ride, &mut body, &patch);
    assert!(
        (body[2] - 6.3).abs() < 1e-6,
        "the trunk holds the driver: {body:?}"
    );
    assert!(body[1] < 1.41, "the driver hangs in the air at {body:?}");
}

#[test]
fn reversing_stays_at_a_walking_pace() {
    let flat = |_: i32, y: i32, _: i32| Block {
        top: if y < 1 { 1.0 } else { 0.0 },
        surface: Surface::Packed,
    };
    let patch = Patch::read(&flat, [0.0, 1.0, 0.0], 30);
    for vehicle in Vehicle::ALL {
        let mut ride = Ride::new(vehicle, Saddle::Trapper, [0.0, 1.0, 0.0], 0.0);
        ride.vel[2] = 4.0;
        for _ in 0..120 {
            let input = RideInput::from_keys(
                Keys {
                    back: true,
                    ..Keys::default()
                },
                0.0,
                &ride,
            );
            ride.step(&input, &patch, None);
        }
        assert!(
            (-2.6..-1.2).contains(&ride.forward_speed()),
            "{vehicle:?}: {}",
            ride.forward_speed()
        );
    }
}

#[test]
fn a_passenger_who_leans_helps_and_cargo_weighs() {
    let ice = |_: i32, y: i32, _: i32| Block {
        top: if y < 1 { 1.0 } else { 0.0 },
        surface: Surface::Packed,
    };
    let patch = Patch::read(&ice, [0.0, 1.0, 0.0], 60);
    let turned = |passenger, cargo, lean| {
        let mut ride = Ride::new(Vehicle::Sled, Saddle::Trapper, [0.0, 1.0, 0.0], 0.0);
        ride.load.passenger = passenger;
        ride.load.cargo = cargo;
        ride.vel[2] = 15.0;
        for _ in 0..20 {
            ride.step(
                &RideInput {
                    steer: 1.0,
                    lean,
                    ..RideInput::default()
                },
                &patch,
                None,
            );
        }
        ride.heading
    };
    let alone = turned(false, false, 1.0);
    assert_eq!(
        alone,
        turned(true, false, 0.0),
        "a passenger who sits still changes nothing"
    );
    assert!(turned(true, false, 1.0) > alone * 1.1);
    assert!(turned(true, false, -1.0) < alone * 0.9);
    assert!(turned(false, true, 0.0) < alone);
}

#[test]
fn a_faster_animal_runs_faster_and_the_guard_knows_it() {
    let flat = |_: i32, y: i32, _: i32| Block {
        top: if y == 0 { 1.0 } else { 0.0 },
        surface: Surface::Packed,
    };
    let mut ride = Ride::new(Vehicle::Reindeer, Saddle::Trapper, [0.5, 1.0, 0.5], 0.0);
    ride.pace = 1.18;
    let mut guard = RideGuard::new(Vehicle::Reindeer, Saddle::Trapper, ride.pos, 0.0);
    guard.pace = ride.pace;
    let input = RideInput {
        throttle: 1.0,
        ..RideInput::default()
    };
    for tick in 1..=200 {
        let terrain = Patch::read(&flat, ride.pos, ride.reach());
        ride.step(&input, &terrain, None);
        guard
            .plausible(ride.pos, f64::from(tick) * TICK, 0.0, &terrain)
            .unwrap();
    }
    assert!(ride.speed() > 12.5, "speed {}", ride.speed());
}
