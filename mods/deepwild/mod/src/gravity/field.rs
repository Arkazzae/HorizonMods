//! Which way things fall. The caves have a tide that turns it over and back, a Heart bends it in a ball around itself,
//! a lift carries what is above it, and the Weightless effect takes it away. The server tells every body its pull.
use super::{layout::Layout, lift};
use crate::{Pos, cave::Cave, place::Place};
use mod_api::*;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
};

type Point = [f64; 3];
pub const GRAVITY: &str = "minecraft:gravity";
/// What `minecraft:gravity` is for everybody.
const USUAL: f64 = 0.08;
pub const WEIGHTLESS: &str = "deepwild:weightless";
/// The pull in each part of the tide and its ticks. 1 is the pull of the world, below zero things fall up.
const TIDE: [(f64, i64); 4] = [(0.4, 2400), (0., 600), (-0.4, 2400), (0., 600)];
/// Ticks in which the tide turns from one part to the next.
const TURN: i64 = 80;
/// Bodies are looked at once in so many ticks.
const BEAT: i64 = 4;
/// How far a Heart reaches.
const REACH: f64 = 12.;
/// A Heart or a lift that hasn't ticked for so long is gone.
const LAPSE: i64 = 30;
/// One in so many blocks of a cave is turned with the tide each tick.
const STRIDE: usize = 90;
/// Marks bodies whose own fall is off, so that they get it back even after the world was closed.
pub(super) const LIGHT: &str = "deepwild.light";
/// What falls and isn't alive.
const THINGS: [&str; 9] = [
    "minecraft:item",
    "minecraft:experience_orb",
    "minecraft:arrow",
    "minecraft:spectral_arrow",
    "minecraft:snowball",
    "minecraft:ender_pearl",
    "minecraft:tnt",
    "minecraft:minecart",
    "minecraft:chest_minecart",
];
const LOFTITE: [&str; 2] = ["deepwild:loftite", "deepwild:loftite_block"];
/// How fast the Weightless effect lifts a mob off the ground.
const LIFTS: f64 = 0.16;
/// Loftite that rose this high is gone.
const SKY: f64 = 400.;

/// The pull of the caves at a time of the world.
pub fn tide(time: i64) -> f64 {
    let whole: i64 = TIDE.iter().map(|(_, ticks)| ticks).sum();
    let mut left = time.rem_euclid(whole);
    let mut before = TIDE[3].0;
    for (pull, ticks) in TIDE {
        if left < ticks {
            let t = (left as f64 / TURN as f64).min(1.);
            return before + (pull - before) * t * t * (3. - 2. * t);
        }
        left -= ticks;
        before = pull;
    }
    before
}

/// How blocks show a pull.
pub fn way(pull: f64) -> &'static str {
    match pull {
        pull if pull > 0.12 => "down",
        pull if pull < -0.12 => "up",
        _ => "still",
    }
}

/// The pull around a Heart with this much redstone power: from usual over none to the other way round.
fn bent(power: i32) -> f64 {
    let power = f64::from(power);
    if power < 9. { 1. - power / 8. } else { -(power - 8.) / 7. }
}

struct Hall {
    place: Place,
    cave: Arc<OnceLock<Layout>>,
    /// Blocks that turn with the tide.
    leaning: Vec<Pos>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Heart { pull: f64 },
    Lift { up: bool },
}

#[derive(Clone, Copy)]
struct Source {
    dimension: LevelDimension,
    pos: Pos,
    kind: Kind,
    until: i64,
}

#[derive(Default)]
struct Field {
    halls: Vec<Hall>,
    sources: Vec<Source>,
    /// Who doesn't have the pull of the world now, and what pulls them instead.
    held: HashMap<EntityRef, f64>,
    /// Who has just come into a level.
    joined: Vec<u32>,
    /// Mobs that the Weightless effect holds.
    afloat: HashSet<EntityRef>,
}

static FIELD: Mutex<Option<Field>> = Mutex::new(None);

fn field() -> MutexGuard<'static, Option<Field>> {
    FIELD.lock().unwrap_or_else(PoisonError::into_inner)
}
fn with<T>(f: impl FnOnce(&mut Field) -> T) -> T {
    f(field().get_or_insert_default())
}
pub fn clear() {
    *field() = None;
}

/// Where the caves are that have been loaded.
pub(super) fn places() -> Vec<Place> {
    with(|field| field.halls.iter().map(|hall| hall.place).collect())
}

/// Whether a block lies in the open part of a cave.
pub(super) fn inside(h: &dyn Host, l: LevelRef, at: Pos) -> bool {
    let sways = |hall: &Hall| hall.cave.get().is_some_and(|cave| cave.sways(hall.place.local(at)));
    l.dimension().id(h).is_some_and(|id| id.to_string() == "minecraft:overworld") && with(|field| field.halls.iter().any(sways))
}

/// A cave of a chunk that was loaded.
pub fn found(pieces: &[Compound]) {
    let Some(place) = pieces.first().and_then(Place::read) else { return };
    if with(|field| field.halls.iter().any(|hall| hall.place == place)) {
        return;
    }
    let cave = Layout::drawn().get(place.seed);
    let leaning = cave.get_or_init(|| Layout::new(place.seed as u64)).leaning.iter().map(|at| place.world(*at)).collect();
    with(|field| field.halls.push(Hall { place, cave, leaning }));
}

fn is(dimension: LevelDimension, name: &str) -> bool {
    match dimension {
        LevelDimension::Overworld => name == "minecraft:overworld",
        LevelDimension::Nether => name == "minecraft:the_nether",
        LevelDimension::End => name == "minecraft:the_end",
        LevelDimension::Custom(_) => !name.starts_with("minecraft:"),
    }
}
fn middle(pos: Pos) -> Point {
    pos.map(|n| f64::from(n) + 0.5)
}
fn spot(pos: BlockPos) -> Pos {
    [pos.x, pos.y, pos.z]
}
fn cell(at: Point) -> Pos {
    at.map(|n| n.floor() as i32)
}

impl Field {
    /// The pull at a point, without lifts. `None` is that of the world.
    fn pull(&self, dimension: &str, at: Point, now: i64) -> Option<f64> {
        let far = |source: &Source| crate::mobs::distance(middle(source.pos), at);
        let hearts = self.sources.iter().filter(|source| is(source.dimension, dimension));
        let hearts = hearts.filter_map(|source| match source.kind {
            Kind::Heart { pull } => Some((far(source), pull)),
            Kind::Lift { .. } => None,
        });
        if let Some((_, pull)) = hearts.filter(|(far, _)| *far < REACH).min_by(|a, b| a.0.total_cmp(&b.0)) {
            return Some(pull);
        }
        let inside = |hall: &Hall| hall.cave.get().is_some_and(|cave| cave.sways(hall.place.local(cell(at))));
        (dimension == "minecraft:overworld" && self.halls.iter().any(inside)).then(|| tide(now))
    }
    /// Boxes in which bodies may feel something else than the world.
    fn areas(&self, dimension: &str) -> Vec<[Point; 2]> {
        let halls = self.halls.iter().filter(|_| dimension == "minecraft:overworld").map(|hall| {
            let [a, b] = [[0; 3], super::layout::SIZE].map(|at| hall.place.world(at));
            [std::array::from_fn(|i| f64::from(a[i].min(b[i]))), std::array::from_fn(|i| f64::from(a[i].max(b[i])))]
        });
        let hearts = self.sources.iter().filter(|source| is(source.dimension, dimension) && matches!(source.kind, Kind::Heart { .. }));
        halls.chain(hearts.map(|heart| [-REACH, REACH].map(|by| middle(heart.pos).map(|n| n + by)))).collect()
    }
}

/// Belongs to `level_tick_post` on the server.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h) else { return };
    let Some(dimension) = l.dimension().id(h).map(|id| id.to_string()) else { return };
    if dimension == "minecraft:overworld" {
        lean(h, l, now);
    }
    fall(h, l);
    if now % BEAT != 0 {
        return;
    }
    welcome(h);
    let (areas, lifts) = with(|field| {
        field.sources.retain(|source| !is(source.dimension, &dimension) || source.until > now);
        let lifts = field.sources.iter().filter(|source| is(source.dimension, &dimension));
        let lifts = lifts.filter_map(|source| if let Kind::Lift { up } = source.kind { Some((source.pos, up)) } else { None });
        (field.areas(&dimension), lifts.collect::<Vec<_>>())
    });
    let mut pulls = HashMap::new();
    for [low, high] in areas {
        for body in l.entities_in(h, low, high).unwrap_or_default() {
            if let Some([x, y, z]) = body.position(h)
                && let Some(pull) = with(|field| field.pull(&dimension, [x, y + 0.5, z], now))
            {
                pulls.insert(body, pull);
            }
        }
    }
    for (pos, up) in lifts {
        let top = lift::top(h, l, pos);
        let [low, high] = [[pos[0], pos[1] + 1, pos[2]], [pos[0] + 1, top, pos[2] + 1]].map(|at| at.map(f64::from));
        for body in l.entities_in(h, low, high).unwrap_or_default() {
            pulls.insert(body, 0.);
            // A player's own game moves them, see `lift::ride`.
            if let (Some(at), Some([x, y, z])) = (body.position(h), body.velocity(h))
                && !is_player(h, body)
            {
                body.set_velocity(h, [x, lift::speed(y, at[1], f64::from(top), up, BEAT), z]);
            }
        }
    }
    // Players come and go, so nobody has to tell about them.
    for body in l.online_players(h).unwrap_or_default().into_iter().map(PlayerRef::entity) {
        if weightless(h, body) {
            pulls.insert(body, 0.);
        }
    }
    for body in with(|field| field.afloat.clone()) {
        if body.level(h).is_some_and(|level| level.dimension() == l.dimension()) {
            pulls.insert(body, 0.);
        }
    }
    let light = rise(h, l);
    pulls.retain(|body, _| !light.contains(body));
    pulls.retain(|body, pull| hold(h, *body, *pull));
    let gone: Vec<_> = with(|field| {
        let gone = field.held.keys().filter(|body| !pulls.contains_key(body)).copied().collect();
        field.held.extend(pulls);
        gone
    });
    for body in gone {
        // Bodies of other levels are looked at when those tick.
        if body.level(h).is_none_or(|level| level.dimension() == l.dimension()) {
            release(h, body);
            with(|field| field.held.remove(&body));
        }
    }
}

fn id() -> Option<Identifier> {
    Identifier::parse("deepwild:tide").ok()
}

fn is_player(h: &dyn Host, body: EntityRef) -> bool {
    body.kind(h).is_some_and(|kind| kind.id(h) == "minecraft:player")
}

/// Gives a body its pull. False if it can't be pulled.
fn hold(h: &mut dyn ServerHost, body: EntityRef, pull: f64) -> bool {
    if is_player(h, body) {
        let (living, Some(id)) = (LivingRef::new(body), id()) else { return false };
        let amount = USUAL * (pull - 1.);
        let old = living.attribute_modifiers(h, GRAVITY).and_then(|all| all.iter().find(|m| m.id == id).map(|m| m.amount));
        if old.is_none_or(|old| (old - amount).abs() > 1e-4) {
            living.remove_attribute_modifier(h, GRAVITY, &id);
            let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddValue);
            living.add_attribute_modifier(h, GRAVITY, modifier, ModifierLifetime::Transient);
        }
        return true;
    }
    // Mobs don't heed the attribute, so `fall` moves them like things.
    let falls = h.living(body).is_some() || body.kind(h).is_some_and(|kind| THINGS.contains(&&*kind.id(h)));
    let light = body.tags(h).is_some_and(|tags| tags.iter().any(|tag| tag == LIGHT));
    // What flies by itself goes on doing so.
    if !falls || !light && body.no_gravity(h) != Some(false) {
        return false;
    }
    if !light {
        body.add_tag(h, LIGHT);
        body.set_no_gravity(h, true);
    }
    true
}
fn release(h: &mut dyn ServerHost, body: EntityRef) {
    if is_player(h, body) {
        if let Some(id) = id() {
            LivingRef::new(body).remove_attribute_modifier(h, GRAVITY, &id);
        }
    } else if body.remove_tag(h, LIGHT) {
        body.set_no_gravity(h, false);
    }
}

/// Pulls everything but players, whose own games do that.
fn fall(h: &mut dyn ServerHost, l: LevelRef) {
    for (body, pull) in with(|field| field.held.clone()) {
        if pull != 0.
            && !is_player(h, body)
            && body.level(h).is_some_and(|level| level.dimension() == l.dimension())
            && let Some([x, y, z]) = body.velocity(h)
        {
            let usual = if h.living(body).is_some() { USUAL } else { USUAL / 2. };
            body.set_velocity(h, [x, y - usual * pull, z]);
        }
    }
}

/// Belongs to `entity_join_level`.
pub fn joined(body: u32) {
    with(|field| field.joined.push(body));
}
/// Takes up bodies that were light when they were saved.
fn welcome(h: &dyn Host) {
    for body in with(|field| std::mem::take(&mut field.joined)).into_iter().filter_map(|id| h.entity(id)) {
        if body.tags(h).is_some_and(|tags| tags.iter().any(|tag| tag == LIGHT)) {
            let floats = weightless(h, body);
            with(|field| {
                field.held.insert(body, 0.);
                if floats {
                    field.afloat.insert(body);
                }
            });
        }
    }
}

/// Loftite falls up wherever it is. Gives back what does.
fn rise(h: &mut dyn ServerHost, l: LevelRef) -> HashSet<EntityRef> {
    let mut light = HashSet::new();
    for (body, stack) in l.item_entities(h).unwrap_or_default() {
        if !LOFTITE.contains(&&*stack.item().id(h)) {
            continue;
        }
        light.insert(body);
        let (Some([x, y, z]), Some(at)) = (body.velocity(h), body.position(h)) else { continue };
        if at[1] > SKY {
            body.remove(h, RemovalReason::Discarded);
            continue;
        }
        body.set_no_gravity(h, true);
        body.set_velocity(h, [x, (y + 0.06).min(0.18), z]);
    }
    light
}

/// Turns some of the blocks of the caves with the tide, so that it runs through a hall.
fn lean(h: &mut dyn ServerHost, l: LevelRef, now: i64) {
    let turn = now.rem_euclid(STRIDE as i64) as usize;
    let some: Vec<Pos> =
        with(|field| field.halls.iter().flat_map(|hall| hall.leaning.iter().skip(turn).step_by(STRIDE).copied()).collect());
    for pos in some {
        let pull = with(|field| field.pull("minecraft:overworld", middle(pos), now)).unwrap_or(1.);
        let Some(state) = l.block_state(h, pos).and_then(|state| h.block_state_string(state)) else { continue };
        if let Some(turned) = turned(&state, way(pull)).and_then(|state| h.block_state_id(&state)) {
            let _ = l.set_block(h, pos, turned, BlockUpdateFlags::CLIENTS);
        }
    }
}
/// The state of a block with another `way`, if it has one and that changes it.
fn turned(state: &str, way: &str) -> Option<String> {
    let (before, rest) = state.split_once("way=")?;
    let end = rest.find([',', ']'])?;
    (&rest[..end] != way).then(|| format!("{before}way={way}{}", &rest[end..]))
}

/// Whether a fall of this body does no harm.
pub fn soft(e: &LivingIncomingDamageEvent<'_>) -> bool {
    e.source.damage_type == "minecraft:fall" && with(|field| field.held.keys().any(|body| body.id() as i32 == e.entity))
}

fn weightless(h: &dyn Host, body: EntityRef) -> bool {
    LivingRef::new(body).effects(h).is_some_and(|all| all.iter().any(|effect| effect.id.id(h) == WEIGHTLESS))
}

/// Belongs to `mob_effect_added`.
pub fn float(h: &mut dyn ServerHost, e: &MobEffectAddedEvent) {
    if e.effect.id(h) != WEIGHTLESS {
        return;
    }
    let Some(body) = e.entity.and_then(|id| h.entity(id as u32)) else { return };
    if !is_player(h, body) && with(|field| field.afloat.insert(body)) && hold(h, body, 0.) {
        // Whoever has no say in it is lifted off the ground.
        let [x, _, z] = body.velocity(h).unwrap_or_default();
        body.set_velocity(h, [x, LIFTS, z]);
    }
}
/// Belongs to the end of an effect, however it came.
pub fn land(h: &dyn Host, body: LivingRef, effect: EffectKey) {
    if effect.id(h) == WEIGHTLESS {
        with(|field| field.afloat.remove(&body.entity()));
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [("ring_heart", Part::Heart), ("gravity_lift", Part::Lift)] {
        let key = r.block_key(&format!("deepwild:{name}"));
        r.block_part(key, kind);
    }
    for name in ["hollow_umbrite", "dusty_umbrite", "silver_threads"] {
        let key = r.block_key(&format!("deepwild:{name}"));
        r.block_part(key, Leaning);
    }
}

/// Blocks that bend the pull. They tick by themselves and say that they are still there.
enum Part {
    Heart,
    Lift,
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        level.schedule_block_tick(spot(e.pos), e.state.block(), 1);
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        let pos = spot(e.pos);
        // The Heart of a cave follows its tide until somebody takes it home.
        if level.state_property(e.state, "wild") == Some("true") {
            return Flow::Continue;
        }
        let power = level.best_neighbor_signal(pos);
        let (kind, shows) = match self {
            Self::Heart => (Kind::Heart { pull: bent(power) }, way(bent(power))),
            Self::Lift => (Kind::Lift { up: power == 0 }, if power == 0 { "up" } else { "down" }),
        };
        if let Some(now) = level.game_time() {
            with(|field| {
                field.sources.retain(|source| source.pos != pos || source.dimension != e.dimension);
                field.sources.push(Source { dimension: e.dimension, pos, kind, until: now + LAPSE });
            });
        }
        if level.state_property(e.state, "way") != Some(shows)
            && let Some(state) = level.state_with_property(e.state, "way", shows)
        {
            level.set_block(pos, state, BlockUpdateFlags::CLIENTS);
        }
        level.schedule_block_tick(pos, e.state.block(), 10);
        Flow::Continue
    }
}

/// Dust and threads. In a cave `lean` turns them, anywhere else they feel it after a while.
struct Leaning;

/// The side that a block of threads hangs or stands on.
fn holds(level: &dyn LevelHost, pos: BlockPos, state: BlockState) -> Option<bool> {
    let hangs = level.state_property(state, "hangs")? == "true";
    let (by, face) = if hangs { (1, BlockFace::Down) } else { (-1, BlockFace::Up) };
    level.face_sturdy([pos.x, pos.y + by, pos.z], face, SupportType::Center)
}

#[mod_api::horizon_part]
impl BlockPart for Leaning {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        level.state_property(e.state, "hangs")?;
        let hangs = match e.context.face {
            Direction::Down => "true",
            Direction::Up => "false",
            _ => return Some(None),
        };
        Some(level.state_with_property(e.state, "hangs", hangs))
    }
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        holds(level, e.pos, e.state)
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if holds(level, e.pos, e.state)? { None } else { level.block_state_id("minecraft:air") }
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let (pos, Some(now)) = (spot(e.pos), level.game_time()) else { return Flow::Continue };
        let name = match e.dimension {
            LevelDimension::Overworld => "minecraft:overworld",
            LevelDimension::Nether => "minecraft:the_nether",
            LevelDimension::End => "minecraft:the_end",
            LevelDimension::Custom(_) => "",
        };
        let shows = way(with(|field| field.pull(name, middle(pos), now)).unwrap_or(1.));
        if level.state_property(e.state, "way") != Some(shows)
            && let Some(state) = level.state_with_property(e.state, "way", shows)
        {
            level.set_block(pos, state, BlockUpdateFlags::CLIENTS);
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tide_turns_without_a_jump() {
        let whole: i64 = TIDE.iter().map(|(_, ticks)| ticks).sum();
        for time in 0..whole {
            assert!((tide(time + 1) - tide(time)).abs() < 0.01, "{time}");
        }
        assert_eq!([1000, 2900, 4000, 5900].map(|time| way(tide(time))), ["down", "still", "up", "still"]);
        assert_eq!(tide(whole * 7 + 1000), tide(1000));
    }

    #[test]
    fn redstone_turns_a_heart_from_usual_to_the_other_way() {
        assert_eq!([0, 8, 15].map(bent), [1., 0., -1.]);
        assert!((0..15).all(|power| bent(power + 1) < bent(power)));
    }

    #[test]
    fn a_block_turns_only_when_it_has_to() {
        let state = "deepwild:silver_threads[hangs=true,way=down]";
        assert_eq!(turned(state, "up").as_deref(), Some("deepwild:silver_threads[hangs=true,way=up]"));
        assert_eq!(turned(state, "down"), None);
        assert_eq!(turned("deepwild:noctite", "up"), None);
    }

    #[test]
    fn a_heart_is_stronger_than_the_world_only_around_it() {
        let heart = |pos, pull| Source { dimension: LevelDimension::Nether, pos, kind: Kind::Heart { pull }, until: 9 };
        let field = Field { sources: vec![heart([0, 9, 0], -1.), heart([14, 9, 0], 0.)], ..Field::default() };
        let pull = |at| field.pull("minecraft:the_nether", at, 0);
        assert_eq!([pull([2., 9., 0.]), pull([13., 9., 0.]), pull([0., 40., 0.])], [Some(-1.), Some(0.), None]);
        assert_eq!(field.pull("minecraft:the_end", [2., 9., 0.], 0), None);
    }
}
