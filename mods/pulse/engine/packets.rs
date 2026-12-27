// Compare identical shared columns. Keep the SDK's real Light storage, merge
// code and section copy-on-write. Omit block palettes and world bookkeeping.
use super::{black_box, columns::Layers, light_rows::NibbleRows, measure, rendering};
use std::sync::Arc;
include!("packet_sdk.rs");

#[derive(Clone)]
struct Section {
    light: Light,
}
impl Section {
    fn compact(&mut self) {} // from_slice already returns canonical light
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
    }
    let changes = update_light_layers(Arc::make_mut(&mut chunk), &layers, sky);
    (chunk, changes)
}

pub fn check() {
    let mut cases = 0;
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
                }
            }
        }
    }
    println!("Verified {cases} shared-column light packets and changed section lists");
}
