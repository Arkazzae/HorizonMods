//! The server's check: honest rides pass through any connection, cheats don't.

use super::blocks::{BlockHill, drive, fits, follow, mount};
use super::hill::{Hill, trail};
use crate::physics::{
    Implausible, Keys, Patch, Ride, RideGuard, RideInput, Saddle, Seat, Terrain, Vehicle,
};
use crate::rng::Rng;

type Vec3 = [f64; 3];
const WILD_RIDES: u32 = 300;

/// When each claim, one per client tick, is seen by the server. TCP keeps the order, everything else goes wrong:
/// delays change, the line freezes, and the server looks only on its own ticks.
fn arrivals(rng: &mut Rng, claims: usize, freezes: bool, server_tick: f64) -> Vec<f64> {
    let mut last = 0.0_f64;
    let mut frozen = 0.0;
    (0..claims)
        .map(|i| {
            let sent = i as f64 * 0.05;
            if freezes && sent > frozen && rng.chance(0.004) {
                frozen = sent + f64::from(rng.range(0.3, 1.6));
            }
            let seen = (sent + f64::from(rng.range(0.01, 0.14)))
                .max(frozen)
                .max(last);
            last = seen;
            (seen / server_tick).ceil() * server_tick
        })
        .collect()
}

fn feet(ride: &Ride, terrain: &impl Terrain) -> Vec3 {
    ride.body_target(terrain)
}

/// Every place of the driver's feet on a ride down the trail with a jump, a brake and a swerve now and then.
fn way_down(vehicle: Vehicle, saddle: Saddle, wind: f64, hill: &Hill) -> Vec<Vec3> {
    let mut ride = Ride::mount(vehicle, saddle, [trail(24.0), 0.0, 24.0], 0.0, hill);
    let mut path = vec![feet(&ride, hill)];
    for tick in 0..700 {
        let mut input = RideInput {
            wind: [wind, 0.0],
            ..follow(&ride)
        };
        match tick % 160 {
            60..70 => input.jump = vehicle.astride(),
            100..112 => input.brake = !vehicle.astride(),
            130..138 => (input.steer, input.aim) = (1.0, None),
            _ => {}
        }
        ride.step(&input, hill, None);
        path.push(feet(&ride, hill));
    }
    path
}

#[test]
fn honest_rides_pass_on_a_bad_connection() {
    let hill = Hill::new();
    let mut rng = Rng::new(2026);
    for vehicle in Vehicle::ALL {
        for (saddle, wind) in [
            (Saddle::Trapper, 0.0),
            (Saddle::Pack, 1.0),
            (Saddle::Bareback, 0.5),
        ] {
            let path = way_down(vehicle, saddle, wind, &hill);
            for (freezes, server_tick) in [(false, 0.05), (true, 0.05), (true, 0.17)] {
                for _ in 0..4 {
                    let times = arrivals(&mut rng, path.len(), freezes, server_tick);
                    let mut guard = RideGuard::new(vehicle, saddle, path[0], 0.0);
                    for (i, (at, now)) in path.iter().zip(&times).enumerate() {
                        let verdict = guard.plausible(*at, *now, wind, &hill);
                        assert_eq!(
                            verdict,
                            Ok(()),
                            "{vehicle:?} {saddle:?} tick {i}, {guard:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn honest_rides_pass_on_blocks() {
    let mut rng = Rng::new(7);
    for layers in [true, false] {
        let blocks = BlockHill::new(layers);
        for vehicle in Vehicle::ALL {
            let (mut ride, mut body) =
                mount(&blocks, vehicle, Saddle::Trapper, trail(24.0), 24.0, 0.0);
            let mut guard = RideGuard::new(vehicle, Saddle::Trapper, body, 0.0);
            let times = arrivals(&mut rng, 700, true, 0.05);
            for now in times {
                let input = follow(&ride);
                drive(&mut ride, &mut body, &input, &blocks);
                let seen = Patch::read(&blocks, guard.pos, 5);
                assert_eq!(
                    guard.plausible(body, now, 0.0, &seen),
                    Ok(()),
                    "{vehicle:?} {guard:?}"
                );
            }
        }
    }
}

/// Whether walls on opposite sides hold the ride.
fn squeezed(ride: &Ride, terrain: &impl Terrain) -> bool {
    let mut touching: Vec<[f64; 2]> = Vec::new();
    terrain.obstacles(ride.pos[0], ride.pos[2], 3.0, &mut |o| {
        let to = [o.x - ride.pos[0], o.z - ride.pos[2]];
        let far = to[0].hypot(to[1]);
        if far < o.radius + ride.numbers().radius {
            touching.push(to.map(|v| v / far));
        }
    });
    touching
        .iter()
        .any(|a| touching.iter().any(|b| a[0] * b[0] + a[1] * b[1] < -0.5))
}

#[test]
fn honest_rides_pass_whatever_the_driver_does() {
    let hills = [true, false].map(BlockHill::new);
    let mut rng = Rng::new(24);
    let mut ridden = 0;
    for round in 0..WILD_RIDES {
        let hill = &hills[rng.below(2)];
        let (vehicle, saddle) = (Vehicle::ALL[rng.below(4)], Saddle::ALL[rng.below(6)]);
        let (x, z) = (
            f64::from(rng.range(12.0, 76.0)),
            f64::from(rng.range(20.0, 400.0)),
        );
        let (mut ride, mut body) =
            mount(hill, vehicle, saddle, x, z, f64::from(rng.range(-3.1, 3.1)));
        // a game moves the player to the seat, it never puts them inside a wall, and no ride gets into a gap
        // narrower than itself
        if !fits(hill, body) || squeezed(&ride, &Patch::read(hill, ride.pos, 5)) {
            continue;
        }
        ridden += 1;
        ride.load.passenger = vehicle != Vehicle::Reindeer && rng.chance(0.5);
        let wind = if rng.chance(0.3) { 1.0 } else { 0.0 };
        let mut guard = RideGuard::new(vehicle, saddle, body, 0.0);
        let (mut keys, mut lean, mut look) = (Keys::default(), 0.0, ride.heading);
        for (tick, now) in arrivals(&mut rng, 400, round % 2 == 0, 0.05)
            .into_iter()
            .enumerate()
        {
            if tick % 15 == 0 {
                keys = Keys {
                    forward: rng.chance(0.7),
                    back: rng.chance(0.15),
                    left: rng.chance(0.4),
                    right: rng.chance(0.4),
                    action: rng.chance(0.25),
                };
                lean = f64::from(rng.range(-1.0, 1.0));
                look = f64::from(rng.range(-3.1, 3.1));
            }
            let input = RideInput {
                lean,
                wind: [wind, 0.0],
                ..RideInput::from_keys(keys, look, &ride)
            };
            let before = ride.clone();
            drive(&mut ride, &mut body, &input, hill);
            let verdict = guard.plausible(body, now, wind, &Patch::read(hill, guard.pos, 5));
            assert_eq!(
                verdict,
                Ok(()),
                "round {round} tick {tick}: {body:?}\n{before:?}\n{ride:?}\n{guard:?}"
            );
        }
    }
    assert!(
        ridden > WILD_RIDES * 3 / 4,
        "only {ridden} rides had room to start"
    );
}

/// Moves claimed once per tick from the top of the trail. Gives the first refusal and the tick it came in.
fn cheat(
    vehicle: Vehicle,
    start_z: f64,
    ticks: u32,
    path: impl Fn(f64, &Hill) -> Vec3,
) -> Option<(u32, Implausible)> {
    let hill = Hill::new();
    let start = [
        trail(start_z),
        hill.height(trail(start_z), start_z),
        start_z,
    ];
    let mut guard = RideGuard::new(vehicle, Saddle::Trapper, start, 0.0);
    (1..=ticks).find_map(|tick| {
        let now = f64::from(tick) * 0.05;
        guard
            .plausible(path(now, &hill), now, 0.0, &hill)
            .err()
            .map(|why| (tick, why))
    })
}

fn on_trail(z: f64, hill: &Hill) -> Vec3 {
    [trail(z), hill.height(trail(z), z), z]
}

#[test]
fn speeding_is_refused() {
    let within = |found: Option<(u32, Implausible)>, ticks| {
        assert!(
            matches!(found, Some((t, Implausible::TooFast { .. })) if t <= ticks),
            "{found:?}"
        );
    };
    // flat snow in the village, a sled pushed at 12 blocks a second instead of 4.5
    within(
        cheat(Vehicle::Sled, 365.0, 60, |t, h| {
            on_trail(365.0 + 12.0 * t, h)
        }),
        30,
    );
    // up the hill as fast as down
    within(
        cheat(Vehicle::Sled, 340.0, 100, |t, h| {
            on_trail(340.0 - 18.0 * t, h)
        }),
        20,
    );
    within(
        cheat(Vehicle::DogSled, 340.0, 100, |t, h| {
            on_trail(340.0 - 20.0 * t, h)
        }),
        40,
    );
    within(
        cheat(Vehicle::Reindeer, 340.0, 100, |t, h| {
            on_trail(340.0 - 16.0 * t, h)
        }),
        40,
    );
    // a blink across the hill
    within(
        cheat(Vehicle::Reindeer, 100.0, 5, |_, h| on_trail(150.0, h)),
        1,
    );
    // the same rides at honest speeds are fine
    assert_eq!(
        cheat(Vehicle::Sled, 365.0, 100, |t, h| on_trail(
            365.0 + 4.5 * t,
            h
        )),
        None
    );
    assert_eq!(
        cheat(Vehicle::DogSled, 340.0, 200, |t, h| on_trail(
            340.0 - 11.0 * t,
            h
        )),
        None
    );
}

#[test]
fn a_faster_clock_is_refused() {
    let hill = Hill::new();
    let path = way_down(Vehicle::Sled, Saddle::Trapper, 0.0, &hill);
    let refused = |rate: f64| {
        let mut guard = RideGuard::new(Vehicle::Sled, Saddle::Trapper, path[0], 0.0);
        path.iter().enumerate().any(|(i, at)| {
            guard
                .plausible(*at, i as f64 * 0.05 / rate, 0.0, &hill)
                .is_err()
        })
    };
    assert!(!refused(1.0));
    assert!(refused(1.2), "the whole ride a fifth faster");
}

#[test]
fn flying_is_refused() {
    let within = |found: Option<(u32, Implausible)>, ticks| {
        assert!(
            matches!(found, Some((t, Implausible::Flying { .. })) if t <= ticks),
            "{found:?}"
        );
    };
    // straight up, hanging in the air, and floating along above the slope
    within(
        cheat(Vehicle::Reindeer, 100.0, 60, |t, h| {
            [trail(100.0), on_trail(100.0, h)[1] + 8.0 * t, 100.0]
        }),
        30,
    );
    within(
        cheat(Vehicle::Sled, 100.0, 60, |_, h| {
            [trail(100.0), on_trail(100.0, h)[1] + 1.4, 100.0]
        }),
        25,
    );
    within(
        cheat(Vehicle::Reindeer, 100.0, 100, |t, h| {
            let at = on_trail(100.0 + 9.0 * t, h);
            [at[0], on_trail(100.0, h)[1] + 2.0, at[2]]
        }),
        30,
    );
}

#[test]
fn rolling_down_stairs_of_blocks_is_no_speeding() {
    let hill = BlockHill::new(false);
    for vehicle in Vehicle::ALL {
        let (mut ride, mut body) = mount(&hill, vehicle, Saddle::Trapper, trail(24.0), 24.0, 0.0);
        let mut guard = RideGuard::new(vehicle, Saddle::Trapper, body, 0.0);
        let mut top = 0.0_f64;
        for tick in 1..=500 {
            let input = follow(&ride);
            drive(&mut ride, &mut body, &input, &hill);
            let patch = Patch::read(&hill, guard.pos, 5);
            assert_eq!(
                guard.plausible(body, f64::from(tick) * 0.05, 0.0, &patch),
                Ok(()),
                "{vehicle:?} tick {tick}"
            );
            // SPEED_MARGIN and SPEED_SLACK of the guard
            top = top.max(ride.speed());
            let allowed = guard.speed * 1.08 + 0.4;
            assert!(
                ride.speed() <= allowed,
                "{vehicle:?} tick {tick}: {} over {allowed}",
                ride.speed()
            );
        }
        let fast = 11.0;
        assert!(top > fast, "{vehicle:?} really rolled down, at {top}");
    }
}

#[test]
fn few_claims_do_not_make_a_flight_longer() {
    let hill = Hill::new();
    let start = on_trail(100.0, &hill);
    let mut guard = RideGuard::new(Vehicle::Reindeer, Saddle::Trapper, start, 0.0);
    // one claim a second, all of them four blocks up
    let refused = (1..10).find(|s| {
        guard
            .plausible(
                [start[0], start[1] + 2.0, start[2]],
                f64::from(*s),
                0.0,
                &hill,
            )
            .is_err()
    });
    assert!(refused.is_some_and(|s| s <= 5), "{refused:?}");
}

#[test]
fn a_refused_driver_goes_on_from_the_last_good_place() {
    let hill = Hill::new();
    let start = on_trail(100.0, &hill);
    let mut guard = RideGuard::new(Vehicle::Reindeer, Saddle::Trapper, start, 0.0);
    let away = [start[0] + 60.0, start[1], start[2]];
    assert!(guard.plausible(away, 1.0, 0.0, &hill).is_err());
    assert!(
        guard
            .plausible([f64::NAN, 0.0, 0.0], 1.0, 0.0, &hill)
            .is_err()
    );
    assert_eq!(guard.pos, start);
    assert!(!guard.should_dismount());
    let mut ride = Ride::new(Vehicle::Reindeer, Saddle::Trapper, start, 0.0);
    for tick in 0..200 {
        ride.step(
            &RideInput {
                throttle: 1.0,
                ..RideInput::default()
            },
            &hill,
            None,
        );
        assert_eq!(
            guard.plausible(ride.pos, 1.05 + f64::from(tick) * 0.05, 0.0, &hill),
            Ok(())
        );
    }
    assert_eq!(guard.strikes, 0.0, "forgiven");

    // someone who insists loses the ride
    let now = guard.checked;
    let tries = (1..100).find(|i| {
        let _ = guard.plausible([0.0, 500.0, 0.0], now + f64::from(*i) * 0.05, 0.0, &hill);
        guard.should_dismount()
    });
    assert!(tries.is_some_and(|t| t <= 12), "{tries:?}");
}

#[test]
fn a_hover_made_of_refusals_leads_nowhere() {
    let hill = Hill::new();
    let start = on_trail(100.0, &hill);
    let mut guard = RideGuard::new(Vehicle::Reindeer, Saddle::Trapper, start, 0.0);
    let mut dismounted = false;
    for tick in 1..400 {
        let at = guard.pos;
        let _ = guard.plausible(
            [at[0], start[1] + 3.0, at[2] + 0.4],
            f64::from(tick) * 0.05,
            0.0,
            &hill,
        );
        dismounted |= guard.should_dismount();
    }
    assert!(dismounted);
}

#[test]
fn seats_follow_the_ride() {
    let mut ride = Ride::new(Vehicle::DogSled, Saddle::Trapper, [10.0, 5.0, 10.0], 0.0);
    let [driver, passenger] = [Seat::Driver, Seat::Passenger].map(|s| ride.seat(s));
    assert!(driver[2] < 8.0 && passenger[2] < driver[2]);
    ride.heading = std::f64::consts::FRAC_PI_2;
    let turned = ride.seat(Seat::Driver);
    assert!((turned[0] - (10.0 - 34.0 / 16.0)).abs() < 1e-9 && (turned[2] - 10.0).abs() < 1e-9);
    ride.pose.pitch = 20.0;
    assert!(
        ride.seat(Seat::Driver)[1] > driver[1] + 0.5,
        "nose down, back up"
    );
}
