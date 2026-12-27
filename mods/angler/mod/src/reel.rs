//! The reel over the network. The client numbers every fight step, so a packet that comes late
//! changes when the server learns something, never what it learns.

use crate::fight::{Fight, FightEnd, FightSetup};
use crate::tuning as t;
use std::collections::VecDeque;

/// The button in up to 64 consecutive fight steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReelChunk {
    /// Number of the first step.
    pub from: u32,
    pub count: u8,
    /// Bit `i` is step `from + i`: 1 for held.
    pub held: u64,
}

/// Client side: collects the button step by step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reel {
    pub open: ReelChunk,
}

impl Reel {
    /// Returns a chunk every [`t::CHUNK_STEPS`] steps.
    pub fn push(&mut self, held: bool) -> Option<ReelChunk> {
        self.open.held |= u64::from(held) << self.open.count;
        self.open.count += 1;
        if u32::from(self.open.count) >= t::CHUNK_STEPS {
            self.flush()
        } else {
            None
        }
    }

    /// Whatever is left, for the end of the fight.
    pub fn flush(&mut self) -> Option<ReelChunk> {
        if self.open.count == 0 {
            return None;
        }
        let chunk = self.open;
        self.open = ReelChunk {
            from: chunk.from + u32::from(chunk.count),
            count: 0,
            held: 0,
        };
        Some(chunk)
    }
}

/// Server side: repeats the client's fight from its reel.
#[derive(Clone, Debug)]
pub struct Replay {
    pub fight: Fight,
    /// Steps that have arrived but may not happen yet.
    pub pending: VecDeque<bool>,
    /// Server ticks since the strike.
    pub ticks: u32,
    /// Ticks since the last news from the client.
    pub silent: u32,
}

impl Replay {
    pub fn new(setup: FightSetup) -> Self {
        Self {
            fight: Fight::new(setup),
            pending: VecDeque::new(),
            ticks: 0,
            silent: 0,
        }
    }

    /// Takes in a chunk. Steps that are already known are skipped. A chunk that starts after a gap is ignored
    /// whole: play packets arrive in order, so a gap means a broken client, and the silence ends its fight.
    pub fn receive(&mut self, chunk: &ReelChunk) {
        let known = self.fight.steps as usize + self.pending.len();
        let Some(skip) = known.checked_sub(chunk.from as usize) else {
            return;
        };
        let count = usize::from(chunk.count).min(64);
        let room = t::PENDING_STEPS - self.pending.len().min(t::PENDING_STEPS);
        for i in (skip..count).take(room) {
            self.pending.push_back(chunk.held >> i & 1 == 1);
            self.silent = 0;
        }
    }

    /// Once per server tick. Goes as far as the reel is known, but not faster than time allows.
    pub fn tick(&mut self) -> Option<FightEnd> {
        self.ticks += 1;
        self.silent += 1;
        let allowed = (self.ticks + t::LEAD_TICKS) * t::STEPS_PER_TICK;
        while self.fight.end.is_none() && self.fight.steps < allowed {
            let Some(held) = self.pending.pop_front() else {
                break;
            };
            self.fight.step(held);
        }
        if self.fight.end.is_none() && self.silent > t::SILENCE_TICKS {
            self.fight.end = Some(FightEnd::Escaped);
        }
        self.fight.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish::{SizeClass, Style};

    const SETUP: FightSetup = FightSetup {
        seed: 11,
        style: Style::Diving,
        class: SizeClass::Medium,
        strength: 1.0,
        rod: crate::fight::Rod {
            line: 0,
            hook: 0,
            reel: 0,
            bonus: [0; 3],
        },
        glints: false,
    };

    /// A whole fight with a simple player, and the chunks it sends.
    fn play() -> (Fight, Vec<ReelChunk>) {
        let (mut fight, mut reel, mut chunks) = (Fight::new(SETUP), Reel::default(), Vec::new());
        while fight.end.is_none() {
            let held = fight.tension < 0.55;
            chunks.extend(reel.push(held));
            fight.step(held);
        }
        chunks.extend(reel.flush());
        (fight, chunks)
    }

    fn same(a: &Fight, b: &Fight) -> bool {
        (a.end, a.steps, a.tension.to_bits(), a.green.to_bits())
            == (b.end, b.steps, b.tension.to_bits(), b.green.to_bits())
    }

    #[test]
    fn the_replay_gives_the_same_fight_bit_for_bit() {
        let (fight, chunks) = play();
        let mut replay = Replay::new(SETUP);
        for chunk in &chunks {
            replay.receive(chunk);
            replay.receive(chunk); // a repeated packet changes nothing
            replay.tick();
            replay.tick();
        }
        assert!(same(&replay.fight, &fight) && fight.end == Some(FightEnd::Landed));
    }

    #[test]
    fn a_burst_after_a_long_lag_gives_the_same_fight() {
        let (fight, chunks) = play();
        let mut replay = Replay::new(SETUP);
        let (early, late) = chunks.split_at(chunks.len() / 3);
        early.iter().for_each(|c| replay.receive(c));
        for _ in 0..t::SILENCE_TICKS - 10 {
            assert_eq!(replay.tick(), None);
        }
        late.iter().for_each(|c| replay.receive(c));
        while replay.tick().is_none() {}
        assert!(same(&replay.fight, &fight));
    }

    #[test]
    fn a_fight_cannot_run_faster_than_time() {
        let (fight, chunks) = play();
        let mut replay = Replay::new(SETUP);
        chunks.iter().for_each(|c| replay.receive(c));
        let mut ticks = 1;
        while replay.tick().is_none() {
            ticks += 1;
        }
        assert!(same(&replay.fight, &fight));
        assert!(
            (ticks + t::LEAD_TICKS) * t::STEPS_PER_TICK >= fight.steps,
            "{ticks} ticks"
        );
    }

    #[test]
    fn gaps_and_silence_lose_the_fish() {
        let (_, chunks) = play();
        let mut replay = Replay::new(SETUP);
        replay.receive(&chunks[0]);
        replay.receive(&chunks[2]);
        assert_eq!(replay.pending.len(), usize::from(chunks[0].count));
        let mut end = None;
        for _ in 0..=t::SILENCE_TICKS {
            end = replay.tick();
        }
        assert_eq!(end, Some(FightEnd::Escaped));
    }

    #[test]
    fn nonsense_from_the_network_is_harmless() {
        let mut replay = Replay::new(SETUP);
        for from in [0, 3, u32::MAX] {
            replay.receive(&ReelChunk {
                from,
                count: u8::MAX,
                held: u64::MAX,
            });
        }
        assert_eq!(replay.pending.len(), 64 + 3);
        for from in (0..5000).step_by(64) {
            replay.receive(&ReelChunk {
                from,
                count: 64,
                held: 0,
            });
        }
        assert!(replay.pending.len() <= t::PENDING_STEPS);
    }
}
