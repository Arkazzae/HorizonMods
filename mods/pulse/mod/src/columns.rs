//! Fast paths for tall columns. No assumptions about sea level, terrain or biome.
type Channel<'a> = (&'a [u8], &'a [u8], &'a [Vec<u8>]);
pub type Layers<'a> = (Option<&'a [u8]>, Option<&'a [u8]>);
pub(crate) static DARK: [u8; 2048] = [0; 2048];

/// Packet indices include one light section below and above the dimension.
/// Consume out-of-view data too, to preserve the indexing of subsequent layers.
pub fn layers<'a>(
    column: usize,
    first: i32,
    count: usize,
    channels: [Channel<'a>; 2],
) -> Vec<Layers<'a>> {
    let mut result = vec![(None, None); column];
    for (channel, (present, empty, values)) in channels.into_iter().enumerate() {
        let mut data = values.iter();
        for byte in 0..count.div_ceil(8).min(present.len().max(empty.len())) {
            let set = present.get(byte).copied().unwrap_or(0);
            let mut active = set | empty.get(byte).copied().unwrap_or(0);
            while active != 0 {
                let bit = active.trailing_zeros();
                active &= active - 1;
                let b = byte * 8 + bit as usize;
                if b >= count {
                    break;
                }
                let layer = if set & (1 << bit) != 0 {
                    data.next().map(Vec::as_slice)
                } else {
                    Some(&DARK[..])
                };
                if let Some(pair) = result.get_mut((first + b as i32) as usize) {
                    if channel == 0 {
                        pair.0 = layer;
                    } else {
                        pair.1 = layer;
                    }
                }
            }
        }
    }
    result
}

/// Inclusive radius in blocks, expressed as a half-open range of section indices.
pub fn rod_sections(bottom: i32, center: i32) -> std::ops::Range<usize> {
    let local = i64::from(center) - i64::from(bottom);
    let lo = (local - 128).div_euclid(16);
    let hi = (local + 128).div_euclid(16) + 1;
    lo.max(0) as usize..hi.max(0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radius_includes_both_edges_and_no_disjoint_section() {
        for (min, height) in [(-2032, 3440), (-64, 384), (-2032, 4064), (0, 256)] {
            for y in min - 160..min + height + 160 {
                let indices = rod_sections(min, y);
                assert!(indices.len() <= 17);
                for i in 0..height / 16 {
                    let base = min + 16 * i;
                    assert_eq!(
                        indices.contains(&(i as usize)),
                        base <= y + 128 && base + 15 >= y - 128
                    );
                }
            }
        }
    }

    #[test]
    fn sparse_layers_match_dense_decoding_including_packet_padding() {
        let mut n = 173u32;
        let mut random = || {
            n = n.wrapping_mul(1664525).wrapping_add(1013904223);
            (n >> 24) as u8
        };
        let values: Vec<_> = (0..256).map(|v| vec![v as u8, 1]).collect();
        for column in [1, 24, 32, 63, 64, 65, 131, 215, 254] {
            for first in [-49, -1, 0, 1, 16] {
                for case in 0..48 {
                    let count = column + 2;
                    let mut mask = || (0..random() % 35).map(|_| random()).collect::<Vec<_>>();
                    let (a, b, c, d) = (mask(), mask(), mask(), mask());
                    let input = [
                        (&a[..], &b[..], &values[..]),
                        (&c[..], &d[..], &values[..case]),
                    ];
                    let decoded = layers(column, first, count, input);
                    let mut expected = vec![(None, None); column];
                    for (ch, (present, empty, data)) in input.into_iter().enumerate() {
                        let mut iter = data.iter();
                        for i in 0..count {
                            let set = |mask: &[u8]| {
                                mask.get(i / 8).is_some_and(|x| x & (1 << (i % 8)) != 0)
                            };
                            let value = if set(present) {
                                iter.next().map(Vec::as_slice)
                            } else if set(empty) {
                                Some(&DARK[..])
                            } else {
                                None
                            };
                            if let Some(slot) = expected.get_mut((first + i as i32) as usize) {
                                if ch == 0 {
                                    slot.0 = value;
                                } else {
                                    slot.1 = value;
                                }
                            }
                        }
                    }
                    assert_eq!(decoded, expected);
                }
            }
        }
    }
}
