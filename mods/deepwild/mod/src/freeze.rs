pub(crate) mod crevasse;
pub(crate) mod halls;

use super::Pos;
use mod_api::*;

pub(crate) const BIOME: &str = "minecraft:ice_caves";
const SIDES: [Pos; 4] = [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0]];
const UP: Pos = [0, 1, 0];
const MIN_SIZE: usize = 6;
const MAX_SIZE: usize = 14;

#[derive(Clone, Copy)]
pub struct DeepFreeze {
    packed: BlockKey,
    blue: BlockKey,
    calcite: BlockKey,
    ice: BlockKey,
    moss: BlockKey,
    flower: BlockKey,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Ice,
    Calcite,
    Air,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Addition {
    Echo,
    Rim,
    Moss,
    Flower,
}

trait Site {
    fn tile(&mut self, pos: Pos) -> Tile;
    fn allowed(&mut self, pos: Pos) -> bool;
    fn carvable(&mut self, pos: Pos) -> bool {
        self.tile(pos) != Tile::Other
    }
}

struct Cave<'a> {
    context: &'a mut dyn FeatureContext,
    blocks: &'a DeepFreeze,
    corner: Pos,
}

impl Site for Cave<'_> {
    fn tile(&mut self, pos: Pos) -> Tile {
        let Some(state) = self.context.block(pos) else {
            return Tile::Other;
        };
        let block = state.block();
        if block == self.blocks.packed || block == self.blocks.blue {
            Tile::Ice
        } else if block == self.blocks.calcite {
            Tile::Calcite
        } else if self.context.is_air(state) {
            Tile::Air
        } else {
            Tile::Other
        }
    }

    fn carvable(&mut self, pos: Pos) -> bool {
        let Some(state) = self.context.block(pos) else {
            return false;
        };
        let block = state.block();
        self.context.is_air(state)
            || block == self.blocks.packed
            || block == self.blocks.blue
            || block == self.blocks.calcite
            || matches!(
                self.context.metadata().name(block).ok(),
                Some(
                    "minecraft:stone"
                        | "minecraft:deepslate"
                        | "minecraft:andesite"
                        | "minecraft:diorite"
                        | "minecraft:granite"
                        | "minecraft:tuff"
                        | "minecraft:gravel"
                )
            )
    }

    fn allowed(&mut self, pos: Pos) -> bool {
        // Own only this chunk's writes. Neighbor checks need at most a one-block halo.
        (pos[0] >> 4) == (self.corner[0] >> 4)
            && (pos[2] >> 4) == (self.corner[2] >> 4)
            && self.context.noise_biome_is(pos.map(|n| n >> 2), BIOME) == Some(true)
            && self.context.ensure_can_write(pos)
    }
}

fn shift(p: Pos, vector: Pos, steps: i32) -> Pos {
    std::array::from_fn(|i| p[i] + steps * vector[i])
}

fn floor(site: &mut impl Site, feet: Pos) -> bool {
    matches!(site.tile(shift(feet, UP, -1)), Tile::Ice | Tile::Calcite)
}

// The frontier stays on a single wall. Grow from a reachable face so that even
// a partial patch on an irregular surface remains connected and usable.
fn vein(site: &mut impl Site, feet: Pos, inward: Pos, count: usize, flip: i32) -> Vec<Pos> {
    let wall = shift(feet, inward, 1);
    let tangent = [inward[2] * flip, 0, -inward[0] * flip];
    let mut result = Vec::with_capacity(count);
    let mut pending = vec![(0_i32, 1_i32)];
    let mut cursor = 0;
    while let Some(&(x, y)) = pending.get(cursor) {
        cursor += 1;
        let pos = shift(shift(wall, tangent, x), UP, y);
        if !site.allowed(pos)
            || site.tile(pos) != Tile::Ice
            || site.tile(shift(pos, inward, -1)) != Tile::Air
        {
            continue;
        }
        // Keep a full block behind the tapping face and leave all attachments intact.
        let back = site.tile(shift(pos, inward, 1));
        if back == Tile::Other || (result.is_empty() && back == Tile::Air) {
            continue;
        }
        if [UP, tangent].into_iter().any(|axis| {
            [-1, 1]
                .into_iter()
                .any(|n| site.tile(shift(pos, axis, n)) == Tile::Other)
        }) {
            continue;
        }
        result.push(pos);
        if result.len() == count {
            break;
        }
        for next in [(x, y + 1), (x + 1, y), (x, y - 1), (x - 1, y)] {
            if (0..=5).contains(&next.1)
                && (next.0 * 2 - next.1 + 1).abs() <= 3
                && !pending.contains(&next)
            {
                pending.push(next);
            }
        }
    }
    result
}

// Blue ice around a vein, so that packed ice darkens step by step. It only
// replaces ice of the same wall, and the wall keeps its shape.
fn rim(site: &mut impl Site, vein: &[Pos], inward: Pos, plan: &mut Vec<(Pos, Addition)>) {
    let along = [inward[2], 0, -inward[0]];
    for &pos in vein {
        for (axis, step) in [(UP, 1), (UP, -1), (along, 1), (along, -1)] {
            let p = shift(pos, axis, step);
            if !plan.iter().any(|(q, _)| *q == p)
                && site.allowed(p)
                && site.tile(p) == Tile::Ice
                && site.tile(shift(p, inward, -1)) == Tile::Air
            {
                plan.push((p, Addition::Rim));
            }
        }
    }
}

fn decorate(
    site: &mut impl Site,
    feet: Pos,
    inward: Pos,
    flip: i32,
    plan: &mut Vec<(Pos, Addition)>,
) {
    let along = [inward[2] * flip, 0, -inward[0] * flip];
    // Denser at the wall. Keep the standing space and the line of approach clear.
    for (x, z, plant) in [
        (1, 0, Addition::Moss),
        (2, 0, Addition::Flower),
        (1, 1, Addition::Moss),
        (-1, 0, Addition::Moss),
        (-2, 1, Addition::Moss),
        (3, 3, Addition::Moss),
        (-3, 6, Addition::Moss),
    ] {
        let p = shift(shift(feet, along, x), inward, -z);
        if !plan.iter().any(|(q, _)| *q == p)
            && site.allowed(p)
            && site.tile(p) == Tile::Air
            && site.tile(shift(p, UP, 1)) == Tile::Air
            && floor(site, p)
        {
            plan.push((p, plant));
        }
    }
}

fn survey(site: &mut impl Site, corner: Pos, seed: u32) -> Vec<(Pos, Addition)> {
    let mut plan = Vec::new();
    let mut centers: Vec<Pos> = Vec::new();
    let limit = 1 + (seed >> 16) % 3;
    // Scan ten blocks either side of one center in each of the two depth bands.
    let offset = ((seed >> 8) % 13) as i32;
    let mut bands = [-44 + offset, -6 + offset];
    if seed & 1 == 1 {
        bands.swap(0, 1);
    }
    // 37 is coprime to 196. Probe distinct columns in the inner 14x14 area.
    for step in 0..48 {
        let column = (seed % 196 + 37 * step) % 196;
        let x = corner[0] + 1 + (column % 14) as i32;
        let z = corner[2] + 1 + (column / 14) as i32;
        'column: for center in bands {
            if !site.allowed([x, center, z]) {
                continue;
            }
            for y in (center - 10..=center + 10).rev() {
                let feet = [x, y, z];
                if site.tile(feet) != Tile::Air
                    || !floor(site, feet)
                    || centers
                        .iter()
                        .any(|p| (p[0] - x).abs() + (p[2] - z).abs() < 8)
                    || !(1..8).all(|n| site.tile([x, y + n, z]) == Tile::Air)
                {
                    continue;
                }
                for turn in 0..4 {
                    let inward = SIDES[((turn + step + seed % 4) % 4) as usize];
                    let approach = shift(feet, inward, -1);
                    if !floor(site, approach)
                        || site.tile(approach) != Tile::Air
                        || site.tile(shift(approach, UP, 1)) != Tile::Air
                    {
                        continue;
                    }
                    let flip = if (seed ^ step) & 2 == 0 { 1 } else { -1 };
                    let size =
                        MIN_SIZE + (seed as usize / 8 + step as usize) % (MAX_SIZE - MIN_SIZE + 1);
                    let patch = vein(site, feet, inward, size, flip);
                    if patch.len() < MIN_SIZE
                        || patch.iter().any(|p| {
                            plan.iter()
                                .any(|(q, part)| p == q && *part != Addition::Rim)
                        })
                    {
                        continue;
                    }
                    // A vein may take over the rim of another one.
                    plan.retain(|(p, _)| !patch.contains(p));
                    plan.extend(patch.iter().map(|&pos| (pos, Addition::Echo)));
                    rim(site, &patch, inward, &mut plan);
                    decorate(site, feet, inward, flip, &mut plan);
                    centers.push(feet);
                    if centers.len() == limit as usize {
                        return plan;
                    }
                    break 'column;
                }
            }
        }
    }
    plan
}

impl DeepFreeze {
    pub fn new(r: &mut dyn Registrar, ice: BlockKey, moss: BlockKey, flower: BlockKey) -> Self {
        Self {
            packed: r.block_key("minecraft:packed_ice"),
            blue: r.block_key("minecraft:blue_ice"),
            calcite: r.block_key("minecraft:calcite"),
            ice,
            moss,
            flower,
        }
    }
    /// Whether a chamber leaves this block in its walls.
    fn keeps(&self, block: BlockKey) -> bool {
        [self.packed, self.blue, self.calcite].contains(&block)
    }
}

impl FeatureType for DeepFreeze {
    fn place(&self, context: &mut dyn FeatureContext, origin: Pos) -> Result<bool, FeatureError> {
        if context.dimension() != Some("minecraft:overworld")
            || context.min_y().is_none_or(|y| y > -55)
            || context.max_y().is_none_or(|y| y < 23)
        {
            return Ok(false);
        }
        let corner = [origin[0] & !15, 0, origin[2] & !15];
        let seed = context.random().next_int_bound(i32::MAX) as u32;
        let plan = survey(
            &mut Cave {
                context,
                blocks: self,
                corner,
            },
            corner,
            seed,
        );
        if plan.is_empty() {
            return Ok(false);
        }
        let ice = context.state(self.ice);
        let blue = context.state(self.blue);
        let moss = context.state(self.moss);
        let flower = context.state(self.flower);
        for (pos, addition) in plan {
            let state = match addition {
                Addition::Echo => ice,
                Addition::Rim => blue,
                Addition::Moss => moss,
                Addition::Flower => flower,
            };
            if !context.set_block(pos, state, BlockUpdateFlags::CLIENTS) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
