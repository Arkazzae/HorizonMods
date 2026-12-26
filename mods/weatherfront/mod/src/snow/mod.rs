mod depth;
mod shape;

use depth::{Depth, WIDTH};
use mod_api::{
    BiomePrecipitation, BlockState, ClientHost, Direction, Heightmap, HostBlockStates, LightLayer,
    SectionGeometry, SectionGeometryContext, SectionQuad,
};
use shape::{Bed, LAYERS, Surface};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, RwLock};

type Chunk = [i32; 2];
type Pos = [i32; 3];

#[derive(Default)]
pub struct Snow {
    cursor: i32,
    depths: HashMap<Chunk, Box<[Depth; 256]>>,
    surfaces: HashMap<BlockState, Surface>,
}

#[derive(Clone, Copy, PartialEq)]
struct Patch {
    pos: Pos,
    support: BlockState,
    space: BlockState,
    bed: Option<Bed>,
    shaded: bool,
    base: u8,
    layers: u8,
}

#[derive(Default)]
struct Meshes {
    sections: HashMap<Pos, Arc<Vec<Patch>>>,
    changed: HashSet<Pos>,
}

static MESHES: LazyLock<RwLock<Meshes>> = LazyLock::new(Default::default);

pub fn changed_sections() -> Vec<Pos> {
    let mut meshes = MESHES.write().unwrap();
    meshes.changed.drain().collect()
}

fn nearby([x, z]: Chunk, [cx, cz]: Chunk) -> bool {
    (x - cx).abs().max((z - cz).abs()) <= WIDTH / 2
}

impl Snow {
    pub fn clear(&mut self) {
        if !self.depths.is_empty() {
            self.depths.clear();
            let mut meshes = MESHES.write().unwrap();
            let Meshes { sections, changed } = &mut *meshes;
            changed.extend(sections.drain().map(|(key, _)| key));
        }
    }

    pub fn tick(
        &mut self,
        host: &dyn ClientHost,
        pos: [i32; 2],
        air: &crate::air::Air,
        physical: bool,
    ) {
        let Some(level) = host.client_session().client_level() else {
            return;
        };
        let Some((rain, storm)) = level.weather(host) else {
            return;
        };
        if rain <= 0. && self.depths.is_empty() {
            return;
        }
        let center = pos.map(|n| n >> 4);
        self.depths.retain(|&chunk, _| nearby(chunk, center));
        // Select by absolute chunk coordinates so walking cannot starve a column.
        let [cx, cz] = [self.cursor % WIDTH, self.cursor / WIDTH];
        self.cursor = (self.cursor + 1) % (WIDTH * WIDTH);
        let start = center.map(|c| c - WIDTH / 2);
        let chunk = [
            start[0] + (cx - start[0]).rem_euclid(WIDTH),
            start[1] + (cz - start[1]).rem_euclid(WIDTH),
        ];
        let mut sections: HashMap<Pos, Vec<Patch>> = HashMap::new();
        if rain > 0. || self.depths.contains_key(&chunk) {
            let depths = self
                .depths
                .entry(chunk)
                .or_insert_with(|| Box::new([Depth::default(); 256]));
            let columns: [_; 256] = std::array::from_fn(|i| {
                (chunk[0] * 16 + i as i32 % 16, chunk[1] * 16 + i as i32 / 16)
            });
            let heights = host
                .client_surface_heights(&columns, Heightmap::WorldSurface)
                .unwrap_or_default();
            let shaded = !host.shader_pack_active();
            let mut surface = |state| {
                *self.surfaces.entry(state).or_insert_with(|| {
                    let name = host.block_state_string(state).unwrap_or_default();
                    shape::surface(
                        &name,
                        host.block_states().is_solid_render(state).unwrap_or(false),
                    )
                })
            };
            for (i, ((x, z), height)) in columns.into_iter().zip(heights).enumerate() {
                let Some(top) = height else {
                    depths[i] = Depth::default();
                    continue;
                };
                let read = |y| level.block_state(host, [x, y, z]);
                let Some(block) = read(top - 1) else { continue };
                let (y, bed, base, limit) = match surface(block) {
                    Surface::Bare => {
                        depths[i] = Depth::default();
                        continue;
                    }
                    Surface::Snow(n) => (top - 1, None, n, LAYERS.saturating_sub(n)),
                    Surface::Partial(bed) => (top, Some(bed), 0, LAYERS),
                    Surface::Floor => (top, None, 0, LAYERS),
                    Surface::Plant(limit) => {
                        let mut y = top - 1;
                        if read(y - 1).is_some_and(|s| matches!(surface(s), Surface::Plant(_))) {
                            y -= 1;
                        }
                        if !read(y - 1).is_some_and(|s| surface(s) == Surface::Floor) {
                            depths[i] = Depth::default();
                            continue;
                        }
                        (y, None, 0, limit)
                    }
                };
                // Never draw an extra layer over the collision surface the host controls.
                if physical && matches!(surface(block), Surface::Floor | Surface::Snow(_)) {
                    depths[i] = Depth::default();
                    continue;
                }
                let pos = [x, y, z];
                if limit == 0
                    || !matches!(
                        level.precipitation_at(host, pos),
                        Some(BiomePrecipitation::Snow)
                    )
                {
                    depths[i] = Depth::default();
                    continue;
                }
                let light = level
                    .brightness(host, LightLayer::Block, [x, top, z])
                    .unwrap_or(15);
                let intensity = (rain + storm.min(rain)) * (0.65 + 0.35 * air.shower(x, z));
                let layers = depths[i].step(pos, intensity, light, limit);
                if layers == 0 {
                    continue;
                }
                let (Some(support), Some(space)) = (read(y - 1), read(y)) else {
                    continue;
                };
                let patch = Patch {
                    pos,
                    support,
                    space,
                    bed,
                    shaded,
                    base,
                    layers,
                };
                let key = |h| [chunk[0], h & !15, chunk[1]];
                // A fence can carry a ridge on top and stand in snow at ground level.
                if matches!(
                    bed,
                    Some(Bed::Fence(_) | Bed::Gate { .. } | Bed::Wall { .. })
                ) && let Some(floor) = read(y - 2).filter(|s| surface(*s) == Surface::Floor)
                    && level
                        .brightness(host, LightLayer::Block, [x, y - 1, z])
                        .is_some_and(|l| l < 10)
                {
                    sections.entry(key(y - 1)).or_default().push(Patch {
                        pos: [x, y - 1, z],
                        support: floor,
                        space: support,
                        bed: None,
                        ..patch
                    });
                }
                sections.entry(key(y)).or_default().push(patch);
                if bed.is_some() && key(y) != key(y - 1) {
                    sections.entry(key(y - 1)).or_default().push(patch);
                }
            }
            if !depths.iter().any(Depth::remaining) {
                self.depths.remove(&chunk);
            }
        }
        let mut meshes = MESHES.write().unwrap();
        let Meshes {
            sections: current,
            changed,
        } = &mut *meshes;
        current.retain(|&key, _| {
            let at = [key[0], key[2]];
            let keep = nearby(at, center) && (at != chunk || sections.contains_key(&key));
            if !keep {
                changed.insert(key);
            }
            keep
        });
        for (key, patches) in sections {
            if current.get(&key).is_none_or(|old| **old != patches) {
                current.insert(key, Arc::new(patches));
                changed.insert(key);
            }
        }
    }
}

pub struct Cover;

impl SectionGeometry for Cover {
    fn add(&self, origin: Pos, context: &mut dyn SectionGeometryContext) {
        let [ox, oy, oz] = origin;
        let key = [ox >> 4, oy, oz >> 4];
        let patches = MESHES.read().unwrap().sections.get(&key).cloned();
        let Some(patches) = patches else {
            return;
        };
        let shaded = patches[0].shaded;
        let mut heaps = HashMap::new();
        for patch in patches.iter() {
            let [x, y, z] = patch.pos;
            let level = context.level();
            if level.block_state([x, y - 1, z]) != patch.support
                || level.block_state(patch.pos) != patch.space
            {
                continue;
            }
            let piles = if let Some(bed) = patch.bed {
                shape::heaps(bed, patch.layers)
            } else {
                let mut bank = shape::bank(patch.layers + patch.base);
                bank.at[0][1] = 2 * i32::from(patch.base);
                vec![bank]
            };
            heaps.insert(patch.pos, piles);
        }
        for (&pos, piles) in &heaps {
            let [x, y, z] = pos;
            let light = [LightLayer::Sky, LightLayer::Block]
                .map(|l| context.level().brightness(l, pos).clamp(0, 15) as u8);
            for pile in piles {
                let hidden = |side: shape::Side, own| {
                    let [dx, dy, dz] = side.step();
                    heaps.get(&[x + dx, y + dy, z + dz]).is_some_and(|next| {
                        next.iter().any(|other| {
                            let moved = other
                                .at
                                .map(|[a, b, c]| [a + 16 * dx, b + 16 * dy, c + 16 * dz]);
                            shape::covers(moved, side, own)
                        })
                    })
                };
                for face in shape::faces(pile, [oy - y, oy + 16 - y].map(|n| 16 * n), &hidden) {
                    let color = if shaded {
                        let direction = match face.side {
                            shape::Side::Up => Direction::Up,
                            shape::Side::Down => Direction::Down,
                            shape::Side::North => Direction::North,
                            shape::Side::South => Direction::South,
                            shape::Side::East => Direction::East,
                            shape::Side::West => Direction::West,
                        };
                        let grey =
                            (context.level().shade(direction).clamp(0., 1.) * 255.).round() as u32;
                        0xff000000 | grey * 0x010101
                    } else {
                        0xffffffff
                    };
                    let quad = SectionQuad {
                        positions: face.corners.map(|p| {
                            std::array::from_fn(|i| (pos[i] - origin[i]) as f32 + p[i] as f32 / 16.)
                        }),
                        uvs: face.on_texture.map(|uv| uv.map(|n| n as f32 / 16.)),
                        color,
                        light,
                        translucent: false,
                    };
                    if !context.add("minecraft:block/snow", quad) {
                        return;
                    }
                }
            }
        }
    }
}
