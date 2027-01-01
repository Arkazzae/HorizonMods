//! The streams of the world that is open. A plan is made when somebody first asks about its plate, and reads the land
//! through the world's own generator while the streams keep out of it.
use super::{Land, Plan, Shape, plate_of};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock};

/// Plans that are kept. One covers about 770 by 770 blocks.
const KEPT: usize = 256;

/// Reads the land of one world. None once that is closed.
pub type Survey = Box<dyn Fn() -> Option<Box<dyn Land>> + Send + Sync>;

struct Rivers {
    id: u64,
    /// Told by the generator that asks first.
    seed: OnceLock<i64>,
    survey: Survey,
    plans: Mutex<HashMap<[i32; 2], (Arc<OnceLock<Option<Plan>>>, u64)>>,
}

/// The shapes of all columns of a chunk.
pub struct Patch([Option<Shape>; 256]);

impl Patch {
    pub fn at(&self, x: i32, z: i32) -> Option<&Shape> {
        self.0[((z & 15) << 4 | x & 15) as usize].as_ref()
    }
}

static OPEN: RwLock<Option<Arc<Rivers>>> = RwLock::new(None);
static COUNT: AtomicU64 = AtomicU64::new(1);

type Last = (u64, [i32; 2], Option<Arc<Patch>>);

thread_local! {
    /// Set while this thread reads the land for a plan.
    static RAW: Cell<bool> = const { Cell::new(false) };
    /// The chunks this thread has asked about last.
    static LAST: RefCell<Vec<Last>> = const { RefCell::new(Vec::new()) };
}

/// Only worlds that began with Hydroflow have its rivers. In an older one they would end at the edge of the explored land.
pub fn belongs(root: &Path) -> bool {
    let mark = root.join("data").join("hydroflow").join("rivers.json");
    if mark.is_file() {
        return true;
    }
    let explored = ["region", "dimensions/minecraft/overworld/region"]
        .iter()
        .any(|folder| std::fs::read_dir(root.join(folder)).is_ok_and(|mut files| files.next().is_some()));
    if explored {
        return false;
    }
    let made = mark.parent().is_some_and(|folder| std::fs::create_dir_all(folder).is_ok());
    made && std::fs::write(&mark, "{ \"version\": 1 }\n").is_ok()
}

pub fn open(survey: Survey) {
    let id = COUNT.fetch_add(1, Ordering::Relaxed);
    let rivers = Rivers { id, seed: OnceLock::new(), survey, plans: Mutex::default() };
    *OPEN.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(rivers));
}

pub fn close() {
    *OPEN.write().unwrap_or_else(PoisonError::into_inner) = None;
}

impl Rivers {
    fn plan(&self, seed: i64, plate: [i32; 2]) -> Arc<OnceLock<Option<Plan>>> {
        let now = COUNT.fetch_add(1, Ordering::Relaxed);
        let plan = {
            let mut plans = self.plans.lock().unwrap_or_else(PoisonError::into_inner);
            if plans.len() >= KEPT
                && !plans.contains_key(&plate)
                && let Some(oldest) = plans.iter().min_by_key(|(_, (_, used))| *used).map(|(&plate, _)| plate)
            {
                plans.remove(&oldest);
            }
            let (plan, used) = plans.entry(plate).or_default();
            *used = now;
            plan.clone()
        };
        plan.get_or_init(|| {
            RAW.set(true);
            let start = std::time::Instant::now();
            let made = (self.survey)().map(|land| Plan::new(seed, plate, &*land));
            RAW.set(false);
            if std::env::var_os("HYDROFLOW_TIMES").is_some() {
                let pieces = made.as_ref().map_or(0, |plan| plan.pieces.len());
                let wide = made.as_ref().and_then(|plan| plan.pieces.iter().max_by(|a, b| a.half[1].total_cmp(&b.half[1])).copied());
                let fall = made.as_ref().and_then(|plan| plan.falls.iter().max_by_key(|fall| fall.top - fall.foot).copied());
                eprintln!("Hydroflow: widest {wide:?}, highest {fall:?}");
                eprintln!("Hydroflow: plate {plate:?} with {pieces} pieces took {} ms", start.elapsed().as_millis());
            }
            made
        });
        plan
    }

    fn patch(&self, seed: i64, cx: i32, cz: i32) -> Option<Patch> {
        let mut plan = None;
        let mut patch = Patch([None; 256]);
        let mut any = false;
        for z in 0..16 {
            for x in 0..16 {
                let (bx, bz) = (cx * 16 + x, cz * 16 + z);
                let plate = plate_of(seed, bx, bz);
                if plan.as_ref().is_none_or(|(at, _)| *at != plate) {
                    plan = Some((plate, self.plan(seed, plate)));
                }
                let shape = plan.as_ref().and_then(|(_, plan)| plan.get()?.as_ref()?.shape(bx, bz));
                any |= shape.is_some();
                patch.0[(z * 16 + x) as usize] = shape;
            }
        }
        any.then_some(patch)
    }
}

/// What the streams make of a chunk. None without any, in other worlds and while a plan reads the land.
pub fn shapes(seed: i64, cx: i32, cz: i32) -> Option<Arc<Patch>> {
    if RAW.get() {
        return None;
    }
    let rivers = OPEN.read().unwrap_or_else(PoisonError::into_inner).clone()?;
    if *rivers.seed.get_or_init(|| seed) != seed {
        return None;
    }
    LAST.with_borrow_mut(|last| {
        if let Some(found) = last.iter().position(|(id, at, _)| *id == rivers.id && *at == [cx, cz]) {
            last.swap(0, found);
            return last[0].2.clone();
        }
        let patch = rivers.patch(seed, cx, cz).map(Arc::new);
        last.insert(0, (rivers.id, [cx, cz], patch.clone()));
        last.truncate(12);
        patch
    })
}

fn here(x: i32, z: i32) -> Option<(i64, Arc<Patch>)> {
    let seed = *OPEN.read().unwrap_or_else(PoisonError::into_inner).as_ref()?.seed.get()?;
    Some((seed, shapes(seed, x >> 4, z >> 4)?))
}

/// The current of the stream at a place, with its direction and speed.
pub fn flow(x: i32, y: i32, z: i32) -> Option<[f32; 2]> {
    let (_, patch) = here(x, z)?;
    let shape = patch.at(x, z)?;
    let level = shape.water?;
    (shape.cut as i32 - 1..=level + 1).contains(&y).then_some(shape.flow)
}

/// Whether the water of this block runs down a step of a stream. It has no spring, so a tick of the game would dry it up.
pub fn swift(x: i32, y: i32, z: i32) -> bool {
    let Some((seed, patch)) = here(x, z) else { return false };
    if patch.at(x, z).is_none_or(|shape| shape.water.is_none_or(|level| y <= level)) {
        return false;
    }
    super::cells(seed, x, z).iter().any(|cell| cell.y == y && !matches!(cell.water, super::Water::Still))
}
