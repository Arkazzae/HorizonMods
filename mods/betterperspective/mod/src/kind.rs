//! What a held item is, how its model sits in the fist and which moves it has.
use crate::clips::{self, Clip, Pose};
use crate::math::*;
use ::serde_json::{Value, from_slice};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Empty,
    Sword,
    Axe,
    Mace,
    Pickaxe,
    Shovel,
    Hoe,
    Spear,
    Trident,
    Bow,
    Crossbow,
    Rod,
    Shears,
    Igniter,
    Bucket,
    Thrown,
    /// Hangs from the fist instead of standing in it.
    Lantern,
    Chalk,
    /// Shot into the sky out of the hand.
    Rocket,
    /// Held up while it gathers its power.
    Crystal,
    Shield,
    Spyglass,
    Brush,
    /// Hangs below the fist from the top strap.
    Backpack,
    Bedroll,
    Mushroom,
    /// Also saddles and whatever else is too large for a fist.
    Block,
    Thing,
    /// The game or another mod draws it best: maps, and shields of other mods.
    Own,
}
use Kind::*;

fn named(id: &str) -> Kind {
    let name = id.split_once(':').map_or(id, |(_, name)| name);
    let ends = |tail: &str| {
        name.strip_suffix(tail)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('_'))
    };
    match name {
        "filled_map" => return Own,
        "spyglass" => return Spyglass,
        "brush" => return Brush,
        "shield" if id == "minecraft:shield" => return Shield,
        "warped_fungus_on_a_stick" | "carrot_on_a_stick" => return Rod,
        "flint_and_steel" => return Igniter,
        "snowball" | "egg" | "brown_egg" | "blue_egg" | "ender_pearl" | "ender_eye"
        | "experience_bottle" | "splash_potion" | "lingering_potion" | "wind_charge" => {
            return Thrown;
        }
        "sailcloth_sack" | "miner_pack_frame" | "diver_pack" | "caver_backpack"
        | "rescue_backpack" | "stove_backpack" | "traveler_backpack"
            if id.starts_with("trailbound:") => return Backpack,
        "travel_sleeping_bag" | "fur_sleeping_bag" | "crew_quilt"
            if id.starts_with("trailbound:") => return Bedroll,
        "brown_mushroom" | "red_mushroom" | "crimson_fungus" | "warped_fungus"
            if id.starts_with("minecraft:") => return Mushroom,
        "chanterelle" | "inkcap" | "coral_fungus" | "oyster_mushroom"
            if id.starts_with("deepwild:") => return Mushroom,
        _ if id.starts_with("angler:") && ends("rod") => return Rod,
        _ => {}
    }
    [
        ("pickaxe", Pickaxe),
        ("axe", Axe),
        ("sword", Sword),
        ("shovel", Shovel),
        ("hoe", Hoe),
        ("mace", Mace),
        ("spear", Spear),
        ("trident", Trident),
        ("crossbow", Crossbow),
        ("bow", Bow),
        ("fishing_rod", Rod),
        ("shears", Shears),
        ("shield", Own),
        ("bucket", Bucket),
        ("flare", Thrown),
        ("frost_charge", Thrown),
        ("signal_rocket", Rocket),
        ("chalk", Chalk),
        ("return_crystal", Crystal),
        ("meeting_crystal", Crystal),
    ]
    .into_iter()
    .find_map(|(tail, kind)| ends(tail).then_some(kind))
    .unwrap_or(Thing)
}

/// Things that are carried by their side, as a block is, if they are modelled.
fn bulky(id: &str) -> bool {
    [
        "saddle", "harness", "pack", "boots", "skates", "sled", "_fur",
    ]
    .iter()
    .any(|tail| id.ends_with(tail))
}

/// Where a model puts itself in one hand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Display {
    turn: V3,
    offset: V3,
    scale: V3,
}
/// The first-person look of an item, read from the packs in use.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    /// In the right and in the left hand.
    sides: [Display; 2],
    /// A sprite with a little depth instead of a modelled shape.
    flat: bool,
    handheld: bool,
    /// The middle of the underside of a modelled shape and its size, in texels.
    base: V3,
    size: V3,
}
impl Look {
    /// The narrower side of a modelled shape, seen from above.
    fn width(&self) -> f32 {
        self.size[0].min(self.size[2])
    }
    /// A sign or a button: a block that is no wider than a plank from one side.
    fn thin(&self) -> bool {
        self.width() < 0.4 * self.size[0].max(self.size[2])
    }
    /// A tool modelled as thick as cardboard, along the diagonal of a sprite.
    fn cut_out(&self, kind: Kind) -> bool {
        let [x, y, z] = self.size;
        let tool = matches!(kind, Sword | Axe | Mace | Pickaxe | Shovel | Hoe);
        !self.flat && tool && z <= 3. && x.min(y) >= 12.
    }
    /// How far a modelled shape has to shrink to leave the hand and the view free.
    fn fit(&self, room: f32) -> f32 {
        let scale = times(self.sides[0].scale, 1. / 16.);
        let wide = (self.size[0] * scale[0]).max(self.size[2] * scale[2]);
        let high = self.size[1] * scale[1];
        let large = (wide * high).sqrt().max(0.85 * wide.max(high));
        (room / large.max(1e-3)).min(1.)
    }
}
impl Display {
    const NONE: Self = Self {
        turn: ZERO,
        offset: ZERO,
        scale: [1.; 3],
    };
    fn read(d: &Value) -> Self {
        Self {
            turn: numbers(d.get("rotation"), ZERO),
            offset: times(numbers(d.get("translation"), ZERO), 1. / 16.),
            scale: numbers(d.get("scale"), [1.; 3]),
        }
    }
    /// The game mirrors whatever a model says about the left hand.
    fn mirrored(self) -> Self {
        let ([x, y, z], [a, b, c]) = (self.turn, self.offset);
        Self {
            turn: [x, -y, -z],
            offset: [-a, b, c],
            ..self
        }
    }
    fn point(&self, texel: V3) -> V3 {
        let p = std::array::from_fn(|i| (texel[i] - 8.) / 16. * self.scale[i]);
        add(self.offset, Turn::display(self.turn).apply(p))
    }
    fn way(&self, v: V3) -> V3 {
        let v = std::array::from_fn(|i| v[i] * self.scale[i]);
        unit(Turn::display(self.turn).apply(v), Y)
    }
}

/// How an item sits in the fist: the grip and its own directions, in the frame
/// in which the game draws first-person items.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mount {
    pub grip: V3,
    /// How large the item is next to what the game makes of it.
    pub size: f32,
    frame: Turn,
    /// Holds the item the way its own model asks for.
    natural: bool,
}
impl Mount {
    /// The turn that makes the item point along the pose.
    pub fn turn(&self, pose: &Pose, rest: &Pose) -> Turn {
        let frame = if self.natural {
            Turn::frame(rest.tip, rest.edge)
        } else {
            self.frame
        };
        Turn::frame(pose.tip, pose.edge).then(frame.back())
    }
}

#[derive(Clone, Debug)]
pub struct Held {
    pub id: String,
    pub kind: Kind,
    /// In the right and in the left hand.
    pub mounts: [Mount; 2],
    /// In the right hand. The left one mirrors it.
    pub rest: Pose,
}

fn numbers(v: Option<&Value>, other: V3) -> V3 {
    let Some(Value::Array(v)) = v else {
        return other;
    };
    std::array::from_fn(|i| {
        v.get(i)
            .and_then(Value::as_f64)
            .map_or(other[i], |n| n as f32)
    })
}

/// The model an item definition shows in the right hand while it isn't used.
fn model_of(node: &Value, depth: usize) -> Option<&str> {
    if depth > 12 {
        return None;
    }
    let kind = node.get("type")?.as_str()?;
    let next = match kind.trim_start_matches("minecraft:") {
        "model" => return node.get("model")?.as_str(),
        "special" => return node.get("base")?.as_str(),
        "condition" => node.get("on_false"),
        "composite" => node.get("models").and_then(|m| m.get(0)),
        "select" => {
            let hand = "firstperson_righthand";
            let says = |when: &Value| match when {
                Value::Array(all) => all.iter().any(|w| w == hand),
                one => one == hand,
            };
            node.get("cases")
                .and_then(Value::as_array)
                .and_then(|cases| {
                    cases
                        .iter()
                        .find(|case| case.get("when").is_some_and(says))
                        .and_then(|case| case.get("model"))
                })
                .or_else(|| node.get("fallback"))
        }
        "range_dispatch" => node
            .get("fallback")
            .or_else(|| node.get("entries")?.get(0)?.get("model")),
        _ => node.get("fallback").or_else(|| node.get("model")),
    };
    model_of(next?, depth + 1)
}

/// Follows a model to its parents. `read` gives the JSON of a pack file.
fn look_at(id: &str, read: &dyn Fn(&str) -> Option<Value>) -> Option<Look> {
    let full = |id: &str, folder: &str| {
        let (space, path) = id.split_once(':').unwrap_or(("minecraft", id));
        format!("{space}:{folder}/{path}.json")
    };
    let definition = read(&full(id, "items"))?;
    let mut model = model_of(definition.get("model")?, 0)?.to_owned();
    let mut look = Look {
        sides: [Display::NONE; 2],
        flat: false,
        handheld: false,
        base: [8., 0., 8.],
        size: [16.; 3],
    };
    let (mut shown, mut shaped) = ([None; 2], false);
    for _ in 0..12 {
        let name = model.trim_start_matches("minecraft:").to_owned();
        look.flat |= !shaped && matches!(name.as_str(), "item/generated" | "builtin/generated");
        look.handheld |= name.starts_with("item/handheld");
        let Some(json) = read(&full(&model, "models")) else {
            break;
        };
        if let Some(display) = json.get("display") {
            for (side, name) in shown.iter_mut().zip(["right", "left"]) {
                let own = display.get(format!("firstperson_{name}hand"));
                *side = side.or(own.map(Display::read));
            }
        }
        if let Some(Value::Array(boxes)) = json.get("elements").filter(|_| !shaped) {
            shaped = true;
            let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
            for part in boxes {
                let (from, to) = (
                    numbers(part.get("from"), ZERO),
                    numbers(part.get("to"), ZERO),
                );
                for i in 0..3 {
                    low[i] = low[i].min(from[i].min(to[i]));
                    high[i] = high[i].max(from[i].max(to[i]));
                }
            }
            if !boxes.is_empty() {
                look.base = [(low[0] + high[0]) / 2., low[1], (low[2] + high[2]) / 2.];
                look.size = sub(high, low);
            }
        }
        match json.get("parent").and_then(Value::as_str) {
            Some(parent) => model = parent.to_owned(),
            None => break,
        }
    }
    let right = shown[0].unwrap_or(Display::NONE);
    look.sides = [right, shown[1].unwrap_or(right).mirrored()];
    Some(look)
}

/// A loaded crossbow, with the free hand under its front.
const AIMED: Pose = Pose::new(
    [0.36, -0.38, -0.74],
    [-0.14, 0.08, -0.99],
    [0., -0.99, -0.08],
)
.off([0.20, -0.52, -0.98]);

/// Where the game puts an item in the right hand.
const VANILLA: V3 = [0.56, -0.52, -0.72];

fn hold(kind: Kind, look: &Look) -> ([Mount; 2], Pose) {
    // The grip in texels from the lower left, the way along the item and the side that leads.
    let (grip, tip, edge): (V3, V3, V3) = match kind {
        Sword => ([3., 3., 8.], [1., 1., 0.], [-1., 1., 0.]),
        Axe | Pickaxe | Shovel | Hoe => ([3.8, 3.8, 8.], [1., 1., 0.], [-1., 1., 0.]),
        Mace => ([3.6, 3.6, 8.], [1., 1., 0.], [-1., 1., 0.]),
        Rod => ([3., 3., 8.], [1., 1., 0.], [-1., 1., 0.]),
        Bow => ([4.7, 11.3, 8.], [1., 1., 0.], [-1., 1., 0.]),
        Crossbow => ([11.5, 4.5, 8.], [-1., 1., 0.], [0., 0., -1.]),
        Spear => ([10., 6., 8.], [-1., 1., 0.], [1., 1., 0.]),
        Trident => ([0., -13., 0.], [0., 1., 0.], [-1., 0., 0.]),
        Shears => ([5., 5., 8.], [1., 1., 0.], [-1., 1., 0.]),
        Brush => ([3.4, 3.4, 8.], [1., 1., 0.], [-1., 1., 0.]),
        // Drawn from a corner, with the handle behind the board.
        Shield => ([0., 0., -3.], [0., 1., 0.], [0., 0., 1.]),
        Mushroom => ([8., 0.5, 8.], Y, [-1., 0., 0.]),
        _ if look.handheld => ([3.6, 3.6, 8.], [1., 1., 0.], [-1., 1., 0.]),
        _ => ([8., 2.6, 8.], [0., 1., 0.], [-1., 0., 0.]),
    };
    // Tools lean out and lead with the edge. Turned flat to the eye they would
    // look like cut-outs.
    let rest = match kind {
        Empty => Pose::new([0.56, -0.50, -0.76], Y, [0., 0., -1.]),
        Sword => Pose::new(
            [0.53, -0.49, -0.92],
            [0.42, 0.88, -0.22],
            [-0.423, -0.025, -0.906],
        ),
        Axe | Mace | Pickaxe | Shovel | Hoe => Pose::new(
            [0.53, -0.50, -0.96],
            [0.441, 0.883, -0.161],
            [-0.30, -0.023, -0.953],
        ),
        Spear | Trident => Pose::new(
            [0.55, -0.47, -0.88],
            [0.34, 0.92, -0.195],
            [-0.422, -0.036, -0.906],
        ),
        Bow => Pose::new(
            [0.52, -0.45, -0.82],
            [0.20, 0.95, -0.24],
            [-0.50, -0.11, -0.86],
        ),
        Crossbow => Pose::new(
            [0.50, -0.44, -0.78],
            [-0.24, 0.32, -0.92],
            [0.08, -0.94, -0.33],
        ),
        Rod => Pose::new(
            [0.54, -0.47, -0.78],
            [0.02, 0.82, -0.57],
            [-0.20, 0.56, 0.80],
        ),
        Shears => Pose::new(
            [0.52, -0.47, -0.90],
            [-0.05, 0.72, -0.69],
            [-0.55, -0.60, -0.58],
        ),
        Mushroom => Pose::new([0.49, -0.36, -0.93], Y, [-0.87, 0., -0.5]),
        Lantern => Pose::new([0.54, -0.21, -0.94], Y, [0., 0., -1.]),
        Brush => Pose::new(
            [0.53, -0.48, -0.86],
            [0.22, 0.90, -0.38],
            [-0.60, -0.18, -0.78],
        ),
        Shield => Pose::new(
            [0.60, -0.56, -0.74],
            [0.16, 0.97, -0.18],
            [0.42, 0.10, -0.90],
        ),
        _ if look.handheld => Pose::new(
            [0.53, -0.49, -0.92],
            [0.42, 0.88, -0.22],
            [-0.423, -0.025, -0.906],
        ),
        _ => Pose::new(
            [0.52, -0.47, -0.82],
            [0.06, 0.98, -0.20],
            [-0.70, -0.10, -0.70],
        ),
    };
    // Sprites are laid along the pose. A modelled shape keeps the angle its author gave it.
    let cut_out = look.cut_out(kind);
    let natural = !(look.flat || cut_out || matches!(kind, Trident | Empty | Lantern | Shield));
    if natural && matches!(kind, Backpack | Bedroll | Mushroom) {
        // Anchor in model space so the hand still meets the strap or stalk
        // when a resource pack moves or tilts the entire model.
        let (height, span, at) = match kind {
            Backpack => (0.94, 0.95, [0.79, 0.015, -1.29]),
            Bedroll => (0.18, 0.62, [0.56, -0.33, -0.94]),
            _ => (0.10, 0.38, rest.at),
        };
        let grip = add(look.base, [0., height * look.size[1], 0.]);
        let mounts = look.sides.map(|side| Mount {
            grip: side.point(grip),
            size: look.fit(span),
            frame: Turn::NONE,
            natural,
        });
        return (mounts, Pose::new(at, rest.tip, rest.edge));
    }
    if natural && kind == Block && !look.thin() {
        // Held by its side, or the block would hide the hand.
        let scale = look.sides[0].scale[0] / 16.;
        let out = 0.5 * look.width() * scale;
        let low = look.base[1] + (0.5 * look.size[1]).min(4.);
        let grip = |side: &Display, x: f32| {
            let middle = side.point([look.base[0], low, look.base[2]]);
            add(middle, [x * out, 0., 0.5 * out])
        };
        let origin = [0.45, -0.40, -0.88];
        let rest = Pose::new(
            add(grip(&look.sides[0], 1.), origin),
            rest.tip,
            rest.edge,
        );
        let [right, left] = &look.sides;
        let mounts = [(right, 1.), (left, -1.)].map(|(side, x)| Mount {
            grip: grip(side, x),
            size: look.fit(0.40),
            frame: Turn::NONE,
            natural,
        });
        return (mounts, rest);
    }
    // Next to a fist a snowball as wide as a sword is long looks like a toy.
    let size = match kind {
        Shield => 0.62,
        Mushroom => 1.08,
        Bedroll => 0.82,
        Bucket | Igniter | Shears => 0.85,
        Thrown | Thing | Chalk | Rocket | Crystal | Backpack if look.flat && !look.handheld => 0.72,
        // As long as the game's own tools.
        _ if cut_out => 0.68 / look.sides[0].scale[0],
        _ => 1.,
    };
    if natural {
        let mut rest = rest;
        rest.at = add(VANILLA, look.sides[0].point(look.base));
        rest.at = add(rest.at, [-0.03, 0.05, -0.12]);
        // A tall model would leave the fist far below the screen.
        rest.at[1] = rest.at[1].clamp(-0.62, -0.30);
        let mounts = look.sides.map(|side| Mount {
            grip: side.point(look.base),
            size: size * look.fit(if kind == Thrown { 0.24 } else { 0.34 }),
            frame: Turn::NONE,
            natural,
        });
        return (mounts, rest);
    }
    let mounts = look.sides.map(|side| Mount {
        grip: side.point(grip),
        size,
        frame: Turn::frame(side.way(tip), side.way(edge)),
        natural,
    });
    (mounts, rest)
}

fn plain() -> Look {
    let right = Display {
        turn: [0., -90., 25.],
        offset: [0.0706, 0.2, 0.0706],
        scale: [0.68; 3],
    };
    Look {
        sides: [right, right.mirrored()],
        flat: true,
        handheld: false,
        base: [8., 0., 8.],
        size: [16.; 3],
    }
}

/// Whether a crossbow is ready to shoot.
fn loaded(stack: &ItemStack) -> bool {
    let bolts = "minecraft:charged_projectiles";
    stack
        .components()
        .and_then(|c| c.as_nbt().get(&bolts.into()))
        .is_some_and(|bolts| matches!(bolts, Tag::List(all) if !all.is_empty()))
}

static KNOWN: Mutex<Option<HashMap<(String, bool), Arc<Held>>>> = Mutex::new(None);

/// Resource packs may change how items are held.
pub fn forget() {
    *KNOWN.lock().unwrap() = None;
}

pub fn held(host: &dyn ClientHost, stack: Option<&ItemStack>) -> Arc<Held> {
    let id = stack.map_or_else(String::new, |s| s.item().id(host).to_string());
    let key = (id.clone(), stack.is_some_and(loaded));
    if let Some(known) = KNOWN.lock().unwrap().as_ref().and_then(|k| k.get(&key)) {
        return known.clone();
    }
    let read = |path: &str| -> Option<Value> {
        let bytes = host.resource(PackType::ClientResources, &Identifier::parse(path).ok()?)?;
        from_slice(&bytes).ok()
    };
    let look = if id.is_empty() {
        plain()
    } else {
        look_at(&id, &read).unwrap_or_else(plain)
    };
    let kind = match stack {
        None => Empty,
        Some(stack) => match named(&id) {
            Thing if look.flat && id.ends_with("lantern") => Lantern,
            Thing if !look.flat && (bulky(&id) || host.item_block(stack.item()).is_some()) => Block,
            kind => kind,
        },
    };
    let (mounts, mut rest) = hold(kind, &look);
    if key.1 {
        rest = AIMED;
    }
    let new = Arc::new(Held {
        id,
        kind,
        mounts,
        rest,
    });
    KNOWN
        .lock()
        .unwrap()
        .get_or_insert_default()
        .insert(key, new.clone());
    new
}

impl Kind {
    /// The next attack of a chain. `run` and `fall` replace it with a heavier one.
    pub fn attack(self, chain: usize, run: bool, fall: bool) -> &'static Clip {
        let turn = |moves: &[&'static Clip]| moves[chain % moves.len()];
        match self {
            Sword if fall => &clips::LEAP_CUT,
            Sword if run => &clips::THRUST,
            Sword => turn(&[&clips::CUT_LEFT, &clips::CUT_RIGHT, &clips::CUT_DOWN]),
            Mace => &clips::SLAM,
            Axe if fall => &clips::SLAM,
            Axe | Pickaxe | Shovel | Hoe => turn(&[&clips::CHOP_LEFT, &clips::CHOP_DOWN]),
            Spear | Trident => &clips::JAB,
            Rod => &clips::CAST,
            Empty => turn(&[&clips::PUNCH, &clips::CROSS, &clips::HOOK]),
            _ => turn(&[&clips::CUT_LEFT, &clips::CUT_RIGHT]),
        }
    }
    /// Made for blows, not for work: a held button strikes again and again.
    pub fn fights(self) -> bool {
        matches!(self, Sword | Spear | Trident)
    }
    pub fn mine(self) -> &'static Clip {
        match self {
            Pickaxe | Mace => &clips::PICK,
            Axe | Hoe => &clips::FELL,
            Shovel => &clips::DIG,
            Empty => &clips::PUMMEL,
            _ => &clips::SCRATCH,
        }
    }
    pub fn using(self) -> &'static Clip {
        match self {
            Empty => &clips::TOUCH,
            Hoe | Shovel => &clips::RAKE,
            Axe | Sword | Pickaxe | Mace => &clips::CHOP_LEFT,
            Rod => &clips::CAST,
            Thrown => &clips::THROW,
            Bucket => &clips::POUR,
            Igniter | Shears => &clips::STRIKE,
            Chalk => &clips::SCRIBBLE,
            Rocket => &clips::SIGNAL,
            Crystal => &clips::OFFER,
            _ => &clips::PLACE,
        }
    }
    /// How much the item lags behind the hand: a mace more than a feather.
    pub fn weight(self) -> f32 {
        match self {
            Empty => 0.35,
            Mace | Shield => 1.5,
            Axe | Trident => 1.2,
            Sword | Pickaxe | Shovel | Hoe | Spear | Crossbow => 1.,
            Backpack => 1.3,
            Block | Bucket | Lantern => 0.8,
            _ => 0.7,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An item of that kind, drawn as a plain sprite.
    pub fn example(kind: Kind) -> Arc<Held> {
        let (mounts, rest) = hold(kind, &plain());
        Arc::new(Held {
            id: format!("{kind:?}"),
            kind,
            mounts,
            rest,
        })
    }

    fn pack(path: &str) -> Option<Value> {
        let text = match path {
            "minecraft:items/iron_axe.json" => {
                r#"{"model":{"type":"minecraft:model","model":"minecraft:item/iron_axe"}}"#
            }
            "minecraft:models/item/iron_axe.json" => r#"{"parent":"minecraft:item/handheld"}"#,
            "minecraft:models/item/handheld.json" => {
                r#"{"parent":"item/generated","display":{"firstperson_righthand":
                {"rotation":[0,-90,25],"translation":[1.13,3.2,1.13],"scale":[0.68,0.68,0.68]}}}"#
            }
            "minecraft:models/item/generated.json" => r#"{"parent":"builtin/generated"}"#,
            "toys:items/drum.json" => {
                r#"{"model":{"type":"minecraft:select","property":"minecraft:display_context",
                "cases":[{"when":["gui","fixed"],"model":{"type":"minecraft:model","model":"toys:item/icon"}},
                {"when":"firstperson_righthand","model":{"type":"minecraft:condition","on_true":{},
                "on_false":{"type":"minecraft:model","model":"toys:item/drum"}}}]}}"#
            }
            "toys:models/item/drum.json" => {
                r#"{"elements":[{"from":[4,2,5],"to":[10,9,11]},{"from":[2,3,5],"to":[6,4,7]}],
                "display":{"firstperson_righthand":{"scale":[0.5,0.5,0.5]}}}"#
            }
            _ => return None,
        };
        Some(::serde_json::from_str(text).unwrap())
    }

    #[test]
    fn names_decide_only_on_whole_words() {
        for (id, kind) in [
            ("minecraft:netherite_pickaxe", Pickaxe),
            ("somemod:battle_axe", Axe),
            ("minecraft:crossbow", Crossbow),
            ("minecraft:bow", Bow),
            ("minecraft:rainbow", Thing),
            ("minecraft:bowl", Thing),
            ("minecraft:powder_snow_bucket", Bucket),
            ("minecraft:filled_map", Own),
            ("angler:fishing_rod", Rod),
            ("angler:cork_rod", Rod),
            ("minecraft:blaze_rod", Thing),
            ("trailbound:red_flare", Thrown),
            ("trailbound:glow_chalk", Chalk),
            ("trailbound:blue_signal_rocket", Rocket),
            ("minecraft:ice", Thing),
        ] {
            assert_eq!(named(id), kind, "{id}");
        }
    }
    #[test]
    fn sprites_and_shapes_are_told_apart() {
        let axe = look_at("minecraft:iron_axe", &pack).unwrap();
        assert!(axe.flat && axe.handheld);
        assert_eq!(axe.sides[0].scale, [0.68; 3]);
        assert_eq!(axe.sides[1].turn, [0., 90., -25.]);
        let drum = look_at("toys:drum", &pack).unwrap();
        assert!(!drum.flat && !drum.handheld);
        assert_eq!((drum.base, drum.size), ([6., 2., 8.], [8., 7., 6.]));
        assert!(look_at("toys:missing", &pack).is_none());
    }
    #[test]
    fn the_item_points_where_the_pose_says() {
        let look = look_at("minecraft:iron_axe", &pack).unwrap();
        let (mounts, rest) = hold(Axe, &look);
        for (side, mount) in look.sides.iter().zip(mounts) {
            for pose in [rest, clips::CHOP_LEFT.sample(0.32, &rest)] {
                let turn = mount.turn(&pose, &rest);
                assert!(dot(turn.apply(side.way([1., 1., 0.])), pose.tip) > 0.999);
                assert!(dot(turn.apply(side.way([-1., 1., 0.])), pose.edge) > 0.95);
            }
            // The fist closes around the handle, not around the head of the axe.
            let head = sub(side.point([12., 12., 8.]), mount.grip);
            assert!(dot(head, side.way([1., 1., 0.])) > 0.25);
        }
    }
    #[test]
    fn a_shape_rests_as_its_model_asks() {
        let look = look_at("toys:drum", &pack).unwrap();
        let ([mount, _], rest) = hold(Thing, &look);
        let (_, angle) = mount.turn(&rest, &rest).axis();
        assert!(angle < 1e-3);
        assert!(rest.at[1] >= -0.62);
    }
    fn shape(size: V3, scale: f32) -> Look {
        let side = Display {
            scale: [scale; 3],
            ..Display::NONE
        };
        Look {
            sides: [side; 2],
            flat: false,
            handheld: false,
            base: [8., 0., 8.],
            size,
        }
    }
    #[test]
    fn large_shapes_shrink_and_small_ones_stay() {
        assert_eq!(shape([4., 6., 4.], 0.5).fit(0.38), 1.);
        let look = shape([16., 16., 16.], 0.6);
        assert!((look.fit(0.38) * 0.6 - 0.38).abs() < 1e-3);
        let ([mount, _], _) = hold(Thing, &look);
        assert_eq!(mount.size, look.fit(0.34));
    }
    #[test]
    fn a_tool_of_cardboard_is_held_like_a_sprite() {
        let look = shape([14., 14., 2.5], 1.);
        assert!(look.cut_out(Pickaxe) && !look.cut_out(Thing));
        assert!(!shape([14., 14., 6.], 1.).cut_out(Pickaxe));
        let ([mount, _], rest) = hold(Pickaxe, &look);
        assert!(!mount.natural && (mount.size - 0.68).abs() < 1e-5);
        let tip = mount
            .turn(&rest, &rest)
            .apply(look.sides[0].way([1., 1., 0.]));
        assert!(dot(tip, rest.tip) > 0.999);
    }
    #[test]
    fn trailbound_bags_hang_from_the_top_in_either_hand() {
        for name in [
            "sailcloth_sack", "miner_pack_frame", "diver_pack", "caver_backpack",
            "rescue_backpack", "stove_backpack", "traveler_backpack",
        ] {
            assert_eq!(named(&format!("trailbound:{name}")), Backpack);
        }
        assert_eq!(named("other:diver_pack"), Thing);
        let mut bag = shape([14., 16., 6.], 1.);
        bag.sides[0].offset = [0.125, 0.25, -0.5];
        bag.sides[0].turn = [0., -25., 0.];
        bag.sides[1] = bag.sides[0].mirrored();
        let ([right, left], rest) = hold(Backpack, &bag);
        assert_eq!(right.grip, bag.sides[0].point([8., 15.04, 8.]));
        let base = add(rest.at, sub(bag.sides[0].point(bag.base), right.grip));
        assert!(base[1] < -0.90 && base[1] > -0.96);
        assert!(Backpack.weight() > Block.weight());
        assert_eq!([right.size, left.size], [1., 1.]);
        assert_eq!(left.grip, [-right.grip[0], right.grip[1], right.grip[2]]);
        assert!(!hold(Backpack, &plain()).0[0].natural);
    }
    #[test]
    fn fingers_stay_below_the_cap_and_bedroll_straps() {
        assert_eq!(named("other:inkcap"), Thing);
        assert_eq!(named("minecraft:brown_mushroom"), Mushroom);
        assert_eq!(named("deepwild:inkcap"), Mushroom);
        assert_eq!(named("trailbound:crew_quilt"), Bedroll);
        for kind in [Mushroom, Bedroll] {
            let item = shape([12., 10., 8.], 0.68);
            let ([mount, _], rest) = hold(kind, &item);
            let top = item.sides[0].point([8., 10., 8.]);
            assert!(mount.natural && (top[1] - mount.grip[1]) * mount.size > 0.2);
            assert!(rest.at[1] >= -0.36);
        }
        let ([sprite, _], rest) = hold(Mushroom, &plain());
        assert!(!sprite.natural && rest.at[1] >= -0.36);
    }
    #[test]
    fn signs_stand_in_the_fist_and_blocks_beside_it() {
        assert!(shape([16., 12., 2.], 0.4).thin());
        assert!(!shape([16., 16., 16.], 0.4).thin());
    }
}
