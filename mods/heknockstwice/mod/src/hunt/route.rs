use super::{
    Point, ground,
    mind::{Phase, distance},
};
use mod_api::{ClipBlock, ClipFluid, LevelRef, ServerHost};

pub fn high(mut p: Point, dy: f64) -> Point {
    p[1] += dy;
    p
}
pub fn face(at: Point, phase: Phase) -> Point {
    high(at, if phase == Phase::Visit { 2.1 } else { 2.7 })
}
pub fn direction(a: Point, b: Point) -> [f64; 2] {
    let (x, z) = (b[0] - a[0], b[2] - a[2]);
    let d = x.hypot(z).max(0.001);
    [x / d, z / d]
}
pub fn gaze(eye: Point, view: Point, at: Point) -> f64 {
    (0..3).map(|i| (at[i] - eye[i]) * view[i]).sum::<f64>() / distance(eye, at).max(0.001)
}

pub fn place(
    host: &dyn ServerHost,
    l: LevelRef,
    start: Point,
    view: Point,
    phase: Phase,
    manual: bool,
    side: f64,
) -> Option<Point> {
    let angle = view[0].atan2(view[2]);
    let eye = high(start, 1.62);
    // Keep road pursuits on the causeway, preferring the stretch behind the player.
    if phase == Phase::Chase
        && let Some(center) = crate::realm::road_point(start[2])
        && (center[0] - start[0]).abs() <= 5.
        && l.dimension()
            .id(host)
            .as_deref()
            .is_some_and(crate::realm::is_realm)
    {
        let behind = if view[2] > 0. { -1. } else { 1. };
        return [16., 13., 10., -16., -13., -10.]
            .into_iter()
            .find_map(|distance| {
                let at = crate::realm::road_point(start[2] + behind * distance)?;
                let p = ground(host, l, at)?;
                (p[1] == at[1] && l.line_of_sight(host, eye, face(p, phase)) == Some(true))
                    .then_some(p)
            });
    }
    let far = matches!(phase, Phase::Observe | Phase::Stalk);
    let (radius, offset) = match phase {
        Phase::Observe => (if manual { 13. } else { 30. }, 0.),
        Phase::Stalk => (
            if manual { 12. } else { 22. },
            if manual { 0. } else { 1.45 },
        ),
        Phase::Feint => (if manual { 7. } else { 10. }, 0.),
        Phase::Ambush => (if manual { 8. } else { 13. }, 0.38),
        _ if manual => (6., 0.),
        _ => (16., std::f64::consts::PI),
    };
    // If the usual circle falls in water, also try block centres farther
    // along a narrow pier or on shore during a manual encounter.
    (0..if manual && phase == Phase::Chase {
        32
    } else {
        16
    })
        .find_map(|sample| {
            let i = sample % 16;
            let turn = if i % 2 == 0 { 1. } else { -1. };
            let a = angle + side * (offset + turn * f64::from((i + 1) / 2) * 0.39);
            let d = if i >= 9 && far { radius * 0.72 } else { radius };
            let offset = |v: f64, dir: f64| {
                if sample < 16 {
                    v + dir * d
                } else {
                    (v + dir * 8.).floor() + 0.5
                }
            };
            let p = ground(
                host,
                l,
                [
                    offset(start[0], a.sin()),
                    start[1],
                    offset(start[2], a.cos()),
                ],
            )?;
            (l.line_of_sight(host, eye, face(p, phase)) == Some(true)).then_some(p)
        })
}

// Score actual walkable positions once per leg. Prefer a trunk or corner that
// occludes the face, even when that means taking a longer route.
pub fn leg(
    host: &dyn ServerHost,
    l: LevelRef,
    at: Point,
    last: Point,
    phase: Phase,
    side: f64,
) -> Option<Point> {
    use Phase::*;
    let [mut x, mut z] = direction(last, at);
    if x == 0. && z == 0. {
        x = 1.;
        z = 0.;
    }
    let mut best = None;
    let mut score = f64::NEG_INFINITY;
    let center =
        if phase == Search && l.line_of_sight(host, high(at, 1.), high(last, 1.)) == Some(true) {
            last
        } else {
            at
        };
    for (forward, lateral) in match phase {
        Circle => [
            (0., 5.),
            (1., 7.),
            (-3., 8.),
            (-6., 7.),
            (0., -5.),
            (1., -7.),
            (-3., -8.),
            (-6., -7.),
        ],
        Stalk => [
            (-7., 4.),
            (-6., -4.),
            (-5., 3.),
            (-5., -3.),
            (-6., 1.),
            (-5., -1.),
            (-3., 0.),
            (-2., 1.),
        ],
        Hide | Retreat | Feint => [
            (5., 5.),
            (4., -5.),
            (0., 6.),
            (0., -6.),
            (7., 2.),
            (7., -2.),
            (8., 0.),
            (3., 0.),
        ],
        _ => [
            (0., 3.),
            (2., 2.),
            (-2., 3.),
            (0., -3.),
            (2., -3.),
            (-2., -2.),
            (4., 1.),
            (-3., 0.),
        ],
    } {
        let goal = [
            center[0] + x * forward - z * lateral * side,
            center[1],
            center[2] + z * forward + x * lateral * side,
        ];
        let Some(p) = ground(host, l, goal) else {
            continue;
        };
        if phase == Stalk && distance(last, p) < 8. {
            continue;
        }
        let concealed = l.line_of_sight(host, high(last, 1.62), high(p, 2.3)) == Some(false);
        let clear = l.line_of_sight(host, high(at, 1.), high(p, 1.)) == Some(true);
        if phase == Search && !clear {
            continue;
        }
        let value = if concealed { 10. } else { 0. }
            + if clear { 4. } else { 0. }
            + if lateral >= 0. { 1. } else { 0. }
            + if phase == Circle { -forward * 0.5 } else { 0. }
            - distance(at, p) * 0.09;
        if value > score {
            score = value;
            best = Some(p);
        }
    }
    best
}

pub fn glass(host: &dyn ServerHost, l: LevelRef, from: Point, to: Point) -> bool {
    let Some(hit) = l.clip(host, from, to, ClipBlock::Collider, ClipFluid::None) else {
        return false;
    };
    if hit.miss {
        return true;
    }
    let Some(name) = l
        .block_state(host, hit.block)
        .and_then(|b| host.block_state_string(b))
    else {
        return false;
    };
    let name = name.split('[').next().unwrap_or("");
    if !(name.ends_with("glass") || name.ends_with("glass_pane")) {
        return false;
    }
    let d = distance(from, to);
    if d < 0.01 {
        return false;
    }
    let after = std::array::from_fn(|i| hit.location[i] + (to[i] - from[i]) / d * 1.12);
    l.line_of_sight(host, after, to) == Some(true)
}

/// Find the end of the actual wall, then continue past it far enough that
/// the whole body fits before stepping around the corner.
pub fn facade(
    host: &dyn ServerHost,
    l: LevelRef,
    at: Point,
    out: [f64; 2],
    side: f64,
) -> Option<(Point, Option<Point>)> {
    let [x, z] = out;
    for sign in [side, -side] {
        let along = |t: f64, depth: f64| {
            [
                at[0] - z * sign * t - x * depth,
                at[1],
                at[2] + x * sign * t - z * depth,
            ]
        };
        let wall = |i: f64| {
            let [a, b, c] = along(i, 1.48);
            l.has_collisions(
                host,
                [a - 0.48, b + 0.12, c - 0.48, a + 0.48, b + 2.35, c + 0.48],
            ) == Some(true)
        };
        let mut end = None;
        for i in 1..=12 {
            let d = i as f64;
            if !wall(d) && !wall(d + 1.) {
                // Leave space for the wide mob and vanilla node arrival tolerance.
                end = Some(d + 2.55);
                break;
            }
        }
        let length = end.unwrap_or(10.);
        let Some(first) = ground(host, l, along(length, 0.)) else {
            continue;
        };
        if l.line_of_sight(host, high(at, 1.), high(first, 1.)) != Some(true) {
            continue;
        }
        let exit = if end.is_some() {
            [6., 4.].into_iter().find_map(|d| {
                ground(host, l, along(length, d))
                    .filter(|&p| l.line_of_sight(host, high(first, 1.), high(p, 1.)) == Some(true))
            })
        } else {
            None
        };
        return Some((first, exit));
    }
    None
}
