// Compare identical shared columns. Keep the SDK's real Light storage, merge
// code and section copy-on-write. Omit block palettes and world bookkeeping.
use super::uniform_light as uniform_nibble_layer;
use super::{black_box, columns::Layers, light_rows::NibbleRows, measure, rendering};
use std::sync::Arc;
mod pulse_packed;
include!("packet_sdk.rs");

#[derive(Clone)]
struct Section {
    light: Light,
}
impl Section {
    fn compact(&mut self) {
        if let Light::Full(pair) = &self.light
            && (pair.sky.uniform().is_some() || pair.block.uniform().is_some())
        {
            self.light = Light::from_slice(&self.light.to_array());
        }
    }
}

#[derive(Clone)]
pub struct Chunk {
    sections: Vec<Arc<Section>>,
}

fn replay(
    source: &Arc<Chunk>,
    packet: &[Layers<'_>],
    sky: bool,
    optimized: bool,
) -> (Arc<Chunk>, Vec<usize>) {
    let mut chunk = source.clone();
    let mut layers = packet.to_vec();
    if optimized {
        let mut masks = [0; 256];
        let (end, exact) =
            rendering::filter_light(&mut layers, sky, &mut masks, |i, channel, out| {
                let light = &chunk.sections[i].light;
                if let Light::Uniform(v) = light {
                    return Some(if channel { v >> 4 } else { v & 15 });
                }
                light.write_layer(channel, out);
                None
            });
        if end == 0 {
            return (chunk, vec![]);
        }
        if exact {
            black_box(&masks);
        }
        layers.truncate(end);
        if !exact
            && let Some(changes) = pulse_packed::apply(Arc::make_mut(&mut chunk), &layers, sky)
        {
            return (chunk, changes);
        }
    }
    let changes = update_light_layers(Arc::make_mut(&mut chunk), &layers, sky);
    (chunk, changes)
}

fn mixed_packets() -> usize {
    let variable: [u8; 2048] = std::array::from_fn(|i| (i ^ (i >> 7)) as u8);
    let channels = [
        None,
        Some(&[0; 2048][..]),
        Some(&[0x99; 2048][..]),
        Some(&variable[..]),
    ];
    let source = Chunk {
        sections: (0..24)
            .map(|i| {
                let mask = [0, 0x0f, 0xf0, 0xff][i % 4];
                let bytes = std::array::from_fn(|j| 0x37 ^ (j as u8 & mask));
                let light = if i % 5 == 0 {
                    Light::full(&bytes)
                } else {
                    Light::from_slice(&bytes)
                };
                Arc::new(Section { light })
            })
            .collect(),
    };
    let mut count = 0;
    for skylight in [true, false] {
        for sky in channels {
            for block in channels {
                let mut a = source.clone();
                let mut b = source.clone();
                let packet = [(sky, block); 24];
                let expected = update_light_layers(&mut a, &packet, skylight);
                let got = pulse_packed::apply(&mut b, &packet, skylight).unwrap();
                assert_eq!(expected, got);
                for (i, section) in a.sections.iter().enumerate() {
                    assert!(section.light.same_as(&b.sections[i].light));
                    assert_eq!(
                        Arc::ptr_eq(&source.sections[i], &b.sections[i]),
                        !got.contains(&i)
                    );
                }
                count += 1;
            }
        }
    }
    // Late validation failures cannot change the first sections before fallback.
    let mut test = source.clone();
    let mut bad = [(None, Some(&variable[..])); 25];
    assert!(pulse_packed::apply(&mut test, &bad, true).is_none());
    bad[23].0 = Some(&variable[..100]);
    assert!(pulse_packed::apply(&mut test, &bad[..24], true).is_none());
    assert!(
        test.sections
            .iter()
            .zip(&source.sections)
            .all(|(a, b)| Arc::ptr_eq(a, b))
    );
    count
}

pub fn check() {
    let mut cases = mixed_packets();
    for height in [24, 215] {
        let mut data = [0u8; 4096];
        for (i, v) in data.iter_mut().enumerate() {
            *v = (i.wrapping_mul(47) ^ (i >> 5)) as u8;
        }
        for kind in [0, 0x0f, 0xf0, 0xff] {
            let input = Light::from_slice(&data.map(|b| b & kind));
            let (mut sky, mut block) = ([0; 2048], [0; 2048]);
            input.write_layer(true, &mut sky);
            input.write_layer(false, &mut block);
            let mut other = block;
            other[2047] ^= 0x10;
            let source = Arc::new(Chunk {
                sections: vec![Arc::new(Section { light: input }); height],
            });
            for has_sky in [true, false] {
                for n in [0, 1, 8, 9, height] {
                    let mut packet = vec![(Some(&sky[..]), Some(&block[..])); height];
                    for (i, slot) in packet.iter_mut().rev().take(n).enumerate() {
                        slot.1 = Some(&other);
                        if !i.is_multiple_of(2) {
                            slot.0 = None;
                        }
                    }
                    let (base, a) = replay(&source, &packet, has_sky, false);
                    let (fast, b) = replay(&source, &packet, has_sky, true);
                    assert_eq!(a, b);
                    assert_eq!(a.len(), n);
                    assert_eq!(Arc::ptr_eq(&fast, &source), n == 0);
                    for (x, y) in base.sections.iter().zip(&fast.sections) {
                        assert!(x.light.same_as(&y.light));
                    }
                    cases += 1;
                    if has_sky && height == 215 && kind == 0 && [0, 1, height].contains(&n) {
                        measure(&format!("light packet {n}/{height}"), 64, |on| {
                            black_box(replay(black_box(&source), black_box(&packet), has_sky, on));
                        });
                    }
                    if has_sky && height == 215 && kind != 0 && n == height {
                        let label = match kind {
                            0xf0 => "sky to dual channel",
                            0x0f => "variable block light",
                            _ => "dual channel update",
                        };
                        measure(label, 16, |on| {
                            black_box(replay(black_box(&source), black_box(&packet), has_sky, on));
                        });
                    }
                }
            }
        }
    }
    println!("Verified {cases} shared-column light packets and changed section lists");
}
