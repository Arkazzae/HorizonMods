// Build the height fields from the same resident tiles the player sees, and the shade their blocks cast.
// Amortise extraction, then publish a whole field in a single frame.
use super::Game;
use horizon_client::{
    gfx::{native_pack::NativePack, native_post::kept::Held},
    lod::{Lod, TileKey},
};
use horizon_world::environment_attributes::Value;
use horizon_world::worldgen::terrain::TerrainBlockStates;
use horizon_world::{heightmap::HeightmapType, registry::BlockStateId};
use skyreach::relief::{
    GRID, HALF, Light, MAX_LEVEL, Relief, SHADE, SHADES, Shade, WIDE_HALF, WORDS,
};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Sweep {
    started: Instant,
    center: (i32, i32),
    keys: Vec<TileKey>,
    map: Relief,
    // What the fine grid already holds of a wide one.
    inner: Option<Rc<Relief>>,
}

impl Sweep {
    fn new(lod: &Lod, center: (i32, i32), inner: Option<Rc<Relief>>) -> Self {
        let (half, top) = match inner {
            Some(_) => (WIDE_HALF, u8::MAX),
            None => (HALF, MAX_LEVEL),
        };
        // Near columns cut a hole in the active far tiles. Keep those
        // trees in the shadow field, including during the handoff.
        let near = lod.covered.iter().map(|&(x, z)| TileKey { x, z, level: 0 });
        let keys = lod.active.iter().copied().chain(near).filter(|key| {
            let [x, _, z] = key.origin();
            key.level <= top
                && x < center.0 * 16 + half
                && z < center.1 * 16 + half
                && x + key.size() > center.0 * 16 - half
                && z + key.size() > center.1 * 16 - half
                && !inner
                    .as_ref()
                    .is_some_and(|fine| key.level <= MAX_LEVEL && fine.holds(x, z, key.size()))
        });
        let mut keys: Vec<_> = keys.collect();
        keys.sort_unstable_by_key(|key| (key.level, key.z, key.x));
        keys.dedup();
        Self {
            started: Instant::now(),
            center,
            keys,
            map: match inner {
                Some(_) => Relief::wide(center),
                None => Relief::fine(center),
            },
            inner,
        }
    }

    // Start again after the camera has left the middle, or when the field has grown old.
    fn stale(&self, center: (i32, i32), reach: i32, age: Duration) -> bool {
        let (x, z) = (self.center.0 - center.0, self.center.1 - center.1);
        x.abs().max(z.abs()) * 16 > reach || (self.keys.is_empty() && self.started.elapsed() >= age)
    }

    // Returns true once, when the last tile is in.
    fn step(&mut self, game: &Game<'_>, lod: &Lod, tiles: usize) -> bool {
        if self.keys.is_empty() {
            return false;
        }
        for _ in 0..tiles {
            let Some(key) = self.keys.pop() else { break };
            let [x, _, z] = key.origin();
            if key.level == 0
                && let Some(chunk) = game.world.chunks.get(&(key.x, key.z))
            {
                // Use the same cached heightmap as rain. The fine LOD
                // stand-in underneath a resident chunk can be empty.
                let properties = &game.pack.assets.properties;
                self.map.add(
                    x,
                    z,
                    0,
                    (0..256).map(|i| {
                        let top = chunk.motion_blocking(i & 15, i >> 4, |state| {
                            HeightmapType::MotionBlocking
                                .is_opaque(properties.heightmap_state(BlockStateId(state)))
                        });
                        (top > chunk.min_y()).then_some(top as i16)
                    }),
                );
            } else if let Some(spans) = lod.tile_top_spans(key) {
                self.map
                    .add(x, z, key.level, spans.map(|span| span.map(|s| s.max)));
            }
        }
        self.keys.is_empty()
    }
}

// The last whole field with its shade.
struct Field {
    map: Rc<Relief>,
    shade: Shade,
}

#[derive(Default)]
struct Fields {
    fine: Option<Field>,
    wide: Option<Field>,
    fine_sweep: Option<Sweep>,
    wide_sweep: Option<Sweep>,
}

impl Fields {
    fn shade(&mut self, game: &Game<'_>, map: Rc<Relief>, wide: bool, light: Light) {
        let beyond = self.wide.as_ref().filter(|_| !wide);
        let shade = map.shade(light, beyond.map(|field| (&*field.map, &field.shade)));
        let grid = usize::from(wide);
        let mut words = map.words.clone();
        words[3] = light.bits();
        upload(game, grid * GRID, &words);
        upload(game, SHADE + grid * SHADES, &shade.words);
        let field = Some(Field { map, shade });
        if wide {
            self.wide = field;
        } else {
            self.fine = field;
        }
    }
}

thread_local! {
    static FIELDS: RefCell<Option<Fields>> = const { RefCell::new(None) };
}

pub fn clear(game: &Game<'_>) {
    // The pack can outlive a LOD toggle or a world change. Clear the
    // headers immediately so the previous heights can no longer cast.
    if FIELDS.with_borrow_mut(|fields| fields.take().is_some()) {
        upload(game, 0, &[0i32; 4]);
        upload(game, GRID, &[0i32; 4]);
    }
}

pub fn update(game: &Game<'_>) {
    let (Some(renderer), Some(lod)) = (&game.renderer, &game.lod) else {
        return;
    };
    if game.dim.id() != "minecraft:overworld" || renderer.native_pack_name() != Some("Skyreach") {
        return;
    }
    let center = game.streaming.center;
    let light = light(game);
    FIELDS.with_borrow_mut(|slot| {
        let fields = slot.get_or_insert_default();
        if fields
            .fine_sweep
            .as_ref()
            .is_none_or(|s| s.stale(center, 64, Duration::from_millis(450)))
        {
            fields.fine_sweep = Some(Sweep::new(lod, center, None));
        }
        // At most 32768 cells from already sampled tiles per frame.
        if let Some(sweep) = &mut fields.fine_sweep
            && sweep.step(game, lod, 128)
        {
            let map = std::mem::replace(&mut sweep.map, Relief::fine(center));
            fields.shade(game, Rc::new(map), false, light);
            return;
        }
        // The land further away changes slowly and holds many more tiles.
        if let Some(fine) = &fields.fine
            && fields
                .wide_sweep
                .as_ref()
                .is_none_or(|s| s.stale(center, 512, Duration::from_secs(3)))
        {
            let inner = fine.map.clone();
            fields.wide_sweep = Some(Sweep::new(lod, center, Some(inner)));
        }
        if let Some(sweep) = &mut fields.wide_sweep
            && sweep.step(game, lod, 48)
        {
            let mut map = std::mem::replace(&mut sweep.map, Relief::wide(center));
            if let Some(inner) = sweep.inner.take() {
                map.cover(&inner);
            }
            fields.shade(game, Rc::new(map), true, light);
            return;
        }
        // The shader corrects the shade for a light that moves on a little. After a jump of the clock, and where the
        // moon takes over from the sun, cast it again at once.
        for wide in [true, false] {
            let field = if wide { &fields.wide } else { &fields.fine };
            if let Some(field) = field
                && light.moved(field.shade.light) > 1.5
            {
                let map = field.map.clone();
                fields.shade(game, map, wide, light);
                return;
            }
        }
    });
}

fn light(game: &Game<'_>) -> Light {
    let viewed = game.view_day_time();
    let clock = |name: &str| {
        if name == game.active_clock() {
            viewed
        } else {
            game.named_clock_time(name)
        }
    };
    let angle =
        game.res
            .core
            .environment
            .value_at("visual/sun_angle", &clock, (0.0, 0.0), None, None);
    Light::of_sun(match angle {
        Some(Value::Float(angle)) => angle,
        _ => 0.0,
    })
}

fn upload<T: bytemuck::NoUninit>(game: &Game<'_>, word: usize, words: &[T]) {
    let Some(renderer) = &game.renderer else {
        return;
    };
    let Some(pipeline) = renderer.external.as_deref() else {
        return;
    };
    let Some(pack) = (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>() else {
        return;
    };
    let Some(store) = &pack.post.kept else { return };
    let Some(index) = store
        .kept
        .resources
        .iter()
        .position(|resource| resource.name == "far_relief")
    else {
        return;
    };
    if let Some(Held::Buffer(buffer, _)) = store.held.get(index)
        && buffer.size() == (WORDS * 4) as u64
    {
        renderer
            .queue
            .write_buffer(buffer, word as u64 * 4, bytemuck::cast_slice(words));
    }
}
