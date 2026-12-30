// The first few far tiles can use the integrated world's actual blocks.
// Keep the planner, near cutout and fade ownership entirely with Horizon.
use super::Game;
use horizon_client::{
    chunk::Chunk,
    gfx::{block_light::SectionSources, native_pack::NativePack, native_post::kept::Held},
    lod::{self, TileKey},
    mesher::{self, MeshScratch, Mesher, Region, SectionMesh, TerrainVertex},
};
use horizon_threads::jobs::{self, Class, Rank, Source};
use skyreach::surface::{Depth, Extent, OUTER, distance, observation_order, retain_surface};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    hash::{DefaultHasher, Hash, Hasher},
    sync::{
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

type Key = (i32, i32);
type Columns = HashMap<Key, Arc<Chunk>>;
type Task = Box<dyn FnOnce() + Send>;
const AHEAD: usize = 6;
const REFRESH: Duration = Duration::from_millis(300);

// Share the game's far-work budget. Never generate, load or mesh a chunk
// on the window or server thread. Each outstanding task owns one 3x3 view.
#[derive(Default)]
struct Workers {
    count: AtomicUsize,
    queue: Mutex<VecDeque<Task>>,
}

impl Source for Workers {
    fn next(&self) -> Option<Rank> {
        (self.count.load(Ordering::Acquire) > 0).then_some(Rank::new(Class::Far, 0))
    }

    fn run(&self, _: usize) -> bool {
        let task = {
            let mut queue = self.queue.lock().unwrap();
            let task = queue.pop_front();
            self.count.store(queue.len(), Ordering::Release);
            task
        };
        if let Some(task) = task {
            task();
            return true;
        }
        false
    }
}

fn submit(task: Task) {
    static POOL: OnceLock<(Arc<Workers>, jobs::Registration)> = OnceLock::new();
    let (source, reg) = POOL.get_or_init(|| {
        let source = Arc::new(Workers::default());
        let registration = jobs::pool().register(source.clone());
        (source, registration)
    });
    {
        let mut queue = source.queue.lock().unwrap();
        queue.push_back(task);
        source.count.store(queue.len(), Ordering::Release);
    }
    reg.notify();
}

fn build(game: &Game<'_>, region: Region, depth: Depth, done: mpsc::Sender<(Region, Cached)>) {
    let context = game.worker_context();
    let s = &game.streaming;
    // Native packs encode the fluid bit differently from GLSL packs.
    let shader_pack = s.shader_pack;
    let (lighting, separate, looks) = (s.shader_pack_lighting, s.separate_ao, s.looks);
    let (zoom, blend, smooth) = (s.biome_zoom, s.biome_blend, s.smooth_lighting);
    let (leaves, culling, ice) = (s.cutout_leaves, s.leaf_culling, s.opaque_ice);
    let layers = s.translucent_layers.clone();
    let grass = s.better_grass_mode;
    submit(Box::new(move || {
        let mut mesher = Mesher {
            nether_shading: false,
            shader_pack_lighting: lighting,
            separate_ao: separate,
            shader_pack,
            looks,
            zoom,
            blend_radius: blend,
            smooth_lighting: smooth,
            cutout_leaves: leaves,
            opaque_ice: ice,
            translucent_layers: &layers,
            leaf_culling: culling,
            hidden_states: &context.hidden_states,
            part_tables: &context.part_tables,
            model_data: &[],
            assets: &context.assets,
            render: &context.render,
            tables: &context.tables,
            biomes: &context.biomes,
            visibility: context.tables.visibility.clone(),
        };
        let mut scratch = MeshScratch::default();
        scratch.better_grass_mode = grass;
        let mut tile = SectionMesh::default();
        let mut part = SectionMesh::default();
        let mut lights = Vec::new();
        let neighbours = mesher::borrow(&region);
        let chunk = neighbours[1][1].unwrap();
        let first = depth.first_section(|| {
            neighbours
                .iter()
                .flatten()
                .flatten()
                .filter_map(|c| {
                    c.sections
                        .iter()
                        .position(|section| section.light.any(0xf0))
                })
                .min()
        });
        for (index, section) in chunk.sections.iter().enumerate().skip(first) {
            if section.is_uniform(0) {
                continue;
            }
            part = mesher.mesh_reusing(&neighbours, index as i32, part, &mut scratch);
            if !part.lights.is_empty() {
                lights.push(SectionSources::from(part.lights.as_slice()));
            }
            // Section vertices are local in all axes. Far tiles have y=0
            // and use 32 fixed-point UV steps per repeated sprite.
            let y = (chunk.min_y() + index as i32 * 16) as f32;
            let convert = |v: &TerrainVertex| {
                let [x, dy, z] = v.pos;
                TerrainVertex::tiled([x, y + dy, z], v.uv(), v.layer, v.color, v.light)
            };
            tile.solid.extend(part.solid.iter().map(convert));
            tile.translucent
                .extend(part.translucent.iter().map(convert));
            tile.solid_looks.extend_from_slice(&part.solid_looks);
            tile.translucent_looks
                .extend_from_slice(&part.translucent_looks);
            // Some models omit the trailing default looks of a section.
            // Preserve the quad indices of the next section in the tile.
            if looks {
                tile.solid_looks
                    .resize(tile.solid.len() / 4, Default::default());
                tile.translucent_looks
                    .resize(tile.translucent.len() / 4, Default::default());
            }
        }
        tile.sort_solid_for_lod();
        lod::packed::lay_out(&mut tile);
        let _ = done.send((
            region,
            Cached {
                revision: None,
                dirty: false,
                depth,
                mesh: tile,
                lights,
            },
        ));
    }));
}

fn neighbourhood((x, z): Key, columns: &Columns) -> Option<Region> {
    let mut region = Region::default();
    for (dz, row) in region.iter_mut().enumerate() {
        for (dx, cell) in row.iter_mut().enumerate() {
            *cell = Some(
                columns
                    .get(&(x + dx as i32 - 1, z + dz as i32 - 1))?
                    .clone(),
            );
        }
    }
    Some(region)
}

fn same_terrain(a: &Arc<Chunk>, b: &Arc<Chunk>) -> bool {
    Arc::ptr_eq(a, b)
        || (a.sections.len() == b.sections.len()
            && a.sections
                .iter()
                .zip(&b.sections)
                .all(|(l, r)| Arc::ptr_eq(l, r)))
}

fn current(region: &Region, columns: &Columns) -> bool {
    region.iter().flatten().flatten().all(|c| {
        columns
            .get(&(c.x, c.z))
            .is_some_and(|latest| same_terrain(latest, c))
    })
}

struct Cached {
    revision: Option<u64>,
    dirty: bool,
    depth: Depth,
    mesh: SectionMesh,
    lights: Vec<SectionSources>,
}

// Merge the same per-section source lists as the near renderer. No pixel
// history or screen visibility is required, even for an off-screen lamp.
#[derive(Default)]
struct Lighting {
    pending: Option<mpsc::Receiver<Vec<u32>>>,
    buffer_id: Option<u64>,
    requested: Option<([i32; 3], u64, Instant)>,
    dirty: bool,
}

impl Lighting {
    fn update(&mut self, game: &Game<'_>, terrain: Option<&Surface>) {
        let Some([x, y, z]) = game.camera_eye_position() else {
            return;
        };
        let center = [x, y, z].map(|v| v.floor() as i32 >> 4);
        let Some(renderer) = game.renderer.as_ref() else {
            return;
        };
        let Some(pack) = native_pack(renderer) else {
            return;
        };
        let Some(Held::Buffer(buffer, _)) = lamp_store(pack) else {
            return;
        };
        // A pack reload replaces world resources even at a fixed camera.
        let mut id = DefaultHasher::new();
        buffer.hash(&mut id);
        let id = id.finish();
        if self.buffer_id != Some(id) {
            self.buffer_id = Some(id);
            self.pending = None;
            self.requested = None;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(words) => renderer
                    .queue
                    .write_buffer(buffer, 0, bytemuck::cast_slice(&words)),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => self.dirty = true,
            }
            self.pending = None;
        }
        let revision = renderer.light_revision;
        if self.requested.is_some_and(|(at, rev, when)| {
            at == center
                && ((!self.dirty && rev == revision) || when.elapsed() < Duration::from_millis(100))
        }) {
            return;
        }
        // The native renderer lists emitters even with LOD disabled or
        // beyond OUTER. Only substitute a tile for a missing full column.
        let far = terrain.zip(game.lod.as_ref());
        let mut sections = Vec::new();
        if let Some((surface, lod)) = far {
            for (key, tile) in &surface.installed {
                if !lod.full.contains(key) {
                    sections.extend(tile.lights.iter().cloned());
                }
            }
        }
        // Renderer section keys count up from the dimension floor.
        let bottom = game.world.bottom_y() >> 4;
        for (&(x, y, z), sources) in &renderer.light_blocks {
            if skyreach::lamps::covers(center, [x, bottom + y, z])
                && !far.is_some_and(|(surface, lod)| {
                    !lod.full.contains(&(x, z)) && surface.installed.contains_key(&(x, z))
                })
            {
                sections.push(sources.clone());
            }
        }
        let table = pack.frame.block_light.table.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.requested = Some((center, revision, Instant::now()));
        self.dirty = false;
        submit(Box::new(move || {
            let mut field = skyreach::lamps::Lamps::new(center);
            for section in sections {
                // A lava lake contains thousands of identical sources. Keep
                // one sample per colour and four-block cube in dense sections.
                let mut dense = HashMap::<_, u64>::new();
                for (pos, state) in section.iter() {
                    let Some(&(tint, level)) = table.get(&state) else {
                        continue;
                    };
                    if section.len() > 64 && level == 15 {
                        let [x, y, z] = pos.map(|v| (v & 15) >> 2);
                        let bit = 1u64 << (x + 4 * y + 16 * z);
                        let cubes = dense.entry(tint.map(f32::to_bits)).or_default();
                        if *cubes & bit != 0 {
                            continue;
                        }
                        *cubes |= bit;
                    }
                    field.add(pos, tint, level);
                }
            }
            let _ = tx.send(field.pack());
        }));
    }
}

fn native_pack(renderer: &horizon_client::gfx::Renderer) -> Option<&NativePack> {
    let pipeline = renderer.external.as_deref()?;
    (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>()
}

fn lamp_store(pack: &NativePack) -> Option<&Held> {
    let store = pack.post.kept.as_ref()?;
    let index = store
        .kept
        .resources
        .iter()
        .position(|resource| resource.name == "far_lamps")?;
    let resource = store.held.get(index)?;
    match resource {
        Held::Buffer(buffer, _) if buffer.size() == (skyreach::lamps::WORDS * 4) as u64 => {
            Some(resource)
        }
        _ => None,
    }
}

fn clear_lamps(game: &Game<'_>) {
    let old = LIGHTING.take();
    if old.buffer_id.is_none() {
        return;
    }
    if let Some(renderer) = &game.renderer
        && let Some(Held::Buffer(buffer, _)) = native_pack(renderer).and_then(lamp_store)
    {
        renderer.queue.write_buffer(buffer, 0, &[0; 16]);
    }
}

struct Surface {
    lights_changed: bool,
    owner: Weak<lod::Shared>,
    requested: Option<(Key, Instant)>,
    pending: Option<mpsc::Receiver<Columns>>,
    columns: Columns,
    seen: HashSet<Key>,
    observe: Vec<Key>,
    work: HashSet<Key>,
    installed: HashMap<Key, Cached>,
    reach: Extent,
    send: mpsc::Sender<(Region, Cached)>,
    results: mpsc::Receiver<(Region, Cached)>,
}

impl Surface {
    fn new(lod: &lod::Lod) -> Self {
        let (send, results) = mpsc::channel();
        Self {
            lights_changed: true,
            owner: Arc::downgrade(&lod.shared),
            requested: None,
            pending: None,
            columns: Columns::new(),
            seen: HashSet::new(),
            observe: Vec::new(),
            work: HashSet::new(),
            installed: HashMap::new(),
            reach: Extent::default(),
            send,
            results,
        }
    }

    fn refresh(&mut self, game: &mut Game<'_>, center: Key, near: i32) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(mut next) => {
                    // A fast move may cross several rows before the server
                    // responds. Keep the intersection instead of starving
                    // the worker for another whole server round trip.
                    next.retain(|&key, _| distance(key, center) <= OUTER + 1);
                    let unchanged = |key: &Key| {
                        self.columns
                            .get(key)
                            .zip(next.get(key))
                            .is_some_and(|(a, b)| same_terrain(a, b))
                    };
                    // Remember a submitted summary while its mesh waits
                    // outside the latest snapshot. On re-entry compare
                    // the world sections again, including any edits.
                    self.seen.retain(|key| {
                        unchanged(key)
                            || (!next.contains_key(key) && self.installed.contains_key(key))
                    });
                    self.observe.clear();
                    self.observe.extend(
                        next.keys().copied().filter(|&key| {
                            distance(key, center) > near && !self.seen.contains(&key)
                        }),
                    );
                    self.observe.sort_unstable_by_key(|&key| {
                        std::cmp::Reverse((observation_order(distance(key, center)), key))
                    });
                    self.reach
                        .update(Instant::now(), center, near, |key| next.contains_key(&key));
                    let lod = game.lod.as_mut().unwrap();
                    let previous = self.installed.len();
                    self.installed.retain(|&(x, z), tile| {
                        let d = distance((x, z), center);
                        let key = TileKey { x, z, level: 0 };
                        let summarized = self.seen.contains(&(x, z))
                            && !lod.summarizing.contains_key(&(x, z))
                            && lod.shown_version.get(&key) == lod.mesh_version.get(&key);
                        if retain_surface(d, near, summarized) && !next.is_empty() {
                            // Only rebuild inside the real mesh band. Outside
                            // it the old surface is a bounded stand-in.
                            tile.dirty |=
                                !(-1..=1).all(|dx| (-1..=1).all(|dz| unchanged(&(x + dx, z + dz))));
                            return true;
                        }
                        if d > near
                            && tile.revision.is_some()
                            && lod.shown_version.get(&key).copied() == tile.revision
                            && lod.active.contains(&key)
                        {
                            lod.invalidate_chunk(x, z);
                        }
                        false
                    });
                    self.lights_changed |= self.installed.len() != previous;
                    self.columns = next;
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
            self.pending = None;
        }
        if self
            .requested
            .is_some_and(|(at, when)| at == center && when.elapsed() < REFRESH)
        {
            return;
        }
        let Some(server) = &game.integrated else {
            return;
        };
        let dim = game.dim;
        let (tx, rx) = mpsc::sync_channel(1);
        self.requested = Some((center, Instant::now()));
        if server.post(move |g| {
            let mut columns = Columns::new();
            if g.dim == dim
                && let Some(host) = &g.lan
            {
                let hub = &host.hub;
                if let Some(owner) = hub.guests.iter().find(|guest| {
                    hub.here(guest)
                        && guest.address == horizon_client::lan::conn::MEMORY_ADDRESS
                        && hub.singleplayer_owner == Some(guest.uuid)
                        && !hub.terrain_protected(guest.conn, &guest.dimension)
                }) {
                    // Refresh only from the integrated client while its Full
                    // surface is active. The server owns the actual centre.
                    VIEW.with(|v| v.set(Some((owner.uuid, Instant::now()))));
                    let r = OUTER + 1;
                    for x in center.0 - r..=center.0 + r {
                        for z in center.1 - r..=center.1 + r {
                            if g.streaming.full_column_ready(&g.world, (x, z))
                                && let Some(chunk) = g.world.chunks.get(&(x, z))
                            {
                                columns.insert((x, z), chunk.clone());
                            }
                        }
                    }
                }
            }
            let _ = tx.try_send(columns);
        }) {
            self.pending = Some(rx);
        }
    }

    fn tick(&mut self, game: &mut Game<'_>, center: Key, near: i32) {
        self.refresh(game, center, near);
        // Vertical movement changes neither column keys nor terrain revisions.
        // Check the view even when no new server snapshot has arrived.
        let depth = game.camera_eye_position().map_or(Depth::Surface, |eye| {
            let [x, y, z] = eye.map(|v| v.floor() as i32);
            Depth::at(|dx, dy, dz| game.world.light(x + dx, y + dy, z + dz))
        });
        let lod = game.lod.as_mut().unwrap();
        // A fine mesh and the far planner must describe the same
        // trees. Supply the actual column before its mesh leaves our
        // band, respecting Horizon's limit on pinned snapshots.
        let free = lod::OBSERVE_AHEAD.saturating_sub(lod.observing());
        for _ in 0..free {
            let Some(key) = self.observe.pop() else { break };
            if !lod.full.contains(&key) && self.seen.insert(key) {
                lod.observe(&self.columns[&key], game.res.facts());
            }
        }
        let renderer = game.renderer.as_mut().unwrap();
        // Only replace an existing, stable finest tile. Never introduce a
        // new tile, override a cutout, or disturb either half of a fade.
        let version = |(x, z): Key| {
            let key = TileKey { x, z, level: 0 };
            if !lod.active.contains(&key)
                || lod.full.contains(&(x, z))
                || renderer.lod_cutout.contains(&(x, z))
                || renderer
                    .lod_pending
                    .as_ref()
                    .is_some_and(|p| p.meshes.contains_key(&key) || p.removed.contains(&key))
            {
                return None;
            }
            // Fine cells are 128 blocks wide in the pinned renderer.
            let t = renderer
                .lods
                .fine
                .get(&(x.div_euclid(8), z.div_euclid(8)))?
                .tiles
                .get(&key)?;
            // upload_lod(false) preserves the outgoing mesh and timer.
            // Prepare its replacement before the fade completes.
            if t.dying.is_some() {
                return None;
            }
            lod.shown_version.get(&key).copied()
        };
        // Budget new meshes, not repairs. When several existing
        // tiles remesh together every old surface must survive the same
        // frame, otherwise the uncovered grass flashes for one frame.
        for _ in 0..3 {
            let Ok((region, tile)) = self.results.try_recv() else {
                break;
            };
            let c = region[1][1].as_ref().unwrap();
            let key = (c.x, c.z);
            self.work.remove(&key);
            if (near - 1..=OUTER).contains(&distance(key, center))
                && current(&region, &self.columns)
            {
                self.lights_changed |= self
                    .installed
                    .get(&key)
                    .is_none_or(|old| old.lights != tile.lights);
                self.installed.insert(key, tile);
            }
        }
        let mut uploads = Vec::new();
        for (&key, cached) in &mut self.installed {
            let d = distance(key, center);
            if d <= OUTER + 3
                && cached.mesh.bounds.is_some()
                && let Some(v) = version(key)
                && Some(v) != cached.revision
            {
                cached.revision = Some(v);
                uploads.push(key);
            }
        }
        let mut todo = Vec::new();
        if self.work.len() < AHEAD {
            for &key in self.columns.keys() {
                let d = distance(key, center);
                if (near - 1..=OUTER).contains(&d)
                    && !self.work.contains(&key)
                    && self
                        .installed
                        .get(&key)
                        .is_none_or(|tile| tile.dirty || !tile.depth.covers(depth))
                {
                    // The inner row can be exposed on the very next
                    // step. Prepare it before spending work on the horizon.
                    todo.push((d.max(near + 1), key));
                }
            }
            todo.sort_unstable();
        }
        for (x, z) in uploads {
            let mesh = &self.installed[&(x, z)].mesh;
            renderer.upload_lod(TileKey { x, z, level: 0 }, mesh, false);
        }
        for (_, key) in todo {
            if self.work.len() >= AHEAD {
                break;
            }
            if let Some(region) = neighbourhood(key, &self.columns) {
                self.work.insert(key);
                build(game, region, depth, self.send.clone());
            }
        }
    }
}

// An integrated server runs in its own thread. Its streaming plan may
// finish extra columns for drawing without sending them to the player
// or moving the entity-ticking radius. No ticket persists in the save.
thread_local! {
    static VIEW: Cell<Option<(u128, Instant)>> = const { Cell::new(None) };
    static LIGHTING: RefCell<Lighting> = RefCell::new(Lighting::default());
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
}

// advance_chunk_streaming truncates temporary areas after each commit.
// Follow only a local owner who is already allowed to generate terrain.
pub fn prepare_view(game: &mut Game<'_>) {
    let Some((owner, last)) = VIEW.with(Cell::get) else {
        return;
    };
    if last.elapsed() > Duration::from_secs(2) || game.dim.id() != "minecraft:overworld" {
        return;
    }
    let Some(host) = &game.lan else { return };
    let hub = &host.hub;
    if hub.singleplayer_owner != Some(owner) || hub.config.view_distance + 1 >= OUTER {
        return;
    }
    let spectators = game
        .ui
        .rules
        .bool_at(horizon_client::gamerules::vanilla::SPECTATORS_GENERATE_CHUNKS);
    if let Some(center) = hub
        .loading_chunks(|g| {
            g.uuid == owner
                && hub.here(g)
                && g.address == horizon_client::lan::conn::MEMORY_ADDRESS
                && !hub.terrain_protected(g.conn, &g.dimension)
                && (spectators || !g.spectator())
        })
        .next()
    {
        game.streaming.extra.push((center, OUTER));
    }
}

pub fn update(game: &mut Game<'_>) {
    if game.renderer.is_none() {
        return;
    }
    update_tiles(game);
    SURFACE.with_borrow_mut(|state| {
        LIGHTING.with_borrow_mut(|lamps| {
            if let Some(surface) = state {
                lamps.dirty |= std::mem::take(&mut surface.lights_changed);
            }
            lamps.update(game, state.as_ref());
        });
    });
}

fn update_tiles(game: &mut Game<'_>) {
    if game.integrated.is_none() {
        return;
    }
    SURFACE.with_borrow_mut(|state| {
        let near = game.streaming.radius;
        let Some(lod) = game.lod.as_ref().filter(|l| {
            !l.reduced_detail
                && !l.active.is_empty()
                && (2..OUTER).contains(&near)
                && game.dim.id() == "minecraft:overworld"
                && game.lod_request.is_none()
                && game.renderer.as_ref().unwrap().native_pack_name() == Some("Skyreach")
        }) else {
            // A change to Reduced can leave the same level-zero tiles
            // active. Release any surviving replacements back to Horizon.
            if state.is_some() {
                clear_lamps(game);
            }
            if let Some(old) = state.take()
                && let Some(lod) = &mut game.lod
                && old.owner.as_ptr() == Arc::as_ptr(&lod.shared)
            {
                for ((x, z), tile) in old.installed {
                    let key = TileKey { x, z, level: 0 };
                    if distance((x, z), game.streaming.center) > near
                        && tile.revision.is_some()
                        && lod.shown_version.get(&key).copied() == tile.revision
                        && lod.active.contains(&key)
                    {
                        lod.invalidate_chunk(x, z);
                    }
                }
            }
            return;
        };
        if state
            .as_ref()
            .is_none_or(|s| s.owner.as_ptr() != Arc::as_ptr(&lod.shared))
        {
            clear_lamps(game);
            *state = Some(Surface::new(lod));
        }
        state
            .as_mut()
            .unwrap()
            .tick(game, game.streaming.center, near);
    });
}

// Feed the grass and corner-light transition only. The streaming radius,
// terrain planner and remote view distance stay where the player set them.
pub fn reach(game: &Game<'_>, near: i32) -> i32 {
    let Some(lod) = &game.lod else { return near };
    SURFACE.with_borrow(|slot| {
        slot.as_ref()
            .filter(|s| s.owner.as_ptr() == Arc::as_ptr(&lod.shared))
            .map_or(near, |s| near.max(s.reach.chunks))
    })
}

pub fn clear(game: &Game<'_>) {
    SURFACE.take();
    clear_lamps(game);
}
