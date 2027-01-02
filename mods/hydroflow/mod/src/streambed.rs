//! Lays the water and the bed of the streams into a chunk whose valleys the terrain already has.
use crate::rivers::{Water, around, column, dice, shapes, share, walls};
use mod_api::{BlockKey, BlockState, BlockUpdateFlags, FeatureContext, FeatureError, FeatureType, Registrar};

pub struct Stream {
    air: BlockKey,
    water: BlockKey,
    lava: BlockKey,
    stone: BlockKey,
    gravel: BlockKey,
    sand: BlockKey,
    clay: BlockKey,
    soft: [BlockKey; 9],
}

impl Stream {
    pub fn new(r: &mut dyn Registrar) -> Self {
        let mut key = |name: &str| r.block_key(&format!("minecraft:{name}"));
        Self {
            air: key("air"),
            water: key("water"),
            lava: key("lava"),
            stone: key("stone"),
            gravel: key("gravel"),
            sand: key("sand"),
            clay: key("clay"),
            soft: ["dirt", "grass_block", "podzol", "coarse_dirt", "stone", "deepslate", "sand", "sandstone", "mud"].map(key),
        }
    }
}

/// Smooth patches about `size` blocks wide.
fn patches(seed: i64, x: i32, z: i32, size: i32) -> f32 {
    let (cx, cz) = (x.div_euclid(size), z.div_euclid(size));
    let (u, v) = (x.rem_euclid(size) as f32 / size as f32, z.rem_euclid(size) as f32 / size as f32);
    let at = |dx, dz| share(dice(seed, cx + dx, cz + dz, 31));
    let row = |dz| at(0, dz) * (1. - u) + at(1, dz) * u;
    row(0) * (1. - v) + row(1) * v
}

fn is_tree(context: &dyn FeatureContext, block: BlockState) -> bool {
    context.metadata().name(block.block()).is_ok_and(|name| ["_leaves", "_log", "_wood"].iter().any(|end| name.ends_with(end)))
}

impl FeatureType for Stream {
    fn place(&self, context: &mut dyn FeatureContext, origin: [i32; 3]) -> Result<bool, FeatureError> {
        if context.dimension() != Some("minecraft:overworld") {
            return Ok(false);
        }
        let Some(seed) = context.seed() else { return Ok(false) };
        let (cx, cz) = (origin[0] >> 4, origin[2] >> 4);
        let Some(patch) = shapes(seed, cx, cz) else { return Ok(false) };
        let flags = BlockUpdateFlags::CLIENTS;
        let still = context.state(self.water);
        let levels: [BlockState; 9] = std::array::from_fn(|i| context.state_with(self.water, &[("level", &i.to_string())]));
        let soft = self.soft.map(|key| context.state(key));
        let [gravel, sand, clay, stone] = [self.gravel, self.sand, self.clay, self.stone].map(|key| context.state(key));
        let lava = context.state(self.lava).block();
        let mut near = around(seed);
        for z in cz * 16..cz * 16 + 16 {
            for x in cx * 16..cx * 16 + 16 {
                let Some(shape) = patch.at(x, z).copied() else { continue };
                let bed = shape.cut as i32;
                // A cave has opened the bed or a bank.
                for y in walls(&mut near, x, z) {
                    if context.block([x, y, z]).is_some_and(|block| context.is_air(block) || block.block() == lava) {
                        let held = context.block([x, y - 1, z]).is_some_and(|block| !context.is_air(block));
                        let bare = held && shape.water.is_none() && y == shape.dam.round() as i32;
                        context.set_block([x, y, z], if bare { gravel } else { stone }, flags);
                    }
                }
                if let Some(level) = shape.water {
                    let cells = column(&mut near, x, z);
                    for cell in &cells {
                        let state = match cell.water {
                            Water::Still => still,
                            Water::Running(level) => levels[usize::from(level)],
                            Water::Falling => levels[8],
                        };
                        context.set_block([x, cell.y, z], state, flags);
                    }
                    // Plants that a neighbouring chunk has sown while the land still filled the stream.
                    for at in [level + 1, level + 2].map(|y| [x, y, z]).into_iter().filter(|at| cells.iter().all(|cell| cell.y != at[1])) {
                        let plant = context.block(at).is_some_and(|block| !context.is_air(block) && !is_tree(context, block));
                        if plant {
                            context.set_block(at, context.state(self.air), flags);
                        }
                    }
                } else if shape.shore > 2.5 {
                    continue;
                }
                let chance = share(dice(seed, x, z, 32));
                // Fast water washes the sand away, slow water drops clay. A bank is only bare in places.
                let speed = shape.flow[0].hypot(shape.flow[1]);
                let lot = patches(seed, x, z, 9) + (chance - 0.5) * 0.3;
                let ground = if shape.water.is_none() {
                    if lot < 0.62 || chance < shape.shore * 0.3 {
                        continue;
                    }
                    gravel
                } else if speed > 1.1 || lot > 0.55 {
                    gravel
                } else if lot < 0.2 {
                    clay
                } else {
                    sand
                };
                // Where no bank was raised the edge of the water is the natural one.
                let top = if shape.water.is_some() { bed } else { shape.cut.min(1e3) as i32 };
                for y in [top, top - 1] {
                    let natural = context.block([x, y, z]).is_some_and(|block| soft.iter().any(|soft| soft.block() == block.block()));
                    // Sand and gravel must not hang over a cave.
                    let held = y == top - 1 || context.block([x, y - 1, z]).is_some_and(|block| !context.is_air(block));
                    if natural && held {
                        context.set_block([x, y, z], ground, flags);
                    }
                }
            }
        }
        Ok(true)
    }
}
