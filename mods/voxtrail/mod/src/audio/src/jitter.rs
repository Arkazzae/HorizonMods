//! The queue between the network and the ear: puts frames in order, waits a little for late ones and says which are lost.
//!
//! All times are milliseconds of one steady clock. A frame that came as early as the line allows is `0` late; the queue
//! remembers how late the last few seconds of frames were and waits just long enough for nearly all of them. When the
//! wait is not what it should be, because it changed or because two sound cards don't run equally fast,
//! [`Queue::speed`] says how much faster or slower to play until it is.

use crate::FRAME_MS;
use crate::tuning::{WAIT_LONGEST, WAIT_SHORTEST, WAIT_SPARE};

/// Frames it can hold: 1.28 s.
const SLOTS: usize = 64;
/// Frames whose lateness it remembers: about 5 s of speech.
const MEMORY: usize = 256;
/// This many frames in a row may be missing with nothing after them before the voice counts as gone.
const PATIENCE: u32 = 5;
/// So much longer than it should be, in milliseconds, and frames are thrown away instead of played faster.
const FAR_TOO_LONG: f64 = 240.0;
/// Lateness above this is a hole in the line, no reason to wait so long from now on.
const HOLE: f64 = 400.0;
/// Frames of old numbers in a row after which the speaker must have started counting anew.
const STRANGERS: u32 = 3;
/// The clock of a sender may be this much slower: milliseconds per frame, 500 ppm.
const DRIFT: f64 = 0.01;
/// Playing faster or slower: from this error on, by this much per millisecond, at most so much.
const CALM: f64 = 10.0;
const HURRY: f64 = 0.0005;
const HURRY_MOST: f64 = 0.015;

/// What to play next.
#[derive(Debug, PartialEq)]
pub enum Next<'a, T> {
    /// Nobody speaks.
    Quiet,
    Frame {
        frame: T,
        /// The first and the last one of an utterance.
        first: bool,
        last: bool,
    },
    /// A frame is missing: make something up. With the one after it, if that is here, because Opus can carry a poorer
    /// copy of a frame inside the next one.
    Lost(Option<&'a T>),
}

struct Held<T> {
    seq: u16,
    last: bool,
    arrived: f64,
    frame: T,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Idle,
    /// The first frames are here and wait for the others.
    Filling,
    Playing,
}

pub struct Queue<T> {
    slots: [Option<Held<T>>; SLOTS],
    phase: Phase,
    /// The number that is played next and its place within the utterance.
    head: u16,
    place: i64,
    /// Number of the last frame of this utterance, once it is here.
    end: Option<u16>,
    /// When the first frame of the utterance would have come on a perfect line.
    base: f64,
    lateness: [f32; MEMORY],
    noted: usize,
    /// How long a frame should lie here.
    wait: f64,
    /// How much longer than that they do, smoothed.
    error: f64,
    missing: u32,
    strangers: u32,
    /// The last number played of the utterance before and when that was.
    done: Option<(u16, f64)>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            phase: Phase::Idle,
            head: 0,
            place: 0,
            end: None,
            base: 0.0,
            lateness: [0.0; MEMORY],
            noted: 0,
            wait: WAIT_SHORTEST,
            error: 0.0,
            missing: 0,
            strangers: 0,
            done: None,
        }
    }

    /// How long frames wait here at the moment, in milliseconds.
    pub fn wait(&self) -> f64 {
        self.wait
    }

    /// How fast to play what comes out, 1 is normal.
    pub fn speed(&self) -> f32 {
        if self.phase != Phase::Playing {
            return 1.0;
        }
        let over = self.error - self.error.clamp(-CALM, CALM);
        (1.0 + (over * HURRY).clamp(-HURRY_MOST, HURRY_MOST)) as f32
    }

    /// How many milliseconds longer than they should the frames lie here at the moment.
    pub fn behind(&self) -> f64 {
        if self.phase == Phase::Playing { self.error } else { 0.0 }
    }

    /// The listener has left out this many milliseconds of what came from here.
    pub fn left_out(&mut self, ms: f64) {
        self.error -= ms;
    }

    /// Whether anything is here or expected.
    pub fn idle(&self) -> bool {
        self.phase == Phase::Idle
    }

    /// Takes a frame that arrived `now`.
    pub fn push(&mut self, seq: u16, last: bool, frame: T, now: f64) {
        let held = Held { seq, last, arrived: now, frame };
        if self.phase == Phase::Idle {
            let old = self.done.is_some_and(|(done, at)| now - at < 1000.0 && steps(done, seq) <= 0);
            if !old || self.stranger() {
                self.start(held);
            }
            return;
        }
        let ahead = steps(self.head, seq);
        if ahead >= SLOTS as i64 {
            self.start(held);
            return;
        }
        if ahead < 0 {
            if self.phase == Phase::Filling && ahead > -(SLOTS as i64) / 2 && self.place == 0 {
                // the first ones came in the wrong order
                self.head = seq;
                self.base += ahead as f64 * f64::from(FRAME_MS);
            } else {
                if -ahead < SLOTS as i64 {
                    self.note(now - self.due(ahead));
                }
                // With good ones waiting they are only late, however many.
                if !self.anything_after(self.head.wrapping_sub(1)) && self.stranger() {
                    self.start(held);
                }
                return;
            }
        }
        self.strangers = 0;
        let slot = usize::from(seq) % SLOTS;
        if self.slots[slot].as_ref().is_some_and(|h| h.seq == seq) {
            return;
        }
        // what comes after the end is the next utterance, with a pause of any length before it
        if self.end.is_none_or(|end| steps(end, seq) < 0) {
            let ahead = steps(self.head, seq);
            self.base = (self.base + DRIFT).min(now - (self.place + ahead) as f64 * f64::from(FRAME_MS));
            self.note(now - self.due(ahead));
            if last {
                self.end = Some(seq);
            }
        }
        self.slots[slot] = Some(held);
    }

    /// The next 20 ms. `at` is the time an even flow would ask for them: whoever takes several frames at once, because
    /// a sound card does, says so here. Never later than the real time, or frames that are still on their way are
    /// missed.
    pub fn pull(&mut self, at: f64) -> Next<'_, T> {
        if self.phase == Phase::Idle {
            return Next::Quiet;
        }
        let first = self.phase == Phase::Filling;
        if first {
            if at - self.due(0) < self.wait && self.end.is_none() {
                return Next::Quiet;
            }
            self.phase = Phase::Playing;
            // The beginning of a word comes all at once and late, when the word itself has opened the microphone.
            self.error = (at - self.due(0) - self.wait).max(0.0);
            self.missing = 0;
        }
        self.error += (at - self.due(0) - self.wait - self.error) * 0.05;
        if at - self.due(0) > self.wait + FAR_TOO_LONG && self.end.is_none() {
            while at - self.due(0) > self.wait && self.anything_after(self.head) {
                self.slots[usize::from(self.head) % SLOTS] = None;
                self.step();
            }
            self.error = 0.0;
        }
        if let Some(held) = self.take(self.head) {
            self.missing = 0;
            self.step();
            if held.last {
                self.finish(held.seq, at);
            }
            return Next::Frame { frame: held.frame, first, last: held.last };
        }
        self.missing += 1;
        if self.anything_after(self.head) {
            self.step();
            let next = self.slots[usize::from(self.head) % SLOTS].as_ref().filter(|h| h.seq == self.head);
            return Next::Lost(next.map(|h| &h.frame));
        }
        if self.missing > PATIENCE {
            self.finish(self.head.wrapping_sub(1), at);
            return Next::Quiet;
        }
        // nothing after it either: it is only late, so the voice pauses instead of jumping
        Next::Lost(None)
    }

    /// When the frame `ahead` of the next one would have come on a perfect line.
    fn due(&self, ahead: i64) -> f64 {
        self.base + (self.place + ahead) as f64 * f64::from(FRAME_MS)
    }

    fn step(&mut self) {
        self.head = self.head.wrapping_add(1);
        self.place += 1;
    }

    fn take(&mut self, seq: u16) -> Option<Held<T>> {
        self.slots[usize::from(seq) % SLOTS].take_if(|h| h.seq == seq)
    }

    fn anything_after(&self, seq: u16) -> bool {
        self.slots.iter().flatten().any(|h| steps(seq, h.seq) > 0)
    }

    /// Counts frames that don't fit; `true` when there were so many that they are the right ones.
    fn stranger(&mut self) -> bool {
        self.strangers += 1;
        self.strangers >= STRANGERS
    }

    fn start(&mut self, held: Held<T>) {
        self.slots.iter_mut().for_each(|s| *s = None);
        self.begin(held.seq, held.arrived);
        self.end = held.last.then_some(held.seq);
        let slot = usize::from(held.seq) % SLOTS;
        self.slots[slot] = Some(held);
    }

    fn begin(&mut self, seq: u16, arrived: f64) {
        self.phase = Phase::Filling;
        self.head = seq;
        self.place = 0;
        self.base = arrived;
        self.strangers = 0;
    }

    /// The utterance is over. What is here already belongs to the next one.
    fn finish(&mut self, seq: u16, now: f64) {
        self.phase = Phase::Idle;
        self.done = Some((seq, now));
        self.end = None;
        let next = self.slots.iter().flatten().filter(|h| steps(seq, h.seq) > 0).min_by_key(|h| steps(seq, h.seq));
        let Some((next, arrived)) = next.map(|h| (h.seq, h.arrived)) else { return };
        self.begin(next, arrived);
        for held in self.slots.iter().flatten() {
            let ahead = steps(next, held.seq);
            if held.last && self.end.is_none_or(|end| steps(next, end) > ahead) {
                self.end = Some(held.seq);
            }
        }
        for held in self.slots.iter().flatten().filter(|h| self.end.is_none_or(|end| steps(h.seq, end) >= 0)) {
            self.base = self.base.min(held.arrived - steps(next, held.seq) as f64 * f64::from(FRAME_MS));
        }
    }

    /// Remembers how late a frame was and decides how long to wait from now on.
    fn note(&mut self, late: f64) {
        if late > HOLE {
            return;
        }
        self.lateness[self.noted % MEMORY] = late as f32;
        self.noted += 1;
        if self.noted % 8 == 0 || late + WAIT_SPARE > self.wait {
            let known = self.noted.min(MEMORY);
            let mut sorted = self.lateness;
            let nearly_all = (known * 97 / 100).min(known - 1);
            let (_, late, _) = sorted[..known].select_nth_unstable_by(nearly_all, f32::total_cmp);
            self.wait = (f64::from(*late) + WAIT_SPARE).clamp(WAIT_SHORTEST, WAIT_LONGEST);
        }
    }
}

/// How many frames `to` comes after `from`; numbers start again at 0 after 65535.
fn steps(from: u16, to: u16) -> i64 {
    i64::from(to.wrapping_sub(from) as i16)
}

#[cfg(test)]
mod tests {
    use crate::rng::Rng;

    use super::*;
    use crate::tuning::{LEAP_EVERY, LEAP_FROM};

    /// What came out: numbers, `None` for a lost one, in the order they were played.
    struct Heard {
        frames: Vec<Option<u16>>,
        utterances: u32,
        /// Milliseconds between the birth and the playing of each frame.
        ages: Vec<f64>,
        longest_wait: f64,
    }

    /// Sends frames `(born, arrives, seq, last)` and plays with a sound card that runs `card` times as fast as the clock.
    fn run(mut line: Vec<(f64, f64, u16, bool)>, card: f64) -> Heard {
        line.sort_by(|a, b| a.1.total_cmp(&b.1));
        let until = line.last().map_or(0.0, |l| l.1) + 1000.0;
        let mut queue = Queue::new();
        let mut heard = Heard { frames: Vec::new(), utterances: 0, ages: Vec::new(), longest_wait: 0.0 };
        let (mut now, mut sent, mut owed, mut blocks) = (0.0, 0, 0.0, 0);
        while now < until {
            while sent < line.len() && line[sent].1 <= now {
                let (born, arrives, seq, last) = line[sent];
                queue.push(seq, last, (born, seq), arrives);
                sent += 1;
            }
            blocks += 1;
            if blocks % LEAP_EVERY == 0 && queue.behind() > LEAP_FROM {
                queue.left_out(8.0);
                owed -= 8.0;
            }
            // 10 ms of the card eat 10 ms of frames, a bit more or less by the wanted speed
            owed -= 10.0 * f64::from(queue.speed());
            while owed <= 0.0 {
                match queue.pull(now + owed) {
                    Next::Quiet => owed = 0.01,
                    Next::Frame { frame: (born, seq), first, .. } => {
                        heard.frames.push(Some(seq));
                        heard.ages.push(now - born);
                        heard.utterances += u32::from(first);
                        owed += 20.0;
                    }
                    Next::Lost(_) => {
                        heard.frames.push(None);
                        owed += 20.0;
                    }
                }
            }
            heard.longest_wait = heard.longest_wait.max(queue.wait());
            now += 10.0 / card;
        }
        heard
    }

    fn talk(count: u16, from: u16, start: f64, mut late: impl FnMut(u16) -> f64) -> Vec<(f64, f64, u16, bool)> {
        (0..count)
            .map(|i| {
                let born = start + f64::from(i) * 20.0;
                (born, born + 30.0 + late(i), from.wrapping_add(i), i + 1 == count)
            })
            .collect()
    }

    #[test]
    fn a_good_line_is_short_and_whole() {
        let mut rng = Rng::new(1);
        let heard = run(talk(500, 0, 5.0, |_| f64::from(rng.range(0.0, 8.0))), 1.0);
        assert_eq!(heard.frames, (0..500).map(Some).collect::<Vec<_>>());
        assert_eq!(heard.utterances, 1);
        let age = heard.ages.iter().sum::<f64>() / heard.ages.len() as f64;
        assert!((60.0..95.0).contains(&age), "30 ms of line and 40 to 60 of waiting, not {age}");
    }

    #[test]
    fn numbers_start_again_after_the_highest() {
        let heard = run(talk(300, 65400, 0.0, |_| 0.0), 1.0);
        assert_eq!(heard.frames, (0..300u16).map(|i| Some(65400u16.wrapping_add(i))).collect::<Vec<_>>());
    }

    #[test]
    fn shuffled_and_doubled_frames_come_out_in_order() {
        let mut rng = Rng::new(2);
        let mut line = talk(400, 10, 0.0, |i| if i % 2 == 0 { 28.0 } else { 0.0 });
        let again: Vec<_> = line.iter().filter(|_| rng.chance(0.3)).map(|l| (l.0, l.1 + 15.0, l.2, l.3)).collect();
        line.extend(again);
        let heard = run(line, 1.0);
        let played: Vec<u16> = heard.frames.iter().flatten().copied().collect();
        assert!(played.windows(2).all(|w| w[0] < w[1]), "never twice, never backwards");
        assert!(played.len() >= 397, "{}", played.len());
        assert_eq!(heard.utterances, 1, "a repeated last frame is no new utterance");
    }

    #[test]
    fn a_lost_frame_is_told_with_its_neighbour() {
        let mut queue = Queue::new();
        for i in (0..6u16).filter(|i| *i != 2) {
            queue.push(i, false, i, f64::from(i) * 20.0);
        }
        let mut told = Vec::new();
        for i in 0..5 {
            told.push(match queue.pull(100.0 + f64::from(i) * 20.0) {
                Next::Frame { frame, .. } => format!("{frame}"),
                Next::Lost(next) => format!("lost before {next:?}"),
                Next::Quiet => "quiet".into(),
            });
        }
        assert_eq!(told, ["0", "1", "lost before Some(3)", "3", "4"]);
    }

    #[test]
    fn a_line_with_holes_keeps_its_pace() {
        let mut rng = Rng::new(3);
        let line: Vec<_> = talk(1000, 0, 0.0, |_| 0.0).into_iter().filter(|_| !rng.chance(0.1)).collect();
        let sent = line.len();
        let heard = run(line, 1.0);
        assert_eq!(heard.frames.iter().flatten().count(), sent, "everything that came is played");
        assert!((990..=1006).contains(&heard.frames.len()), "{} for 1000", heard.frames.len());
    }

    #[test]
    fn it_waits_longer_on_a_bad_line_and_shorter_again() {
        let mut rng = Rng::new(4);
        // through the game's connection: three frames at once every 60 ms, then the line gets better
        let line = talk(1500, 0, 0.0, |i| {
            if i < 500 { 40.0 - f64::from(i % 3) * 20.0 + f64::from(rng.range(0.0, 30.0)) } else { 0.0 }
        });
        let heard = run(line, 1.0);
        let missed = heard.frames[50..].iter().filter(|f| f.is_none()).count();
        assert!(missed < 12, "{missed} of 1500 missing");
        assert!((70.0..130.0).contains(&heard.longest_wait), "{}", heard.longest_wait);
        let late = &heard.ages[heard.ages.len() - 100..];
        assert!(late.iter().sum::<f64>() / 100.0 < 100.0, "back to short: {late:?}");
    }

    #[test]
    fn a_pause_starts_a_new_utterance() {
        let mut line = talk(20, 0, 0.0, |_| 0.0);
        line.extend(talk(20, 20, 520.0, |_| 5.0));
        line.extend(talk(3, 40, 1500.0, |_| 0.0));
        let heard = run(line, 1.0);
        assert_eq!(heard.frames, (0..43).map(Some).collect::<Vec<_>>());
        assert_eq!(heard.utterances, 3);
        assert_eq!(heard.longest_wait, WAIT_SHORTEST, "a pause is no lateness");
    }

    #[test]
    fn an_utterance_without_an_end_ends() {
        let mut line = talk(20, 0, 0.0, |_| 0.0);
        line.pop();
        line.extend(talk(10, 300, 2000.0, |_| 0.0));
        let heard = run(line, 1.0);
        assert_eq!(heard.utterances, 2);
        let lost = heard.frames.iter().filter(|f| f.is_none()).count();
        assert_eq!(lost as u32, PATIENCE);
    }

    #[test]
    fn a_speaker_who_counts_anew_is_heard() {
        let mut line = talk(30, 5000, 0.0, |_| 0.0);
        line.pop();
        line.extend(talk(30, 4990, 700.0, |_| 0.0));
        let heard = run(line, 1.0);
        assert!(heard.frames.iter().flatten().count() >= 29 + 27, "{:?}", heard.frames);
    }

    #[test]
    fn two_sound_cards_that_differ_stay_together() {
        // 20 minutes without a pause, the listener's card 0.03 % off either way
        for card in [0.9997, 1.0003] {
            let heard = run(talk(60_000, 0, 0.0, |i| f64::from(i % 5)), card);
            let lost = heard.frames.iter().filter(|f| f.is_none()).count();
            assert_eq!(lost, 0, "card {card}");
            let (early, late) = (heard.ages[100], heard.ages[59_900]);
            assert!((early - late).abs() < 30.0, "card {card}: {early} ms at first, {late} at the end");
        }
    }

    #[test]
    fn a_stall_is_not_dragged_along() {
        // nothing for 300 ms, then all of it at once
        let line = talk(500, 0, 0.0, |i| if (200..215).contains(&i) { 300.0 - f64::from(i - 200) * 20.0 } else { 0.0 });
        let heard = run(line, 1.0);
        let end = &heard.ages[heard.ages.len() - 50..];
        assert!(end.iter().sum::<f64>() / 50.0 < 160.0, "{end:?}");
        assert_eq!(*heard.frames.last().unwrap(), Some(499));
    }

    #[test]
    fn a_word_that_comes_all_at_once_is_whole_and_soon_on_time() {
        // the voice opened the microphone after 180 ms of the word, then it goes on evenly
        let line = talk(200, 0, 0.0, |i| 180.0 - f64::from(i.min(9)) * 20.0);
        let heard = run(line, 1.0);
        assert_eq!(heard.frames, (0..200).map(Some).collect::<Vec<_>>());
        assert!(heard.ages[0] < 30.0 + 180.0 + 11.0, "plays at once: {}", heard.ages[0]);
        assert!(heard.ages[60] < 115.0, "{} ms after 1.2 s", heard.ages[60]);
        assert_eq!(heard.longest_wait, WAIT_SHORTEST, "that is no bad line");
    }

    #[test]
    fn overtaken_frames_break_nothing() {
        // four in a row come all at once, 170 ms after the first of them should have been here
        let line = talk(100, 0, 0.0, |i| if (40..44).contains(&i) { 170.5 - f64::from(i - 40) * 20.0 } else { 0.0 });
        let heard = run(line, 1.0);
        assert_eq!(heard.utterances, 1);
        assert_eq!(heard.frames.iter().flatten().count(), 96);
        assert!(heard.frames.len() <= 104, "a short pause and no hole: {}", heard.frames.len());
    }

    #[test]
    fn rubbish_never_breaks_it() {
        let mut rng = Rng::new(9);
        let mut queue = Queue::new();
        for i in 0..200_000u32 {
            let now = f64::from(i) * 5.0;
            if rng.chance(0.6) {
                queue.push(rng.next_u64() as u16, rng.chance(0.2), i, now + f64::from(rng.range(-50.0, 50.0)));
            }
            let _ = queue.pull(now);
            assert!(queue.wait() <= WAIT_LONGEST && (0.98..1.02).contains(&queue.speed()));
        }
    }
}
