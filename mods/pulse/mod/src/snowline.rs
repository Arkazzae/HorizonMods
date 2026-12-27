use std::cell::Cell;

#[derive(Clone, Copy, PartialEq)]
struct Climate {
    position: [i32; 3],
    temperature: u32,
    frozen: bool,
}

// The camera sees at most 31 columns per axis. The low bits only
// choose the slot. Check the full position even across teleports.
thread_local! {
    static COLUMNS: [Cell<Option<(Climate, bool)>>; 32*32] = const { [const { Cell::new(None) }; 32*32] };
}

#[inline]
pub fn at(
    position: [i32; 3],
    temperature: f32,
    frozen: bool,
    compute: impl FnOnce() -> Option<bool>,
) -> Option<bool> {
    let key = Climate {
        position,
        temperature: temperature.to_bits(),
        frozen,
    };
    let slot = (position[0] as usize & 31) + 32 * (position[2] as usize & 31);
    COLUMNS.with(|columns| {
        if let Some((saved, value)) = columns[slot].get()
            && key == saved
        {
            return Some(value);
        }
        let value = compute()?;
        columns[slot].set(Some((key, value)));
        Some(value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_frames_only_classify_the_exposed_edge() {
        let mut calls = 0;
        for center in [-16, -16, -15] {
            for z in -15..=15 {
                for x in center - 15..=center + 15 {
                    let snow = (x ^ z) & 1 == 0;
                    assert_eq!(
                        at([x, 110, z], 0.17, false, || {
                            calls += 1;
                            Some(snow)
                        }),
                        Some(snow)
                    );
                }
            }
        }
        assert_eq!(calls, 31 * 32);
    }

    #[test]
    fn climate_height_and_wrapped_coordinates_invalidate_a_hit() {
        for (pos, temperature, frozen, snow) in [
            ([-1, 200, -2], 0.2, false, true),
            ([-1, 70, -2], 0.2, false, false),
            ([-1, 70, -2], 0.1, false, true),
            ([-1, 70, -2], 0.1, true, false),
            ([31, 70, -2], 0.1, true, true),
            ([31, 70, 30], 0.1, true, false),
        ] {
            assert_eq!(at(pos, temperature, frozen, || Some(snow)), Some(snow));
            assert_eq!(
                at(pos, temperature, frozen, || panic!("cache miss")),
                Some(snow)
            );
        }
    }
}
