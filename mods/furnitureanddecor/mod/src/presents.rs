//! Only decorate newly generated Overworld chunks. No player proximity scans,
//! persistent coordinate lists or edits to an existing container.
use mod_api::*;

pub const PAPERS: [&str; 6] = ["cranberry", "fir", "frost", "vanilla", "plum", "ginger"];
const OVERWORLD: &str = "minecraft:overworld";
type Pos = [i32; 3];

fn roll(seed: i64, pos: Pos) -> u64 {
    let mut n = seed as u64;
    for v in pos {
        n = (n ^ (v as u32 as u64)).wrapping_add(0x9e3779b97f4a7c15);
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        n ^= n >> 31;
    }
    n
}

fn suitable(base: &str, village: bool) -> bool {
    if village {
        matches!(
            base,
            "minecraft:grass_block"
                | "minecraft:sand"
                | "minecraft:snow_block"
                | "minecraft:podzol"
                | "minecraft:terracotta"
        )
    } else {
        matches!(
            base,
            "minecraft:stone"
                | "minecraft:deepslate"
                | "minecraft:tuff"
                | "minecraft:dripstone_block"
                | "minecraft:andesite"
                | "minecraft:gravel"
        )
    }
}

fn site(h: &dyn ServerHost, l: LevelRef, [cx, cz]: [i32; 2], n: u64) -> Option<Pos> {
    // One in 64 chunks gets a village check, another one in 64 a cave check.
    if n & 31 != 0 {
        return None;
    }
    let heights = l
        .chunk_ref(h, [cx, cz])?
        .heightmap(h, Heightmap::WorldSurface)?;
    let air = h.block_key("minecraft:air")?;
    let cave = h.block_key("minecraft:cave_air")?;
    let empty = |p| matches!(l.block(h,p),Some(b) if b==air || b==cave);
    let village = n & 63 == 0;
    let attempts = if village { 5 } else { 2 };
    for i in 0..attempts {
        let col = ((n >> 8) as usize + 53 * i) & 255;
        let x = cx * 16 + (col % 16) as i32;
        let z = cz * 16 + (col / 16) as i32;
        let top = i32::from(*heights.get(col)?);
        let ground = |y| {
            l.block(h, [x, y - 1, z])
                .map(|b| b.id(h).to_string())
                .unwrap_or_default()
        };
        let p = [x, top, z];
        if village
            && suitable(&ground(top), true)
            && l.structures_at(h, p).is_some_and(|s| {
                s.iter().any(|a| {
                    a.structure.starts_with("minecraft:village_") && (a.in_box || a.in_piece)
                })
            })
            && empty(p)
            && empty([x, top + 1, z])
        {
            return Some(p);
        }
        if village {
            continue;
        }
        // Lighting may be unavailable on first load. Require a solid cave roof.
        let high = (top - 8).min(48);
        for y in (-52..=high).rev() {
            let p = [x, y, z];
            if empty(p)
                && !empty([x, y - 1, z])
                && suitable(&ground(y), false)
                && empty([x, y + 1, z])
                && (y + 2..=y + 7).any(|above| suitable(&ground(above + 1), false))
            {
                return Some(p);
            }
        }
    }
    None
}

pub fn generate(h: &mut dyn ServerHost, e: &ChunkLoadEvent<'_>) {
    if !e.new || e.dimension != OVERWORLD {
        return;
    }
    let Some(l) = h.level(OVERWORLD) else { return };
    let [x, z] = e.chunk;
    let Some(seed) = l.seed(h) else { return };
    let n = roll(seed, [x, 73, z]);
    let Some(pos) = site(h, l, e.chunk, n) else {
        return;
    };
    let paper = PAPERS[((n >> 24) % 6) as usize];
    let Some(state) = h.block_state_id(&format!("furnitureanddecor:gift_{paper}[wild=true]")) else {
        return;
    };
    let _ = l.set_block(
        h,
        pos,
        state,
        BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
    );
}

fn trap(seed: i64, pos: Pos) -> bool {
    roll(seed, pos) & 7 == 0
}

// Called only after committing the once-only opened state. If the companion
// cannot spawn, keep the same reward path as a normal present.
pub fn awaken(
    h: &mut dyn ServerHost,
    l: LevelRef,
    [x, y, z]: Pos,
    paper: &str,
    opener: EntityRef,
) -> bool {
    let pos = [x, y, z];
    if !h.is_loaded("friendsandfoes")
        || l.difficulty(h) == Some("peaceful")
        || l.game_rule(h, "minecraft:spawn_mobs") == Ok(Some(GameRuleValue::Bool(false)))
        || !l.seed(h).is_some_and(|s| trap(s, pos))
        || l.dimension()
            .id(h)
            .is_none_or(|id| id.to_string() != OVERWORLD)
        || !l
            .collision_boxes(
                h,
                [
                    x as f64,
                    y as f64 + 1.,
                    z as f64,
                    x as f64 + 1.,
                    y as f64 + 1.4,
                    z as f64 + 1.,
                ],
            )
            .is_some_and(|b| b.is_empty())
    {
        return false;
    }
    let Some(air) = h.block_state_id("minecraft:air") else {
        return false;
    };
    let update = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    if l.set_block(h, pos, air, update) != Ok(true) {
        return false;
    }
    let at = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
    let to = opener.position(h).unwrap_or(at);
    let yaw = (at[0] - to[0]).atan2(to[2] - at[2]).to_degrees() as f32;
    let data = Compound::from([
        (
            "Rotation".into(),
            Tag::List(vec![Tag::Float(yaw.to_bits()), Tag::Float(0)]),
        ),
        ("NoAI".into(), Tag::Byte(1)),
        (
            "Tags".into(),
            Tag::List(vec![
                Tag::String("furnitureanddecor.unwrap".into()),
                Tag::String(format!("furnitureanddecor.paper.{paper}").as_str().into()),
            ]),
        ),
    ]);
    h.summon(OVERWORLD, "friendsandfoes:biting_present", at, data)
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn treasure_never_uses_storage_paths_or_farmland_as_support() {
        for b in [
            "chest",
            "barrel",
            "dirt_path",
            "farmland",
            "oak_planks",
            "water",
        ] {
            for village in [true, false] {
                assert!(!suitable(&format!("minecraft:{b}"), village));
            }
        }
        assert!(suitable("minecraft:deepslate", false));
        assert!(suitable("minecraft:grass_block", true));
    }
    #[test]
    fn traps_are_rare_and_stable_across_loads() {
        let count = (-4096..4096).filter(|&x| trap(76, [x, -32, 45])).count();
        assert!((850..1200).contains(&count));
        assert_ne!(roll(76, [-1, 0, 2]), roll(77, [-1, 0, 2]));
    }
}
