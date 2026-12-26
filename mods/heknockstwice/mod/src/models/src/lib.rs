//! Krampus model geometry and animation poses.
//!
//! Lengths are in sixteenths of a block. A model stands on y = 0 and looks towards +z, its left is +x. That is also the
//! frame in which Horizon draws an entity, so nothing has to be turned around.

#[rustfmt::skip]
mod facing;
mod crawl;
pub use crawl::{claw_strike,crawl_speed,footfall,reach};
mod forms;
mod generated;
mod mesh;
mod paper;
mod pose;
mod trail;
mod turn;

pub use facing::*;
pub use forms::*;
pub use generated::*;
pub use mesh::*;
pub use paper::*;
pub use pose::*;
pub use trail::*;

/// Side of a tile in the pictures, in pixels.
pub const TILE: f32 = 16.0;

/// One thing that moves: a tree of bones with boxes, the paints for them and its clips.
#[derive(Debug)]
pub struct Model {
    /// Name of the entity type, of the pictures `textures/entity/<id>.png` and of the folder with the clips.
    pub id: &'static str,
    /// Size of the whole model.
    pub scale: f32,
    /// Blocks by which it is raised into its collision box, because it hangs around its middle instead of standing.
    pub lift: f32,
    /// Blocks a second at which its walking clip goes as in the prototype. A faster mob moves its legs faster.
    pub pace: f32,
    /// Columns and rows of tiles in `<id>.png`. There is no such picture when no paint has a tile: a jellyfish only glows.
    pub atlas: [u16; 2],
    /// The same for `<id>_glow.png`. `None`: nothing on it glows.
    pub glow_atlas: Option<[u16; 2]>,
    /// Looks. The first one has no suffix, the others are `<id>_<skin>.png`.
    pub skins: &'static [&'static str],
    /// How many flat faces the prototype has. Only the tests need it.
    pub quads: usize,
    pub options: &'static [Choice],
    pub clips: &'static [Clip],
    pub paints: &'static [Paint],
    pub faces: &'static [Face],
    /// Parents come before their children.
    pub bones: &'static [Bone],
}

/// Parts that can be taken off: a saddle, a scarf, a pair of boots.
#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub name: &'static str,
    /// Whether it is on when nobody says anything.
    pub on: bool,
    pub bones: &'static [u16],
}

/// A clip that has a file `neoforge/animations/entity/<id>/<name>.json`.
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    pub name: &'static str,
    pub seconds: f32,
    /// `false`: it plays once and stops at the end.
    pub looped: bool,
}

/// What a face is painted with.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    /// Place in `<id>.png`, tiles counted from the top left. `None`: nothing of ours lies there.
    pub tile: Option<u16>,
    /// A texture of the game that covers the tile, and its tint. It is never copied to our files.
    pub game: Option<(&'static str, u32)>,
    pub glow: Glow,
}

/// Light that comes from the face itself. `tile` counts tiles in `<id>_glow.png`, which has only the pixels that glow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glow {
    Never,
    /// Never darker than at this light level.
    Shine {
        tile: u16,
        level: u8,
    },
    /// Full light.
    Full(u16),
    /// Full light that goes on and off.
    Blink(u16),
    /// The game's own texture at full light.
    Game,
}

/// A paint and the piece of the tile that lands on the face.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub paint: u16,
    pub cut: Cut,
}

#[derive(Clone, Copy, Debug)]
pub enum Cut {
    /// A pixel is a sixteenth of a block. Longer faces repeat the tile.
    Tiled,
    /// The whole tile, however big the face is.
    Whole,
    /// A window of the tile: x, y, width and height in pixels.
    Window([f32; 4]),
}

/// A part that turns around its pivot.
#[derive(Debug)]
pub struct Bone {
    /// Unique in the model. Clips find their bone by it.
    pub name: &'static str,
    pub parent: Option<u16>,
    /// Where it turns, in the frame of the whole model.
    pub pivot: [f32; 3],
    /// How far it is moved and turned (degrees, around z, then y, then x) when it rests.
    pub shift: [f32; 3],
    pub turn: [f32; 3],
    pub cubes: &'static [Cube],
}

/// Stands in [`Cube::faces`] for a side that is left out.
pub const UNSEEN: u16 = u16::MAX;

/// A box in the frame of the whole model.
#[derive(Clone, Copy, Debug)]
pub struct Cube {
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// By how much it is pushed out on every side.
    pub grow: f32,
    /// Index into [`Model::faces`] for up, down, left (+x), right (-x), front (+z) and back (-z).
    /// [`UNSEEN`]: nobody ever sees that side.
    pub faces: [u16; 6],
}

impl Model {
    pub fn find(id: &str) -> Option<&'static Self> {
        MODELS.iter().copied().find(|m| m.id == id)
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }

    pub fn clip(&self, name: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name == name)
    }

    pub fn skin(&self, name: &str) -> Option<usize> {
        self.skins.iter().position(|s| *s == name)
    }

    /// Options that are on when nobody says anything, one bit each in the order of [`Model::options`].
    pub fn default_options(&self) -> u32 {
        self.options.iter().enumerate().filter(|(_, o)| o.on).map(|(i, _)| 1 << i).sum()
    }

    /// The bit of an option.
    pub fn option(&self, name: &str) -> Option<u32> {
        self.options.iter().position(|o| o.name == name).map(|i| 1 << i)
    }

    /// Whether every bone shows with these options on.
    pub fn shown(&self, options: u32) -> Vec<bool> {
        let mut shown = vec![true; self.bones.len()];
        for (i, option) in self.options.iter().enumerate() {
            for &bone in option.bones {
                shown[bone as usize] = options & (1 << i) != 0;
            }
        }
        shown
    }

    /// The pieces of a body that goes where the head went ([`Trail`]), from the neck to the tail. Most mobs have none.
    pub fn body(&self) -> Vec<usize> {
        let tail =
            |body: &[usize], b: &Bone| b.name == "tail" && b.parent.is_some_and(|p| body.last() == Some(&p.into()));
        let mut body = Vec::new();
        for (i, bone) in self.bones.iter().enumerate() {
            if bone.name.starts_with("segment") || tail(&body, bone) {
                body.push(i);
            }
        }
        body
    }

    /// How far in front of its middle it reaches when it rests, in blocks: a tusk is much longer than the box of its
    /// owner.
    pub fn ahead(&self) -> f32 {
        let front = self.bones.iter().flat_map(|b| b.cubes).map(|c| c.to[2] + c.grow).fold(0.0, f32::max);
        front * self.scale / 16.0
    }

    /// Path of a picture inside the namespace, without the extension: `entity/husky_grey_glow`.
    pub fn texture(&self, skin: usize, glow: bool) -> String {
        let skin = if skin == 0 { String::new() } else { format!("_{}", self.skins[skin]) };
        format!("entity/{}{skin}{}", self.id, if glow { "_glow" } else { "" })
    }
}
