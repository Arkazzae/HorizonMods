use super::*;
use entry::{Bodies, Meets, splash};
use falls::{Cell, Falls, foot};

/// A fall three blocks wide and nine high into a pool, with a wall behind it and rapids of one step beside it.
fn land([x, y, z]: [i32; 3]) -> Cell {
    match () {
        () if (0..3).contains(&x) && z == 0 && (1..10).contains(&y) => Cell::Falling,
        () if z < 0 && y < 10 => Cell::Solid,
        () if x == 9 && z == 9 && y == 1 => Cell::Falling,
        () if (-2..=0).contains(&y) => Cell::Water,
        () if y < 0 => Cell::Solid,
        () => Cell::Air,
    }
}

#[test]
fn a_fall_is_found_and_measured() {
    let (low, one) = foot(&land, [0, 5, 0]).unwrap();
    assert_eq!((low, one.drop, one.pool), (1, 9, true));
    // Right is the rest of the fall and behind it the wall.
    assert_eq!(one.open, [false, true, true, false]);
    assert_eq!(foot(&land, [9, 1, 9]), None, "a single step is no fall");

    let mut falls = Falls::default();
    for _ in 0..60 {
        falls.sweep(&|at| land(at) == Cell::Falling, &land, [5, 4, 6]);
    }
    assert_eq!(falls.feet().count(), 3);
    let [group] = falls.groups()[..] else { panic!("one fall") };
    assert_eq!((group.at, group.wide, group.drop), ([1.5, 1.5, 0.5], 3, 9));
    assert!((0.3..0.8).contains(&group.force()), "{}", group.force());

    falls.check(&|at| if land(at) == Cell::Falling { Cell::Air } else { land(at) });
    assert_eq!(falls.feet().count(), 0, "the foam ends with the water");
}

#[test]
fn a_far_fall_is_forgotten() {
    let mut falls = Falls::default();
    for _ in 0..60 {
        falls.sweep(&|at| land(at) == Cell::Falling, &land, [5, 4, 6]);
    }
    falls.sweep(&|at| land(at) == Cell::Falling, &land, [500, 4, 6]);
    assert_eq!(falls.feet().count(), 0);
}

#[test]
fn a_body_enters_once() {
    let mut bodies = Bodies::default();
    let mut met = vec![];
    for tick in 0..20 {
        let y = (70. - 0.6 * f64::from(tick)).max(62.);
        met.extend(bodies.meet(1, i64::from(tick), [0., y, 0.], 1.8, Some(62.9)));
    }
    let [Meets::Enters(speed)] = met[..] else { panic!("{met:?}") };
    assert!((speed - 0.6).abs() < 1e-9);
    // Who is already in the water when the game first sees it, or comes there by a teleport, makes no splash.
    assert_eq!(bodies.meet(2, 20, [0., 62., 0.], 1., Some(62.9)), None);
    assert_eq!(bodies.meet(1, 20, [90., 80., 0.], 1., None), None);
    assert_eq!(bodies.meet(1, 21, [90., 62., 0.], 1., Some(62.9)), None);
}

/// The game stutters most when something happens, which is when somebody falls into the water.
#[test]
fn a_stutter_hides_no_splash() {
    let mut bodies = Bodies::default();
    bodies.meet(1, 0, [0., 72., 0.], 1., Some(62.9));
    bodies.meet(1, 1, [0., 71., 0.], 1., Some(62.9));
    assert_eq!(bodies.meet(1, 11, [0., 61., 0.], 1., Some(62.9)), Some(Meets::Enters(1.)));
    // After a longer time nobody knows how it got there.
    bodies.meet(1, 12, [0., 70., 0.], 1., Some(62.9));
    assert_eq!(bodies.meet(1, 90, [0., 62., 0.], 1., Some(62.9)), None);
}

#[test]
fn a_swimmer_wades_and_a_diver_does_not() {
    let mut bodies = Bodies::default();
    bodies.meet(1, 0, [0., 62., 0.], 1.8, Some(62.9));
    assert_eq!(bodies.meet(1, 1, [0.25, 62., 0.], 1.8, Some(62.9)), Some(Meets::Wades(0.25)));
    bodies.meet(1, 2, [0.5, 55., 0.], 1.8, Some(62.9));
    assert_eq!(bodies.meet(1, 3, [0.75, 55., 0.], 1.8, Some(62.9)), None);
}

#[test]
fn a_harder_fall_throws_more_water() {
    let (step, jump, dive) = (splash(0.1, 0.6), splash(0.4, 0.6), splash(1.4, 0.6));
    assert!(step.force == 0. && jump.force > 0.2 && dive.force == 1.);
    assert!(step.tall < 0.3 && jump.tall < dive.tall && dive.tall < 2., "{step:?} {jump:?} {dive:?}");
    assert!((6.0..20.).contains(&step.life) && dive.life < 24., "{step:?} {dive:?}");
    assert!(splash(0.6, 1.4).tall > splash(0.6, 0.6).tall);
}
