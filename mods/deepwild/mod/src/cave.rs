//! A big cave of this mod as a structure of the game. It is drawn from a seed, placed one piece per chunk, and joined
//! with the caves around it.
use crate::{
    Pos,
    ground::{Old, old},
    place::{Drawn, Place, Site, Version, deep},
    springs::OUTSIDE,
};
use mod_api::*;
use std::{
    collections::{BTreeMap, HashMap},
    fmt,
    hash::Hash,
    marker::PhantomData,
    sync::Arc,
};

/// A block and its properties.
pub type Block = (&'static str, Vec<(&'static str, &'static str)>);
type Keys = Arc<BTreeMap<&'static str, BlockKey>>;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Air,
    /// Rock of the world may stay in its place.
    Plain,
    Other,
}

/// What a tile finds in its place.
pub struct Spot<'a> {
    pub old: &'a str,
    /// How far it is above the first free block of the land. Below zero it lies in the ground.
    pub above: i32,
}

/// The drawing of a cave.
pub trait Cave: Sized + Send + Sync + 'static {
    type Tile: Copy + Eq + Hash;
    const SITE: Site;
    /// What is higher than this only leads outside. It keeps the biome of the land and ends where the ground ends.
    const INSIDE: i32 = i32::MAX;
    /// More blocks that spill over from the chunks around it, see `mend`.
    const SPILLED: &[&str] = &[];
    /// How a new cave is drawn. Saved ones keep the version they were made with.
    const NEWEST: Version = Version::Current;
    fn draw(seed: u64) -> Self;
    fn original(seed: u64) -> Self {
        Self::draw(seed)
    }
    fn versioned(seed: i64, version: Version) -> Self {
        match version {
            Version::Original => Self::original(seed as u64),
            Version::Current | Version::Zoned | Version::Geodes => Self::draw(seed as u64),
        }
    }
    fn drawn() -> &'static Drawn<Self>;
    /// `None` is the world outside, which stays as it is.
    fn tile(&self, at: Pos) -> Option<Self::Tile>;
    /// Every column of the cave with its lowest and its highest block.
    fn outline(&self) -> Vec<([i32; 2], [i32; 2])>;
    /// Whether a cave of the world may break through this block.
    fn loose(&self, at: Pos) -> bool;
    /// At least one tile for every block.
    fn every() -> Vec<Self::Tile>;
    fn kind(tile: Self::Tile) -> Kind;
    /// `deep` is whether rock is deepslate here.
    fn block(tile: Self::Tile, deep: bool, place: Place) -> Block;
    /// Whether rock of the world stays where this tile belongs.
    fn keeps(tile: Self::Tile, rock: &str) -> bool {
        Self::kind(tile) == Kind::Plain && !PALE.contains(&rock)
    }
    /// What a vein that a neighbouring chunk spilled over this tile becomes.
    fn mended(tile: Self::Tile) -> Option<Self::Tile>;
    /// Looks for a place in the world.
    fn place(context: &mut dyn GenerationContext) -> Option<Place> {
        Place::search(context, &Self::SITE, Self::fits)
    }
    /// Whether a tile depends on what is there. Then `fitted` says what comes of it, `None` for nothing.
    fn minds(_: Self::Tile, _outside: bool) -> bool {
        false
    }
    fn fitted(_: Self::Tile, _: Spot, _: Place) -> Option<Block> {
        None
    }
    /// What a tile is where the land shows, `None` for the block that is there already.
    fn in_land(tile: Self::Tile, _old: &str) -> Option<Self::Tile> {
        Some(tile)
    }
    /// The blocks that only `fitted` gives.
    fn fittings() -> Vec<&'static str> {
        Vec::new()
    }
    /// What was built here before the cave and gives way to it.
    fn clears(_old: &str) -> bool {
        false
    }
    /// A last look at a place that has the right biome.
    fn fits(_: &mut dyn GenerationContext, _: Place) -> bool {
        true
    }
    /// The way from what a block grows on to the block.
    fn grows(_: Self::Tile) -> Option<Pos> {
        None
    }
    /// The contents of a block that has any.
    fn saved(_: Self::Tile) -> Option<Compound> {
        None
    }
}

/// Veins and pools of the world that would stand out as patches in the walls.
const PALE: [&str; 7] = [
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "minecraft:calcite",
    "minecraft:smooth_basalt",
    "minecraft:dirt",
    "minecraft:clay",
];

pub fn register<C: Cave>(r: &mut dyn Registrar, id: &str) {
    let place = Place { seed: 0, origin: [0; 3], turn: 0 };
    let keys = C::every().into_iter().flat_map(|tile| [false, true].map(|deep| C::block(tile, deep, place).0));
    let keys = keys.chain(C::fittings()).map(|name| (name, r.block_key(name))).collect();
    r.register_structure_type(id, Caves::<C>(Arc::new(keys), PhantomData));
}

struct Caves<C>(Keys, PhantomData<C>);

impl<C: Cave> Caves<C> {
    fn piece(&self, place: Place, version: Version, bounds: BoundingBox, outside: bool) -> Arc<dyn StructurePiece> {
        Arc::new(Piece::<C> { place, version, bounds, outside, keys: self.0.clone(), cave: PhantomData })
    }
}

impl<C: Cave> StructureType for Caves<C> {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let place = C::place(context)?;
        let cave = C::drawn().for_version(place.seed, C::NEWEST);
        let cave = cave.get_or_init(|| C::versioned(place.seed, C::NEWEST));
        // One piece for each chunk, so that their boxes follow the outline of the cave.
        let mut boxes = BTreeMap::<([i32; 2], bool), BoundingBox>::new();
        for ([x, z], [low, high]) in cave.outline() {
            for (outside, low, high) in [(false, low, high.min(C::INSIDE)), (true, low.max(C::INSIDE.saturating_add(1)), high)] {
                if low > high {
                    continue;
                }
                let low = place.world([x, low, z]);
                let column = BoundingBox::new(low, place.world([x, high, z]));
                let chunk = [low[0] >> 4, low[2] >> 4];
                boxes.entry((chunk, outside)).and_modify(|b| b.encapsulate(&column)).or_insert(column);
            }
        }
        Some(FoundStructure {
            position: place.world(C::SITE.middle),
            pieces: boxes.into_iter().map(|((_, outside), bounds)| self.piece(place, C::NEWEST, bounds, outside)).collect(),
        })
    }

    fn load_piece(&self, _: &dyn BlockMetadata, tag: &Compound) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let sides = match tag.get(&"BB".into()) {
            Some(Tag::IntArray(sides)) => sides.as_slice(),
            _ => &[],
        };
        let (Some(place), &[a, b, c, d, e, f]) = (Place::read(tag), sides) else {
            return Err(StructureError("a cave has no place".into()));
        };
        let outside = tag.get(&OUTSIDE.into()).is_some();
        Ok(self.piece(place, Version::read(tag), BoundingBox::new([a, b, c], [d, e, f]), outside))
    }
}

/// Chunks beside a cave are decorated after it and spill their veins over its walls. Paints them over in the part of a
/// saved piece between `min` and `max`. Only for chunks nobody has been to.
pub fn mend<C: Cave>(h: &mut dyn ServerHost, l: LevelRef, piece: &Compound, [min, max]: [Pos; 2]) {
    let mut spilled = HashMap::new();
    let Some(place) = Place::read(piece) else { return };
    let version = Version::read(piece);
    let cave = C::drawn().for_version(place.seed, version);
    let cave = cave.get_or_init(|| C::versioned(place.seed, version));
    for x in min[0]..max[0] {
        for z in min[2]..max[2] {
            for y in min[1]..max[1] {
                let pos = [x, y, z];
                let Some(tile) = cave.tile(place.local(pos)).and_then(C::mended) else { continue };
                let Some(found) = l.block_state(h, pos) else { continue };
                let foreign = *spilled.entry(found).or_insert_with(|| {
                    let name = l.block(h, pos).map(|block| block.id(h).to_string()).unwrap_or_default();
                    PALE.contains(&name.as_str()) || C::SPILLED.contains(&name.as_str())
                });
                if foreign
                    && let Some(state) = h.block_state_id(&written(&C::block(tile, deep(pos), place)))
                {
                    let _ = l.set_block(h, pos, state, BlockUpdateFlags::CLIENTS);
                }
            }
        }
    }
}

/// A block state as text.
fn written((name, properties): &Block) -> String {
    let properties: Vec<_> = properties.iter().map(|(key, value)| format!("{key}={value}")).collect();
    format!("{name}[{}]", properties.join(","))
}

struct Piece<C> {
    place: Place,
    version: Version,
    bounds: BoundingBox,
    outside: bool,
    keys: Keys,
    cave: PhantomData<C>,
}

impl<C> fmt::Debug for Piece<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} {:?}", self.place, self.bounds)
    }
}

impl<C: Cave> StructurePiece for Piece<C> {
    fn bounding_box(&self) -> BoundingBox {
        self.bounds
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let cave = C::drawn().for_version(self.place.seed, self.version);
        let cave = cave.get_or_init(|| C::versioned(self.place.seed, self.version));
        let mut states = HashMap::new();
        let mut olds = HashMap::new();
        let (clip, own) = (context.chunk_box(), self.bounds);
        let empty = |context: &mut dyn PieceContext, pos| context.block(pos).is_some_and(|state| context.is_air(state));
        let range = |i: usize| clip.min[i].max(own.min[i])..=clip.max[i].min(own.max[i]);
        for x in range(0) {
            for z in range(2) {
                for y in range(1) {
                    let pos = [x, y, z];
                    let local = self.place.local(pos);
                    let Some(tile) = cave.tile(local) else { continue };
                    let Some(state) = context.block(pos) else { continue };
                    if C::minds(tile, self.outside) {
                        let ground = context.height(HeightmapType::WorldSurfaceWg, x, z);
                        let name = context.metadata().name(state.block()).unwrap_or_default();
                        let spot = Spot { old: name, above: ground.map_or(-1, |ground| y - ground) };
                        if let Some((name, properties)) = C::fitted(tile, spot, self.place) {
                            let state = context.state_with(self.keys[name], &properties);
                            context.set_block(pos, state);
                        }
                        continue;
                    }
                    let (old, kept) = *olds.entry((tile, state)).or_insert_with(|| {
                        let name = context.metadata().name(state.block()).unwrap_or_default();
                        (if C::clears(name) { Old::Heap } else { old(context, state) }, C::keeps(tile, name))
                    });
                    let stays = match old {
                        Old::Built => true,
                        Old::Rock => kept,
                        // Caves of the world open into this one wherever its rock carries nothing.
                        Old::Air => self.outside || C::kind(tile) == Kind::Air || cave.loose(local),
                        Old::Plant if self.outside => C::kind(tile) != Kind::Air,
                        Old::Plant => cave.loose(local),
                        Old::Fluid | Old::Heap => false,
                    };
                    let shown = |context: &mut dyn PieceContext| C::in_land(tile, context.metadata().name(state.block()).unwrap_or_default());
                    let Some(tile) = (if self.outside { shown(context) } else { Some(tile) }) else { continue };
                    let foot = |way: Pos| self.place.world(std::array::from_fn(|i| local[i] - way[i]));
                    if stays || self.outside && C::grows(tile).is_some_and(|way| empty(context, foot(way))) {
                        continue;
                    }
                    let deep = deep(pos);
                    let state = *states.entry((tile, deep)).or_insert_with(|| {
                        let (name, properties) = C::block(tile, deep, self.place);
                        context.state_with(self.keys[name], &properties)
                    });
                    context.set_block(pos, state);
                    if let Some(saved) = C::saved(tile) {
                        context.block_entity(pos, saved);
                    }
                }
            }
        }
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        self.place.save(tag);
        self.version.save(tag);
        if self.outside {
            tag.insert(OUTSIDE.into(), Tag::Byte(1));
        }
    }
}

/// The game looks for the starts of a chunk within eight chunks.
#[cfg(test)]
pub fn stays_near_its_start<C: Cave>() {
    let outline = C::draw(5).outline();
    for turn in 0..8 {
        let place = Place::around([24, 0, 24], C::SITE.middle, 5, turn);
        for ([x, z], _) in &outline {
            let [x, _, z] = place.world([*x, 0, *z]);
            assert!((x >> 4).abs().max((z >> 4).abs()) <= 8, "{x} {z}");
        }
    }
}
