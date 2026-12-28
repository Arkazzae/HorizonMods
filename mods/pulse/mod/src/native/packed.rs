// Adapted from Horizon a397cae, light.rs and remote_chunks.rs, LGPL-3.0-or-later.
use super::{Arc, Chunk, FullLight, Light, NibbleRows, uniform_nibble_layer};
use pulse::columns::Layers;

enum Channel {
    Flat(u8),
    Rows(NibbleRows),
}

// The wire format is already the input to NibbleRows. Preserve the opposite
// light channel when the server only replaced one of the two.
fn channel(old: &Light, sky: bool, data: Option<&[u8]>) -> Channel {
    use Channel::{Flat, Rows};
    if let Some(layer) = data {
        return match uniform_nibble_layer(layer) {
            Some(v) => Flat(v),
            None => Rows(NibbleRows::from_layer(
                layer.try_into().expect("checked layer"),
            )),
        };
    }
    match (old, sky) {
        (Light::Uniform(v), _) => Flat(if sky { v >> 4 } else { v & 15 }),
        (Light::Sky(_, b), false) | (Light::Block(_, b), true) => Flat(*b),
        (Light::Sky(rows, _), true) | (Light::Block(rows, _), false) => Rows(rows.clone()),
        (Light::Full(pair), true) => Rows(pair.sky.clone()),
        (Light::Full(pair), false) => Rows(pair.block.clone()),
    }
}

pub(super) fn apply(
    chunk: &mut Chunk,
    layers: &[Layers<'_>],
    skylight: bool,
) -> Option<Vec<usize>> {
    use Channel::{Flat, Rows};
    // Validate before the first write. A fallback must see the original chunk.
    if layers.len() > chunk.sections.len()
        || layers.iter().any(|(s, b)| {
            (skylight && s.is_some_and(|x| x.len() != 2048)) || b.is_some_and(|x| x.len() != 2048)
        })
    {
        return None;
    }
    let mut changed = Vec::new();
    for (i, &(sky, block)) in layers.iter().enumerate() {
        let sky = sky.filter(|_| skylight);
        if sky.is_none() && block.is_none() {
            continue;
        }
        let old = &chunk.sections[i].light;
        let next = match (channel(old, true, sky), channel(old, false, block)) {
            (Flat(s), Flat(b)) => Light::Uniform(s << 4 | b),
            (Rows(rows), Flat(b)) => Light::Sky(rows, b),
            (Flat(s), Rows(rows)) => Light::Block(rows, s),
            (Rows(sky), Rows(block)) => Light::Full(Box::new(FullLight { sky, block })),
        };
        // A newly varying second channel cannot equal the old constant.
        // In this case same_as would expand both sections to compare them.
        let gained_channel = !matches!(old, Light::Full(_)) && matches!(next, Light::Full(_));
        if !gained_channel && old.same_as(&next) {
            continue;
        }
        let section = Arc::make_mut(&mut chunk.sections[i]);
        section.light = next;
        section.compact();
        changed.push(i);
    }
    Some(changed)
}
