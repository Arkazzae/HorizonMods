//! Scheduling policy shared by the client hook and the standalone tests.
use std::sync::atomic::AtomicBool;

pub static HIZ: AtomicBool = AtomicBool::new(false);
pub static JOBS: AtomicBool = AtomicBool::new(false);
pub static VISIBILITY: AtomicBool = AtomicBool::new(false);
pub const LIMIT: usize = 64;

/// Each entry is (heap index, Y, submission order). Only equal-priority
/// mesh jobs in the same column are passed here. Keep the permutation of
/// order numbers exact, including gaps left by other kinds of jobs.
pub fn promote(group: &mut [(usize, i32, u64)], here: i32, direction: i32) -> bool {
    if group.len() < 2 || group.len() > LIMIT || !matches!(direction, -1 | 1) {
        return false;
    }
    group.sort_unstable_by_key(|e| e.2);
    let mut next = 0;
    let mut changed = false;
    for y in [here, here + direction, here + 2 * direction] {
        let Some(i) = group[next..].iter().position(|e| e.1 == y) else {
            continue;
        };
        // Rotate job identities while the ordered list of tickets stays put.
        for j in (next..next + i).rev() {
            let (left, right) = group.split_at_mut(j + 1);
            std::mem::swap(&mut left[j].0, &mut right[0].0);
            std::mem::swap(&mut left[j].1, &mut right[0].1);
        }
        changed |= i > 0;
        next += 1;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ticket_owners_change_in_both_directions() {
        for direction in [-1, 1] {
            let mut rows = [
                (0, 1, 80),
                (1, 8, 90),
                (2, 6, 40),
                (3, 7, 93),
                (4, 5, 51),
                (5, 4, 91),
            ];
            let before = rows;
            assert!(promote(&mut rows, 6, direction));
            assert_eq!(rows.map(|r| r.2), [40, 51, 80, 90, 91, 93]);
            assert_eq!(
                rows.map(|r| r.1),
                if direction == 1 {
                    [6, 7, 8, 5, 1, 4]
                } else {
                    [6, 5, 4, 1, 8, 7]
                }
            );
            for (index, y, _) in rows {
                assert_eq!(before[index].1, y);
            }
            assert!(!promote(&mut rows, 6, direction));
        }
    }

    #[test]
    fn missing_targets_and_empty_queues_are_noops() {
        assert!(!promote(&mut [], 8, 1));
        assert!(!promote(&mut [(0, 10, 5), (1, 11, 6)], 2, -1));
        assert!(!promote(&mut [(0, 10, 5), (1, 11, 6)], 11, 0));
    }
}
