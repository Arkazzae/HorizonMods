use super::drifts::{self, DROP, POST, SNOW};
use super::prism;
use mod_api::{
    BlockState, ClientHost, HostBlockStates, LightLayer, SectionGeometry, SectionGeometryContext,
    SectionQuad, StateCollision,
};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        LazyLock, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

// Rounded slopes over the steps between blocks of matching sand. Off for
// now, so sand keeps its square blocks. Snow banks do not depend on this.
// LOOSE_SAND in sand.wgsl switches the ripples and grains.
const SAND_BANKS: bool = false;

// Mesh workers read one value per section. The client tick is the sole
// writer and also catches a choice restored from client.toml on first join.
static SMOOTH: AtomicBool = AtomicBool::new(false);
static REBUILD: AtomicBool = AtomicBool::new(false);

pub fn set_smooth(enabled: bool) {
    if SMOOTH.load(Ordering::Relaxed) != enabled {
        SMOOTH.store(enabled, Ordering::Relaxed);
        REBUILD.store(true, Ordering::Release);
    }
}

pub fn take_bank_rebuild() -> bool {
    REBUILD.swap(false, Ordering::Acquire)
}

struct States {
    air: BlockState,
    full: BlockState,
    powder: BlockState,
    layers: [BlockState; 8],
    sand: [Option<BlockState>; 2],
    prism: Option<BlockState>,
    soil: HashMap<BlockState, u8>,
    stairs: HashMap<BlockState, u8>,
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
    let mut stairs = HashMap::new();
    let mut narrow = HashSet::new();
    for key in host.block_keys() {
        let Some(range) = registry.states_of(key) else {
            continue;
        };
        let stair = range
            .iter()
            .next()
            .and_then(|state| host.block_state_string(state))
            .is_some_and(|s| s.split('[').next().unwrap_or_default().ends_with("_stairs"));
        for state in range.iter() {
            if registry.is_solid_render(state) == Some(true) {
                soil.insert(state, 0);
                continue;
            }
            if let Some(StateCollision::Fixed(boxes)) = registry.collision(state) {
                if stair {
                    // Reuse the light grid's x/y/z occupancy bits. Top stairs
                    // form a flat floor. Bottom stairs have two exposed treads.
                    let mask = (super::shape_word(0, &boxes) >> 8) as u8;
                    if mask & 0xcc == 0xcc {
                        soil.insert(state, 0);
                    } else if mask & 0x33 == 0x33
                        && mask & 0xcc != 0
                        && !host
                            .block_state_string(state)
                            .is_some_and(|s| s.contains("waterlogged=true"))
                    {
                        stairs.insert(state, mask);
                    }
                    continue;
                }
                // A flat path is 1/16 below the block above it. A bottom
                // slab is 8/16 lower.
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
        stairs,
        narrow,
        air,
        full,
        powder,
        layers,
        sand: ["minecraft:sand", "minecraft:red_sand"].map(|name| host.block_state_id(name)),
        prism: host.block_state_id("deepwild:sun_prism"),
    });
}

pub fn is_prism(state: BlockState) -> bool {
    STATES
        .get()
        .is_some_and(|states| states.prism == Some(state))
}

impl States {
    fn tile(&self, state: BlockState, below: impl FnOnce() -> BlockState) -> i8 {
        if state != self.air {
            let height = self.height(state);
            if height == -1
                && self.narrow.contains(&state)
                && matches!(self.floor(below()), 0 | SNOW)
            {
                return POST;
            }
            return height;
        }
        self.floor(below())
    }

    fn floor(&self, below: BlockState) -> i8 {
        if self.height(below) == 8 {
            SNOW
        } else if below == self.air {
            DROP
        } else if self.soil.contains_key(&below) {
            0
        } else {
            -1
        }
    }

    fn patch(
        &self,
        base: i8,
        stair: Option<bool>,
        at: impl Fn(i32, i32, i32) -> BlockState,
    ) -> Option<drifts::Patch> {
        let mut heights: drifts::Patch = std::array::from_fn(|j| {
            std::array::from_fn(|i| {
                if (i, j) == (1, 1) {
                    return base;
                }
                let (x, z) = (i as i32 - 1, j as i32 - 1);
                if let Some(upper) = stair {
                    // Both halves of the stair sample the same snow sources.
                    let y = -i32::from(upper);
                    let neighbour = at(x, y, z);
                    return if self.height(at(x, y + 1, z)) > 0 {
                        8
                    } else if self.stairs.contains_key(&neighbour) {
                        0
                    } else {
                        self.height(neighbour)
                    };
                }
                let state = at(x, 0, z);
                let tile = self.tile(state, || at(x, -1, z));
                // A snowy hillside is usually a thin layer on top of a
                // solid block. Measure the snow above the riser as well.
                if tile == -1 && self.soil.get(&state) == Some(&0) {
                    let cap = self.height(at(x, 1, z));
                    if cap > 0 && at(0, 1, 0) == self.air {
                        return 8 + cap;
                    }
                }
                tile
            })
        });
        if !drifts::needs_bank(&heights) {
            return None;
        }
        // Follow stacked snow from the foot. Each raised tread with
        // open air on its downhill side already has a ramp of its own.
        if matches!(base, 0 | SNOW)
            && heights.iter().flatten().any(|&h| h == 8)
            && !heights.iter().flatten().any(|&h| h == DROP)
        {
            let clearance = (1..drifts::HEIGHT)
                .take_while(|&dy| at(0, dy, 0) == self.air)
                .count() as i32;
            for (j, row) in heights.iter_mut().enumerate() {
                for (i, h) in row.iter_mut().enumerate() {
                    if *h != 8 {
                        continue;
                    }
                    for dy in 1..=clearance {
                        if self.height(at(i as i32 - 1, dy, j as i32 - 1)) != 8 {
                            break;
                        }
                        *h += 8;
                    }
                }
            }
        }
        Some(heights)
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

// Horizon invalidates one block beyond an edit. A tall bank can reach
// further into the section above or below, including across chunk corners.
static UPDATES: LazyLock<Mutex<HashSet<[i32; 3]>>> = LazyLock::new(Default::default);

pub fn changed(host: &dyn ClientHost, event: &mod_api::ClientBlockChangedEvent<'_>) {
    if !SMOOTH.load(Ordering::Relaxed) {
        return;
    }
    let (x, y, z) = (event.pos.x, event.pos.y, event.pos.z);
    let offset = y.rem_euclid(16);
    let section = if (1..drifts::HEIGHT - 1).contains(&offset) {
        y - offset - 16
    } else if (16 - drifts::HEIGHT..15).contains(&offset) {
        y - offset + 16
    } else {
        return;
    };
    let Some(states) = STATES.get() else { return };
    if states.height(event.old) < 1 && states.height(event.new) < 1 {
        if event.old != states.air && event.new != states.air {
            return;
        }
        let Some(level) = host.level(event.dimension) else {
            return;
        };
        let snow_nearby = (-1..=1).any(|dx| {
            (-1..=1).any(|dz| {
                level
                    .block_state(host, [x + dx, y.clamp(section, section + 15), z + dz])
                    .is_some_and(|s| states.height(s) == 8)
            })
        });
        if !snow_nearby {
            return;
        }
    }
    let mut dirty = UPDATES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for cx in (x - 1) >> 4..=(x + 1) >> 4 {
        for cz in (z - 1) >> 4..=(z + 1) >> 4 {
            dirty.insert([cx, section, cz]);
        }
    }
}

pub fn take_bank_updates() -> Vec<[i32; 3]> {
    UPDATES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .drain()
        .collect()
}

pub struct Banks;

impl SectionGeometry for Banks {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        let Some(states) = STATES.get() else { return };
        let snow = SMOOTH.load(Ordering::Relaxed);
        if !snow && !SAND_BANKS && states.prism.is_none() {
            return;
        }
        let [ox, oy, oz] = origin;
        let mut prisms = Vec::new();
        'blocks: for z in oz..oz + 16 {
            for x in ox..ox + 16 {
                // Include banks rooted in the section just below this one.
                let start = if snow { oy - (drifts::HEIGHT - 1) } else { oy };
                let mut below = context.level().block_state([x, start - 1, z]);
                for y in start..oy + 16 {
                    let level = context.level();
                    let pos = [x, y, z];
                    let state = level.block_state(pos);
                    if y >= oy && Some(state) == states.prism {
                        prisms.push(pos);
                    }
                    if !snow && !SAND_BANKS {
                        continue;
                    }
                    let support = below;
                    let base = states.tile(state, || support);
                    below = state;
                    // A layer or a tuft below a snowy ledge can rise
                    // into the next section by up to one block.
                    if y < oy
                        && !matches!(base, 0 | SNOW)
                        && !(y == oy - 1 && matches!(base, POST | 1..=7))
                    {
                        continue;
                    }
                    let upper = state == states.air;
                    let stair = if base == -1 {
                        states.stairs.get(if upper { &support } else { &state })
                    } else {
                        None
                    };
                    if stair.is_none() && matches!(base, -1 | 8 | DROP) {
                        continue;
                    }

                    let at = |dx, dy, dz| level.block_state([x + dx, y + dy, z + dz]);
                    // Snow takes priority. Sand only fills open air above the
                    // same kind of sand and stays inside one section cell.
                    let (heights, sand) = if snow
                        && let Some(patch) = states.patch(base, stair.map(|_| upper), at)
                    {
                        (patch, None)
                    } else if SAND_BANKS
                        && upper
                        && y >= oy
                        && let Some(index) = states.sand.iter().position(|&id| id == Some(support))
                    {
                        let Some(patch) = drifts::sand_patch(|dx, dz| {
                            let next = at(dx, 0, dz);
                            if next == support {
                                8
                            } else if next == states.air && at(dx, -1, dz) == support {
                                0
                            } else {
                                DROP
                            }
                        }) else {
                            continue;
                        };
                        (
                            patch,
                            Some(["minecraft:block/sand", "minecraft:block/red_sand"][index]),
                        )
                    } else {
                        continue;
                    };
                    if y < oy
                        && !heights
                            .iter()
                            .flatten()
                            .any(|&h| i32::from(h) > 8 * (oy - y))
                    {
                        continue;
                    }
                    let lower = stair.is_some() && !upper;
                    let drop = if lower {
                        8
                    } else {
                        states.soil.get(&support).copied().unwrap_or(0)
                    };
                    let sky = level.brightness(LightLayer::Sky, pos).clamp(0, 15) as u8;
                    // Sample the air above solid neighbours, never the dark interior.
                    let lamps: [[f32; 3]; 3] = std::array::from_fn(|j| {
                        std::array::from_fn(|i| {
                            let p = [
                                x + i as i32 - 1,
                                y + i32::from(heights[j][i].max(0)) / 8,
                                z + j as i32 - 1,
                            ];
                            level.brightness(LightLayer::Block, p) as f32
                        })
                    });
                    if context.remaining() < drifts::MAX_FACES {
                        break 'blocks;
                    }
                    let mut emit = |face: [drifts::Vertex; 4]| {
                        let centre = |axis: usize| (face[0].0[axis] + face[2].0[axis]) * 0.5;
                        let (lamp, fraction) = drifts::lamplight(&lamps, centre(0), centre(2));
                        let wall = face[0].0[0] == face[3].0[0] && face[0].0[2] == face[3].0[2];
                        let fringe = sand.is_none()
                            && !wall
                            && (stair.is_some()
                                || base == 0
                                || base == POST && states.soil.contains_key(&support))
                            && face.iter().all(|(p, _)| p[1] < 0.85)
                            && face
                                .iter()
                                .any(|(p, _)| p[1] < if lower { 0.64 } else { 0.14 });
                        let green = if fringe { 250 - drop } else { 250 };
                        context.add(
                            sand.unwrap_or("minecraft:block/snow"),
                            SectionQuad {
                                positions: face.map(|(p, _)| {
                                    std::array::from_fn(|i| (pos[i] - origin[i]) as f32 + p[i])
                                }),
                                uvs: face.map(|(_, uv)| uv),
                                // Reverse the frost tint for warm sand banks.
                                color: if wall {
                                    0xffffffff
                                } else if sand.is_some() {
                                    0xfffffae0 | u32::from(fraction)
                                } else {
                                    0xffe000ff
                                        | (u32::from(fraction) << 16)
                                        | (u32::from(green) << 8)
                                },
                                light: [sky, lamp],
                                // Only the thin outer edge fades into the underlying terrain.
                                translucent: fringe,
                            },
                        );
                    };
                    if sand.is_some() {
                        drifts::sand_banks(heights, [x, z], emit);
                    } else if let Some(&mask) = stair {
                        drifts::tread(heights, mask, upper, emit);
                    } else {
                        drifts::banks(heights, [x, z], |face| {
                            drifts::clip(face, oy - y, &mut emit)
                        });
                    }
                }
            }
        }
        prism::found(origin, prisms);
    }
}
