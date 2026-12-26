use std::time::Instant;

use super::Material::*;
use super::*;
use crate::tuning::{AIR_WORTH, DOOR_DETOUR, UNDER_WATER_HZ, WETTEST};

/// The lowest block of the test places: high up and in the negative, as on our map.
const LOW: [i32; 3] = [-72, -1000, 40];
const SIZE: [i32; 3] = [64, 48, 64];

/// A place from a function of the block, counted from the lowest corner.
fn place(ground: Option<i32>, block: impl Fn([i32; 3]) -> Material) -> Grid {
    let mut grid = Grid::default();
    grid.move_to(LOW);
    for y in 0..SIZE[1] {
        for z in 0..SIZE[2] {
            for x in 0..SIZE[0] {
                grid.set([LOW[0] + x, LOW[1] + y, LOW[2] + z], block([x, y, z]));
            }
        }
    }
    let height = ground.map_or(i16::MAX, |y| (LOW[1] + y) as i16);
    for x in -5..0 {
        for z in 2..7 {
            grid.put_sky([x, z], &[height; 256]);
        }
    }
    grid
}

/// A room of this size around the middle of an endless block of `wall`.
fn room(size: [i32; 3], wall: Material) -> Grid {
    let low: [i32; 3] = std::array::from_fn(|i| (SIZE[i] - size[i]) / 2);
    place(None, |at| if (0..3).all(|i| (low[i]..low[i] + size[i]).contains(&at[i])) { Air } else { wall })
}

fn ear_in(size: [i32; 3]) -> [f64; 3] {
    let floor = (SIZE[1] - size[1]) / 2;
    at([32.3, f64::from(floor) + 1.6, 32.2])
}

fn at(place: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| place[i] + f64::from(LOW[i]))
}

fn field(ground: Material) -> Grid {
    place(Some(20), move |[_, y, _]| if y < 20 { ground } else { Air })
}

fn ways(grid: &Grid, ear: [f64; 3]) -> Ways {
    let mut ways = Ways::default();
    ways.find(grid, ear.map(|v| v.floor() as i32));
    ways
}

fn hear(grid: &Grid, ear: [f64; 3], from: [f64; 3]) -> Heard {
    heard(grid, &ways(grid, at(ear)), 0.0, at(ear), at(from))
}

#[test]
fn rooms_of_the_design_ring_as_long_as_it_says() {
    let rooms = [
        ("wool room", [5, 3, 5], Cloth, 0.0..0.15),
        ("wooden house", [9, 4, 9], Wood, 0.9..1.3),
        ("stone hut", [5, 3, 5], Stone, 1.6..2.2),
        ("great grotto", [80, 40, 80], Stone, 3.4..4.01),
        ("stone cave", [24, 12, 24], Stone, 3.5..3.9),
        ("ice cave", [24, 12, 24], Ice, 3.8..4.0),
    ];
    let mut last = 0.0;
    for (name, size, wall, expected) in rooms {
        let heard = echo(&room(size, wall), ear_in(size)).unwrap();
        println!(
            "{name:14} {:.2} s, wet {:.2}, bright {:.0}, hush {:.1}",
            heard.seconds, heard.wet, heard.bright, heard.hush
        );
        assert!(expected.contains(&heard.seconds), "{name}: {} s", heard.seconds);
        assert!(heard.seconds > last || name == "stone cave", "{name} rings shorter than the one before");
        last = heard.seconds;
    }
}

#[test]
fn an_echo_is_mixed_from_the_three_of_the_game() {
    assert_eq!(buses(0.0), [0.0; 3]);
    assert!(buses(0.3)[0] < buses(0.6)[0]);
    for (seconds, loudest) in [(0.6, 0), (1.8, 1), (4.0, 2)] {
        assert!(buses(seconds)[loudest] > 0.99, "{seconds}");
    }
    for step in 6..=40 {
        let power: f32 = buses(step as f32 * 0.1).iter().map(|v| v * v).sum();
        assert!((power - 1.0).abs() < 0.01);
    }
}

#[test]
fn soft_places_are_dry_and_hard_ones_are_not() {
    let wet = |grid: &Grid, ear| echo(grid, ear).unwrap();
    let snow = wet(&field(Snow), at([32.3, 21.6, 32.2]));
    let rock = wet(&field(Stone), at([32.3, 21.6, 32.2]));
    let wool = wet(&room([5, 3, 5], Cloth), ear_in([5, 3, 5]));
    let house = wet(&room([9, 4, 9], Wood), ear_in([9, 4, 9]));
    let cave = wet(&room([24, 12, 24], Stone), ear_in([24, 12, 24]));
    println!("snow {snow:?}\nrock {rock:?}\nwool {wool:?}\nhouse {house:?}\ncave {cave:?}");
    assert_eq!((snow.wet, wool.wet), (0.0, 0.0));
    assert!(snow.seconds < 0.3 && snow.hush > 0.9);
    assert!(rock.wet < 0.12 && rock.hush == 0.0);
    assert!(house.wet > 0.3 && cave.wet > house.wet && cave.wet <= WETTEST);
}

#[test]
fn a_thin_cover_of_snow_hushes_a_hard_floor() {
    let floor = |cover| {
        place(None, move |[_, y, _]| {
            if !(20..26).contains(&y) {
                Stone
            } else if y == 20 {
                cover
            } else {
                Air
            }
        })
    };
    let ear = at([32.3, 22.0, 32.2]);
    let (bare, covered) = (echo(&floor(Air), ear).unwrap(), echo(&floor(Cover), ear).unwrap());
    assert!(covered.seconds < 0.6 * bare.seconds, "{covered:?} {bare:?}");
}

#[test]
fn what_is_not_read_yet_neither_rings_nor_blocks() {
    let mut grid = Grid::default();
    grid.move_to(LOW);
    let (ear, there) = (at([32.0; 3].map(|v: f64| v.min(24.0))), at([40.0, 24.0, 32.0]));
    assert_eq!(echo(&grid, ear), None);
    assert_eq!(heard(&grid, &ways(&grid, ear), 1.0, ear, there).gain, 1.0);
    assert_eq!(echo(&grid, [0.0, 0.0, 0.0]), None);
    let far = heard(&grid, &ways(&grid, ear), 0.0, ear, [f64::NAN; 3]);
    assert_eq!((far.gain, far.lowpass), (1.0, 20_000.0));
}

#[test]
fn an_open_field_changes_nothing() {
    let grid = field(Snow);
    for from in [[32.0, 21.0, 40.0], [32.0, 20.0, 60.0], [200.0, 30.0, 32.0]] {
        let heard = hear(&grid, [32.3, 21.6, 32.2], from);
        assert_eq!((heard.gain, heard.lowpass, heard.from), (1.0, 20_000.0, at(from)));
    }
}

/// Two rooms of 9x4x9 with a wall at x = 32, and what stands in its doorway.
fn two_rooms(door: Material) -> Grid {
    place(None, move |[x, y, z]| match (x, y, z) {
        (32, 20 | 21, 32) => door,
        (32, _, _) => Stone,
        (23..42, 20..24, 28..37) => Air,
        _ => Stone,
    })
}

#[test]
fn a_wall_muffles_and_a_door_less() {
    let (ear, there) = ([28.5, 21.6, 32.5], [36.5, 21.0, 32.5]);
    let [open, door, wall] = [Air, Thin, Stone].map(|door| hear(&two_rooms(door), ear, there));
    println!("open {open:?}\ndoor {door:?}\nwall {wall:?}");
    assert_eq!((open.gain, open.lowpass), (1.0, 20_000.0));
    assert!((0.30..0.40).contains(&door.gain) && (2400.0..3500.0).contains(&door.lowpass));
    assert!((0.17..0.25).contains(&wall.gain) && (900.0..1900.0).contains(&wall.lowpass));
    assert_eq!(wall.from, at(there));
}

#[test]
fn a_mountain_leaves_a_faint_rumble() {
    let grid = place(None, |[x, ..]| if (10..50).contains(&x) { Stone } else { Air });
    let heard = hear(&grid, [5.5, 24.0, 32.0], [55.5, 24.0, 32.0]);
    assert!((0.02..0.05).contains(&heard.gain) && (250.0..500.0).contains(&heard.lowpass), "{heard:?}");
}

/// A corridor along x that turns to z at its end.
fn corridor() -> Grid {
    place(None, |[x, y, z]| match (x, y, z) {
        (10..42, 20..23, 10..12) | (40..42, 20..23, 10..50) => Air,
        _ => Stone,
    })
}

#[test]
fn around_a_corner_a_sound_comes_from_the_corner() {
    let (ear, there) = ([20.5, 21.6, 11.0], [41.0, 21.0, 30.0]);
    let heard = hear(&corridor(), ear, there);
    println!("{heard:?}");
    let away: [f64; 3] = std::array::from_fn(|i| heard.from[i] - at(ear)[i]);
    let length = away.iter().map(|v| v * v).sum::<f64>().sqrt();
    assert!(away[0] / length > 0.97, "it comes along the corridor, not through the rock: {away:?}");
    assert!((27.0..29.0).contains(&length), "as far away as it is: {length}");
    assert!(heard.gain > 0.4 && heard.lowpass > 5000.0);
}

#[test]
fn a_block_in_a_wall_is_heard_from_its_free_side() {
    let heard = hear(&corridor(), [20.5, 21.6, 11.0], [42.5, 21.5, 30.5]);
    assert!(heard.gain > 0.5, "{heard:?}");
}

#[test]
fn stepping_out_from_behind_a_wall_is_smooth() {
    // Along z behind a stone wall with an opening from 30 to 34.
    let grid = place(None, |[x, y, z]| match (x, y, z) {
        (32, _, _) if !(30..34).contains(&z) => Stone,
        (10..54, 20..26, 5..60) => Air,
        _ => Stone,
    });
    let (mut last, mut quietest) = (None::<Heard>, 1.0_f32);
    for step in 0..400 {
        let ear = [27.0, 21.6, 10.5 + f64::from(step) * 0.1];
        let now = hear(&grid, ear, [39.0, 21.5, 32.0]);
        if let Some(last) = last {
            let jump = 20.0 * (now.gain / last.gain).log10().abs();
            assert!(jump < 4.0, "a step of ten centimetres at {} makes {jump} dB", ear[2]);
        }
        (last, quietest) = (Some(now), quietest.min(now.gain));
    }
    assert!(quietest < 0.9);
}

#[test]
fn the_surface_of_water_takes_the_high_notes() {
    let pool = place(Some(30), |[_, y, _]| {
        if y < 10 {
            Stone
        } else if y < 30 {
            Water
        } else {
            Air
        }
    });
    let (above, below, deep) = ([32.0, 32.0, 32.0], [32.0, 25.5, 36.0], [40.0, 25.5, 36.0]);
    let (into, together) = (hear(&pool, above, below), hear(&pool, below, deep));
    assert!(into.gain < 0.4 && into.lowpass < 3000.0, "{into:?}");
    assert!(together.gain > 0.6 && together.lowpass > into.lowpass, "{together:?}");
    assert!(echo(&pool, at(below)).is_some());
}

#[test]
fn a_block_is_known_by_its_name_its_shape_and_its_step() {
    use Shape::{Full, Open, Thin as Slim};
    for (state, step, shape, expected) in [
        ("minecraft:air", "", Open, Air),
        ("minecraft:stone", "minecraft:block.stone.step", Full, Stone),
        ("minecraft:snow[layers=1]", "minecraft:block.snow.step", Open, Cover),
        ("minecraft:snow[layers=8]", "minecraft:block.snow.step", Full, Snow),
        ("minecraft:snow_block", "minecraft:block.snow.step", Full, Snow),
        ("minecraft:powder_snow", "minecraft:block.powder_snow.step", Open, Snow),
        ("minecraft:packed_ice", "minecraft:block.glass.step", Full, Ice),
        ("minecraft:spruce_leaves[persistent=true,waterlogged=false]", "minecraft:block.grass.step", Full, Leaves),
        ("minecraft:spruce_planks", "minecraft:block.wood.step", Full, Wood),
        ("minecraft:oak_door[half=lower,open=false]", "minecraft:block.wood.step", Slim, Thin),
        ("minecraft:oak_door[half=lower,open=true]", "minecraft:block.wood.step", Slim, Air),
        ("minecraft:barrel[facing=up,open=true]", "minecraft:block.wood.step", Full, Wood),
        ("minecraft:spruce_fence[waterlogged=false]", "minecraft:block.wood.step", Slim, Air),
        ("minecraft:spruce_fence[waterlogged=true]", "minecraft:block.wood.step", Slim, Water),
        ("minecraft:glass_pane[east=true]", "minecraft:block.glass.step", Slim, Thin),
        ("minecraft:kelp_plant", "minecraft:block.wet_grass.step", Open, Water),
        ("minecraft:short_grass", "minecraft:block.grass.step", Open, Air),
        ("minecraft:gravel", "minecraft:block.gravel.step", Full, Earth),
        ("minecraft:white_wool", "minecraft:block.wool.step", Full, Cloth),
        ("another_mod:who_knows", "another_mod:block.odd.step", Full, Stone),
    ] {
        assert_eq!(material(state, step, shape), expected, "{state}");
    }
    assert!(Material::ALL.iter().enumerate().all(|(i, material)| *material as usize == i));
}

#[test]
fn the_copy_moves_with_the_ear_and_keeps_what_it_knows() {
    let mut grid = Grid::default();
    grid.move_to([0, 0, 0]);
    grid.put([4, 3, 4], &[Stone; 512]);
    grid.move_to([8, -8, 16]);
    assert_eq!((grid.at([32, 24, 32]), grid.at([39, 31, 39])), (Stone, Stone));
    assert_eq!((grid.at([31, 24, 32]), grid.at([40, 31, 39])), (Unknown, Unknown));
    grid.move_to([5000, 0, -5000]);
    grid.move_to([0, 0, 0]);
    assert_eq!(grid.at([32, 24, 32]), Unknown);
}

#[test]
fn the_window_reads_the_nearest_first_and_nothing_twice() {
    let mut window = Window::default();
    assert_eq!((window.unread().count(), window.again()), (0, None));
    let ear = [100.0, -1500.0, 3.0];
    let low = window.follow(ear).unwrap();
    assert!((0..3).all(|i| (24.0..40.0).contains(&(ear[i] - f64::from(low[i])))));
    let first = window.unread().next().unwrap();
    assert!((0..3).all(|i| (ear[i] - f64::from(first[i] * BRICK)).abs() < 16.0));
    assert_eq!(window.unread().count(), 384);
    let all: Vec<_> = window.unread().collect();
    for brick in all {
        window.done(brick);
    }
    assert_eq!(window.unread().count(), 0);
    assert_eq!(window.follow([102.0, -1500.0, 5.0]), None, "a step moves nothing");
    assert!(window.follow([111.0, -1500.0, 3.0]).is_some());
    assert_eq!(window.unread().count(), 48, "one layer is new");
    assert!(window.follow([1e9, 1e9, -1e9]).is_some());
    assert_eq!(window.unread().count(), 384);
}

fn db(gain: f32) -> f32 {
    20.0 * gain.log10()
}

/// Where a sound seems to come from, in degrees around the ear.
fn bearing(ear: [f64; 3], heard: &Heard) -> f64 {
    (heard.from[2] - at(ear)[2]).atan2(heard.from[0] - at(ear)[0]).to_degrees()
}

/// A corridor along x with a room beside it, and what stands in the doorway of the room.
fn side_room(door: Material) -> Grid {
    place(None, move |[x, y, z]| match (x, y, z) {
        (35, 20 | 21, 32) => door,
        (10..50, 20..23, 30 | 31) | (34..41, 20..23, 33..40) => Air,
        _ => Stone,
    })
}

#[test]
fn a_closed_door_around_a_corner_is_still_a_door() {
    let (ear, there) = ([26.5, 21.6, 31.0], [38.5, 21.5, 37.5]);
    let [open, door, wall] = [Air, Thin, Stone].map(|door| hear(&side_room(door), ear, there));
    println!(
        "open {:.1} dB, door {:.1} dB {:.0} Hz, wall {:.1} dB",
        db(open.gain),
        db(door.gain),
        door.lowpass,
        db(wall.gain)
    );
    // In a straight line a door takes about 8.5 dB.
    assert!((8.0..10.0).contains(&(db(open.gain) - db(door.gain))));
    assert!(db(door.gain) > db(wall.gain) + 12.0 && (1400.0..2000.0).contains(&door.lowpass));
    assert!((bearing(ear, &door) - bearing(ear, &open)).abs() < 10.0, "it comes from the door, not from the rock");
    assert!((db(door.echo) - db(door.gain)).abs() < 3.0, "the door swallows the echo too: {door:?}");
}

#[test]
fn nobody_goes_through_a_door_when_an_open_way_is_hardly_longer() {
    // Two corridors along x with a door between them, and an open passage so many blocks further on.
    let doors = |passage: i32| {
        let grid = place(None, move |[x, y, z]| match (x, y, z) {
            (20, 20 | 21, 32) => Thin,
            (10..50, 20..23, 30 | 31 | 33 | 34) => Air,
            (_, 20..23, 32) if x == passage => Air,
            _ => Stone,
        });
        let ear = at([20.5, 21.5, 30.5]);
        ways(&grid, ear).around(&grid, ear, at([20.5, 21.5, 34.5])).unwrap().doors
    };
    let further = DOOR_DETOUR as i32 / 2;
    assert_eq!((doors(20 + further - 2), doors(20 + further + 8)), (0.0, 1.0));
}

#[test]
fn a_cliff_sounds_the_same_from_above_and_from_below() {
    for height in [4, 6, 8, 12] {
        let grid = cliff(height);
        let (low, high) = ([26.5, 11.6, 32.5], [36.5, f64::from(height) + 11.5, 32.5]);
        let (up, down) = (hear(&grid, low, high), hear(&grid, high, low));
        println!("cliff of {height}: {:.1} dB from below, {:.1} dB from above", db(up.gain), db(down.gain));
        assert!((db(up.gain) - db(down.gain)).abs() < 1.5 && db(up.gain) > -5.0);
    }
}

#[test]
fn nothing_ends_at_the_edge_of_the_copy() {
    // A ridge of 5 blocks across the field; the copy ends at x = 64.
    let height = |x: i32| if (40..44).contains(&x) { 25 } else { 20 };
    let mut grid = place(Some(20), |[x, y, _]| if y < height(x) { Stone } else { Air });
    sky(&mut grid, |x, _| height(x));
    let ear = [32.5, 21.6, 32.5];
    let heard: Vec<Heard> = (0..60).map(|i| hear(&grid, ear, [50.0 + f64::from(i) * 0.5, 21.5, 32.5])).collect();
    let most = heard.windows(2).map(|w| (db(w[1].gain) - db(w[0].gain)).abs()).fold(0.0, f32::max);
    println!(
        "over a ridge: {:.1} dB inside, {:.1} dB far outside, steps of {most:.2} dB",
        db(heard[0].gain),
        db(heard[59].gain)
    );
    assert!(most < 1.0 && db(heard[59].gain) > -6.0);
}

#[test]
fn a_long_way_fades_out() {
    // A tunnel with a bend; from x = 51 on the way is longer than any that is looked for.
    let grid = place(None, |[x, y, z]| match (x, y, z) {
        (10 | 11, 20..23, 5..40) | (10..64, 20..23, 38 | 39) => Air,
        _ => Stone,
    });
    let heard: Vec<Heard> =
        (0..64).map(|i| hear(&grid, [11.0, 21.6, 30.5], [30.0 + f64::from(i) * 0.5, 21.5, 39.0])).collect();
    let most = heard.windows(2).map(|w| (db(w[1].gain) - db(w[0].gain)).abs()).fold(0.0, f32::max);
    println!("tunnel: {:.1} dB, at the end {:.1} dB, steps of {most:.1} dB", db(heard[0].gain), db(heard[63].gain));
    assert!(most < 5.0, "it was 25 dB at once: {most}");
}

#[test]
fn a_wall_far_away_comes_in_slowly_and_a_near_one_at_once() {
    let (ear, wall) = ([0.0; 3], |from| Heard { gain: 0.3, echo: 0.3, lowpass: 900.0, from });
    let after = |far: f64, seconds: f32| {
        let (mut trail, mouth) = (Trail::default(), [far, 0.0, 0.0]);
        assert_eq!(trail.step(0.01, ear, mouth, Heard::clear(mouth)).gain, 1.0);
        let mut last = 1.0;
        for _ in 0..(seconds * 100.0) as u32 {
            let now = trail.step(0.01, ear, mouth, wall(mouth)).gain;
            assert!(far < 20.0 || db(last / now) < 0.25, "{} dB in a hundredth of a second", db(last / now));
            last = now;
        }
        last
    };
    assert!(after(5.0, 0.25) < 0.33 && after(30.0, 0.25) > 0.75 && after(30.0, 4.0) < 0.32);
}

#[test]
fn whoever_runs_round_a_house_hears_the_next_corner() {
    let house = |x: i32, z: i32| (20..44).contains(&x) && (20..44).contains(&z);
    let mut grid = place(Some(20), |[x, y, z]| if y < if house(x, z) { 32 } else { 20 } { Stone } else { Air });
    sky(&mut grid, |x, z| if house(x, z) { 32 } else { 20 });
    let there = [46.5, 21.5, 30.5];
    // The ways are still those from in front of the corner.
    let old = ways(&grid, at([17.5, 21.6, 24.5]));
    for x in [17.5, 19.5, 21.5, 23.5] {
        let ear = [x, 21.6, 18.3];
        let (late, now) = (heard(&grid, &old, 0.0, at(ear), at(there)), hear(&grid, ear, there));
        let (late_from, now_from) = (bearing(ear, &late), bearing(ear, &now));
        println!(
            "x = {x}: {late_from:.0} instead of {now_from:.0} degrees, {:.1} and {:.1} dB",
            db(late.gain),
            db(now.gain)
        );
        assert!((late_from - now_from).abs() < 20.0 && (db(late.gain) - db(now.gain)).abs() < 2.0);
    }
}

#[test]
fn steps_on_the_floor_above_come_through_the_floor() {
    let grid = place(None, |[_, y, _]| match y {
        20..23 | 24..27 => Air,
        23 => Wood,
        _ => Stone,
    });
    let ear = [32.5, 21.62, 32.5];
    for aside in [0.0, 0.5, 0.9, 1.5] {
        let step = [32.5 + aside, 24.0, 32.5];
        assert!(!own_body(at(ear), at(step)) && db(hear(&grid, ear, step).gain) < -6.0, "{aside}");
    }
    for own in [[32.5, 20.0, 32.5], [32.9, 20.5, 32.2], [32.5, 21.2, 32.5]] {
        assert!(own_body(at(ear), at(own)), "{own:?}");
    }
    assert!(!own_body(at(ear), at([34.1, 20.0, 32.5])), "somebody behind the wall beside");
}

#[test]
fn a_voice_in_a_cave_rings_there() {
    // Rock with a cave from x = 30 on; the field in front of it lies open.
    let mut grid = place(None, |[x, y, z]| match (x, y, z) {
        (..30, 20.., _) | (30..60, 20..28, 26..38) => Air,
        _ => Stone,
    });
    sky(&mut grid, |x, _| if x < 30 { 20 } else { 48 });
    let (inside, outside) = (at([50.5, 21.6, 32.2]), at([20.5, 21.6, 32.2]));
    let mut rooms = Rooms::default();
    rooms.look(&grid, 0.1, &[(7, inside)]);
    let (cave, field) = (rooms.of(7).unwrap(), echo(&grid, outside).unwrap());
    println!("cave {cave:?}\nfield {field:?}");
    assert!(cave.wet > 0.6 && cave.wet > 4.0 * field.wet && cave.seconds > 2.0 * field.seconds);
    // A block in that cave should also be heard with the cave's long tail from out on the field.
    let clear = Heard::clear(inside);
    let ring = treat(&field, source_echo(&grid, inside), &clear, 30.0, false, 0.7).unwrap();
    let dry = treat(&field, None, &clear, 30.0, false, 0.7).unwrap();
    assert!(ring.sends[1].hypot(ring.sends[2]) > 0.5 && dry.sends[1].hypot(dry.sends[2]) < 0.05, "{ring:?} vs {dry:?}");
    assert!(ring.echo_lowpass < 6500.0);
    // Out of the copy it stays as it was, and it changes little by little.
    rooms.look(&grid, 0.1, &[(7, at([90.0, 21.6, 32.2]))]);
    assert_eq!(rooms.of(7), Some(cave));
    rooms.look(&grid, 0.1, &[(7, outside), (8, outside)]);
    let step = cave.wet - rooms.of(7).unwrap().wet;
    assert!(step > 0.0 && step < 0.4 * (cave.wet - field.wet));
    assert_eq!((rooms.of(8), rooms.of(9)), (Some(field), None));
}

#[test]
fn rock_swallows_the_echo_as_it_swallows_the_voice() {
    let ear = [28.5, 21.6, 32.5];
    let wall = hear(&two_rooms(Stone), ear, [36.5, 21.0, 32.5]);
    println!("wall {:.1} dB, echo {:.1} dB", db(wall.gain), db(wall.echo));
    assert!((wall.echo - wall.gain).abs() < 1e-6 && db(wall.gain) < -9.0);
    // A pillar in one cave: the voice has to go around, the echo is everywhere.
    let pillar = place(None, |[x, y, z]| match (x, y, z) {
        (30..34, _, 30..35) => Stone,
        (10..54, 20..30, 10..54) => Air,
        _ => Stone,
    });
    let behind = hear(&pillar, [27.5, 21.6, 32.5], [36.5, 21.5, 32.5]);
    println!("pillar {:.1} dB, echo {:.1} dB", db(behind.gain), db(behind.echo));
    assert!(db(behind.gain) < -2.0 && db(behind.echo) > 0.6 * db(behind.gain));
}

#[test]
fn a_sound_of_the_game_gets_the_walls_the_air_and_the_water() {
    let cave = Echo { seconds: 3.0, wet: 0.8, bright: 5500.0, hush: 0.0, early: 0.3 };
    let (field, clear) = (Echo { bright: 20_000.0, ..Echo::default() }, Heard::clear([0.0; 3]));
    assert_eq!(treat(&field, None, &clear, 8.0, false, 0.7), None, "near by in the open the game does it all");
    let far = treat(&field, None, &clear, 30.0, false, 0.7).unwrap();
    assert!(far.lowpass < AIR_WORTH && far.direct == 1.0 && far.sends == [0.0; 3]);
    let under = treat(&field, None, &clear, 3.0, true, 0.7).unwrap();
    assert!(under.lowpass == UNDER_WATER_HZ && under.direct < 1.0);
    let wall = Heard { gain: 0.1, echo: 0.1, lowpass: 900.0, ..clear };
    let (open, behind) =
        (treat(&cave, None, &clear, 8.0, false, 1.0).unwrap(), treat(&cave, None, &wall, 8.0, false, 1.0).unwrap());
    assert!((behind.sends[2] / open.sends[2] - 0.1).abs() < 1e-4, "all of the wall, not half of it");
}

/// Low ground up to x = 32 and a step up of `height` blocks from there on.
fn cliff(height: i32) -> Grid {
    let mut grid = place(Some(10), |[x, y, _]| if y < if x < 32 { 10 } else { 10 + height } { Stone } else { Air });
    sky(&mut grid, |x, _| if x < 32 { 10 } else { 10 + height });
    grid
}

/// Sets how high every column is, as the game would tell it. Both count from the lowest corner.
fn sky(grid: &mut Grid, height: impl Fn(i32, i32) -> i32) {
    for chunk_x in -5..0 {
        for chunk_z in 2..7 {
            let heights: Vec<i16> = (0..256)
                .map(|i| height(chunk_x * 16 + i % 16 - LOW[0], chunk_z * 16 + i / 16 - LOW[2]))
                .map(|y| (LOW[1] + y) as i16)
                .collect();
            grid.put_sky([chunk_x, chunk_z], &heights);
        }
    }
}

/// Spruces 12 blocks high on snow, one on every 6 blocks.
fn forest() -> Grid {
    let crown = |x: i32, z: i32| (x % 6 - 3).abs().max((z % 6 - 3).abs()) <= 2;
    let mut grid = place(Some(20), |[x, y, z]| match y {
        ..20 => Snow,
        20..32 if x % 6 == 3 && z % 6 == 3 => Wood,
        24..33 if crown(x, z) => Leaves,
        _ => Air,
    });
    sky(&mut grid, |x, z| if crown(x, z) { 33 } else { 20 });
    grid
}

/// Houses of 9x6x9 with a closed door and a window, 5 blocks apart.
fn village() -> Grid {
    let house = |v: i32| (v % 14 < 9).then_some(v % 14);
    let mut grid = place(Some(20), |[x, y, z]| match (house(x), y, house(z)) {
        (_, ..20, _) => Snow,
        (Some(1..8), 20..25, Some(1..8)) => Air,
        (Some(0), 20 | 21, Some(4)) | (Some(4), 21 | 22, Some(0)) => Thin,
        (Some(_), 20..26, Some(_)) => Wood,
        _ => Air,
    });
    sky(&mut grid, |x, z| if house(x).is_some() && house(z).is_some() { 26 } else { 20 });
    grid
}

/// Prints what the work costs: `cargo test --release -p voxtrail_audio costs -- --nocapture --ignored`.
#[test]
#[ignore = "measures"]
fn costs() {
    // The best of many, as other work on the computer only ever adds.
    let time = |name: &str, times: u32, f: &mut dyn FnMut()| {
        let best = (0..times).map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        });
        println!("{name:32} {:9.2} us", best.min().unwrap_or_default().as_secs_f64() * 1e6);
    };
    let (cave, open) = (room([24, 12, 24], Stone), field(Snow));
    let (inside, outside) = (ear_in([24, 12, 24]), at([32.3, 21.6, 32.2]));
    let mut found = Ways::default();
    let (cliff, wood, street) = (cliff(14), forest(), village());
    let places = [
        ("cave", &cave, inside),
        ("field", &open, outside),
        ("cliff", &cliff, at([26.5, 11.6, 32.5])),
        ("forest", &wood, outside),
        ("village", &street, at([39.5, 21.6, 32.2])),
    ];
    for (name, grid, ear) in places {
        time(&format!("{name}: echo"), 500, &mut || {
            std::hint::black_box(echo(grid, ear));
        });
        time(&format!("{name}: ways"), 30, &mut || found.find(grid, ear.map(|v| v.floor() as i32)));
        let near = std::array::from_fn(|i| ear[i] + [8.0, 1.0, 6.0][i]);
        let far = std::array::from_fn(|i| ear[i] + [25.0, 3.0, 12.0][i]);
        time(&format!("{name}: source echo"), 5000, &mut || {
            std::hint::black_box(source_echo(grid, near));
        });
        time(&format!("{name}: a sound 10 blocks away"), 5000, &mut || {
            std::hint::black_box(heard(grid, &found, 0.5, ear, near));
        });
        time(&format!("{name}: a sound 28 blocks away"), 5000, &mut || {
            std::hint::black_box(heard(grid, &found, 0.5, ear, far));
        });
    }
    time("copy of the blocks", 200, &mut || drop(std::hint::black_box(cave.clone())));
    let mut moving = cave.clone();
    let mut x = 0;
    time("moving it by a brick", 200, &mut || {
        x += BRICK;
        moving.move_to([LOW[0] + x, LOW[1], LOW[2]]);
    });
}

#[test]
fn the_listener_sets_how_much_walls_take_away() {
    let wall = Heard { gain: 0.1, echo: 0.2, lowpass: 500.0, from: [1.0, 2.0, 3.0] };
    assert_eq!(wall.by(1.0), wall);
    assert_eq!(wall.by(0.0), Heard { gain: 1.0, echo: 1.0, lowpass: 20_000.0, ..wall });
    let half = wall.by(0.5);
    assert!((half.gain - 0.316).abs() < 0.001, "half the decibels: {}", half.gain);
    assert!((half.lowpass - 3162.3).abs() < 1.0, "half the octaves: {}", half.lowpass);
}

#[test]
fn game_sounds_reflect_from_near_walls_without_doubling_the_room() {
    let (hut, cave) = ([9, 4, 9], [24, 12, 24]);
    let room_tone = |size, wall| echo(&room(size, wall), ear_in(size)).unwrap();
    let (house, stone, ice) = (room_tone(hut, Wood), room_tone(cave, Stone), room_tone(cave, Ice));
    let tunnel = echo(&corridor(), at([20.5, 21.6, 11.0])).unwrap();
    let grotto = room_tone([80, 40, 80], Stone);
    let clear = Heard::clear(ear_in(hut));
    let footstep = |room| treat(&room, None, &clear, 1.6, false, 0.7).unwrap().sends;
    assert!(footstep(house)[0] > 0.45);
    assert!(tunnel.early > stone.early && stone.early > grotto.early);
    assert!(footstep(tunnel)[0] > footstep(stone)[0]);
    assert!(footstep(ice)[1] > footstep(stone)[1]);
    assert!(footstep(stone)[2] > 0.75 && footstep(grotto)[2] > 0.75);
    assert!(treat(&house, None, &clear, 1.6, false, 0.0).is_none());
    let single = treat(&house, None, &clear, 9.0, false, 0.7).unwrap();
    let both = treat(&house, Some(house), &clear, 9.0, false, 0.7).unwrap();
    assert_eq!(single, both);
}

#[test]
fn a_solid_source_uses_the_room_just_outside_and_an_unknown_one_falls_back() {
    let mut grid = room([24, 12, 24], Stone);
    let center = at([32.5, 18.5, 32.5]);
    grid.set(center.map(|x| x.floor() as i32), Wood);
    let above = at([32.5, 19.5, 32.5]);
    assert_eq!(source_echo(&grid, center), source_echo(&grid, above));
    assert!(source_echo(&grid, center).unwrap().seconds > 2.0);
    assert!(source_echo(&grid, at([92.0, 20.0, 32.0])).is_none());
    assert!(source_echo(&Grid::default(), center).is_none());
}
