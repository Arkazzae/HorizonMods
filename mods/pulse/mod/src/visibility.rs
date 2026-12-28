// Adapted from Horizon a397cae, mesher.rs, LGPL-3.0-or-later.
// Only the 4096 solidity bits affect a deferred section. A worker can
// reuse the last exact result even across dimensions and pack changes.
const ALL_VISIBLE: u64 = (1 << 36) - 1;

pub fn section(blocks: &[u32; 4096], solid: &[bool], hidden: &[bool]) -> u64 {
    let mut open = [0u16; 256];
    for (row, cells) in open.iter_mut().zip(blocks.as_chunks::<16>().0) {
        for (x, &id) in cells.iter().enumerate() {
            let i = id as usize;
            let opaque = solid[i] && !hidden.get(i).copied().unwrap_or(false);
            *row |= u16::from(!opaque) << x;
        }
    }
    thread_local! {
        static CACHE: std::cell::RefCell<([u16;256],u64)> = const {std::cell::RefCell::new(([0;256],0))};
    }
    CACHE.with_borrow_mut(|(last, mask)| {
        if *last != open {
            *mask = visibility_rows(&open);
            *last = open;
        }
        *mask
    })
}

#[test]
fn handles_reload_hidden_states_and_different_ids_with_the_same_solidity() {
    let solid = [false, true, true];
    let mut section_ids = [1; 4096];
    assert_eq!(section(&section_ids, &solid, &[]), 0);
    section_ids.fill(2);
    assert_eq!(
        section(&section_ids, &solid, &[false, false, true]),
        ALL_VISIBLE
    );
    assert_eq!(section(&section_ids, &solid, &[]), 0);
    for y in 0..16 {
        section_ids[y * 256 + 8 * 16 + 8] = 0;
    }
    assert_eq!(section(&section_ids, &solid, &[]), face_pairs(3));
    section_ids[8 * 256 + 8 * 16 + 8] = 1;
    assert_eq!(
        section(&section_ids, &solid, &[]),
        face_pairs(1) | face_pairs(2)
    );
}

fn fill_row(seeds: u16, open: u16) -> u16 {
    let (mut up, mut through_up) = (seeds, open);
    let (mut down, mut through_down) = (seeds, open);
    for step in [1, 2, 4, 8] {
        up |= through_up & up << step;
        through_up &= through_up << step;
        down |= through_down & down >> step;
        through_down &= through_down >> step;
    }
    up | down
}
/// Face pairs joined by a single open region. The diagonal is significant.
fn face_pairs(faces: u8) -> u64 {
    let mut pairs = 0;
    for face in 0..6 {
        if faces & (1 << face) != 0 {
            pairs |= u64::from(faces) << (face * 6);
        }
    }
    pairs
}

pub fn visibility_rows(open: &[u16; 256]) -> u64 {
    let open_count: u32 = open.iter().map(|r| r.count_ones()).sum();
    if open_count == 4096 {
        return ALL_VISIBLE;
    }
    if open_count == 0 {
        return 0;
    }
    // A completely open cap connects its own face and all four sides.
    // The opposite cap either proves the sixth face unreachable or a
    // straight open column proves that it belongs to the same component.
    let top = &open[240..];
    let bottom = &open[..16];
    let top_open = top == [u16::MAX; 16];
    let bottom_open = bottom == [u16::MAX; 16];
    if top_open || bottom_open {
        if top_open && bottom == [0; 16] {
            return face_pairs(0b11_1110);
        }
        if bottom_open && top == [0; 16] {
            return face_pairs(0b11_1101);
        }
        let mut columns = [u16::MAX; 16];
        for layer in open.as_chunks::<16>().0 {
            for z in 0..16 {
                columns[z] &= layer[z];
            }
        }
        if columns != [0; 16] {
            return ALL_VISIBLE;
        }
    }

    let mut remaining = *open;
    let mut pending = [0u16; 256];
    // At most one stack entry per row. Merge arrivals before popping it.
    let mut stack = [0u8; 256];
    let mut result = 0;
    for start in 0..256 {
        // Enclosed cavities can never add a pair. Only seed from a face.
        let boundary = if !(16..240).contains(&start) || matches!(start & 15, 0 | 15) {
            u16::MAX
        } else {
            0x8001
        };
        while remaining[start] & boundary != 0 {
            let contact = remaining[start] & boundary;
            stack[0] = start as u8;
            pending[start] = contact.isolate_lowest_one();
            let mut size = 1;
            let mut faces = 0u8;
            while size > 0 {
                size -= 1;
                let r = usize::from(stack[size]);
                let seeds = std::mem::take(&mut pending[r]);
                let row = fill_row(seeds, remaining[r]);
                remaining[r] &= !row;
                let z = r & 15;
                faces |= u8::from(r < 16)
                    | u8::from(r >= 240) << 1
                    | u8::from(z == 0) << 2
                    | u8::from(z == 15) << 3
                    | u8::from(row & 1 != 0) << 4
                    | u8::from(row & 0x8000 != 0) << 5;
                if faces == 63 {
                    return ALL_VISIBLE;
                }
                let mut visit = |n: usize| {
                    let arrived = row & remaining[n];
                    if arrived != 0 {
                        if pending[n] == 0 {
                            stack[size] = n as u8;
                            size += 1;
                        }
                        pending[n] |= arrived;
                    }
                };
                if r >= 16 {
                    visit(r - 16);
                }
                if r < 240 {
                    visit(r + 16);
                }
                if z > 0 {
                    visit(r - 1);
                }
                if z < 15 {
                    visit(r + 1);
                }
            }
            result |= face_pairs(faces);
            if result == ALL_VISIBLE {
                return result;
            }
        }
    }
    result
}
