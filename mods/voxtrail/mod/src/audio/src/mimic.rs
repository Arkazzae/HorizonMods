//! One local utterance for the Postman. This channel never feeds the encoder.
use crate::{FRAME, Frame};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const CAPACITY: usize = 80;
const GAP: Duration = Duration::from_millis(700);
const TTL: Duration = Duration::from_secs(60);
pub const PLAY_RATE: u32 = 38_000;

#[derive(Default)]
pub struct Phrase(VecDeque<(Instant, Frame)>);

impl Phrase {
    pub fn expire(&mut self, now: Instant) {
        while self
            .0
            .front()
            .is_some_and(|(t, _)| now.saturating_duration_since(*t) >= TTL)
        {
            self.0.pop_front();
        }
    }

    pub fn hear(&mut self, now: Instant, frame: &Frame) {
        if self
            .0
            .back()
            .is_some_and(|(t, _)| now.saturating_duration_since(*t) > GAP)
        {
            self.0.clear();
        }
        if self.0.len() == CAPACITY {
            self.0.pop_front();
        }
        self.0.push_back((now, *frame));
    }

    /// The lower playback rate drops the pitch. A second, quieter tap
    /// trails the softened consonants by about a tenth of a second.
    pub fn render(mut self, now: Instant) -> Vec<i16> {
        self.expire(now);
        if self.0.len() < 10 {
            return vec![];
        }
        let len = self.0.len() * FRAME;
        let mut pcm = Vec::<i16>::with_capacity(len);
        let mut low = 0.;
        for (_, frame) in self.0 {
            for sample in frame {
                let i = pcm.len();
                let fade = i.min(len - 1 - i).min(FRAME) as f32 / FRAME as f32;
                low += (sample - low) * 0.26;
                let tap = if i >= 4210 { pcm[i - 4210] as f32 } else { 0. };
                pcm.push(((low * 24500. + tap * 0.28) * fade) as i16);
            }
        }
        pcm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn voice(frames: usize, t: Instant) -> Phrase {
        let mut v = Phrase::default();
        for n in 0..frames {
            let frame = std::array::from_fn(|i| ((i + n * FRAME) as f32 * 0.035).sin());
            v.hear(t, &frame);
        }
        v
    }

    #[test]
    fn one_bounded_phrase_with_soft_edges() {
        let t = Instant::now();
        let pcm = voice(130, t).render(t);
        assert_eq!(pcm.len(), 80 * FRAME);
        assert_eq!((pcm[0], pcm[pcm.len() - 1]), (0, 0));
        assert!(pcm.iter().any(|v| *v > 10000));
    }

    #[test]
    fn forgets_stale_words_and_never_joins_distinct_phrases() {
        let t = Instant::now();
        assert!(voice(20, t).render(t + TTL).is_empty());
        let mut v = voice(60, t);
        v.hear(t + Duration::from_secs(1), &[0.; FRAME]);
        assert!(v.render(t + Duration::from_secs(1)).is_empty());
    }
}
