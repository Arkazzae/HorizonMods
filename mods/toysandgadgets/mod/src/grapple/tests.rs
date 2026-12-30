use super::*;
use crate::tuning::{rope_kind, rope_reach};

const ANCHOR: Vec3 = [0.0, 100.0, 0.0];

/// Boxes in the air.
#[derive(Default)]
struct Boxes(Vec<(Vec3, Vec3)>, bool);

impl Space for Boxes {
    fn clip(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let way = sub(to, from);
        let mut first = 1.0 - 1e-6;
        let mut hit = false;
        for (low, high) in &self.0 {
            let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
            for axis in 0..3 {
                if way[axis].abs() < 1e-12 {
                    if from[axis] <= low[axis] || from[axis] >= high[axis] {
                        leave = -1.0;
                    }
                    continue;
                }
                let (a, b) = (
                    (low[axis] - from[axis]) / way[axis],
                    (high[axis] - from[axis]) / way[axis],
                );
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
            if enter < leave && enter < first {
                (first, hit) = (enter, true);
            }
        }
        hit.then(|| add(from, scale(way, first)))
    }

    fn strike(&self, from: Vec3, to: Vec3) -> Option<Strike> {
        self.clip(from, to).map(|at| Strike {
            at,
            grip: Grip::Block,
            holds: !self.1,
        })
    }
}

fn empty() -> Boxes {
    Boxes::default()
}

/// A rope of `rope` blocks with the player held out sideways at `angle` from straight down.
fn hanging(kind: Rope, rope: f64, angle: f64) -> (Grapple, Body) {
    let hand = add(ANCHOR, [rope * angle.sin(), -rope * angle.cos(), 0.0]);
    let grapple = Grapple {
        hook: Hook::Holding(Grip::Block),
        pins: vec![ANCHOR],
        out: rope,
        clear: hand,
        ..Grapple::new(kind)
    };
    (
        grapple,
        Body {
            pos: sub(hand, [0.0, HAND, 0.0]),
            ..Body::default()
        },
    )
}

fn tick(
    grapple: &mut Grapple,
    body: &mut Body,
    input: &GrappleInput,
    space: &impl Space,
) -> GrappleStep {
    let step = grapple.step(body, input, space);
    if let Some(way) = step.carry {
        body.pos = add(body.pos, way);
    }
    step
}

fn angle(body: &Body) -> f64 {
    let out = sub(hand(body.pos), ANCHOR);
    out[0].atan2(-out[1])
}

fn away(body: &Body) -> f64 {
    length(sub(hand(body.pos), ANCHOR))
}

#[test]
fn a_chain_swings_like_a_damped_pendulum() {
    let (mut grapple, mut body) = hanging(Rope::Chain, 12.0, 0.6);
    let angles: Vec<f64> = (0..200)
        .map(|_| {
            tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
            assert!(away(&body) <= 12.0 + rope_kind(Rope::Chain).give + 1e-9);
            angle(&body)
        })
        .collect();
    let back = (1..angles.len() - 1)
        .find(|&i| angles[i] > angles[i - 1] && angles[i] >= angles[i + 1])
        .unwrap();
    let period = std::f64::consts::TAU * (12.0_f64 / GRAVITY).sqrt() * (1.0 + 0.36 / 16.0);
    assert!(
        ((back + 1) as f64 * TICK - period).abs() < 0.2,
        "period {} not {period}",
        back as f64 * TICK
    );
    assert!(
        (0.0..0.1).contains(&angles[back]),
        "came back to {}",
        angles[back]
    );
}

#[test]
fn a_swing_never_feeds_itself() {
    for kind in [Rope::Vine, Rope::Chain] {
        let (mut grapple, mut body) = hanging(kind, 12.0, 1.2);
        let mut widest = 1.2_f64;
        for round in 0..6 {
            let mut now = 0.0_f64;
            for _ in 0..100 {
                tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
                now = now.max(angle(&body).abs());
            }
            assert!(
                now <= widest + 0.02,
                "{kind:?} round {round}: {now} after {widest}"
            );
            widest = now;
        }
    }
}

#[test]
fn a_vine_bounces_and_a_chain_does_not() {
    let deepest = |kind| {
        let (mut grapple, mut body) = hanging(kind, 10.0, 0.0);
        body.vel = [0.0, -12.0, 0.0];
        let mut most = 0.0_f64;
        for _ in 0..200 {
            tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
            most = most.max(away(&body) - 10.0);
        }
        // it comes to rest where the pull meets the weight
        let rest = GRAVITY / rope_kind(kind).stiff.powi(2);
        assert!(
            (away(&body) - 10.0 - rest).abs() < 0.02,
            "{kind:?} rests at {}",
            away(&body) - 10.0
        );
        assert!(
            (grapple.load - 1.0).abs() < 0.05,
            "{kind:?} load {}",
            grapple.load
        );
        most
    };
    assert!(deepest(Rope::Vine) > 0.6);
    assert!(deepest(Rope::Chain) <= 0.2 + 1e-9);
}

#[test]
fn pumping_swings_higher_but_not_forever() {
    let (mut grapple, mut body) = hanging(Rope::Vine, 12.0, 0.05);
    let mut widest = 0.0_f64;
    for _ in 0..600 {
        let push = if grapple.vel[0] >= 0.0 { 1.0 } else { -1.0 };
        let input = GrappleInput {
            swing: [push, 0.0],
            ..GrappleInput::default()
        };
        tick(&mut grapple, &mut body, &input, &empty());
        widest = widest.max(angle(&body).abs());
        assert!(length(grapple.vel) <= MAX_SPEED + 1e-9);
    }
    assert!(widest > 0.8, "{widest}");
}

#[test]
fn the_winch_lifts_from_the_ground_and_lets_down_again() {
    let (mut grapple, mut body) = hanging(Rope::Vine, 20.0, 0.0);
    body.on_ground = true;
    assert_eq!(
        tick(&mut grapple, &mut body, &GrappleInput::default(), &empty()).carry,
        None,
        "he just stands there"
    );
    let pull = GrappleInput {
        reel: 1.0,
        ..GrappleInput::default()
    };
    tick(&mut grapple, &mut body, &pull, &empty());
    body.on_ground = false;
    for _ in 0..80 {
        tick(&mut grapple, &mut body, &pull, &empty());
    }
    assert!((away(&body) - SHORTEST).abs() < 0.4, "{}", away(&body));
    let out = GrappleInput {
        reel: -1.0,
        ..GrappleInput::default()
    };
    for _ in 0..200 {
        tick(&mut grapple, &mut body, &out, &empty());
    }
    assert!(
        (away(&body) - rope_reach(Rope::Vine)).abs() < 0.4,
        "{}",
        away(&body)
    );
}

#[test]
fn the_rope_runs_out_while_walking_and_holds_over_an_edge() {
    let (mut grapple, mut body) = hanging(Rope::Vine, 5.0, 0.3);
    body.on_ground = true;
    body.pos[0] += 9.0;
    assert_eq!(
        tick(&mut grapple, &mut body, &GrappleInput::default(), &empty()).carry,
        None
    );
    let rope = away(&body);
    assert_eq!(grapple.out, rope);
    body.on_ground = false;
    body.vel = [3.0, 0.0, 0.0];
    for _ in 0..100 {
        tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
        assert!(away(&body) <= rope + rope_kind(Rope::Vine).give + 1e-9);
    }
}

#[test]
fn the_rope_ends_when_walking_too_far() {
    let (mut grapple, mut body) = hanging(Rope::Vine, 23.0, 1.5);
    body.on_ground = true;
    body.pos[0] += 2.0;
    let step = tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
    assert!(step.carry.is_some_and(|way| way[0] < 0.0), "{step:?}");
}

#[test]
fn it_wraps_around_a_beam_and_comes_off_again() {
    // a beam in the way of the swing, a little under the hook
    let beam = Boxes(vec![([-0.5, 95.0, -4.0], [0.5, 96.0, 4.0])], false);
    let (mut grapple, mut body) = hanging(Rope::Chain, 12.0, 0.9);
    let (mut most, mut wrapped_at) = (0, None);
    for t in 0..60 {
        tick(&mut grapple, &mut body, &GrappleInput::default(), &beam);
        most = most.max(grapple.pins.len());
        if grapple.pins.len() > 1 && wrapped_at.is_none() {
            wrapped_at = Some(t);
            let corner = grapple.pins[1];
            assert!(
                (corner[0] - 0.5).abs() < 0.2 && (94.8..96.2).contains(&corner[1]),
                "{corner:?}"
            );
        }
        let rope: Vec<Vec3> = grapple
            .pins
            .iter()
            .copied()
            .chain([hand(body.pos)])
            .collect();
        let long: f64 = rope.windows(2).map(|p| length(sub(p[1], p[0]))).sum();
        assert!(long <= 12.0 + 0.4, "the rope grew to {long} at {t}");
    }
    assert!(
        wrapped_at.is_some() && most >= 2,
        "it went through the beam"
    );
}

#[test]
fn a_corner_lets_go_on_the_way_back() {
    let beam = Boxes(vec![([-0.5, 95.0, -4.0], [0.5, 96.0, 4.0])], false);
    let (mut grapple, _) = hanging(Rope::Chain, 9.0, 0.9);
    let at = |grapple: &mut Grapple, a: f64| {
        grapple.follow_corners(add(ANCHOR, [9.0 * a.sin(), -9.0 * a.cos(), 0.0]), &beam);
        grapple.pins.len()
    };
    let there: Vec<usize> = (0..=60)
        .map(|i| at(&mut grapple, 0.9 - 1.6 * f64::from(i) / 60.0))
        .collect();
    assert_eq!(
        (there[0], there[60]),
        (1, 3),
        "over both corners of the beam: {there:?}"
    );
    assert!(there.is_sorted());
    let back: Vec<usize> = (0..=60)
        .map(|i| at(&mut grapple, -0.7 + 1.6 * f64::from(i) / 60.0))
        .collect();
    assert_eq!(
        (back[0], back[60]),
        (3, 1),
        "it stays on the beam: {back:?}"
    );
}

#[test]
fn the_hook_flies_catches_slips_and_comes_back() {
    let body = Body::default();
    let shoot = |rope, wall: f64, slips| {
        let space = Boxes(
            vec![([-50.0, -50.0, wall], [50.0, 50.0, wall + 1.0])],
            slips,
        );
        let mut grapple = Grapple::new(rope);
        assert!(grapple.fire([0.0, 1.6, 0.0], [0.0, 0.0, 9.0], [0.0; 3]));
        assert!(
            !grapple.fire([0.0, 1.6, 0.0], [0.0, 0.0, 9.0], [0.0; 3]),
            "it is already out"
        );
        let mut events = Vec::new();
        for ticks in 1..100 {
            if let Some(event) = grapple.step(&body, &GrappleInput::default(), &space).event {
                events.push((event, ticks));
                if matches!(event, GrappleEvent::Caught { .. } | GrappleEvent::Home) {
                    return events;
                }
            }
        }
        panic!("the hook never came back: {events:?}");
    };
    let caught = shoot(Rope::Vine, 20.0, false);
    let [
        (
            GrappleEvent::Caught {
                at,
                grip: Grip::Block,
            },
            8,
        ),
    ] = caught[..]
    else {
        panic!("{caught:?}")
    };
    assert!(
        (at[2] - 20.0).abs() < 1e-6 && (0.2..1.5).contains(&at[1]),
        "{at:?}"
    );
    assert!(matches!(
        shoot(Rope::Vine, 20.0, true)[..],
        [(GrappleEvent::Slipped { .. }, 8), (GrappleEvent::Home, _)]
    ));
    let missed = shoot(Rope::Vine, 30.0, false);
    assert!(
        matches!(missed[..], [(GrappleEvent::Missed, _), (GrappleEvent::Home, t)] if t < 25),
        "{missed:?}"
    );
    assert!(matches!(
        shoot(Rope::Chain, 30.0, false)[..],
        [(GrappleEvent::Caught { .. }, _)]
    ));
}

#[test]
fn letting_go_keeps_the_speed() {
    let (mut grapple, mut body) = hanging(Rope::Chain, 12.0, 1.0);
    for _ in 0..18 {
        tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
    }
    let speed = grapple.vel;
    assert!(speed[0] < -10.0, "{speed:?}");
    let step = grapple.step(
        &body,
        &GrappleInput {
            hop: true,
            ..GrappleInput::default()
        },
        &empty(),
    );
    assert_eq!(step.fling, Some([speed[0], speed[1] + HOP, speed[2]]));
    assert_eq!(step.event, Some(GrappleEvent::LetGo));
    assert!(matches!(grapple.hook, Hook::Returning { .. }));
}

#[test]
fn a_jump_under_the_edge_goes_over_it() {
    // the hook sits on the face of a cliff just under its top
    let cliff = Boxes(vec![([-10.0, 80.0, 0.3], [10.0, 100.1, 20.0])], false);
    let (mut grapple, mut body) = hanging(Rope::Vine, 2.0, 0.0);
    grapple.pins[0] = [0.0, 99.8, 0.25];
    let step = grapple.step(
        &body,
        &GrappleInput {
            hop: true,
            ..GrappleInput::default()
        },
        &cliff,
    );
    let mut vel = step.fling.unwrap();
    assert!(vel[2] > 0.0);
    let mut highest = f64::MIN;
    for _ in 0..30 {
        body.pos = add(body.pos, scale(vel, TICK));
        vel[1] -= GRAVITY * TICK;
        highest = highest.max(body.pos[1]);
    }
    assert!((100.1..101.6).contains(&highest), "{highest}");
}

#[test]
fn a_wall_gives_back_a_part_of_the_speed() {
    let (mut grapple, body) = hanging(Rope::Vine, 12.0, 1.0);
    grapple.vel = [-10.0, -3.0, 0.0];
    grapple.carrying = true;
    let way = grapple
        .step(&body, &GrappleInput::default(), &empty())
        .carry
        .unwrap();
    let before = grapple.vel[0];
    grapple.settle(way, [0.0, way[1], way[2]]);
    assert!((grapple.vel[0] + before * BOUNCE).abs() < 1e-9);
    assert!(grapple.vel[1] < 0.0);
}

#[test]
fn the_lighter_end_comes_to_the_heavier() {
    let pull = GrappleInput {
        reel: 1.0,
        ..GrappleInput::default()
    };
    let tugged = |weight| {
        let mut grapple = Grapple {
            hook: Hook::Holding(Grip::Body { id: 7, weight }),
            pins: vec![[0.0, HAND, 10.0]],
            out: 10.0,
            clear: [0.0, HAND, 0.0],
            ..Grapple::new(Rope::Vine)
        };
        let mut body = Body {
            on_ground: true,
            ..Body::default()
        };
        let mut last = GrappleStep::default();
        for _ in 0..10 {
            last = tick(&mut grapple, &mut body, &pull, &empty());
        }
        last
    };
    let hare = tugged(0.1);
    assert_eq!(hare.carry, None);
    let tug = hare.tug.unwrap();
    assert!(
        tug.body == 7 && tug.speed > 7.0 && tug.towards == [0.0, HAND, 0.0],
        "{tug:?}"
    );
    for weight in [1., 1.08] {
        let equal = tugged(weight);
        assert!(equal.carry.is_none());
        assert!(equal.tug.is_some_and(|tug| tug.speed > 7.));
    }
    let mammoth = tugged(20.0);
    assert!(mammoth.carry.is_some_and(|way| way[2] > 0.0), "{mammoth:?}");
    assert!(mammoth.tug.is_none(), "{mammoth:?}");
}

#[test]
fn a_shot_swings_the_shooter() {
    let (mut grapple, mut body) = hanging(Rope::Vine, 10.0, 0.0);
    grapple.push([5.0, 0.0, 0.0]);
    assert_eq!(
        grapple.vel, [0.0; 3],
        "nothing to push before the rope carries"
    );
    tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
    grapple.push([9.0, 0.0, 0.0]);
    for _ in 0..12 {
        tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
    }
    assert!(angle(&body) > 0.3);
}

mod picture {
    use super::*;
    use crate::tuning::line::LINK;

    fn long(joints: &[Vec3]) -> f64 {
        joints.windows(2).map(|p| length(sub(p[1], p[0]))).sum()
    }

    #[test]
    fn a_slack_rope_sags_and_a_tight_one_does_not() {
        let path = [[0.0, 10.0, 0.0], [8.0, 10.0, 0.0]];
        let mut line = Line::default();
        for _ in 0..200 {
            line.step(&path, 11.0, |_| None);
        }
        let lowest = line.at.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        assert!((5.5..7.5).contains(&lowest), "{lowest}");
        assert!(
            line.at.iter().all(|p| finite(*p)) && (long(&line.at) - 11.0).abs() < 0.6,
            "{}",
            long(&line.at)
        );
        for _ in 0..60 {
            line.step(&path, 8.0, |_| None);
        }
        let lowest = line.at.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        assert!(lowest > 9.85, "{lowest}");
    }

    #[test]
    fn it_lies_on_the_ground() {
        let path = [[0.0, 1.0, 0.0], [6.0, 1.3, 0.0]];
        let mut line = Line::default();
        for _ in 0..200 {
            line.step(&path, 12.0, |p| (p[1] < 0.05).then_some([p[0], 0.05, p[2]]));
        }
        assert!(line.at.iter().all(|p| p[1] >= 0.0), "{:?}", line.at);
        assert!(line.at.iter().filter(|p| p[1] < 0.1).count() > 5);
    }

    #[test]
    fn it_bends_over_corners_when_tight() {
        let path = [[0.0, 10.0, 0.0], [4.0, 12.0, 0.0], [8.0, 6.0, 0.0]];
        let rope = long(&path);
        let mut line = Line::default();
        for _ in 0..80 {
            line.step(&path, rope, |_| None);
        }
        let near = line
            .at
            .iter()
            .map(|p| length(sub(*p, path[1])))
            .fold(f64::MAX, f64::min);
        assert!(near < LINK, "{near}");
    }

    #[test]
    fn a_frame_joins_both_ends() {
        let mut line = Line::default();
        line.step(&[[0.0; 3], [5.0, 0.0, 0.0]], 5.0, |_| None);
        line.pluck(0.2);
        line.step(&[[0.0; 3], [5.5, 0.0, 0.0]], 5.5, |_| None);
        let frame = line.frame(0.5, [0.0, 0.1, 0.0], [5.2, 0.0, 0.0]);
        assert_eq!(frame.first(), Some(&[0.0, 0.1, 0.0]));
        assert!(length(sub(*frame.last().unwrap(), [5.2, 0.0, 0.0])) < 1e-9);
        assert_eq!(
            Line::default().frame(0.5, [0.0; 3], [1.0; 3]),
            Vec::<Vec3>::new()
        );
    }
}

#[test]
fn hands_off_settles_and_steering_can_start_again() {
    for kind in [Rope::Vine, Rope::Chain] {
        for rope in [4., 12., rope_reach(kind)] {
            let (mut grapple, mut body) = hanging(kind, rope, 30f64.to_radians());
            for i in 0..600 {
                tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
                if i > 300 || (i > 160 && rope <= 12.) {
                    assert!(
                        body.pos[0].abs() < 0.06,
                        "{kind:?} {rope} {i} {:?}",
                        body.pos
                    );
                }
            }
            tick(
                &mut grapple,
                &mut body,
                &GrappleInput {
                    swing: [0., -1.],
                    ..Default::default()
                },
                &empty(),
            );
            assert!(grapple.vel[2] < -0.3);
        }
    }
}

#[test]
fn braking_removes_momentum_without_reflecting_it() {
    for kind in [Rope::Vine, Rope::Chain] {
        let step = |direction| {
            let (mut grapple, mut body) = hanging(kind, 12., 0.);
            body.vel = [8., 0., 0.];
            tick(
                &mut grapple,
                &mut body,
                &GrappleInput {
                    swing: [direction, 0.],
                    ..Default::default()
                },
                &empty(),
            );
            grapple.vel[0]
        };
        assert!(step(1.) > 8.);
        assert!((0. ..step(0.) - 1.).contains(&step(-1.)));
    }
}

#[test]
fn relocation_clears_the_line_before_it_can_apply_a_correction() {
    for kind in [Rope::Vine, Rope::Chain] {
        for jump in [3., 720.] {
            let (mut grapple, mut body) = hanging(kind, 12., 0.);
            for _ in 0..20 {
                tick(&mut grapple, &mut body, &GrappleInput::default(), &empty());
            }
            body.pos[0] += jump;
            let at = body.pos;
            let step = tick(
                &mut grapple,
                &mut body,
                &GrappleInput {
                    hop: true,
                    ..Default::default()
                },
                &empty(),
            );
            assert_eq!(step, GrappleStep::default());
            assert_eq!(grapple, Grapple::new(kind));
            assert_eq!(body.pos, at);
            assert!(grapple.fire(at, [0., 1., 0.], [0.; 3]));
        }
        let (mut grapple, _) = hanging(kind, 12., 0.);
        grapple.hook = Hook::Holding(Grip::Body { id: 42, weight: 1. });
        grapple.move_anchor(add(ANCHOR, [5., 0., 0.]));
        assert_eq!(grapple, Grapple::new(kind));
    }
}
