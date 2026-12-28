//! A short crack opening off an existing passage. Only remove buried ice.
//! Each cut keeps one block of ice behind every face except its entrance.
use super::*;

fn buried(site: &mut impl Site, frame: Frame, local: Pos) -> bool {
    let p = frame.at(local);
    // Keep the entire back wall in this chunk, including across turns.
    if !(1..=14).contains(&(p[0] & 15))
        || !(1..=14).contains(&(p[2] & 15))
        || site.tile(p) != Tile::Ice
        || !site.allowed(p)
    {
        return false;
    }
    for axis in [frame.inward, frame.right, UP] {
        for step in [-1, 1] {
            match site.tile(shift(p, axis, step)) {
                Tile::Ice => (),
                Tile::Air if local[2] == 1 && axis == frame.inward && step == -1 => (),
                _ => return false,
            }
        }
    }
    true
}

// Follow the ice instead of forcing a fixed outline through an obstacle.
// The bottom stays narrow. Shoulders widen near the middle of the cut.
fn cut(site: &mut impl Site, frame: Frame, seed: u32) -> Option<Plan> {
    // Both sides of the sill must be solid too. An adjacent channel can
    // flood an apparently dry opening as soon as the fluid ticks.
    if !(-1..=1).all(|x| site.tile(frame.at([x, -1, 0])) == Tile::Ice) {
        return None;
    }
    // Reject a stream, loose rock or existing decoration at the lip.
    for z in -1..=0 {
        for x in -1..=1 {
            for y in 0..=2 {
                if !matches!(site.tile(frame.at([x, y, z])), Tile::Air | Tile::Ice) {
                    return None;
                }
            }
        }
    }
    let mut plan = Plan::new();
    let length = 10 + (seed % 5) as i32;
    let mut x = 0;
    let mut tall = 0;
    let mut last = 0;
    for z in 1..=length {
        let floor = -i32::from(z >= 3) - i32::from(z >= 6);
        let rise = 3 + (z - 1).min(length - z).min(3);
        let top = (floor + rise + mottling(seed, x, z) % 2).min(5);
        // Keep the previous column open through the turn and above each step.
        if !(floor..floor + 3).all(|y| buried(site, frame, [x, y, z])) {
            break;
        }
        let mut high = floor + 2;
        while high < top && buried(site, frame, [x, high + 1, z]) {
            high += 1;
        }
        for y in floor..=high {
            plan.insert([x, y, z], Air);
        }
        let height = high - floor + 1;
        if height >= 6 {
            tall += 1;
        }
        let mut next = x;
        let bend = if (z / 4) % 2 == 0 { 1 } else { -1 };
        for side in [-1, 1] {
            let nx = x + side;
            let turn = z % 4 == 3 && side == bend;
            let step = if turn {
                0
            } else {
                mottling(seed, nx, z / 2) % 3
            };
            let edge = (high - mottling(seed, nx, z) % 2).max(floor + 1);
            let mut end = floor + step;
            while end <= edge && buried(site, frame, [nx, end, z]) {
                end += 1;
            }
            if end - floor - step < 2 {
                continue;
            }
            for y in floor + step..end {
                plan.insert([nx, y, z], Air);
            }
            if turn && end >= floor + 3 {
                next = nx;
            }
            // A narrow ledge can open out on one side above head height.
            if side == bend && z > 1 && end > floor + 4 {
                for y in floor + 3..end {
                    let p = [nx + side, y, z];
                    if !buried(site, frame, p) {
                        break;
                    }
                    plan.insert(p, Air);
                }
            }
        }
        x = next;
        last = z;
    }
    if last < 8 || tall < 3 || plan.len() < 70 {
        return None;
    }
    // Select a ceiling over three free cells without widening the cut.
    if let Some(&tip) = plan
        .keys()
        .filter(|&&p| {
            p[2] >= 3
                && !plan.contains_key(&shift(p, UP, 1))
                && (1..=3).all(|n| plan.contains_key(&shift(p, UP, -n)))
        })
        .max_by_key(|p| p[2])
    {
        plan.insert(tip, Cocoon);
    }
    Some(plan)
}

pub(super) fn find(site: &mut impl Site, corner: Pos, seed: u32) -> Option<(Frame, Plan)> {
    // At most one extra crack in an otherwise unused chunk. No extra random
    // draws, so the existing passes and their branches keep the same seeds.
    if seed.is_multiple_of(3) {
        return None;
    }
    for step in 0..96 {
        let n = (seed % 336 + 73 * step) % 336;
        let inward = SIDES[(n % 4) as usize];
        let right = [inward[2], 0, -inward[0]];
        // Keep the approach in our own chunk as well as the cut.
        let start = 1 + (n / 4 % 7) as i32;
        let cross = (n / 28) as i32 + 2;
        let axis = |d| match d {
            1 => start,
            -1 => 15 - start,
            _ => cross,
        };
        let x = corner[0] + axis(inward[0]);
        let z = corner[2] + axis(inward[2]);
        for band in 0..16 {
            let base = ((band + seed / 336) % 16) as i32 * 4 - 40;
            if !site.allowed([x, base, z]) {
                continue;
            }
            for y in base..base + 4 {
                let center = [x, y, z];
                if site.tile(center) != Tile::Air
                    || site.tile([x, y - 1, z]) != Tile::Ice
                    || site.tile([x, y + 1, z]) != Tile::Air
                    || site.tile(shift(center, inward, 1)) != Tile::Ice
                {
                    continue;
                }
                let frame = Frame {
                    center,
                    inward,
                    right: if seed & 1 == 0 {
                        right
                    } else {
                        right.map(|a| -a)
                    },
                };
                if let Some(plan) = cut(site, frame, seed) {
                    return Some((frame, plan));
                }
            }
        }
    }
    None
}
