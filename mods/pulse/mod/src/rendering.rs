//! CPU decisions shared with the pinned native render hooks.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub static GPU: AtomicBool = AtomicBool::new(true);
pub static VERTICAL: AtomicBool = AtomicBool::new(true);
pub static INCREMENTAL: AtomicBool = AtomicBool::new(true);

#[derive(Default, Clone, Copy)]
struct Probe {
    anchor: Option<([f64; 3], [f32; 2])>,
    frames: u8,
}

impl Probe {
    fn moved(&mut self, pos: [f64; 3], angles: [f32; 2]) -> bool {
        if pos.iter().any(|v| !v.is_finite()) || angles.iter().any(|v| !v.is_finite()) {
            self.anchor = None;
            return false;
        }
        let Some((start, view)) = self.anchor else {
            self.anchor = Some((pos, angles));
            return false;
        };
        self.frames = self.frames.saturating_add(1);
        let turn = ((angles[0] - view[0] + 180.).rem_euclid(360.) - 180.).abs();
        if self.frames >= 12
            && (turn >= 45.
                || (angles[1] - view[1]).abs() >= 35.
                || (pos[1] - start[1]).abs() >= 12.
                || (pos[0] - start[0]).hypot(pos[2] - start[2]) >= 24.)
        {
            self.anchor = Some((pos, angles));
            self.frames = 0;
            return true;
        }
        false
    }
}

thread_local! {
    static PROBE: Cell<Probe> = Cell::default();
}

// Re-test a newly obstructed view without waiting 64 frames for the next
// low-occlusion probe. No CPU readback decides visibility.
pub fn extra_test(pos: [f64; 3], angles: [f32; 2], eligible: bool) -> bool {
    let mut state = PROBE.get();
    let moved = state.moved(pos, angles);
    PROBE.set(state);
    moved && eligible && GPU.load(Relaxed)
}

fn look_ahead(height: usize, relative: f64, velocity: f64) -> i32 {
    if height <= 32 || !relative.is_finite() || !(0.5..=5.).contains(&velocity.abs()) {
        return 0;
    }
    let here = (relative / 16.).floor() as i32;
    if !(0..height as i32).contains(&here) {
        return 0;
    }
    // Eight simulation ticks. Keep the current section within one priority
    // step of the predicted center, even during a very fast fall.
    let next = ((relative + velocity * 8.) / 16.).floor() as i32;
    (next.clamp(0, height as i32 - 1) - here).clamp(-1, 1)
}

pub fn priority_y(height: usize, relative: f64, velocity: f64, current: i32) -> i32 {
    if VERTICAL.load(Relaxed) {
        current.saturating_add(look_ahead(height, relative, velocity))
    } else {
        current
    }
}

// The mesh worker's padded cube has a two-block halo. Each packed byte is
// two adjacent X cells. Both belong to the same halo, including x=14..15.
// Only a changed boundary can invalidate a neighboring section.
pub fn affected(old: &[u8; 2048], new: &[u8]) -> u32 {
    let Ok(new) = <&[u8; 2048]>::try_from(new) else {
        return ALL;
    };
    let mut mask = 0;
    for (row, (a, b)) in old
        .as_chunks::<8>()
        .0
        .iter()
        .zip(new.as_chunks::<8>().0)
        .enumerate()
    {
        let diff = u64::from_le_bytes(*a) ^ u64::from_le_bytes(*b);
        if diff == 0 {
            continue;
        }
        let mut x = 2;
        if diff as u8 != 0 {
            x |= 1;
        }
        if diff >> 56 != 0 {
            x |= 4;
        }
        let mut xz = x << 3;
        match row % 16 {
            0 | 1 => xz |= x,
            14 | 15 => xz |= x << 6,
            _ => {}
        }
        mask |= xz << 9;
        match row / 16 {
            0 | 1 => mask |= xz,
            14 | 15 => mask |= xz << 18,
            _ => {}
        }
        if mask == ALL {
            break;
        }
    }
    mask
}

pub const ALL: u32 = (1 << 27) - 1;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_two_block_halo_for_every_voxel() {
        let old = [0u8; 2048];
        let mut new = old;
        for i in 0..4096 {
            new[i / 2] = 1 << (4 * (i % 2));
            let (x, y, z) = ((i % 16) as i32, (i / 256) as i32, ((i / 16) % 16) as i32);
            let mut reference = 0;
            for k in 0..27 {
                let inside = |v, d| (-2..18).contains(&(v - 16 * (d - 1)));
                if inside(x, k % 3) && inside(z, k / 3 % 3) && inside(y, k / 9) {
                    reference |= 1 << k;
                }
            }
            assert_eq!(affected(&old, &new), reference);
            new[i / 2] = 0;
        }
        assert_eq!(affected(&old, &old), 0);
        assert_eq!(affected(&old, &[1; 2048]), ALL);
        assert_eq!(affected(&old, &[1; 64]), ALL);
    }
    #[test]
    fn predicted_center_stays_in_range_for_tall_worlds() {
        for h in [33, 131, 215, 254] {
            for y in 0..h * 16 {
                for speed in [-5., -1.6, 0., 1.6, 5.] {
                    let lead = look_ahead(h, y as f64, speed);
                    assert!(lead.abs() <= 1 && (0..h as i32).contains(&((y / 16) as i32 + lead)));
                    assert!(speed * f64::from(lead) >= 0.);
                }
            }
        }
        assert_eq!(look_ahead(24, 16., -1.6), 0);
        assert_eq!(look_ahead(215, 160., -50.), 0);
        assert_eq!(look_ahead(215, 160., f64::NAN), 0);
        assert_eq!(priority_y(215, 160., -1.6, 10), 9);
        assert_eq!(priority_y(215, 160., 0., 10), 10);
    }

    #[test]
    fn motion_probe_respects_cooldown_wrap_and_eligibility() {
        assert!(!extra_test([0.; 3], [179., 0.], true));
        for _ in 0..12 {
            assert!(!extra_test([0.; 3], [-179., 0.], true));
        }
        assert!(extra_test([0., 16., 0.], [-179., 0.], true));
        for _ in 0..11 {
            assert!(!extra_test([0.; 3], [1., 0.], true));
        }
        assert!(!extra_test([0.; 3], [1., 0.], false));
    }
}
