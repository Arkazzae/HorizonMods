//! Carve from an existing dry cave mouth into a bank of ice. Local +Z points
//! into the glacier. Plan the entire chamber before touching the world.
use super::*;
use crate::crystal::room::Luck;
use std::collections::BTreeMap;

mod clefts;
mod vaults;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Heart,
    Rift,
    Garden,
    Lake,
    Glacier,
    Chasm,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Part {
    Air,
    /// The ice and the calcite that are there already, packed ice instead of anything else.
    Rock,
    Packed,
    Blue,
    Echo,
    Lamp,
    Crystal,
    Pendant,
    Moss,
    Flower,
    Fern,
    Blossom,
    Fan,
    Mimosa,
    HeartBud,
    Cocoon,
    Water,
    IceSheet,
}
use Part::*;

type Plan = BTreeMap<Pos, Part>;

#[derive(Debug, Copy, Clone)]
struct Frame {
    center: Pos,
    inward: Pos,
    right: Pos,
}

impl Frame {
    fn at(self, [x, y, z]: Pos) -> Pos {
        shift(
            shift(shift(self.center, self.inward, z), self.right, x),
            UP,
            y,
        )
    }
}

// Coordinate-based noise keeps a particular ledge stable when another changes.
fn mottling(seed: u32, x: i32, z: i32) -> i32 {
    let n = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (z as u32).wrapping_mul(0x27d4eb2d);
    ((n ^ (n >> 15)).wrapping_mul(0x85ebca6b) >> 24) as i32
}

/// Smooth noise from 0 to 1, for things that lie in patches.
fn patch(luck: Luck, at: Pos, kind: i32) -> f64 {
    luck.noise(at.map(|v| f64::from(v) / 3.4), kind)
}

fn span(kind: Kind, x: i32, z: i32, r2: i32, noise: i32) -> (i32, i32) {
    // Heights of the highest floor block and the first ceiling block.
    match kind {
        Kind::Heart => {
            let level = match r2 {
                0..=5 => -3,
                6..=13 => -2,
                _ => -1,
            };
            (level, 9 - r2 / 6 - noise % 2)
        }
        Kind::Rift => {
            let level = if z.abs() >= 3 {
                -1
            } else {
                -6 + noise % 2 + x.abs() / 4
            };
            (level, 8 - (x * x + z * z / 2) / 5 - noise % 2)
        }
        Kind::Garden => {
            let terrace = (z + 1 + x.abs() + noise % 2).div_euclid(2).clamp(0, 4);
            (terrace - 1, 8 + terrace / 2 - r2 / 7 - noise % 2)
        }
        Kind::Lake | Kind::Glacier | Kind::Chasm => unreachable!(),
    }
}

fn chamber(kind: Kind, seed: u32) -> Plan {
    if matches!(kind, Kind::Lake | Kind::Glacier | Kind::Chasm) {
        return vaults::draw(kind, seed);
    }
    let mut plan = Plan::new();
    let luck = Luck(seed as i32);
    for x in -6_i32..=6 {
        for z in -5_i32..=6 {
            let n = mottling(seed, x, z);
            let r2 = x * x + z * z;
            let rim = r2 + n % 7 - 3;
            if rim > 39 {
                continue;
            }
            let (base, top) = span(kind, x, z, r2, n);
            let top = top.max(base + 3);
            // The bands of the world run on through the walls. Blue ice lies in them in patches.
            for y in base..=top {
                let rock = if patch(luck, [x, y, z], 1) > 0.6 { Blue } else { Rock };
                let part = if rim > 30 && (z >= -3 || x.abs() > 2) {
                    rock
                } else if y == base && base < -1 {
                    Blue
                } else if y == base || y == top {
                    rock
                } else {
                    Air
                };
                plan.insert([x, y, z], part);
            }
            if rim < 30 && x.abs() >= 2 && top - base >= 4 {
                // Plants stand together and leave the rest of the floor bare.
                let dense = patch(luck, [x, 0, z], 2) + if kind == Kind::Garden { 0.1 } else { 0. };
                let cover = match (kind, n % 9) {
                    (_, 0..=3) if dense < 0.34 => Some(Crystal),
                    _ if dense < 0.54 => None,
                    (Kind::Garden, 0..=4) => Some(Fern),
                    (_, 5) => Some(Flower),
                    (_, 6..) => Some(Moss),
                    _ => None,
                };
                if let Some(plant) = cover {
                    plan.insert([x, base + 1, z], plant);
                }
                if patch(luck, [x, 0, z], 3) > 0.6 && n % 3 > 0 {
                    plan.insert([x, top - 1, z], Pendant);
                }
            }
        }
    }

    match kind {
        Kind::Heart => heart(&mut plan, seed),
        Kind::Rift => crossing(&mut plan),
        Kind::Garden => garden(&mut plan),
        Kind::Lake | Kind::Glacier | Kind::Chasm => unreachable!(),
    }
    // A real two-layer cap gives the existing echo probe a solid backing
    // followed by a hollow. The two open locations have a walk-in entrance.
    for z in -6..=-4 {
        for x in -1..=1 {
            plan.insert([x, -1, z], Packed);
            for y in 0..=2 {
                let part = match (kind, z) {
                    (Kind::Heart, -6) if x != 1 || y == 1 => Echo,
                    (Kind::Heart, -6) => Blue,
                    (Kind::Heart, -5) => Packed,
                    _ => Air,
                };
                plan.insert([x, y, z], part);
            }
        }
    }
    finish(&mut plan);
    plan
}

// Seal changes in floor and vault height so ore faces, liquid and
// gravel can't be opened into the room. Keep the entrance open.
fn finish(plan: &mut Plan) {
    let mut rim = Vec::new();
    let mut unsupported = Vec::new();
    for (&p, &part) in plan.iter() {
        if !matches!(part, Air | Water) && !part.attached() {
            continue;
        }
        for axis in SIDES.into_iter().chain([UP, [0, -1, 0]]) {
            let q = shift(p, axis, 1);
            if q[2] >= -6 && !plan.contains_key(&q) {
                rim.push(q);
            }
        }
        if part.attached() {
            let support = plan.get(&shift(p, part.support(), 1));
            let ok = match part {
                Fern | Moss | Flower => matches!(support, Some(Rock | Blue | Packed | Echo)),
                _ => support.is_some_and(|&s| s != Air && !s.attached()),
            };
            if !ok {
                unsupported.push(p);
            }
        }
    }
    for p in rim {
        plan.insert(p, Rock);
    }
    for p in unsupported {
        plan.insert(p, Air);
    }
}

impl Part {
    fn support(self) -> Pos {
        match self {
            Blossom | Fan => [0, 0, 1],
            Cocoon | Pendant => UP,
            _ => [0, -1, 0],
        }
    }
    fn attached(self) -> bool {
        matches!(
            self,
            Crystal | Pendant | Moss | Flower | Fern | Blossom | Fan | Mimosa | HeartBud | Cocoon
        )
    }
}

fn heart(plan: &mut Plan, seed: u32) {
    // A ragged, luminous pendant, framed by shorter spikes around the basin.
    for x in -2_i32..=2 {
        for z in -2_i32..=2 {
            let r2 = x * x + z * z;
            if r2 > 5 {
                continue;
            }
            let n = mottling(seed, x, z);
            let tip = if r2 == 0 { 2 } else { 3 + r2 / 2 + n % 2 };
            for y in tip..=8 {
                let part = if y <= 5 && (r2 <= 1 || y == tip && n % 3 == 0) {
                    Lamp
                } else if y > 6 {
                    Packed
                } else {
                    Blue
                };
                plan.insert([x, y, z], part);
            }
            if n % 3 == 1 || r2 == 0 {
                plan.insert([x, tip - 1, z], Pendant);
            }
        }
    }
    for (x, z, h) in [
        (-3, -2, 1),
        (3, -2, 0),
        (-4, 1, 2),
        (4, 1, 1),
        (-2, 3, 2),
        (2, 3, 3),
        (0, 4, 0),
    ] {
        let h = h + mottling(seed, x, z) % 2;
        for y in -2..=h {
            plan.insert([x, y, z], if y == h { Packed } else { Blue });
            if y >= 0 && y < h {
                plan.insert([x + x.signum(), y, z], Packed);
            }
        }
        plan.insert([x, h + 1, z], Crystal);
    }
    for (x, z) in [(0, 0), (-1, 0), (0, 1)] {
        plan.insert([x, -3, z], Lamp);
    }
    for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        plan.insert([x, -2, z], Water);
    }
    plan.insert([0, -1, 0], HeartBud);
}

fn crossing(plan: &mut Plan) {
    // Undercut the ice ridge so the two sides of the fissure connect below it.
    for z in -2..=2 {
        for x in -1..=1 {
            for y in -4..=0 {
                plan.insert([x, y, z], Air);
            }
        }
    }
    // A rough staircase along one wall gives a way out after a fall.
    for (x, y, z) in [(1, -5, -1), (1, -4, -2), (2, -3, -2), (3, -2, -2)] {
        for base in -5..=y {
            plan.insert([x, base, z], Blue);
        }
        for dy in 1..=3 {
            plan.insert([x, y + dy, z], Air);
        }
    }
    // A lip of blue ice spans the gap. It narrows at the centre.
    for z in -2..=4 {
        plan.insert([0, -1, z], if z.abs() == 1 { Packed } else { Blue });
        for y in 0..=2 {
            plan.insert([0, y, z], Air);
        }
    }
    for (x, z) in [(-1, -2), (-1, -1), (1, 1), (1, 2), (-1, 2)] {
        plan.insert([x, -1, z], Blue);
        if z.abs() == 2 {
            plan.insert([x, -2, z], Packed);
        }
    }
    for (x, z, h) in [(-2, 3, 1), (-1, 4, 0), (2, 3, 0), (2, 4, 2)] {
        for y in -1..=h {
            plan.insert([x, y, z], if y == h { Packed } else { Blue });
        }
        plan.insert([x, h + 1, z], Crystal);
    }
    plan.insert([-1, 0, 3], Flower);
    plan.insert([1, 0, 3], Moss);
    for p in [
        [-2, -3, -1],
        [-2, -4, -1],
        [-2, -4, -2],
        [2, -3, 0],
        [2, -4, 0],
        [2, -4, -1],
    ] {
        plan.insert(p, Lamp);
    }
    for (x, z) in [(-3, 0), (4, 0)] {
        for (dx, dy) in [(0, 0), (0, 1), (-1, 0)] {
            plan.insert([x + dx, -4 + dy, z], Lamp);
            plan.insert([x + dx, -5, z], Blue);
        }
        plan.insert([x, -2, z], Crystal);
    }
    for p in [[-3, 6, 0], [-3, 5, 0], [-3, 4, 0], [-3, 4, 1], [-4, 4, 0]] {
        plan.insert(p, Lamp);
    }
    plan.insert([-3, 3, 0], Pendant);
    plan.insert([-2, -3, 2], Packed);
    plan.insert([-2, -3, 1], Fan);
}

fn garden(plan: &mut Plan) {
    // Two buttresses join over the terraced spine. Leave a path under the arch.
    for side in [-1, 1] {
        for z in 0..=1 {
            for y in 0..=5 {
                plan.insert([side * 3, y, z], if y < 3 { Blue } else { Packed });
            }
            for y in 4..=6 {
                plan.insert([side * 2, y, z], Blue);
            }
            plan.insert([side, 6, z], Packed);
        }
        plan.insert([side * 2, 0, -2], Blue);
        plan.insert([side * 2, 1, -2], Fern);
    }
    // A diagonal vein crosses one root of the arch, opposite the lit shelf.
    // Back each exposed lower face with enough ice for the probe to work.
    for (x, y) in [(-4, 1), (-4, 2), (-3, 1), (-3, 2), (-3, 3), (-3, 4)] {
        plan.insert([x, y, -2], Echo);
        plan.insert([x, y, -1], Packed);
    }
    plan.insert([-4, 3, -2], Crystal);
    plan.insert([-3, 2, -3], Blossom);
    plan.insert([2, 0, -3], Packed);
    plan.insert([2, 1, -3], Mimosa);
    // Keep two clear slices behind the lower Echo Ice vein.
    for x in [-4, -3] {
        for y in [1, 2] {
            for z in [0, 1] {
                plan.insert([x, y, z], Air);
            }
        }
    }
    plan.insert([-3, 5, -2], Crystal);
    plan.insert([-3, 0, -3], Packed);
    plan.insert([-3, 1, -3], Moss);
    plan.insert([-2, 0, -3], Blue);
    plan.insert([-2, 1, -3], Flower);
    plan.insert([4, 1, -2], Lamp);
    plan.insert([4, 2, -2], Lamp);
    plan.insert([3, 1, -2], Lamp);
    plan.insert([4, 3, -2], Crystal);
    plan.insert([3, 2, -2], Crystal);
    plan.insert([3, 1, -3], Flower);
    plan.insert([3, 0, -3], Blue);
    for p in [
        [0, 6, 0],
        [0, 6, 1],
        [0, 5, 1],
        [1, 5, 1],
        [-1, 6, 1],
        [-1, 5, 0],
    ] {
        plan.insert(p, Lamp);
    }
    plan.insert([0, 4, 1], Pendant);
    for (z, y) in [
        (-3, -1),
        (-2, -1),
        (-1, -1),
        (0, -1),
        (1, 0),
        (2, 0),
        (3, 1),
        (4, 1),
    ] {
        plan.insert([0, y, z], Blue);
        for dy in 1..=3 {
            plan.insert([0, y + dy, z], Air);
        }
    }
    for (x, z) in [(-1, 2), (1, 1), (1, 3), (-1, 4)] {
        plan.insert([x, 1, z], Packed);
        plan.insert([x, 2, z], Fern);
    }
}

// The entrance is the only column on the chunk edge. Vary its lateral
// position and try each orientation before giving up on a suitable cave.
fn locate(site: &mut impl Site, corner: Pos, seed: u32, kind: Kind) -> Option<(Frame, Plan)> {
    let mut layout = None;
    for step in 0..16 {
        let i = (step + seed) % 16;
        let inward = SIDES[(i % 4) as usize];
        let right = [inward[2], 0, -inward[0]];
        let c = shift(
            [corner[0] + 7, 0, corner[2] + 7],
            right.map(i32::abs),
            (i / 4) as i32 - 1,
        );
        let x = if inward[0] == -1 { c[0] + 1 } else { c[0] };
        let z = if inward[2] == -1 { c[2] + 1 } else { c[2] };
        let mut frame = Frame {
            center: [x, 0, z],
            inward,
            right,
        };
        if seed & 16 != 0 {
            frame.right = right.map(|a| -a);
        }
        for band in 0..20 {
            let base = ((band + (seed / 32) % 20) % 20) as i32 * 4 - 48;
            if !site.allowed([x, base, z]) {
                continue;
            }
            for y in base..base + 4 {
                frame.center[1] = y;
                let feet = frame.at([0, 0, -7]);
                if site.tile(feet) != Tile::Air
                    || !floor(site, feet)
                    || site.tile(shift(feet, UP, 1)) != Tile::Air
                {
                    continue;
                }
                if !matches!(site.tile(frame.at([0, 2, 1])), Tile::Ice | Tile::Calcite)
                    || site.tile(frame.at([0, 8, 0])) == Tile::Air
                {
                    continue;
                }
                let plan = layout.get_or_insert_with(|| chamber(kind, seed));
                if fits(site, frame, plan) {
                    return Some((frame, layout?));
                }
            }
        }
    }
    None
}

fn fits(site: &mut impl Site, frame: Frame, plan: &Plan) -> bool {
    plan.keys().all(|&p| {
        let pos = frame.at(p);
        site.allowed(pos) && site.carvable(pos)
    })
}

pub struct Halls {
    blocks: DeepFreeze,
    palette: Vec<(Part, BlockKey)>,
}

impl Halls {
    pub fn new(r: &mut dyn Registrar, blocks: DeepFreeze, fern: BlockKey) -> Self {
        let crystal = r.block_key("minecraft:ice_crystal");
        let palette = vec![
            (Air, r.block_key("minecraft:air")),
            (Rock, blocks.packed),
            (Packed, blocks.packed),
            (Blue, blocks.blue),
            (Echo, blocks.ice),
            (Moss, blocks.moss),
            (Flower, blocks.flower),
            (Fern, fern),
            (Blossom, r.block_key(crate::flora::BLOSSOM)),
            (Cocoon, r.block_key(crate::flora::COCOON)),
            (Mimosa, r.block_key(crate::flora::MIMOSA)),
            (Fan, r.block_key(crate::flora::FAN)),
            (HeartBud, r.block_key(crate::flora::HEART)),
            (Water, r.block_key("minecraft:water")),
            (IceSheet, r.block_key("minecraft:ice")),
            (Lamp, r.block_key("deepwild:ice_crystal_lamp")),
            (Crystal, crystal),
            (Pendant, crystal),
        ];
        Self { blocks, palette }
    }
}

impl FeatureType for Halls {
    fn place(&self, context: &mut dyn FeatureContext, origin: Pos) -> Result<bool, FeatureError> {
        if context.dimension() != Some("minecraft:overworld")
            || context.min_y().is_none_or(|y| y > -55)
            || context.max_y().is_none_or(|y| y < 42)
        {
            return Ok(false);
        }
        let corner = [origin[0] & !15, 0, origin[2] & !15];
        let seed = context.random().next_int_bound(i32::MAX) as u32;
        // Taller chambers have fewer viable sites. Limit the much more
        // forgiving gardens so fern terraces stay a discovery.
        let kind = match seed % 12 {
            0 | 3 | 6 => Some(Kind::Heart),
            1 | 4 => Some(Kind::Rift),
            2 => Some(Kind::Garden),
            5 => Some(Kind::Lake),
            7 => Some(Kind::Glacier),
            8 | 9 => Some(Kind::Chasm),
            _ => None,
        };
        let mut site = Cave {
            context,
            blocks: &self.blocks,
            corner,
        };
        let room = kind.and_then(|k| locate(&mut site, corner, seed, k));
        let Some((frame, plan)) = room
            .or_else(|| {
                if (seed / 12).is_multiple_of(5) {
                    growth(&mut site, corner, seed)
                } else {
                    None
                }
            })
            .or_else(|| clefts::find(&mut site, corner, seed))
        else {
            return Ok(false);
        };
        let mount = match frame.inward {
            [1, 0, 0] => "west",
            [-1, 0, 0] => "east",
            [0, 0, 1] => "north",
            _ => "south",
        };
        let states: BTreeMap<_, _> = self
            .palette
            .iter()
            .map(|&(part, key)| {
                (
                    part,
                    match part {
                        Blossom | Fan => context.state_with(key, &[("mount", mount)]),
                        Crystal => context.state_with(key, &[("facing", "up")]),
                        Pendant => context.state_with(key, &[("facing", "down")]),
                        _ => context.state(key),
                    },
                )
            })
            .collect();
        for attached in [false, true] {
            for (&p, &part) in &plan {
                if part.attached() != attached {
                    continue;
                }
                let pos = frame.at(p);
                let Some(&state) = states.get(&part) else {
                    return Ok(false);
                };
                if part == Rock && context.block(pos).is_some_and(|there| self.blocks.keeps(there.block())) {
                    continue;
                }
                if context.block(pos) != Some(state)
                    && !context.set_block(pos, state, BlockUpdateFlags::CLIENTS)
                {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
}

// Small outcrops also form in unmodified caverns. Grow down from a solid
// ceiling in connected steps. Only the original anchor may replace ice.
fn growth(site: &mut impl Site, corner: Pos, seed: u32) -> Option<(Frame, Plan)> {
    for step in 0..18 {
        let i = (seed % 144 + step * 37) % 144;
        let x = corner[0] + 2 + (i % 12) as i32;
        let z = corner[2] + 2 + (i / 12) as i32;
        let base = -40 + ((seed / 144 + step * 11) % 56) as i32;
        if !site.allowed([x, base, z]) {
            continue;
        }
        for y in base..base + 16 {
            if site.tile([x, y, z]) != Tile::Ice
                || !(1..=6).all(|dy| site.tile([x, y - dy, z]) == Tile::Air)
            {
                continue;
            }
            let inward = SIDES[(step % 4) as usize];
            let frame = Frame {
                center: [x, y, z],
                inward,
                right: [inward[2], 0, -inward[0]],
            };
            let mut plan = Plan::new();
            if !site.allowed(frame.center) {
                continue;
            }
            plan.insert([0, 0, 0], Lamp);
            let count = 3 + (mottling(seed, x, z) % 5) as usize;
            for local in [
                [0, -1, 0],
                [1, -1, 0],
                [0, -2, 0],
                [0, -1, 1],
                [-1, -1, 0],
                [0, -2, -1],
            ] {
                let pos = frame.at(local);
                let touches = SIDES
                    .into_iter()
                    .chain([UP])
                    .any(|d| plan.contains_key(&shift(local, d, 1)));
                if touches && site.allowed(pos) && site.tile(pos) == Tile::Air {
                    plan.insert(local, Lamp);
                    if plan.len() == count {
                        break;
                    }
                }
            }
            if plan.len() < 3 {
                continue;
            }
            for (dx, dz) in [(0, 0), (1, 0), (0, 1)] {
                let dy = if plan.contains_key(&[dx, -2, dz]) {
                    -3
                } else {
                    -2
                };
                let p = [dx, dy, dz];
                if plan.contains_key(&[dx, dy + 1, dz])
                    && site.allowed(frame.at(p))
                    && site.tile(frame.at(p)) == Tile::Air
                {
                    plan.insert(p, Pendant);
                }
            }
            return Some((frame, plan));
        }
    }
    None
}

#[cfg(test)]
mod tests;
