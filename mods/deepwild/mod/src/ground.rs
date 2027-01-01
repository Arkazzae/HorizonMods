//! What a structure finds in the place where it wants to stand.
use mod_api::*;

/// Parts of the names of blocks that somebody built or that belong to another place.
const BUILT: [&str; 29] = [
    "planks",
    "_log",
    "fence",
    "rail",
    "chest",
    "barrel",
    "spawner",
    "brick",
    "cobweb",
    "chain",
    "cut_copper",
    "copper_block",
    "copper_bulb",
    "copper_grate",
    "copper_door",
    "chiseled",
    "polished",
    "vault",
    "sculk",
    "bedrock",
    "amethyst",
    "obsidian",
    "stairs",
    "slab",
    "cobblestone",
    "torch",
    "lantern",
    "bars",
    "glazed",
];

/// What was in the world before the structure.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Old {
    Air,
    Fluid,
    Rock,
    /// Sand and gravel, which would fall into it.
    Heap,
    Plant,
    Built,
}

pub(crate) fn old(context: &dyn PieceContext, state: BlockState) -> Old {
    if context.is_air(state) {
        return Old::Air;
    }
    let metadata = context.metadata();
    let name = metadata.name(state.block()).unwrap_or_default();
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    let wet = matches!(
        name,
        "water" | "lava" | "seagrass" | "tall_seagrass" | "kelp" | "kelp_plant" | "bubble_column"
    ) || state.property(metadata, "waterlogged") == Ok(Some("true"));
    // Veins of copper hold raw blocks, which nobody built.
    if !name.starts_with("raw_") && BUILT.iter().any(|part| name.contains(part)) {
        Old::Built
    } else if wet {
        Old::Fluid
    } else if matches!(name, "gravel" | "sand" | "red_sand") {
        Old::Heap
    } else if context.solid_render(state) {
        Old::Rock
    } else {
        Old::Plant
    }
}
