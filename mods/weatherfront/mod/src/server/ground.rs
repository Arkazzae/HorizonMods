use super::layers::{self, Layer, Snow};
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, BiomePrecipitation, BlockState,
    BlockUpdateFlags, Compound, GameRuleValue, Heightmap, Holder, LevelRef, LightLayer, PlayerRef,
    ServerHost, Tag,
};
use std::collections::BTreeSet;

static COVER: AttachmentType<Snow> = AttachmentType {
    namespace: super::ID,
    name: "accumulation",
    default: || [None; 256],
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |snow| {
            Ok(Compound::from([(
                "layers".into(),
                Tag::ByteArray(layers::encode(snow)),
            )]))
        },
        decode: |data| match data.get(&"layers".into()) {
            Some(Tag::ByteArray(bytes)) => layers::decode(bytes).ok_or(AttachmentError::Decode),
            _ => Err(AttachmentError::Decode),
        },
    }),
};

fn store(host: &mut dyn ServerHost, holder: Holder, snow: Snow) {
    if snow.iter().any(Option::is_some) {
        let _ = COVER.set(host, holder, snow);
    } else {
        let _ = COVER.remove(host, holder);
    }
}

// A player placing a new layer takes ownership of that pile, including after a dig.
pub fn placed(host: &mut dyn ServerHost, level: LevelRef, [x, y, z]: [i32; 3]) {
    if level.dimension().id(host).as_deref() != Some(super::OVERWORLD) {
        return;
    }
    let holder = Holder::Chunk([x >> 4, z >> 4]);
    let Ok(Some(mut snow)) = COVER.get_existing(host, holder) else {
        return;
    };
    let cell = &mut snow[((x & 15) + (z & 15) * 16) as usize];
    if cell.is_some_and(|layer| i32::from(layer.y) == y) {
        *cell = None;
        store(host, holder, snow);
    }
}

struct Ground {
    level: LevelRef,
    // Index zero is air, followed by vanilla snow states in ascending order.
    states: [BlockState; 4],
    limit: u8,
}

impl Ground {
    fn update(&self, host: &mut dyn ServerHost, [x, top, z]: [i32; 3], owned: &mut Option<Layer>) {
        let level = self.level;
        let y = owned.map_or(top, |layer| i32::from(layer.y));
        let pos = [x, y, z];
        let Some(state) = level.block_state(host, pos) else {
            return;
        };
        let count = owned.map_or(0, |layer| layer.count);
        // Existing snow belongs to the world. Stop tracking any pile a player changed.
        if self.states[count as usize] != state {
            *owned = None;
            return;
        }
        let exposed = top == y + i32::from(count > 0);
        let snowing = self.limit > 0
            && exposed
            && matches!(
                level.precipitation_at(host, pos),
                Some(BiomePrecipitation::Snow)
            );
        if !snowing && count == 0 {
            return;
        }
        let Some(light) = level.brightness(host, LightLayer::Block, pos) else {
            return;
        };
        let mut next = layers::next(count, self.limit, snowing, light);
        if next == count {
            return;
        }
        if next > count {
            let below = [x, y - 1, z];
            if !level
                .can_survive(host, pos, self.states[1])
                .unwrap_or(false)
            {
                return;
            }
            let Some(name) = level
                .block_state(host, below)
                .and_then(|b| host.block_state_string(b))
            else {
                return;
            };
            let id = name.split('[').next().unwrap_or_default();
            if id.contains("glass")
                || id.ends_with("_ice")
                || matches!(id, "minecraft:ice" | "minecraft:snow")
            {
                return;
            }
            // Multiple layers kill living turf on its random tick.
            if matches!(id, "minecraft:grass_block" | "minecraft:mycelium") && next > 1 {
                return;
            }
            if next > 2
                && [[1, 0], [-1, 0], [0, 1], [0, -1]]
                    .into_iter()
                    .any(|[dx, dz]| {
                        level
                            .block_state(host, [x + dx, y, z + dz])
                            .and_then(|b| host.block_state_string(b))
                            .is_some_and(|s| s.contains("_door[") || s.contains("_fence_gate["))
                    })
            {
                next = 2;
            }
            if next == count {
                return;
            }
        }
        let Ok(y) = i16::try_from(y) else {
            return;
        };
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
        if level.set_block(host, pos, self.states[next as usize], flags) == Ok(true) {
            *owned = (next != 0).then_some(Layer { y, count: next });
        }
    }

    fn chunk(&self, host: &mut dyn ServerHost, chunk: [i32; 2], tick: i64) {
        let holder = Holder::Chunk(chunk);
        let Ok(old) = COVER.get_existing(host, holder) else {
            return;
        };
        if self.limit == 0 && old.is_none() {
            return;
        }
        let indices = layers::columns(chunk, tick).map(usize::from);
        let columns = indices.map(|i| {
            (
                chunk[0] * 16 + (i as i32 & 15),
                chunk[1] * 16 + (i as i32 >> 4),
            )
        });
        let Ok(heights) = host.surface_heights(super::OVERWORLD, &columns, Heightmap::WorldSurface)
        else {
            return;
        };
        let mut snow = old.unwrap_or([None; 256]);
        for ((i, (x, z)), top) in indices.into_iter().zip(columns).zip(heights) {
            if self.limit == 0 && snow[i].is_none() {
                continue;
            }
            if let Some(y) = top {
                self.update(host, [x, y, z], &mut snow[i]);
            }
        }
        if old
            .as_ref()
            .map_or_else(|| snow.iter().any(Option::is_some), |prev| prev != &snow)
        {
            store(host, holder, snow);
        }
    }
}

pub fn tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    players: &[PlayerRef],
    tick: i64,
    enabled: bool,
) {
    let chunks: BTreeSet<_> = players
        .iter()
        .filter(|p| p.is_spectator(host) == Some(false))
        .filter_map(|p| {
            let [x, _, z] = p.entity().position(host)?;
            Some(layers::chunk([x, z].map(|n| (n.floor() as i32) >> 4), tick))
        })
        .collect();
    if chunks.is_empty() {
        return;
    }
    let limit = if enabled && level.weather(host).is_some_and(|(rain, _)| rain > 0.5) {
        match level.game_rule(host, "minecraft:max_snow_accumulation_height") {
            Ok(Some(GameRuleValue::Int(n))) => n.clamp(0, 3) as u8,
            _ => 0,
        }
    } else {
        0
    };
    let [Some(air), Some(one), Some(two), Some(three)] = [
        "minecraft:air",
        "minecraft:snow[layers=1]",
        "minecraft:snow[layers=2]",
        "minecraft:snow[layers=3]",
    ]
    .map(|id| host.block_state_id(id)) else {
        return;
    };
    let ground = Ground {
        level,
        states: [air, one, two, three],
        limit,
    };
    for chunk in chunks {
        ground.chunk(host, chunk, tick);
    }
}
