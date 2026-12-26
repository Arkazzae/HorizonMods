//! Keeps a small copy of the blocks around the listener and lets a thread of its own send rays through it.
//!
//! The game thread reads a few bricks of blocks per tick, the nearest first, and sends them to the thread. That one
//! owns the copy and hangs up a finished [`Scene`] ten times a second, which everybody else only looks at.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use mod_api::{BlockState, ClientBlockChangedEvent, ClientHost, Heightmap, HostBlockStates, LevelRef, StateCollision};
use voxtrail_audio::acoustics::{
    BRICK, Cells, Echo, Grid, Heard, Material, Rooms, Shape, Ways, Window, echo, heard, material,
};
use voxtrail_audio::dsp::desk::Room;
use voxtrail_audio::tuning::ROOM_FOLLOWS;

use super::{settings, sounds};

/// What the game thread may spend on reading blocks in one tick.
const PER_TICK: Duration = Duration::from_micros(130);
/// How often the thread looks around, and how often at least it looks for the ways around corners while the listener
/// moves.
const LOOK: Duration = Duration::from_millis(100);
const SLOWEST_FIND: Duration = Duration::from_millis(800);

/// The last look around.
pub(super) struct Scene {
    ear: [f64; 3],
    grid: Arc<Grid>,
    ways: Arc<Ways>,
    pub(super) echo: Echo,
    /// The same around those who speak.
    rooms: Rooms,
}

impl Scene {
    /// What lies between a sound and the ear.
    pub(super) fn path(&self, from: [f64; 3]) -> Heard {
        heard(&self.grid, &self.ways, self.echo.hush, self.ear, from).by(settings::get().walls)
    }

    pub(super) fn source_echo(&self, from: [f64; 3]) -> Option<Echo> {
        voxtrail_audio::acoustics::source_echo(&self.grid, from)
    }

    pub(super) fn ear(&self) -> [f64; 3] {
        self.ear
    }
}

/// The scene of the thread that runs now. The number tells it from one that is on its way out.
static SCENE: Mutex<(u64, Option<Arc<Scene>>)> = Mutex::new((0, None));

pub(super) fn scene() -> Option<Arc<Scene>> {
    SCENE.lock().unwrap_or_else(PoisonError::into_inner).1.clone()
}

/// The room of the last look around. From any thread.
pub fn here() -> Room {
    scene().map_or_else(Room::default, |scene| scene.echo.into())
}

/// The way from a place to the listener's ear, by the last copy of the blocks. From any thread, about as cheap as
/// four rays. It changes ten times a second at most, so whoever follows a moving sound smooths over that.
/// With it the room around the speaker, once the thread has looked.
pub fn path(speaker: u32, from: [f64; 3]) -> (Heard, Option<Room>) {
    scene().map_or((Heard::clear(from), None), |scene| (scene.path(from), scene.rooms.of(speaker).map(Room::from)))
}

/// Who speaks through the air right now, and where: the thread looks around them too.
static SPEAKERS: Mutex<Vec<(u32, [f64; 3])>> = Mutex::new(Vec::new());

/// From the mixer, once per block.
pub fn speaking(speakers: &[(u32, [f64; 3])]) {
    let mut all = SPEAKERS.lock().unwrap_or_else(PoisonError::into_inner);
    all.clear();
    all.extend_from_slice(speakers);
}

/// The listener's own head is under water.
static UNDER_WATER: AtomicBool = AtomicBool::new(false);

pub(super) fn under_water() -> bool {
    UNDER_WATER.load(Ordering::Relaxed)
}

/// What the game thread tells the other one.
enum News {
    /// The lowest block of the copy.
    Moved([i32; 3]),
    Heights([i32; 2], Vec<i16>),
    Brick([i32; 3], Box<Cells>),
    Block([i32; 3], Material),
    Ear([f64; 3]),
}

/// The part of the game thread: which blocks to read next.
struct Reader {
    level: LevelRef,
    news: Sender<News>,
    window: Window,
    /// Of every chunk the window touches: one above the highest block of each column.
    heights: HashMap<[i32; 2], Vec<i16>>,
    materials: Materials,
}

static READER: Mutex<Option<Reader>> = Mutex::new(None);

fn take() -> Option<Reader> {
    READER.lock().unwrap_or_else(PoisonError::into_inner).take()
}

fn put(reader: Reader) {
    *READER.lock().unwrap_or_else(PoisonError::into_inner) = Some(reader);
}

pub fn changed(host: &dyn ClientHost, event: &mut ClientBlockChangedEvent<'_>) {
    let Some(mut reader) = take() else { return };
    if event.dimension == reader.level.dimension_id() {
        let at = [event.pos.x, event.pos.y, event.pos.z];
        // The next look at this chunk asks for its heights again.
        reader.heights.remove(&[at[0] >> 4, at[2] >> 4]);
        let material = reader.materials.of(host, event.new);
        let _ = reader.news.send(News::Block(at, material));
    }
    put(reader);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let settings = settings::get();
    let level = host.client_session().client_level().filter(|_| settings.on || settings.game_sounds);
    // The game itself listens at the camera.
    let ear = host.camera().map(|camera| camera.position);
    let ear = ear.or_else(|| host.local_player()?.entity().eye_position(host));
    let (Some(level), Some(ear)) = (level, ear.filter(|ear| ear.iter().all(|v| v.is_finite()))) else {
        closed();
        return;
    };
    let under_water = host.local_player().is_some_and(|me| me.entity().is_under_water(host) == Some(true));
    UNDER_WATER.store(under_water, Ordering::Relaxed);
    let reader = match take().filter(|reader| reader.level == level) {
        Some(reader) => Some(reader),
        None => {
            closed();
            start(level)
        }
    };
    let Some(mut reader) = reader else { return };
    reader.look(host, ear);
    put(reader);
    sounds::follow(host);
}

/// Nobody listens any more: the thread sees its line cut and ends.
pub fn closed() {
    drop(take());
    let mut scene = SCENE.lock().unwrap_or_else(PoisonError::into_inner);
    if scene.1.is_some() {
        *scene = (scene.0 + 1, None);
    }
    drop(scene);
    speaking(&[]);
}

fn start(level: LevelRef) -> Option<Reader> {
    let (news, heard) = channel();
    let run = {
        let mut scene = SCENE.lock().unwrap_or_else(PoisonError::into_inner);
        *scene = (scene.0 + 1, None);
        scene.0
    };
    std::thread::Builder::new().name("voxtrail-room".into()).spawn(move || work(&heard, run)).ok()?;
    Some(Reader { level, news, window: Window::default(), heights: HashMap::new(), materials: Materials::default() })
}

impl Reader {
    fn look(&mut self, host: &dyn ClientHost, ear: [f64; 3]) {
        let start = Instant::now();
        if let Some(low) = self.window.follow(ear) {
            let near = |chunk: i32, low: i32| (low - 16..low + 80).contains(&(chunk * 16));
            self.heights.retain(|chunk, _| near(chunk[0], low[0]) && near(chunk[1], low[2]));
            let _ = self.news.send(News::Moved(low));
            for (chunk, heights) in &self.heights {
                let _ = self.news.send(News::Heights(*chunk, heights.clone()));
            }
        }
        let _ = self.news.send(News::Ear(ear));

        let unread: Vec<[i32; 3]> = self.window.unread().collect();
        let mut missing: Vec<[i32; 2]> = Vec::new();
        for brick in unread {
            let chunk = [brick[0] >> 1, brick[2] >> 1];
            if missing.contains(&chunk) {
                continue;
            }
            if self.read(host, brick, chunk) {
                self.window.done(brick);
            } else {
                missing.push(chunk);
            }
            if start.elapsed() > PER_TICK {
                return;
            }
        }
        // All is read. Not every change is reported (none at all in a world of one's own), so it looks again.
        if let Some(brick) = self.window.again() {
            let chunk = [brick[0] >> 1, brick[2] >> 1];
            // Somebody may have built higher than anything was.
            self.measure(host, chunk);
            self.read(host, brick, chunk);
        }
    }

    /// Asks how high the columns of a chunk are; false when it isn't here yet.
    fn measure(&mut self, host: &dyn ClientHost, chunk: [i32; 2]) -> bool {
        let heights = host.chunk(self.level, chunk).and_then(|chunk| chunk.heightmap(host, Heightmap::WorldSurface));
        let Some(heights) = heights.filter(|heights| heights.len() == 256) else {
            return false;
        };
        if self.heights.get(&chunk) != Some(&heights) {
            let _ = self.news.send(News::Heights(chunk, heights.clone()));
            self.heights.insert(chunk, heights);
        }
        true
    }

    /// False when the chunk isn't here yet.
    fn read(&mut self, host: &dyn ClientHost, brick: [i32; 3], chunk: [i32; 2]) -> bool {
        if !self.heights.contains_key(&chunk) && !self.measure(host, chunk) {
            return false;
        }
        let heights = &self.heights[&chunk];
        let [x, y, z] = brick.map(|v| v * BRICK);
        let mut cells = Box::new([Material::Air; (BRICK * BRICK * BRICK) as usize]);
        for (i, cell) in cells.iter_mut().enumerate() {
            let i = i as i32;
            let at = [x + i % BRICK, y + i / (BRICK * BRICK), z + i / BRICK % BRICK];
            // Above the highest block there is only air. Outside the world the game has no answer: air as well.
            if at[1] < i32::from(heights[((at[2] & 15) * 16 + (at[0] & 15)) as usize])
                && let Some(state) = self.level.block_state(host, at)
            {
                *cell = self.materials.of(host, state);
            }
        }
        self.news.send(News::Brick(brick, cells)).is_ok()
    }
}

/// What every block state met so far is made of.
#[derive(Default)]
struct Materials {
    known: HashMap<BlockState, Material>,
    /// Neighbours are mostly alike.
    last: Option<(BlockState, Material)>,
}

impl Materials {
    fn of(&mut self, host: &dyn ClientHost, state: BlockState) -> Material {
        if let Some((last, material)) = self.last
            && last == state
        {
            return material;
        }
        let material = *self.known.entry(state).or_insert_with(|| judge(host, state));
        self.last = Some((state, material));
        material
    }
}

fn judge(host: &dyn ClientHost, state: BlockState) -> Material {
    let states = host.block_states();
    let name = host.block_state_string(state).unwrap_or_default();
    let step = states.sound(state).map(|sound| sound.step);
    let shape = match states.collision(state) {
        Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) => {
            let volume: f64 = boxes.iter().map(|b| (0..3).map(|i| (b[i + 3] - b[i]).max(0.0)).product::<f64>()).sum();
            match volume {
                v if v <= 0.0 => Shape::Open,
                v if v < 0.4 => Shape::Thin,
                _ => Shape::Full,
            }
        }
        _ => Shape::Thin,
    };
    material(&name, step.as_deref().unwrap_or(""), shape)
}

/// The thread of the rays.
fn work(news: &Receiver<News>, run: u64) {
    let mut place = Place::default();
    // It sleeps instead of waiting for news: nothing the game thread sends may wake it in the middle of a tick.
    loop {
        std::thread::sleep(LOOK);
        loop {
            match news.try_recv() {
                Ok(news) => place.hear(news),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        let Some(new) = place.look() else { continue };
        let mut scene = SCENE.lock().unwrap_or_else(PoisonError::into_inner);
        if scene.0 != run {
            return;
        }
        let old = scene.1.replace(Arc::new(new));
        drop(scene);
        drop(old);
    }
}

/// What the thread of the rays knows.
#[derive(Default)]
struct Place {
    grid: Grid,
    ear: Option<[f64; 3]>,
    echo: Echo,
    rooms: Rooms,
    /// The copy that everybody sees; `None` when a block has changed since.
    shown: Option<Arc<Grid>>,
    ways: Arc<Ways>,
    /// The ways before these: nobody looks at them any more, most likely, and their memory serves again.
    spare: Option<Arc<Ways>>,
    /// The block of the ear that the ways lead to; `None` when a block has changed since.
    found: Option<[i32; 3]>,
    /// When it may look for ways again.
    rested: Option<Instant>,
}

impl Place {
    fn hear(&mut self, news: News) {
        let new = match news {
            News::Ear(ear) => {
                self.ear = Some(ear);
                false
            }
            News::Heights(chunk, heights) => {
                self.grid.put_sky(chunk, &heights);
                false
            }
            News::Moved(low) => {
                self.grid.move_to(low);
                true
            }
            News::Brick(at, cells) => self.grid.put(at, &cells),
            News::Block(at, material) => self.grid.set(at, material),
        };
        if new {
            (self.shown, self.found) = (None, None);
        }
    }

    fn look(&mut self) -> Option<Scene> {
        let ear = self.ear?;
        let seconds = LOOK.as_secs_f32();
        self.echo = self.echo.towards(echo(&self.grid, ear).unwrap_or_default(), seconds, ROOM_FOLLOWS);
        let speakers = SPEAKERS.lock().unwrap_or_else(PoisonError::into_inner).clone();
        self.rooms.look(&self.grid, seconds, &speakers);

        let cell = ear.map(|v| v.floor() as i32);
        let start = Instant::now();
        if self.found != Some(cell) && self.rested.is_none_or(|rested| rested <= start) {
            let mut ways = self.spare.take().and_then(|spare| Arc::try_unwrap(spare).ok()).unwrap_or_default();
            ways.find(&self.grid, cell);
            self.spare = Some(std::mem::replace(&mut self.ways, Arc::new(ways)));
            self.found = Some(cell);
            // Out in the open there is most to search, so there it rests longer.
            self.rested = Some(start + (start.elapsed() * 40).clamp(LOOK, SLOWEST_FIND));
        }
        let grid = self.shown.get_or_insert_with(|| Arc::new(self.grid.clone())).clone();
        Some(Scene { ear, grid, ways: self.ways.clone(), echo: self.echo, rooms: self.rooms.clone() })
    }
}
