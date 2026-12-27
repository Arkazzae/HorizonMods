use mod_api::{
    BlockKey, BlockState, ChunkAccess, ChunkBiomes, ChunkGenerator, DimensionSettings, Registrar,
    Tag,
};
use std::borrow::Cow;
use std::collections::HashMap;

mod valley;
pub(crate) use valley::{road, road_point};
#[rustfmt::skip]
mod sack;

pub const DIM: &str = "heknockstwice:krampus_realm";
const PREFIX: &str = "heknockstwice:solitude/";
pub fn personal(who: u128) -> String {
    format!("{PREFIX}{who:032x}")
}
pub fn owner(id: &str) -> Option<u128> {
    let key = id.strip_prefix(PREFIX)?;
    if key.len() != 32 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(key, 16).ok()
}
pub fn is_realm(id: &str) -> bool {
    id == DIM || owner(id).is_some()
}
const BAG: &str = "heknockstwice:krampus_sack";
// Keep the flooded road clear of the former village when migrating saves.
pub(crate) const VALLEY: [i32; 3] = [8192, 976, 9216];
const SACK: [i32; 3] = [9216, 976, 8192];

pub fn mark(id: &str) -> [f64; 3] {
    for (origin, marks) in [(SACK, sack::MARKS), (VALLEY, valley::MARKS)] {
        if let Some((_, p)) = marks.iter().find(|(k, _)| *k == id) {
            let [x, y, z] = [0, 1, 2].map(|i| (origin[i] + p[i]) as f64);
            return [x + 0.5, y, z + 0.5];
        }
    }
    panic!("unknown destination {id}")
}

struct Named {
    block: BlockKey,
    properties: Vec<(&'static str, &'static str)>,
    entity: Option<&'static str>,
}

type Cell = ([i32; 3], usize);
#[derive(Default)]
struct Map {
    palette: Vec<Named>,
    chunks: HashMap<(i32, i32), Vec<Cell>>,
}

fn unpack(size: [i32; 3], runs: &[u8], mut place: impl FnMut([i32; 3], usize)) {
    let [width, height, depth] = size;
    let mut i = 0;
    for run in runs.chunks_exact(2) {
        let n = i32::from(run[0]);
        if run[1] != 0 {
            for j in i..i + n {
                place(
                    [j % width, j / width / depth, j / width % depth],
                    usize::from(run[1]),
                );
            }
        }
        i += n;
    }
    assert_eq!(i, width * height * depth);
}

impl ChunkGenerator for Map {
    fn create_biomes(&self, chunk: &mut dyn ChunkBiomes) {
        chunk.fill_biomes_from_noise(&mut |p| {
            Cow::Borrowed(if p[0] * 4 > 8704 { BAG } else { DIM })
        });
    }
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let pos = chunk.pos();
        let Some(cells) = self.chunks.get(&(pos.x, pos.z)) else {
            return;
        };
        let mut ready: Vec<Option<BlockState>> = vec![None; self.palette.len()];
        for &(at, i) in cells {
            let item = &self.palette[i];
            let state =
                *ready[i].get_or_insert_with(|| chunk.state_with(item.block, &item.properties));
            chunk.set_block(at, state);
            if let Some(id) = item.entity {
                let [x, y, z] = at.map(Tag::Int);
                let data = [("id", Tag::String(id.into())), ("x", x), ("y", y), ("z", z)];
                chunk.set_block_entity_nbt(data.map(|(key, value)| (key.into(), value)).into());
            }
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let mut map = Map::default();
    for (origin, states) in [(SACK, sack::STATES), (VALLEY, valley::STATES)] {
        let offset = map.palette.len();
        for &state in states {
            let (id, props) = state.split_once('[').unwrap_or((state, ""));
            let properties = props
                .trim_end_matches(']')
                .split(',')
                .filter_map(|p| p.split_once('='))
                .collect();
            let entity = matches!(
                id,
                "minecraft:chest" | "minecraft:campfire" | "minecraft:barrel" | "minecraft:bell"
            )
            .then_some(id);
            map.palette.push(Named {
                block: r.block_key(id),
                properties,
                entity,
            });
        }
        let mut place = |p: [i32; 3], i: usize| {
            let at = [0, 1, 2].map(|n| origin[n] + p[n]);
            map.chunks
                .entry((at[0] >> 4, at[2] >> 4))
                .or_default()
                .push((at, offset + i));
        };
        if origin == SACK {
            unpack(sack::SIZE, sack::RUNS, |p, i| {
                place([0, 1, 2].map(|n| sack::MIN[n] + p[n]), i)
            });
        } else {
            valley::generate(place);
        }
    }
    r.register_chunk_generator("krampus_realm", map);
    r.register_dimension(
        "krampus_realm",
        DimensionSettings {
            min_y: 896,
            height: 192,
            logical_height: 192,
            sea_level: Some(960),
            generator: DIM.into(),
            biome: DIM.into(),
            has_skylight: false,
            has_fixed_time: true,
            ambient_light: 0.105,
            skybox: "none".into(),
            hide_sun: true,
            hide_moon: true,
            hide_sunrise: true,
            cardinal_light: "nether".into(),
            day_cycle: "none".into(),
            sky_color: Some("#0a0608".into()),
            fog_color: Some("#1c0d10".into()),
            bed_can_sleep: "never".into(),
            bed_can_set_spawn: "never".into(),
            can_start_raid: false,
            nether_portal_spawns_piglin: false,
            monster_spawn_light_level: (0, 0),
            monster_spawn_block_light_limit: 0,
            ..Default::default()
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_owner_per_dimension() {
        let ids = [0, 1, 1 << 64, u128::MAX];
        for who in ids {
            let id = personal(who);
            assert_eq!(owner(&id), Some(who));
            for other in ids {
                assert_eq!(id == personal(other), who == other);
            }
            assert!(is_realm(&id));
            assert_eq!(owner(&format!("{id}/extra")), None);
        }
        assert_eq!(owner(DIM), None);
        assert!(!is_realm("minecraft:overworld"));
        assert!(!is_realm("heknockstwice:solitude/12"));
    }
    #[test]
    fn complete_layouts() {
        unpack(sack::SIZE, sack::RUNS, |_, i| {
            assert!(i < sack::STATES.len())
        });
        for room in 0..3 {
            assert!(mark(&format!("in_{room}"))[0] > 8704.);
            for n in 0..3 {
                assert!(mark(&format!("way_{room}_{n}"))[0] > 8704.);
            }
        }
        for id in ["arrival", "way_home"] {
            assert!(mark(id)[0] < 8704.);
        }
    }
}
