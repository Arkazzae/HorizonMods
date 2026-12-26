//! Which blocks swallow a sound and which throw it back.

use crate::tuning::SURFACES;

/// What one block is to a sound; a cell of the [`super::Grid`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Material {
    #[default]
    Air,
    /// A thin layer of snow or a carpet: nothing for a sound that passes over it, but it hushes the floor below.
    Cover,
    Leaves,
    Water,
    /// A closed door, a pane, a paper wall.
    Thin,
    Stone,
    Wood,
    Metal,
    Ice,
    Glass,
    Earth,
    Snow,
    Cloth,
    /// Not read yet, or in a chunk that isn't here.
    Unknown,
}

/// The numbers of a [`Material`], in `tuning::SURFACES`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub absorb: f32,
    pub loss: f32,
    pub dull: f32,
    pub bright: f32,
}

impl Material {
    pub const COUNT: usize = Self::Unknown as usize + 1;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Air,
        Self::Cover,
        Self::Leaves,
        Self::Water,
        Self::Thin,
        Self::Stone,
        Self::Wood,
        Self::Metal,
        Self::Ice,
        Self::Glass,
        Self::Earth,
        Self::Snow,
        Self::Cloth,
        Self::Unknown,
    ];

    pub fn surface(self) -> Surface {
        SURFACES[self as usize]
    }

    /// A sound finds its way through here to an ear in the air, or in the water when `wet`.
    pub fn lets_through(self, wet: bool) -> bool {
        match self {
            Self::Air | Self::Cover | Self::Leaves => !wet,
            Self::Water => wet,
            _ => false,
        }
    }

    /// An echo doesn't bounce off it.
    pub fn is_open(self, wet: bool) -> bool {
        self != Self::Leaves && self.lets_through(wet)
    }
}

/// How much of its cell a block fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// One can walk through it.
    Open,
    /// A door, a fence, a lantern.
    Thin,
    Full,
}

/// The material of a block state as the game writes it (`minecraft:oak_door[facing=east,open=true]`), by its name, its
/// shape and the sound of a step on it (`minecraft:block.wood.step`).
pub fn material(state: &str, step: &str, shape: Shape) -> Material {
    let (id, properties) = state.split_once('[').unwrap_or((state, ""));
    let name = id.rsplit(':').next().unwrap_or(id);
    let step = step.rsplit(':').next().unwrap_or(step);
    let is = |words: &[&str]| name.split('_').any(|word| words.contains(&word));
    let sounds = |parts: &[&str]| parts.iter().any(|part| step.contains(part));
    let has = |property: &str| properties.trim_end_matches(']').split(',').any(|p| p == property);

    if matches!(name, "air" | "cave_air" | "void_air" | "light" | "structure_void") {
        return Material::Air;
    }
    // On stairs and fences it never gets deep.
    if name == "snow" || name == "settled_snow" {
        let deep = ["layers=5", "layers=6", "layers=7", "layers=8"].iter().any(|layers| has(layers));
        return if deep { Material::Snow } else { Material::Cover };
    }
    if name == "powder_snow" {
        return Material::Snow;
    }
    if is(&["leaves"]) {
        return Material::Leaves;
    }
    if is(&["carpet", "rug"]) {
        return Material::Cover;
    }
    let in_water = is(&["water", "kelp", "seagrass"]) || name == "bubble_column" || has("waterlogged=true");
    if in_water && shape != Shape::Full {
        return Material::Water;
    }
    match shape {
        Shape::Open => return if name == "lava" { Material::Earth } else { Material::Air },
        Shape::Thin => {
            let closes = is(&["door", "trapdoor", "pane", "screen", "curtain", "window", "bulkhead", "bars"])
                || name.ends_with("paper_wall");
            return match closes && !has("open=true") && !is(&["bars"]) {
                true => Material::Thin,
                false => Material::Air,
            };
        }
        Shape::Full => {}
    }

    if is(&["snow", "snowy"]) || sounds(&["snow"]) {
        Material::Snow
    } else if is(&["ice", "icicle"]) {
        Material::Ice
    } else if is(&["sofa", "armchair", "cushion", "bed", "hay", "sponge", "cotton"]) || sounds(&["wool", "sponge"]) {
        Material::Cloth
    } else if sounds(&["glass", "amethyst"]) {
        Material::Glass
    } else if sounds(&["metal", "copper", "iron", "anvil", "chain", "netherite", "lantern"]) {
        Material::Metal
    } else if sounds(&["wood", "bamboo", "stem", "ladder", "scaffolding", "shelf"]) {
        Material::Wood
    } else if sounds(&[
        "grass",
        "gravel",
        "sand",
        "mud",
        "root",
        "moss",
        "soul_soil",
        "coral",
        "wart",
        "shroom",
        "slime",
        "honey",
        "crop",
        "azalea",
        "sculk",
        "clay",
    ]) {
        Material::Earth
    } else {
        Material::Stone
    }
}
