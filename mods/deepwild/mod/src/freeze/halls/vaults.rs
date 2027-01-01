//! Open chambers cut in cross sections. Even the widest bank leaves a
//! block for the skin added by finish, inside the validated local frame.
use super::*;
use crate::place::Dice;

pub(super) fn draw(kind: Kind, seed: u32) -> Plan {
    let mut dice = Dice(u64::from(seed));
    let end = dice.roll(4, 5);
    let height = dice.roll(5, 9);
    let depth = dice.roll(5, 6);
    let mut plan = Plan::new();
    let luck = Luck(seed as i32);
    for z in -6_i32..=end {
        let min = match z {
            -6 | -5 => 1,
            -4 => 2,
            -3 | 3 => 4,
            -2..=2 => 5,
            _ => 3,
        };
        let sides = [0, 1].map(|_| dice.roll(min, (min + 2).min(5)));
        for x in -sides[0]..=sides[1] {
            let n = mottling(seed, x, z);
            let roof = (height - (x * x + z * z) / 7 - n % 2).max(3);
            let floor = if kind == Kind::Chasm && z.abs() <= 2 {
                -depth
            } else {
                -1
            };
            for y in floor..=roof {
                let part = if y == floor {
                    if patch(luck, [x, y, z], 1) > 0.45 { Blue } else { Rock }
                } else if y == roof {
                    if patch(luck, [x, y, z], 1) > 0.62 { Blue } else { Rock }
                } else if y == roof - 1 && y >= 3 && patch(luck, [x, 0, z], 3) > 0.6 {
                    Pendant
                } else {
                    Air
                };
                plan.insert([x, y, z], part);
            }
            if (x == -sides[0] || x == sides[1]) && z >= -3 && patch(luck, [x, 0, z], 2) > 0.52 {
                plan.insert([x, floor + 1, z], Crystal);
            }
        }
    }
    match kind {
        Kind::Lake => lake(&mut plan, &mut dice, seed, end),
        Kind::Glacier => glacier(&mut plan, &mut dice),
        Kind::Chasm => chasm(&mut plan, &mut dice, depth),
        _ => unreachable!(),
    }
    finish(&mut plan);
    plan
}

fn lake(plan: &mut Plan, dice: &mut Dice, seed: u32, end: i32) {
    // The light level of an ice crystal lamp is 11, allowing real ice
    // above it. Keep a dry bank around both ends of the lake.
    let last = end - 2;
    let deep = dice.roll(3, 5);
    let mut middle = dice.roll(-1, 1);
    for z in -2..=last {
        middle = (middle + dice.roll(-1, 1)).clamp(-1, 1);
        let width = dice.roll(1, 2);
        for x in middle - width..=middle + width {
            let n = mottling(seed, x, z);
            let bed = -deep + n % 2;
            plan.insert([x, -1, z], IceSheet);
            for y in bed..=-2 {
                plan.insert([x, y, z], Water);
            }
            plan.insert(
                [x, bed - 1, z],
                if x == middle || n % 4 == 0 {
                    Lamp
                } else {
                    Blue
                },
            );
        }
    }
    // A fluted frozen waterfall, wider at the foot.
    for x in middle - 2..=middle + 2 {
        let height = dice.roll(4, 8) - (x - middle).abs();
        for y in -1..=height {
            let part = if x == middle {
                IceSheet
            } else {
                Blue
            };
            plan.insert([x, y, last + 1], part);
        }
        plan.insert([x, height + 1, last + 1], Packed);
    }
}

fn glacier(plan: &mut Plan, dice: &mut Dice) {
    // Stagger the ridges. Each arch spans one fork while the opposite
    // fork stays open. Cross over at any gap in the spine.
    let mut side = if dice.roll(0, 1) == 0 { -1 } else { 1 };
    for z in [-2, 0, 2] {
        let center = dice.roll(-1, 1);
        let arch = dice.roll(3, 5);
        for x in 0..=4 {
            let at = center + side * x;
            let pillar = x == 0 || x == 4;
            let top = if pillar { arch + 1 } else { arch };
            for y in if pillar { 0 } else { arch - 1 }..=top {
                let part = if x == 2 && y == top - 1 {
                    Lamp
                } else if pillar && y < 2 {
                    Blue
                } else {
                    Packed
                };
                plan.insert([at, y, z], part);
            }
        }
        if z < 2 && dice.roll(0, 1) == 1 {
            for y in 0..arch {
                plan.insert([center, y, z + 1], Blue);
            }
            plan.insert([center, arch, z + 1], Crystal);
        }
        side *= -1;
    }
}

fn chasm(plan: &mut Plan, dice: &mut Dice, depth: i32) {
    let side = if dice.roll(0, 1) == 0 { -1 } else { 1 };
    let bridge = -side * dice.roll(0, 2);
    for z in -2_i32..=2 {
        plan.insert([bridge, -1, z], Blue);
        if z.abs() == 2 || dice.roll(0, 2) == 0 {
            plan.insert([bridge - side, -1, z], Packed);
        }
        if z.abs() <= 1 {
            plan.insert([bridge, -2, z], Lamp);
        }
    }
    // Across the bottom, then along a stepped shelf up to the far lip.
    let x = side * dice.roll(3, 4);
    for z in -2..=2 {
        let level = (-depth + z + 3).min(-1);
        for y in -depth..=level {
            plan.insert([x, y, z], if y == level { Packed } else { Blue });
        }
        for y in level + 1..=level + 3 {
            plan.insert([x, y, z], Air);
        }
    }
}
