use crate::{
    self as horizon_client, Key, SectionMask, black_box,
    fast_hash::{FxHashMap, FxHashSet},
    measure,
};

struct Layout(usize);
impl Layout {
    fn sections(&self) -> usize {
        self.0
    }
}
struct Renderer {
    layout: Layout,
    detail_columns: FxHashMap<Key, SectionMask>,
}
#[derive(Default)]
struct Coverage {
    full: FxHashSet<Key>,
}
type View = (u64, Key, i32);
include!("covered.rs");

pub(super) fn check() {
    let mut cases = 0;
    for height in [24, 64, 215, 254] {
        let mut renderer = Renderer {
            layout: Layout(height),
            detail_columns: FxHashMap::default(),
        };
        for radius in [1, 8, 32, 64] {
            let full = renderer.complete_column();
            for x in -radius..=radius {
                for z in -radius..=radius {
                    renderer.detail_columns.insert((x, z), full);
                }
            }
            let mut lod = Coverage::default();
            for (step, center, range) in [
                (0, (0, 0), radius),
                (1, (1, 0), radius),
                (2, (-2, 3), radius / 2),
                (3, (90, -140), radius),
            ] {
                let at = (step, center, range);
                if step == 2 {
                    for (&(x, z), mask) in &mut renderer.detail_columns {
                        if (x + z) % 3 == 0 {
                            mask.remove(height - 1);
                        }
                    }
                }
                let expected = stock(&renderer, &lod, at);
                assert_eq!(pulse(&renderer, &lod, at), expected);
                cases += 1;
                if step == 1 && height == 215 && radius > 1 {
                    measure(
                        &format!("LOD coverage r={radius}"),
                        (3200 / radius) as usize,
                        |fast| {
                            let f = if fast { pulse } else { stock };
                            black_box(f(black_box(&renderer), black_box(&lod), at));
                        },
                    );
                }
                lod.full = expected;
            }
        }
    }
    println!("Verified {cases} LOD coverage sets across moves, shrinks, gaps and teleports");
}
