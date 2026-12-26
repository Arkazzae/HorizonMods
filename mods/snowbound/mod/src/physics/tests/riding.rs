//! What a ride does in a driver's hands, on plain ground.

use super::blocks::drive;
use crate::physics::{
    Block, Blocks, Keys, Patch, Ride, RideEvent, RideInput, Saddle, Surface, Terrain, Trail,
    Vehicle,
};
use std::f64::consts::FRAC_PI_2;

const FORWARD: Keys = Keys {
    forward: true,
    back: false,
    left: false,
    right: false,
    action: false,
};

fn flat(surface: Surface) -> impl Fn(i32, i32, i32) -> Block {
    move |_, y, _| Block {
        top: if y < 1 { 1.0 } else { 0.0 },
        surface,
    }
}

/// A slope that falls by one block in `run` towards +Z, built of layers.
fn slope(run: f64, surface: Surface) -> impl Fn(i32, i32, i32) -> Block {
    move |_, y, z| {
        let ground = 100.0 - ((f64::from(z) + 0.5) / run * 8.0).floor() / 8.0;
        Block {
            top: (ground - f64::from(y)).clamp(0.0, 1.0),
            surface,
        }
    }
}

fn start(vehicle: Vehicle, blocks: &impl Blocks, y: f64) -> (Ride, [f64; 3]) {
    let terrain = Patch::read(blocks, [0.5, y, 0.5], 5);
    let ride = Ride::mount(vehicle, Saddle::Trapper, [0.5, y, 0.5], 0.0, &terrain);
    let body = ride.body_target(&terrain);
    (ride, body)
}

fn ride_for(
    ticks: u32,
    keys: Keys,
    look: f64,
    ride: &mut Ride,
    body: &mut [f64; 3],
    blocks: &impl Blocks,
) {
    for _ in 0..ticks {
        let input = RideInput::from_keys(keys, look, ride);
        drive(ride, body, &input, blocks);
    }
}

#[test]
fn a_sled_is_pushed_at_a_walk_and_an_animal_runs() {
    let speeds = Vehicle::ALL.map(|vehicle| {
        let ground = flat(Surface::Packed);
        let (mut ride, mut body) = start(vehicle, &ground, 1.0);
        ride_for(160, FORWARD, 0.0, &mut ride, &mut body, &ground);
        ride.speed()
    });
    println!("on the flat: {speeds:?}");
    // a player walks at 4.3 and sprints at 5.6
    assert!((4.0..5.0).contains(&speeds[0]));
    assert!(speeds[1..].iter().all(|v| *v > 8.0));
}

#[test]
fn a_sled_stays_where_it_was_left_and_slides_off_a_real_slope() {
    let slid = |run: f64, surface| {
        let hill = slope(run, surface);
        let (mut ride, mut body) = start(Vehicle::Sled, &hill, 100.0);
        ride_for(200, Keys::default(), 0.0, &mut ride, &mut body, &hill);
        ride.pos[2] - 0.5
    };
    assert_eq!(slid(16.0, Surface::Packed), 0.0, "one block in sixteen");
    assert!(slid(4.0, Surface::Packed) > 20.0, "one block in four");
    assert!(slid(16.0, Surface::Ice) > 5.0, "ice holds nothing");
}

#[test]
fn a_sled_left_at_speed_slides_on_but_not_far() {
    let slides = |loose| {
        let ground = flat(Surface::Packed);
        let (mut ride, mut body) = start(Vehicle::Sled, &ground, 1.0);
        ride.vel[2] = 10.0;
        ride.loose = loose;
        ride_for(600, Keys::default(), 0.0, &mut ride, &mut body, &ground);
        assert_eq!(ride.speed(), 0.0);
        ride.pos[2]
    };
    let [held, loose] = [false, true].map(slides);
    println!("slides {held:.1} with a driver and {loose:.1} without");
    assert!((8.0..30.0).contains(&loose) && held > loose * 1.4);
}

#[test]
fn a_mount_runs_where_its_rider_looks() {
    let ground = flat(Surface::Packed);
    for look in [0.6, -2.0, 3.0] {
        let (mut ride, mut body) = start(Vehicle::Reindeer, &ground, 1.0);
        ride_for(60, FORWARD, look, &mut ride, &mut body, &ground);
        let off = (ride.heading - look).rem_euclid(std::f64::consts::TAU);
        assert!(
            off.min(std::f64::consts::TAU - off) < 0.03,
            "looks along {look}, runs along {}",
            ride.heading
        );
    }
    // left alone turns it to the left of the look
    let (mut ride, mut body) = start(Vehicle::Reindeer, &ground, 1.0);
    ride_for(
        60,
        Keys {
            left: true,
            ..Keys::default()
        },
        0.0,
        &mut ride,
        &mut body,
        &ground,
    );
    assert!(
        (1.0..FRAC_PI_2 + 0.1).contains(&ride.heading) && ride.speed() > 5.0,
        "{}",
        ride.heading
    );
    // and a sled doesn't care where its driver looks
    let (mut ride, mut body) = start(Vehicle::Sled, &ground, 1.0);
    ride_for(60, FORWARD, 2.0, &mut ride, &mut body, &ground);
    assert_eq!(ride.heading, 0.0);
}

#[test]
fn a_jump_held_longer_goes_higher() {
    let ground = flat(Surface::Packed);
    let high = |held: u32| {
        let (mut ride, mut body) = start(Vehicle::Reindeer, &ground, 1.0);
        ride_for(
            held,
            Keys {
                action: true,
                ..FORWARD
            },
            0.0,
            &mut ride,
            &mut body,
            &ground,
        );
        assert!(!ride.airborne, "it leaps only when the key is let go");
        let mut top = 1.0_f64;
        for _ in 0..40 {
            ride_for(1, FORWARD, 0.0, &mut ride, &mut body, &ground);
            top = top.max(ride.pos[1]);
        }
        top - 1.0
    };
    let [short, full, late] = [high(1), high(10), high(60)];
    println!("jumps: {short:.2} {full:.2} {late:.2}");
    assert!(short > 0.25 && short < 0.6, "a tap is a hop");
    assert!((1.6..2.2).contains(&full), "over a fence");
    assert!(late < full);
}

#[test]
fn whatever_floats_crosses_a_lake_slowly() {
    // land up to z 10, then water up to y 1.89 with a bottom far below, land again from z 30
    let lake = |_: i32, y: i32, z: i32| match (10..30).contains(&z) {
        true if y == 1 => Block {
            top: 0.44,
            surface: Surface::Water,
        },
        true => Block {
            top: if y < -20 { 1.0 } else { 0.0 },
            surface: Surface::Bare,
        },
        false => Block {
            top: if y < 2 { 1.0 } else { 0.0 },
            surface: Surface::Packed,
        },
    };
    for vehicle in Vehicle::ALL {
        let (mut ride, mut body) = start(vehicle, &lake, 2.0);
        let (mut lowest, mut wet) = (2.0_f64, 0);
        for _ in 0..600 {
            ride_for(1, FORWARD, 0.0, &mut ride, &mut body, &lake);
            lowest = lowest.min(ride.pos[1]);
            wet += u32::from((15.0..25.0).contains(&ride.pos[2]));
            if ride.pos[2] > 34.0 {
                break;
            }
        }
        assert!(ride.pos[2] > 34.0, "{vehicle:?} drowned at {:?}", ride.pos);
        assert!(lowest > 1.3, "{vehicle:?} sank to {lowest}");
        let pace = 10.0 / (f64::from(wet) / 20.0);
        println!("{vehicle:?} swims at {pace:.1}");
        assert!((1.0..5.5).contains(&pace), "{vehicle:?} swims at {pace}");
    }
}

#[test]
fn a_ride_dropped_under_water_comes_up() {
    let sea = |_: i32, y: i32, _: i32| match y {
        5 => Block {
            top: 0.44,
            surface: Surface::Water,
        },
        _ => Block {
            top: if y < -10 { 1.0 } else { 0.0 },
            surface: Surface::Bare,
        },
    };
    let ride = Ride::mount(
        Vehicle::Sled,
        Saddle::Trapper,
        [0.5, 4.0, 0.5],
        0.0,
        &Patch::read(&sea, [0.5, 4.0, 0.5], 5),
    );
    assert_eq!(ride.pos[1], 5.44);
}

#[test]
fn a_waterfall_is_no_wall() {
    let fall = |_: i32, y: i32, z: i32| match (y, z) {
        (..1, _) => Block {
            top: 1.0,
            surface: Surface::Packed,
        },
        // the glue gives water a top only where it ends
        (3, 8) => Block {
            top: 0.44,
            surface: Surface::Water,
        },
        _ => Block::default(),
    };
    let (mut ride, mut body) = start(Vehicle::DogSled, &fall, 1.0);
    ride_for(60, FORWARD, 0.0, &mut ride, &mut body, &fall);
    assert!(ride.pos[2] > 14.0, "{:?}", ride.pos);
}

#[test]
fn a_sled_scrapes_along_a_bare_path() {
    let path = flat(Surface::Bare);
    for (vehicle, pace) in [
        (Vehicle::Sled, 1.2..2.5),
        (Vehicle::DogSled, 4.0..7.0),
        (Vehicle::Reindeer, 9.0..12.0),
    ] {
        let (mut ride, mut body) = start(vehicle, &path, 1.0);
        ride_for(100, FORWARD, 0.0, &mut ride, &mut body, &path);
        assert!(
            pace.contains(&ride.speed()),
            "{vehicle:?} goes at {}",
            ride.speed()
        );
        ride_for(80, Keys::default(), 0.0, &mut ride, &mut body, &path);
        assert!(
            ride.speed() < 0.1,
            "{vehicle:?} still slides at {}",
            ride.speed()
        );
    }
}

#[test]
fn powder_slows_a_team_but_not_its_start() {
    let run = |surface| {
        let ground = flat(surface);
        let (mut ride, mut body) = start(Vehicle::DogSled, &ground, 1.0);
        ride_for(160, FORWARD, 0.0, &mut ride, &mut body, &ground);
        ride.speed()
    };
    let [packed, powder] = [Surface::Packed, Surface::Powder].map(run);
    assert!(
        powder > 7.0 && powder < packed * 0.8,
        "{powder} and {packed}"
    );
}

struct Edge;

impl Blocks for Edge {
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        flat(Surface::Packed)(x, y, z)
    }

    fn loaded(&self, _: i32, z: i32) -> bool {
        z < 3
    }
}

#[test]
fn ground_the_game_does_not_hold_is_no_abyss() {
    let patch = Patch::read(&Edge, [0.5, 1.0, 0.5], 5);
    assert!(patch.known(0.5, 0.5) && !patch.known(0.5, 3.5));
    assert_eq!(patch.height(0.5, 3.5), 1.0);
    let mut walls = 0;
    patch.obstacles(0.5, 0.5, 5.0, &mut |_| walls += 1);
    assert_eq!(walls, 0);
}

#[test]
fn the_driver_touches_the_ground_on_landing() {
    // down onto stairs, where a ride in motion holds its driver a little above the steps
    let hill = slope(2.0, Surface::Packed);
    let (mut ride, mut body) = start(Vehicle::Sled, &hill, 100.0);
    (ride.airborne, ride.pos[1], body[1]) = (true, 106.0, 106.0);
    ride.vel[2] = 6.0;
    let landed = (0..60).any(|_| {
        drive(&mut ride, &mut body, &RideInput::default(), &hill);
        ride.landed
    });
    assert!(landed);
    let patch = Patch::read(&hill, ride.pos, 5);
    assert_eq!(body[1], patch.floor(body[0], body[2]));
}

#[test]
fn a_lift_takes_the_ride_along() {
    let ground = flat(Surface::Packed);
    let (mut ride, _) = start(Vehicle::DogSled, &ground, 1.0);
    ride.vel[2] = 5.0;
    ride.moved_to([4.0, -31.0, 7.0]);
    let seat = ride.seat(crate::physics::Seat::Driver);
    assert!((seat[0] - 4.0).abs() < 1e-9 && (seat[2] - 7.0).abs() < 1e-9 && ride.pos[1] == -31.0);
    assert_eq!(ride.speed(), 0.0);
}

#[test]
fn a_hard_landing_costs_speed_and_a_soft_one_does_not() {
    let landed = |from: f64| {
        let ground = flat(Surface::Packed);
        let (mut ride, mut body) = start(Vehicle::Sled, &ground, 1.0);
        (ride.airborne, ride.pos[1], body[1]) = (true, 1.0 + from, 1.0 + from);
        ride.vel[2] = 12.0;
        for _ in 0..60 {
            for event in drive(&mut ride, &mut body, &RideInput::default(), &ground) {
                if let RideEvent::Landed { impact, airtime } = event {
                    return (impact, airtime, ride.speed());
                }
            }
        }
        panic!("it hangs at {:?}", ride.pos);
    };
    let (soft, _, kept) = landed(1.0);
    assert!((5.0..8.0).contains(&soft) && kept > 11.5, "{soft} {kept}");
    let (hard, airtime, left) = landed(9.0);
    assert!(
        hard > 17.0 && airtime > 0.8 && left < 9.0,
        "{hard} {airtime} {left}"
    );
    assert!(left > 4.0, "nobody is thrown off: {left}");
}

/// A whistled team as the server runs it. Returns where it ended up and how fast it still was when it came home.
/// The ride, the speed it came home with, and how far to the side of the straight way it went.
fn come_home(
    from: [f64; 3],
    heading: f64,
    to: [f64; 2],
    ground: &impl Blocks,
) -> (Ride, Option<f64>, f64) {
    let mut ride = Ride::new(Vehicle::DogSled, Saddle::Trapper, from, heading);
    ride.homeward = true;
    let home = Trail::new(vec![to]).unwrap();
    let (mut arrived, mut aside) = (None, 0.0_f64);
    for _ in 0..1200 {
        let terrain = Patch::read(ground, ride.pos, ride.reach());
        let input = RideInput {
            brake: !ride.homeward,
            ..RideInput::default()
        };
        if ride
            .step(&input, &terrain, Some(&home))
            .contains(&RideEvent::CameHome)
        {
            arrived = Some(ride.speed());
        }
        aside = aside.max((ride.pos[0] - from[0]).abs());
        if arrived.is_some() && ride.speed() == 0.0 {
            break;
        }
    }
    (ride, arrived, aside)
}

#[test]
fn a_whistled_team_turns_round_and_stops_by_its_caller() {
    for heading in [0.0, 1.5, 3.1] {
        let (ride, speed, aside) = come_home(
            [0.5, 1.0, 40.5],
            heading,
            [0.5, 0.5],
            &flat(Surface::Packed),
        );
        let speed = speed.expect("it finds its way");
        assert!(speed < 4.0, "it runs into its caller at {speed}");
        let away = (ride.pos[0] - 0.5).hypot(ride.pos[2] - 0.5);
        assert!((1.5..5.5).contains(&away), "it stops {away} away");
        assert!(aside < 5.0, "it turns {aside} wide");
    }
}

#[test]
fn a_team_without_a_driver_does_not_jump_off_a_cliff() {
    // the caller is down below, behind the edge at z 0
    let cliff = |_: i32, y: i32, z: i32| {
        let top = if z >= 0 { 30 } else { 0 };
        Block {
            top: if y < top { 1.0 } else { 0.0 },
            surface: Surface::Packed,
        }
    };
    let (ride, arrived, _) = come_home([0.5, 30.0, 40.5], 3.1, [0.5, -20.5], &cliff);
    assert!(arrived.is_none() && ride.pos[1] > 29.0, "{:?}", ride.pos);
    // a hill of stairs is no cliff
    let (ride, arrived, _) = come_home(
        [0.5, 110.25, -20.5],
        0.0,
        [0.5, 30.5],
        &slope(2.0, Surface::Packed),
    );
    assert!(arrived.is_some(), "{:?}", ride.pos);
}
