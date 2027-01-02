use super::*;

fn ripe(name: &str, age: Option<&str>) -> bool {
    match name {
        "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" => age == Some("7"),
        "minecraft:beetroots" | "minecraft:nether_wart" => age == Some("3"),
        // The crops of Food & Festivities. Tomatoes and strawberries bear again, so a hoe leaves them alone.
        "foodandfestivities:pineapple"
        | "foodandfestivities:sunflower_seeds"
        | "foodandfestivities:corn"
        | "foodandfestivities:cabbage"
        | "foodandfestivities:rice" => age == Some("3"),
        _ => false,
    }
}

/// The upper half of a tall crop of Food & Festivities. It opens when the crop is ripe.
fn ear(name: &str, bloom: Option<&str>) -> bool {
    bloom == Some("open")
        && matches!(
            name,
            "foodandfestivities:corn_top"
                | "foodandfestivities:rice_top"
                | "foodandfestivities:sunflower_head"
        )
}

fn field([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    (-2..=2).flat_map(move |dx| {
        (-2..=2).filter_map(move |dz| (dx != 0 || dz != 0).then_some([x + dx, y, z + dz]))
    })
}

pub(super) fn mature(h: &dyn Host, state: BlockState) -> bool {
    let meta = h.block_states();
    ripe(
        meta.name(state.block()).unwrap_or(""),
        state.property(&meta, "age").ok().flatten(),
    )
}

/// Where the foot of a ripe crop stood that somebody broke by either half.
pub(super) fn foot(h: &dyn Host, state: BlockState, [x, y, z]: Pos) -> Option<Pos> {
    let meta = h.block_states();
    let bloom = state.property(&meta, "bloom").ok().flatten();
    if ear(meta.name(state.block()).unwrap_or(""), bloom) {
        Some([x, y - 1, z])
    } else {
        mature(h, state).then_some([x, y, z])
    }
}

pub(super) fn harvest(h: &mut dyn ServerHost, player: PlayerRef, job: &Cut) {
    for pos in field(job.origin) {
        if let Some(state) = job.level.block_state(h, pos)
            && mature(h, state)
            && !job.mine(h, player, pos)
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn only_ripe_crops_on_the_same_plane_in_the_five_by_five_patch() {
        let patch = field([1, 60, 2]).collect::<HashSet<_>>();
        assert_eq!(patch.len(), 24);
        assert!(patch.contains(&[-1, 60, 4]));
        assert!(!patch.contains(&[1, 60, 2]));
        assert!(!patch.contains(&[1, 61, 3]));
        assert!(!patch.contains(&[4, 60, 2]));
        for crop in ["wheat", "carrots", "potatoes"] {
            let id = format!("minecraft:{crop}");
            assert!(ripe(&id, Some("7")));
            assert!(!ripe(&id, Some("6")));
        }
        for id in [
            "minecraft:beetroots",
            "minecraft:nether_wart",
            "foodandfestivities:pineapple",
            "foodandfestivities:sunflower_seeds",
            "foodandfestivities:corn",
            "foodandfestivities:cabbage",
            "foodandfestivities:rice",
        ] {
            assert!(ripe(id, Some("3")));
            assert!(!ripe(id, Some("2")));
        }
        assert!(!ripe("minecraft:melon_stem", Some("7")));
        for bears_again in ["tomato", "strawberry"] {
            assert!(!ripe(&format!("foodandfestivities:{bears_again}"), Some("3")));
        }
    }

    #[test]
    fn the_upper_half_of_a_ripe_crop_starts_the_harvest_too() {
        for top in ["corn_top", "rice_top", "sunflower_head"] {
            let id = format!("foodandfestivities:{top}");
            assert!(ear(&id, Some("open")));
            assert!(!ear(&id, Some("bud")));
            assert!(!ear(&id, None));
        }
        assert!(!ear("foodandfestivities:tomato_top", Some("open")));
    }
}
