//! Food discoveries survive changes to the set of installed mods. Only the
//! last ten meals, including repeats, affect the next meal’s saturation.
use std::collections::HashSet;

pub const MILESTONES: [usize; 5] = [5, 10, 20, 35, 50];
pub const HISTORY: usize = 10;

const VERSION: u8 = 1;
const MAX_TASTED: usize = 512;
const MAX_ID: usize = 120;
// Header and one length byte per ID. Even a full record fits in 64 KiB.
const MAX_BYTES: usize = 4 + (MAX_TASTED + HISTORY) * (1 + MAX_ID);

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Diet {
    /// Full item IDs in order of first discovery.
    pub tasted: Vec<String>,
    /// Oldest first, with the most recent meal at the end.
    pub recent: Vec<String>,
}

fn valid_id(id: &str) -> bool {
    if id.len() > MAX_ID {
        return false;
    }
    let Some((namespace, path)) = id.split_once(':') else {
        return false;
    };
    let allowed =
        |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.');
    !namespace.is_empty()
        && namespace.bytes().all(allowed)
        && !path.is_empty()
        && path.bytes().all(|b| allowed(b) || b == b'/')
}

impl Diet {
    /// Call once after the player finishes a meal. A full discovery list
    /// keeps its entries, while the recent meals continue to rotate.
    pub fn record(&mut self, id: &str) -> bool {
        if !valid_id(id) {
            return false;
        }
        let fresh = self.tasted.len() < MAX_TASTED && !self.tasted.iter().any(|food| food == id);
        if fresh {
            self.tasted.push(id.to_owned());
        }
        if self.recent.len() == HISTORY {
            self.recent.remove(0);
        }
        self.recent.push(id.to_owned());
        fresh
    }

    /// Evaluate before recording. Repeating a meal from the older half
    /// of the history still counts as a repeat.
    pub fn percent(&self, id: &str) -> u8 {
        let meals = &self.recent;
        match meals.iter().filter(|food| *food == id).count() {
            0 => {
                let last = &meals[meals.len().saturating_sub(5)..];
                if last.len() == 5
                    && last
                        .iter()
                        .enumerate()
                        .all(|(i, food)| !last[..i].contains(food))
                {
                    105
                } else {
                    100
                }
            }
            1 => 90,
            2 => 75,
            _ => 60,
        }
    }

    pub fn hearts(&self) -> usize {
        MILESTONES
            .iter()
            .filter(|&&n| self.tasted.len() >= n)
            .count()
    }

    /// Version, discovery count (big-endian u16), history count, then both
    /// lists in order. Each string starts with its length in bytes.
    pub fn encode(&self) -> Vec<u8> {
        if self.tasted.len() > MAX_TASTED || self.recent.len() > HISTORY {
            return Vec::new();
        }
        let [hi, lo] = (self.tasted.len() as u16).to_be_bytes();
        let mut bytes = vec![VERSION, hi, lo, self.recent.len() as u8];
        for id in self.tasted.iter().chain(&self.recent) {
            if !valid_id(id) {
                return Vec::new();
            }
            bytes.push(id.len() as u8);
            bytes.extend_from_slice(id.as_bytes());
        }
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let &[VERSION, hi, lo, history, ref rest @ ..] = bytes else {
            return None;
        };
        let mut rest = rest;
        let count = usize::from(u16::from_be_bytes([hi, lo]));
        let history = usize::from(history);
        if bytes.len() > MAX_BYTES || count > MAX_TASTED || history > HISTORY {
            return None;
        }
        let mut seen = HashSet::new();
        let mut diet = Self::default();
        for i in 0..count + history {
            let (&len, data) = rest.split_first()?;
            let (raw, tail) = data.split_at_checked(len.into())?;
            rest = tail;
            let id = std::str::from_utf8(raw).ok()?;
            if !valid_id(id) {
                return None;
            }
            if i < count {
                if !seen.insert(id) {
                    return None;
                }
                diet.tasted.push(id.to_owned());
            } else {
                if count < MAX_TASTED && !seen.contains(id) {
                    return None;
                }
                diet.recent.push(id.to_owned());
            }
        }
        rest.is_empty().then_some(diet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const APPLE: &str = "minecraft:apple";

    #[test]
    fn ten_meals_count_repeats_until_each_expires() {
        let mut d = Diet::default();
        for (i, pct) in [100, 90, 75, 60].into_iter().enumerate() {
            assert_eq!(d.percent(APPLE), pct);
            assert_eq!(d.record(APPLE), i == 0);
        }
        for i in 0..10 {
            d.record(&format!("other:food/{i}"));
            if i >= 6 {
                assert_eq!(d.percent(APPLE), [60, 75, 90, 105][i - 6]);
            }
        }
        assert_eq!(d.recent.len(), HISTORY);
        assert_eq!(d.recent[0], "other:food/0");
        assert!(!d.record(APPLE));
        assert_eq!(d.tasted.len(), 11);
    }

    #[test]
    fn five_distinct_meals_unlock_a_variety_bonus_only_for_a_different_food() {
        let mut d = Diet::default();
        for i in [1, 1, 2, 3, 4] {
            d.record(&format!("test:{i}"));
        }
        assert_eq!(d.percent(APPLE), 100);
        d.record("test:5");
        assert_eq!(d.percent(APPLE), 105);
        assert_eq!(d.percent("test:1"), 75);
    }

    #[test]
    fn milestones_are_cumulative_and_survive_missing_mods() {
        let mut d = Diet::default();
        for n in 1..=55 {
            let item = format!("removed:entry_{n}");
            assert!(d.record(&item));
            assert!(!d.record(&item));
            let expected = match n {
                1..=4 => 0,
                5..=9 => 1,
                10..=19 => 2,
                20..=34 => 3,
                35..=49 => 4,
                _ => 5,
            };
            assert_eq!(d.hearts(), expected);
        }
        assert_eq!(Diet::decode(&d.encode()), Some(d));
    }

    #[test]
    fn corrupt_or_unknown_data_must_not_erase_progress() {
        let mut d = Diet::default();
        for bad in ["missing_namespace", ":bad", "bad:", "UPPER:case", "a:b:c"] {
            assert!(!d.record(bad));
        }
        assert_eq!(d, Diet::default());
        d.record(APPLE);
        let mut data = d.encode();
        for n in 0..data.len() {
            assert!(Diet::decode(&data[..n]).is_none());
        }
        data.push(0);
        assert!(Diet::decode(&data).is_none());
        data.pop();
        data[0] += 1;
        assert!(Diet::decode(&data).is_none());
        assert!(Diet::decode(b"\x01\x00\x02\x00\x03a:b\x03a:b").is_none());
        assert!(Diet::decode(b"\x01\x00\x00\x01\x03a:b").is_none());
    }

    #[test]
    fn full_journal_stays_bounded_and_appetite_keeps_working() {
        let mut d = Diet::default();
        for i in 0..MAX_TASTED {
            let id = format!("mod:{i:0width$}", width = MAX_ID - 4);
            assert!(d.record(&id));
        }
        assert_eq!(d.encode().len(), MAX_BYTES);
        assert!(!d.record(APPLE));
        assert_eq!(d.percent(APPLE), 90);
        assert_eq!(Diet::decode(&d.encode()), Some(d));
    }
}
