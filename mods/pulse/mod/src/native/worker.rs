// Mirror module of Game. Access only queued jobs. The engine retains the
// in-flight sequence numbers, stale-result tests and upload ownership.
use horizon_client::streaming::{Job, Streaming};
use pulse::terrain;

pub fn lead(stream: &Streaming, height: usize, y: f64, velocity: f64) {
    if !terrain::JOBS.load(std::sync::atomic::Ordering::Relaxed)
        || height <= 32
        || !(0.5..=5.).contains(&velocity.abs())
        || !(0.0..height as f64 * 16.).contains(&y)
    {
        return;
    }
    let Ok(mut queue) = stream.shared.queue.try_lock() else {
        return;
    };
    if !(2..=terrain::LIMIT).contains(&queue.len()) {
        return;
    }
    let Some(front) = queue.peek() else {
        return;
    };
    let Job::Mesh(x, _, z, .., ref settings) = front.job else {
        return;
    };
    if settings.defer {
        return;
    }
    let mut group = [(0, 0, 0); terrain::LIMIT];
    let mut count = 0;
    for (i, entry) in queue.as_slice().iter().enumerate() {
        if entry.priority == front.priority
            && let Job::Mesh(cx, sy, cz, .., ref setting) = entry.job
            && (cx, cz) == (x, z)
            && !setting.defer
        {
            group[count] = (i, sy, entry.order);
            count += 1;
        }
    }
    let group = &mut group[..count];
    if terrain::promote(group, (y / 16.).floor() as i32, velocity.signum() as i32) {
        let mut jobs = std::mem::take(&mut *queue).into_vec();
        for &(i, _, order) in group.iter() {
            jobs[i].order = order;
        }
        *queue = jobs.into();
    }
}

// Only jobs already marked by the stock deferral policy may enter this
// queue. Use the existing process pool, and the engine's original sequence
// number and result mailbox. Never run a full mesh on the render thread.
use horizon_client::streaming::{Done, Shared, WorkerContext};
use horizon_threads::jobs::{self, Class, Rank, Source};
use std::collections::VecDeque;
use std::sync::{
    Arc, Mutex, OnceLock, Weak,
    atomic::{AtomicI64, Ordering},
};

struct Work {
    owner: Weak<Shared>,
    context: Arc<WorkerContext>,
    chunk: Arc<horizon_client::chunk::Chunk>,
    key: (i32, i32, i32),
    sequence: u64,
    priority: i64,
}

const IDLE: i64 = i64::MAX;
const MAX_BATCH: usize = 4;
struct Masks {
    first: AtomicI64,
    work: Mutex<VecDeque<Work>>,
}

impl Source for Masks {
    fn next(&self) -> Option<Rank> {
        let rank = self.first.load(Ordering::Acquire);
        (rank != IDLE).then_some(Rank::new(Class::Near, rank))
    }
    fn run(&self, _: usize) -> bool {
        let task = {
            let mut work = self.work.lock().unwrap();
            let Some(task) = work.pop_front() else {
                return false;
            };
            self.first
                .store(work.front().map_or(IDLE, |w| w.priority), Ordering::Release);
            task
        };
        let Some(owner) = task.owner.upgrade() else {
            return true;
        };
        if owner.aborted.load(Ordering::Relaxed) {
            return true;
        }
        let (x, y, z) = task.key;
        let mut blocks = [0; 4096];
        task.chunk.sections[y as usize].unpack(&mut blocks);
        let mut mesh = horizon_client::mesher::SectionMesh::default();
        mesh.visibility = pulse::visibility::section(
            &blocks,
            &task.context.tables.solid,
            &task.context.hidden_states,
        );
        mesh.deferred = true;
        owner
            .done
            .done
            .lock()
            .unwrap()
            .push_back(Done::Meshed(x, y, z, mesh, task.sequence));
        owner.done.arrived.notify_one();
        true
    }
}

pub fn masks(stream: &Streaming) {
    if !terrain::VISIBILITY.load(Ordering::Relaxed) || !stream.is_meshing_any() {
        return;
    }
    static POOL: OnceLock<(Arc<Masks>, jobs::Registration)> = OnceLock::new();
    let (source, registration) = POOL.get_or_init(|| {
        let source = Arc::new(Masks {
            first: AtomicI64::new(IDLE),
            work: Mutex::new(VecDeque::with_capacity(MAX_BATCH)),
        });
        let reg = jobs::pool().register(source.clone());
        (source, reg)
    });
    let shared = &stream.shared;
    if shared.aborted.load(Ordering::Relaxed) || source.first.load(Ordering::Relaxed) != IDLE {
        return;
    }
    let Ok(mut batch) = source.work.try_lock() else {
        return;
    };
    if !batch.is_empty() {
        return;
    }
    let Ok(context) = shared.context.try_read() else {
        return;
    };
    let Ok(mut q) = shared.queue.try_lock() else {
        return;
    };
    for _ in 0..MAX_BATCH {
        let Some(job) = q.peek() else {
            break;
        };
        let Job::Mesh(x, y, z, region, _, sequence, settings) = &job.job else {
            break;
        };
        if !settings.defer || job.priority == IDLE {
            break;
        }
        // The first worker to mesh a region draws its ghost blocks. Leave those
        // jobs to the stock queue: drawing them here would stall the frame.
        if region.ghosts.is_some() {
            break;
        }
        let Some(chunk) = region.stored[1][1].as_ref() else {
            break;
        };
        let Some(section) = chunk.sections.get(*y as usize) else {
            break;
        };
        if section.blocks.bits() == 0 || !context.tables.may_defer(section) {
            break;
        }
        batch.push_back(Work {
            owner: Arc::downgrade(shared),
            context: Arc::clone(&context),
            chunk: chunk.clone(),
            key: (*x, *y, *z),
            sequence: *sequence,
            priority: job.priority,
        });
        q.pop();
    }
    drop(q);
    drop(context);
    if let Some(first) = batch.front() {
        source.first.store(first.priority, Ordering::Release);
        drop(batch);
        registration.notify();
    }
}

// A ChunkMap's membership revisions are process-wide. The same revision
// means all live keys checked by push_batch_for_chunks are still resident.
// Every live key owns a heap entry, so equal lengths rule out tombstones.
pub fn reprioritize(
    pending: &mut horizon_client::streaming::PendingUploads,
    origin: ((i32, i32), i32),
    revision: u64,
    incoming: usize,
) {
    if pending.origin == Some(origin)
        || pending.len() < 64
        || pending.chunks_revision != revision
        || pending.heap.len() != pending.len()
        || incoming > pending.len() / 8
        || !pulse::rendering::VERTICAL.load(Ordering::Relaxed)
    {
        return;
    }
    // Leave peak-capacity reclamation to the stock rebuild.
    let cap = pending.heap.capacity();
    if cap > 4096 && cap > (pending.len() + incoming).saturating_mul(4) {
        return;
    }
    let mut keys = std::mem::take(&mut pending.heap).into_vec();
    for std::cmp::Reverse((distance, key)) in &mut keys {
        *distance = pulse::rendering::distance_sq(origin, *key);
    }
    pending.heap = keys.into();
    pending.origin = Some(origin);
}
