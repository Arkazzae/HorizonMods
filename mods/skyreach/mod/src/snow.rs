use mod_api::{
    BlockState, ClientHost, HostBlockStates, LightLayer, SectionGeometry, SectionGeometryContext,
    SectionQuad, StateCollision,
};
use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

struct States {
    air: BlockState,
    full: BlockState,
    powder: BlockState,
    layers: [BlockState; 8],
    soil: HashMap<BlockState, u8>,
    narrow: HashSet<BlockState>,
}

static STATES: OnceLock<States> = OnceLock::new();

pub fn setup(host: &dyn ClientHost) {
    let [Some(air), Some(full), Some(powder)] = [
        "minecraft:air",
        "minecraft:snow_block",
        "minecraft:powder_snow",
    ]
    .map(|name| host.block_state_id(name)) else {
        return;
    };
    let mut layers = [air; 8];
    for (i, state) in layers.iter_mut().enumerate() {
        let Some(id) = host.block_state_id(&format!("minecraft:snow[layers={}]", i + 1)) else {
            return;
        };
        *state = id;
    }
    // Include mod blocks, glass, top slabs and any other full top face.
    let registry = host.block_states();
    let mut soil = HashMap::new();
    let mut narrow = HashSet::new();
    for key in host.block_keys() {
        let Some(range) = registry.states_of(key) else {
            continue;
        };
        for state in range.iter() {
            if registry.is_solid_render(state) == Some(true) {
                soil.insert(state, 0);
                continue;
            }
            if let Some(StateCollision::Fixed(boxes)) = registry.collision(state) {
                // A flat path is 1/16 below the block above it. A bottom
                // slab is 8/16 lower. Never bridge the missing half of stairs.
                if let [b] = boxes.as_slice()
                    && b[0] <= 0.
                    && b[2] <= 0.
                    && b[3] >= 1.
                    && b[5] >= 1.
                    && (0.5..=1.).contains(&b[4])
                {
                    soil.insert(state, ((1. - b[4]) * 16.).round() as u8);
                } else if (boxes.is_empty() && registry.is_bonemealable(state) == Some(true))
                    || (!boxes.is_empty()
                        && boxes
                            .iter()
                            .all(|b| b[0] >= 0.25 && b[2] >= 0.25 && b[3] <= 0.75 && b[5] <= 0.75))
                {
                    // Let tufts of grass and the bases of fittings peek through the drift.
                    narrow.insert(state);
                }
            }
        }
    }
    let _ = STATES.set(States {
        soil,
        narrow,
        air,
        full,
        powder,
        layers,
    });
}

impl States {
    fn tile(&self, state: BlockState, below: impl FnOnce() -> BlockState) -> i8 {
        if state != self.air {
            let height = self.height(state);
            if height == -1 && self.narrow.contains(&state) && self.floor(below()) != -1 {
                return super::drifts::POST;
            }
            return height;
        }
        self.floor(below())
    }

    fn floor(&self, below: BlockState) -> i8 {
        if self.height(below) == 8 {
            super::drifts::SNOW
        } else if self.soil.contains_key(&below) {
            0
        } else {
            -1
        }
    }

    fn height(&self, state: BlockState) -> i8 {
        if state == self.full || state == self.powder {
            return 8;
        }
        if state.block() != self.layers[0].block() {
            return -1;
        }
        self.layers
            .iter()
            .position(|s| *s == state)
            .map_or(-1, |i| i as i8 + 1)
    }
}

pub struct Banks;

impl SectionGeometry for Banks {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        let Some(states) = STATES.get() else { return };
        let [ox, oy, oz] = origin;
        for z in oz..oz + 16 {
            for x in ox..ox + 16 {
                let mut below = context.level().block_state([x, oy - 1, z]);
                for y in oy..oy + 16 {
                    let level = context.level();
                    let pos = [x, y, z];
                    let state = level.block_state(pos);
                    let support = below;
                    let base = states.tile(state, || support);
                    below = state;
                    if base == -1 || base == 8 {
                        continue;
                    }

                    let heights: super::drifts::Patch = std::array::from_fn(|j| {
                        std::array::from_fn(|i| {
                            if (i, j) == (1, 1) {
                                return base;
                            }
                            let p = [x + i as i32 - 1, y, z + j as i32 - 1];
                            states.tile(level.block_state(p), || {
                                level.block_state([p[0], y - 1, p[2]])
                            })
                        })
                    });
                    if !super::drifts::needs_bank(&heights) {
                        continue;
                    }
                    let drop = states.soil.get(&support).copied().unwrap_or(0);
                    let sky = level.brightness(LightLayer::Sky, pos).clamp(0, 15) as u8;
                    // Sample the air above solid neighbours, never the dark interior.
                    let lamps: [[f32; 3]; 3] = std::array::from_fn(|j| {
                        std::array::from_fn(|i| {
                            let p = [
                                x + i as i32 - 1,
                                y + i32::from(heights[j][i] == 8),
                                z + j as i32 - 1,
                            ];
                            level.brightness(LightLayer::Block, p) as f32
                        })
                    });
                    if context.remaining() < super::drifts::MAX_FACES {
                        return;
                    }
                    super::drifts::banks(heights, [x, z], |face| {
                        let centre = |axis: usize| (face[0].0[axis] + face[2].0[axis]) * 0.5;
                        let (lamp, fraction) =
                            super::drifts::lamplight(&lamps, centre(0), centre(2));
                        let fringe = (base == 0
                            || base == super::drifts::POST && states.soil.contains_key(&support))
                            && face.iter().all(|(p, _)| p[1] < 0.85)
                            && face.iter().any(|(p, _)| p[1] < 0.14);
                        let green = if fringe { 250 - drop } else { 250 };
                        context.add(
                            "minecraft:block/snow",
                            SectionQuad {
                                positions: face.map(|(p, _)| {
                                    std::array::from_fn(|i| (pos[i] - origin[i]) as f32 + p[i])
                                }),
                                uvs: face.map(|(_, uv)| uv),
                                // Frost tint identifies our smooth normals in snow.wgsl.
                                color: 0xffe000ff
                                    | (u32::from(fraction) << 16)
                                    | (u32::from(green) << 8),
                                light: [sky, lamp],
                                // Only the thin outer edge fades into the underlying terrain.
                                translucent: fringe,
                            },
                        );
                    });
                }
            }
        }
    }
}
