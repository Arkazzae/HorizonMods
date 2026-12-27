//! Only the bounded leading edge of the square holds transient tickets. Never
//! issue a synchronous chunk read or mark a rejected request as completed.
use mod_api::*;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const STRIP: u32 = 16;
const WINDOW: usize = 192;
const SETTLE: u64 = 40;
const TIMEOUT: u64 = 1200;
const FIRST_POLLS: u64 = 8;
const BUSY_INTERVAL: u64 = 4;

#[derive(Clone, Copy, Debug)]
pub struct Area {
    first: [i32; 2],
    width: u32,
}

impl Area {
    pub fn new(center: [i32; 2], blocks: i32, bounds: [f64; 4]) -> Option<Self> {
        if !(16..=8192).contains(&blocks) {
            return None;
        }
        let r = blocks / 16;
        let first = center.map(|n| n.div_euclid(16) - r);
        let width = (2 * r + 1) as u32;
        // Check the whole extent, including both edges of the outer chunks.
        for axis in 0..2 {
            let start = f64::from(first[axis]) * 16.;
            let end = start + f64::from(width) * 16.;
            if !(start >= bounds[axis].max(-29_999_984.)
                && end <= bounds[axis + 2].min(29_999_984.))
            {
                return None;
            }
        }
        Some(Self { first, width })
    }

    pub fn total(self) -> u32 {
        self.width * self.width
    }

    // Traverse neighboring rows in opposite directions, including a partial last strip.
    fn chunk(self, i: u32) -> [i32; 2] {
        let start = i / (STRIP * self.width) * STRIP;
        let width = STRIP.min(self.width - start);
        let offset = i - start * self.width;
        let row = offset / width;
        let col = offset % width;
        let x = start
            + if row.is_multiple_of(2) {
                col
            } else {
                width - 1 - col
            };
        let z = if (start / STRIP).is_multiple_of(2) {
            row
        } else {
            self.width - 1 - row
        };
        [self.first[0] + x as i32, self.first[1] + z as i32]
    }
}

trait Tickets {
    fn has_time(&self) -> bool;
    fn request(&mut self, level: LevelRef, pos: [i32; 2]) -> Option<ChunkRequestTicket>;
    fn state(&self, ticket: ChunkRequestTicket) -> Option<ChunkTicketState>;
    fn release(&mut self, ticket: ChunkRequestTicket) -> bool;
}

struct Live<'a>(&'a mut dyn ServerHost, TicketController);

impl Tickets for Live<'_> {
    fn has_time(&self) -> bool {
        self.0.server_has_time()
    }
    fn request(&mut self, level: LevelRef, pos: [i32; 2]) -> Option<ChunkRequestTicket> {
        level.request_chunk(self.0, pos, self.1, true)
    }
    fn state(&self, ticket: ChunkRequestTicket) -> Option<ChunkTicketState> {
        ticket.state(self.0)
    }
    fn release(&mut self, ticket: ChunkRequestTicket) -> bool {
        ticket.release(self.0)
    }
}

struct Pending {
    ticket: ChunkRequestTicket,
    requested: u64,
    ready: Option<u64>,
}

pub struct Job {
    level: LevelRef,
    pub area: Area,
    pub done: u32,
    previous: u32,
    pub paused: bool,
    pub throttle: Throttle,
    queue: VecDeque<Pending>,
    // Absolute indices survive popping the completed prefix. A ticket leaves
    // this list once ready, even if an earlier chunk still blocks release.
    waiting: Vec<u32>,
    clock: u64,
    refusals: u32,
    elapsed: Duration,
    active: Instant,
}

#[derive(PartialEq, Debug)]
pub enum Step {
    Working,
    Finished,
    Stalled,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Throttle {
    None,
    Load,
    Deadline,
    Refusal,
}

// Lower both issuance and concurrency before starving the server tick.
fn budget(load: f64) -> (usize, usize) {
    if load < 0.40 {
        (8, 32)
    } else if load < 0.65 {
        (4, 16)
    } else if load < 0.80 {
        (1, 4)
    } else {
        (0, 0)
    }
}

impl Job {
    pub fn new(level: LevelRef, area: Area) -> Self {
        Self {
            level,
            area,
            done: 0,
            previous: 0,
            paused: false,
            throttle: Throttle::None,
            queue: VecDeque::with_capacity(WINDOW),
            waiting: Vec::with_capacity(32),
            clock: 0,
            refusals: 0,
            elapsed: Duration::ZERO,
            active: Instant::now(),
        }
    }

    // Keep only a contiguous, released prefix. An in-flight ticket belongs to
    // this world epoch and cannot be carried across a restart.
    fn checkpoint(&self, dimension: &str) -> String {
        let r = (self.area.width / 2) as i32;
        let [x, z] = self.area.first.map(|n| (n + r) * 16);
        format!("v1 {dimension} {x} {z} {} {}", r * 16, self.done)
    }

    fn from_checkpoint(
        data: &[u8],
        resolve: impl FnOnce(&str) -> Option<(LevelRef, [f64; 4])>,
    ) -> Option<Self> {
        let mut fields = std::str::from_utf8(data).ok()?.split_ascii_whitespace();
        if fields.next()? != "v1" {
            return None;
        }
        let dimension = fields.next()?;
        let center = [fields.next()?.parse().ok()?, fields.next()?.parse().ok()?];
        let radius: i32 = fields.next()?.parse().ok()?;
        let done: u32 = fields.next()?.parse().ok()?;
        if fields.next().is_some() || radius % 16 != 0 {
            return None;
        }
        let (level, border) = resolve(dimension)?;
        let area = Area::new(center, radius, border)?;
        if done >= area.total() {
            return None;
        }
        Some(Self {
            paused: true,
            done,
            previous: done,
            ..Self::new(level, area)
        })
    }

    pub fn save(&self, host: &dyn ServerHost) -> Result<(), ConfigFileError> {
        let path = ConfigPath::new("pregen.txt")?;
        let dimension = self
            .level
            .dimension()
            .id(host)
            .ok_or(ConfigFileError::NoWorld)?;
        host.world_data_files()
            .write(&path, self.checkpoint(&dimension).as_bytes())
    }

    pub fn reopen(host: &dyn ServerHost) -> Result<Option<Self>, &'static str> {
        let files = host.world_data_files();
        let path = ConfigPath::new("pregen.txt").expect("fixed relative path");
        let Some(stat) = files
            .stat(&path)
            .map_err(|_| "Cannot inspect pregeneration checkpoint.")?
        else {
            return Ok(None);
        };
        if stat.len > 1024 {
            return Err("Oversized pregeneration checkpoint ignored.");
        }
        let bytes = files
            .read(&path)
            .map_err(|_| "Cannot read pregeneration checkpoint.")?;
        let job = Self::from_checkpoint(&bytes, |dimension| {
            let level = host.level(dimension)?;
            Some((level, level.world_border(host)?))
        })
        .ok_or(
            "Invalid pregeneration checkpoint or unavailable dimension. Check the world border.",
        )?;
        // Consume once. A subsequent cancel/completion must not resurrect this cursor.
        files
            .delete(&path)
            .map_err(|_| "Cannot consume pregeneration checkpoint.")?;
        Ok(Some(job))
    }

    /// Outstanding requests and loaded chunks held for lighting or ordered release.
    pub fn counts(&self) -> (usize, usize) {
        let pending = self.waiting.len();
        (pending, self.queue.len() - pending)
    }

    pub fn speed(&self) -> f64 {
        let elapsed = if self.paused {
            self.elapsed
        } else {
            self.elapsed + self.active.elapsed()
        };
        f64::from(self.done - self.previous) / elapsed.as_secs_f64().max(0.001)
    }

    pub fn pause(&mut self, host: &mut dyn ServerHost) {
        self.drain(|ticket| {
            ticket.release(host);
        });
    }

    fn drain(&mut self, mut release: impl FnMut(ChunkRequestTicket)) {
        if !self.paused {
            self.elapsed += self.active.elapsed();
        }
        self.paused = true;
        self.throttle = Throttle::None;
        // Uncommitted work starts again at the same cursor on resume.
        self.waiting.clear();
        for entry in self.queue.drain(..) {
            release(entry.ticket);
        }
    }

    pub fn resume(&mut self) {
        if self.paused {
            self.active = Instant::now();
            self.refusals = 0;
            self.paused = false;
        }
    }

    pub fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        controller: TicketController,
        load: f64,
    ) -> Step {
        self.advance(&mut Live(host, controller), load)
    }

    fn advance(&mut self, host: &mut impl Tickets, load: f64) -> Step {
        if self.paused {
            return Step::Working;
        }
        self.clock += 1;
        let (batch, limit) = budget(load);
        self.throttle = if batch == 0 {
            Throttle::Load
        } else {
            Throttle::None
        };
        let mut pending = 0;
        for i in 0..self.waiting.len() {
            let index = self.waiting[i];
            let entry = &mut self.queue[(index - self.done) as usize];
            let age = self.clock - entry.requested;
            // While the server cannot admit new work, spread older requests
            // over four ticks. Always check the timeout tick itself. On the
            // first cool tick poll every ticket before admitting replacements.
            if batch == 0
                && age > FIRST_POLLS
                && age < TIMEOUT
                && self.clock % BUSY_INTERVAL != u64::from(index) % BUSY_INTERVAL
            {
                self.waiting[pending] = index;
                pending += 1;
                continue;
            }
            match host.state(entry.ticket) {
                Some(ChunkTicketState::Ready) => entry.ready = Some(self.clock),
                Some(ChunkTicketState::Pending) if age < TIMEOUT => {
                    self.waiting[pending] = index;
                    pending += 1;
                }
                _ => {
                    self.drain(|t| {
                        host.release(t);
                    });
                    return Step::Stalled;
                }
            }
        }
        self.waiting.truncate(pending);
        // Keep ready chunks together long enough for neighboring lighting jobs.
        for _ in 0..16 {
            if self
                .queue
                .front()
                .and_then(|e| e.ready)
                .is_none_or(|t| self.clock - t < SETTLE)
            {
                break;
            }
            let entry = self.queue.pop_front().unwrap();
            if !host.release(entry.ticket) {
                self.drain(|t| {
                    host.release(t);
                });
                return Step::Stalled;
            }
            self.done += 1;
        }
        if self.done == self.area.total() {
            return Step::Finished;
        }
        for _ in 0..batch.min(limit.saturating_sub(pending)) {
            let cursor = self.done + self.queue.len() as u32;
            if self.queue.len() == WINDOW || cursor >= self.area.total() {
                break;
            }
            if !host.has_time() {
                self.throttle = Throttle::Deadline;
                break;
            }
            let pos = self.area.chunk(cursor);
            let Some(ticket) = host.request(self.level, pos) else {
                self.throttle = Throttle::Refusal;
                self.refusals += 1;
                if self.refusals >= 100 {
                    self.drain(|t| {
                        host.release(t);
                    });
                    return Step::Stalled;
                }
                break;
            };
            self.refusals = 0;
            self.waiting.push(cursor);
            self.queue.push_back(Pending {
                ticket,
                requested: self.clock,
                ready: None,
            });
        }
        Step::Working
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BORDER: [f64; 4] = [-30000000., -30000000., 30000000., 30000000.];

    #[derive(Default)]
    struct Fake {
        polls: std::cell::Cell<usize>,
        busy: bool,
        refuse: bool,
        pending: bool,
        slow: Option<u64>,
        absent: bool,
        issued: Vec<[i32; 2]>,
        released: std::collections::HashSet<u64>,
    }

    impl Tickets for Fake {
        fn has_time(&self) -> bool {
            !self.busy
        }
        fn request(&mut self, level: LevelRef, pos: [i32; 2]) -> Option<ChunkRequestTicket> {
            if self.refuse {
                return None;
            }
            self.issued.push(pos);
            Some(ChunkRequestTicket::new(level, self.issued.len() as u64))
        }
        fn state(&self, ticket: ChunkRequestTicket) -> Option<ChunkTicketState> {
            self.polls.set(self.polls.get() + 1);
            Some(if self.absent {
                ChunkTicketState::Absent
            } else if self.pending || self.slow == Some(ticket.id()) {
                ChunkTicketState::Pending
            } else {
                ChunkTicketState::Ready
            })
        }
        fn release(&mut self, ticket: ChunkRequestTicket) -> bool {
            assert!(self.released.insert(ticket.id()), "double release");
            true
        }
    }

    fn fresh(blocks: i32) -> Job {
        Job::new(
            LevelRef::new(WorldEpoch::new(1), DimensionKey::OVERWORLD),
            Area::new([0, 0], blocks, BORDER).unwrap(),
        )
    }

    #[test]
    fn busy_or_refused_never_advances_and_resume_repeats_unfinished_work() {
        let mut job = fresh(16);
        let mut fake = Fake {
            busy: true,
            ..Default::default()
        };
        job.advance(&mut fake, 0.);
        assert_eq!(job.throttle, Throttle::Deadline);
        fake.busy = false;
        job.advance(&mut fake, 1.);
        assert_eq!(job.throttle, Throttle::Load);
        fake.refuse = true;
        for _ in 0..99 {
            assert_eq!(job.advance(&mut fake, 0.), Step::Working);
            assert_eq!(job.throttle, Throttle::Refusal);
        }
        assert_eq!(job.advance(&mut fake, 0.), Step::Stalled);
        assert!(fake.issued.is_empty() && job.paused && job.done == 0);
        assert_eq!(job.throttle, Throttle::None);
        fake.refuse = false;
        job.resume();
        job.advance(&mut fake, 0.);
        assert_eq!(fake.issued.len(), 8);
        job.drain(|t| {
            fake.release(t);
        });
        assert_eq!(fake.released.len(), 8);
        job.advance(&mut fake, 0.);
        assert_eq!(fake.issued.len(), 8);
        job.resume();
        for _ in 0..100 {
            if job.advance(&mut fake, 0.) == Step::Finished {
                break;
            }
        }
        assert_eq!(job.done, 9);
        assert_eq!(fake.issued[0], fake.issued[8]);
        assert_eq!(fake.released.len(), 17);
    }

    #[test]
    fn overloaded_ticks_share_the_polling_work_and_catch_up_immediately() {
        let mut job = fresh(256);
        let mut fake = Fake {
            pending: true,
            ..Default::default()
        };
        for _ in 0..4 {
            job.advance(&mut fake, 0.);
        }
        assert_eq!(job.counts(), (32, 0));
        for _ in 0..FIRST_POLLS {
            job.advance(&mut fake, 0.80);
        }
        fake.polls.set(0);
        for tick in 1..=100 {
            assert_eq!(job.advance(&mut fake, 0.80), Step::Working);
            assert_eq!(fake.polls.get(), 8 * tick);
            assert_eq!(job.counts(), (32, 0));
        }
        assert_eq!(fake.issued.len(), 32);
        assert_eq!(job.done, 0);
        fake.pending = false;
        job.advance(&mut fake, 0.81);
        assert_eq!(job.counts(), (24, 8));
        job.advance(&mut fake, 0.);
        assert_eq!(job.throttle, Throttle::None);
        assert_eq!(job.counts(), (8, 32));
        assert_eq!(fake.polls.get(), 832);
        for _ in 0..SETTLE - 2 {
            job.advance(&mut fake, 1.);
        }
        assert_eq!(job.done, 0);
        for _ in 0..800 {
            if job.advance(&mut fake, 0.) == Step::Finished {
                break;
            }
        }
        assert_eq!(job.done, job.area.total());
        assert_eq!(job.counts(), (0, 0));
        assert_eq!(fake.issued.len(), fake.released.len());
    }

    #[test]
    fn busy_polling_checks_the_deadline_even_outside_the_tickets_slot() {
        for ready_at_deadline in [false, true] {
            let mut job = fresh(16);
            let mut fake = Fake {
                pending: true,
                ..Default::default()
            };
            job.advance(&mut fake, 0.);
            for _ in 1..TIMEOUT {
                assert_eq!(job.advance(&mut fake, 1.), Step::Working);
            }
            fake.pending = !ready_at_deadline;
            let result = job.advance(&mut fake, 1.);
            if ready_at_deadline {
                assert_eq!(result, Step::Working);
                assert_eq!(job.counts(), (0, 8));
                for _ in 0..SETTLE {
                    job.advance(&mut fake, 1.);
                }
                assert_eq!(job.done, 8);
            } else {
                assert_eq!(result, Step::Stalled);
                assert!(job.paused);
                assert_eq!(job.done, 0);
            }
            assert_eq!(job.counts(), (0, 0));
            assert_eq!(fake.released.len(), 8);
        }
    }

    #[test]
    fn timeout_or_absent_releases_every_ticket_without_false_progress() {
        for absent in [false, true] {
            let mut job = fresh(512);
            let mut fake = Fake {
                pending: true,
                absent,
                ..Default::default()
            };
            for _ in 0..=TIMEOUT {
                if job.advance(&mut fake, 0.) == Step::Stalled {
                    break;
                }
            }
            assert!(job.paused);
            assert_eq!(job.done, 0);
            assert_eq!(fake.issued.len(), if absent { 8 } else { 32 });
            assert_eq!(fake.released.len(), fake.issued.len());
        }
    }

    #[test]
    fn one_late_ticket_survives_prefix_release_and_ring_wrap() {
        let mut job = fresh(256);
        let mut fake = Fake {
            slow: Some(247),
            ..Default::default()
        };
        for _ in 0..200 {
            job.advance(&mut fake, 0.);
        }
        assert_eq!(job.done, 246);
        assert_eq!(job.queue.len(), WINDOW);
        assert_eq!(job.waiting, [246]);
        fake.slow = None;
        for _ in 0..SETTLE {
            job.advance(&mut fake, 0.);
        }
        assert!(job.waiting.is_empty());
        assert_eq!(job.done, 246);
        job.advance(&mut fake, 0.);
        assert_eq!(job.done, 262);
        for _ in 0..500 {
            if job.advance(&mut fake, 0.) == Step::Finished {
                break;
            }
        }
        assert_eq!(job.done, job.area.total());
        assert_eq!(fake.issued.len(), fake.released.len());
    }

    #[test]
    fn full_window_drains_in_order_and_releases_only_after_settling() {
        let mut job = fresh(256);
        let mut fake = Fake::default();
        for tick in 0..500 {
            let step = job.advance(&mut fake, 0.);
            assert!(job.queue.len() <= WINDOW);
            if tick <= SETTLE {
                assert_eq!(job.done, 0);
            }
            if step == Step::Finished {
                break;
            }
        }
        assert_eq!(job.done, job.area.total());
        assert_eq!(fake.released.len(), job.done as usize);
        assert!(job.queue.is_empty());
    }

    #[test]
    fn restart_rebinds_the_level_and_replays_only_unreleased_tickets() {
        let old = LevelRef::new(WorldEpoch::new(1), DimensionKey::NETHER);
        let new = LevelRef::new(WorldEpoch::new(2), DimensionKey::NETHER);
        let mut job = Job::new(old, Area::new([-513, -17], 145, BORDER).unwrap());
        let mut fake = Fake::default();
        for _ in 0..50 {
            job.advance(&mut fake, 0.);
        }
        assert!(job.done > 0 && !job.queue.is_empty());
        let text = job.checkpoint("minecraft:the_nether");
        let mut restored = Job::from_checkpoint(text.as_bytes(), |id| {
            assert_eq!(id, "minecraft:the_nether");
            Some((new, BORDER))
        })
        .unwrap();
        assert_eq!(restored.level, new);
        assert!(restored.paused && restored.queue.is_empty());
        assert_eq!(restored.done, job.done);
        assert_eq!(restored.speed(), 0.);
        let mut fresh = Fake::default();
        restored.advance(&mut fresh, 0.);
        assert!(fresh.issued.is_empty());
        restored.resume();
        restored.advance(&mut fresh, 0.);
        assert_eq!(fresh.issued[0], job.area.chunk(job.done));
    }

    #[test]
    fn invalid_or_outdated_checkpoint_never_generates() {
        let level = fresh(16).level;
        for data in [
            "",
            "v2 test 0 0 16 1",
            "v1 test 0 0 16 9",
            "v1 d 0 0 15 0",
            "v1 d 0 0 16 0 extra",
        ] {
            assert!(Job::from_checkpoint(data.as_bytes(), |_| Some((level, BORDER))).is_none());
        }
        let valid = b"v1 test 0 0 16 2";
        assert!(Job::from_checkpoint(valid, |_| None).is_none());
        assert!(Job::from_checkpoint(valid, |_| Some((level, [-8., -8., 8., 8.]))).is_none());
    }

    #[test]
    fn every_chunk_once_including_negative_centers_and_short_strips() {
        for blocks in [16, 31, 112, 128, 256, 511, 512, 1000, 8192] {
            let area = Area::new([-1, -17], blocks, BORDER).unwrap();
            let r = blocks / 16;
            assert_eq!(area.first, [-1 - r, -2 - r]);
            assert_eq!(area.total(), (2 * r + 1).pow(2) as u32);
            let mut seen = vec![false; area.total() as usize];
            for i in 0..area.total() {
                let [x, z] = area.chunk(i);
                assert!((x + 1).abs() <= r && (z + 2).abs() <= r);
                let idx = (x + 1 + r) + (z + 2 + r) * (2 * r + 1);
                assert!(!std::mem::replace(&mut seen[idx as usize], true));
            }
        }
    }

    #[test]
    fn refuses_out_of_bounds_before_requesting() {
        for r in [-1, 15, 8193, i32::MAX] {
            assert!(Area::new([0, 0], r, BORDER).is_none());
        }
        for x in [i32::MIN, 29_999_980, i32::MAX] {
            assert!(Area::new([x, 0], 16, BORDER).is_none());
        }
        assert!(Area::new([0, 0], 16, [-16., -16., 32., 32.]).is_some());
        assert!(Area::new([0, 0], 16, [-16., -16., 31., 32.]).is_none());
    }

    #[test]
    fn backs_off_before_overload() {
        assert_eq!(budget(0.39), (8, 32));
        assert_eq!(budget(0.40), (4, 16));
        assert_eq!(budget(0.65), (1, 4));
        for load in [0.8, 1., 10., f64::NAN] {
            assert_eq!(budget(load), (0, 0));
        }
    }
}
