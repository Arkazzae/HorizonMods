//! What grows in the dark water. Buds and bells hold air that somebody can breathe, and get it back in time.
use super::{breath, pull};
use crate::{Pos, place::mix};
use mod_api::*;
use std::sync::OnceLock;

const KELP: &str = "deepwild:star_kelp";
pub const BUD: &str = "deepwild:star_bud";
const RIBBON: &str = "deepwild:ribbon_weed";
const WORMS: &str = "deepwild:tube_worms";
const BELL: &str = "deepwild:air_bell";
const STEM: &str = "deepwild:air_bell_stem";
const VENT: &str = "deepwild:vent";
const WATER: &str = "minecraft:water";
const RISING: &str = "minecraft:bubble_column";

/// A dark bud opens again after about so many random ticks, and a bright one grows on after so many.
const OPENS: i32 = 5;
const GROWS: i32 = 9;
/// Ticks until a bell has caught one more breath.
const CATCHES: i32 = 400;

struct Keys {
    vent: BlockKey,
    smoke: ParticleKey,
    bubble: ParticleKey,
}
static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    for (id, plant) in [(KELP, Plant::Kelp), (BUD, Plant::Bud), (RIBBON, Plant::Ribbon), (WORMS, Plant::Worms), (BELL, Plant::Bell), (STEM, Plant::Stem)] {
        let key = r.block_key(id);
        r.block_part(key, plant);
    }
    let vent = r.block_key(VENT);
    r.block_part(vent, Vent);
    let _ = KEYS.set(Keys { vent, smoke: r.particle_key("minecraft:squid_ink"), bubble: r.particle_key("minecraft:bubble") });
}

fn spot(BlockPos { x, y, z }: BlockPos) -> Pos {
    [x, y, z]
}
fn roll(level: &mut dyn LevelRandomHost, n: i32) -> i32 {
    let Some(mut random) = level.random() else { return 1 };
    let rolled = random.next_int_bound(n).unwrap_or_default();
    level.set_random(random);
    rolled
}
fn name(level: &dyn LevelHost, at: Pos) -> Option<&str> {
    level.state_block(level.block_state(at)?)
}
/// Water that a plant can share its block with.
fn is_wet(level: &dyn LevelHost, at: Pos) -> bool {
    name(level, at) == Some(WATER)
}
fn told() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plant {
    Kelp,
    Bud,
    Ribbon,
    Worms,
    Bell,
    Stem,
}
impl Plant {
    fn hangs(self) -> bool {
        matches!(self, Self::Bell | Self::Stem)
    }
    /// What it can hold on to besides rock.
    fn mates(self) -> &'static [&'static str] {
        match self {
            Self::Kelp | Self::Bud => &[KELP],
            Self::Bell | Self::Stem => &[STEM],
            Self::Ribbon | Self::Worms => &[],
        }
    }
    fn holds(self, level: &dyn LevelHost, [x, y, z]: Pos, state: Option<BlockState>) -> Option<bool> {
        let (by, face) = if self.hangs() { (1, BlockFace::Down) } else { (-1, BlockFace::Up) };
        let base = [x, y + by, z];
        if self == Self::Ribbon && state.and_then(|state| level.state_property(state, "half")) == Some("upper") {
            return Some(level.block_state(base).is_some_and(|below| level.state_block(below) == Some(RIBBON) && level.state_property(below, "half") == Some("lower")));
        }
        if name(level, base).is_some_and(|name| self.mates().contains(&name)) {
            return Some(true);
        }
        level.face_sturdy(base, face, SupportType::Center)
    }
    fn placed(self, level: &dyn LevelHost, at: Pos) -> Option<BlockState> {
        let state = match self {
            Self::Kelp | Self::Stem => return None,
            Self::Bud => format!("{BUD}[lit=true,waterlogged=true]"),
            Self::Worms => format!("{WORMS}[waterlogged=true]"),
            Self::Bell => format!("{BELL}[air=3,waterlogged=true]"),
            Self::Ribbon => {
                let flow = pull::flow(at.map(|v| f64::from(v) + 0.5));
                let way = flow.map_or("none", |[x, _, z]| match (x.abs() > z.abs(), x > 0., z > 0.) {
                    (true, true, _) => "east",
                    (true, false, _) => "west",
                    (false, _, true) => "south",
                    _ => "north",
                });
                format!("{RIBBON}[half=lower,flow={way},waterlogged=true]")
            }
        };
        level.block_state_id(&state)
    }
}
#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        self.holds(level, spot(e.pos), Some(e.state))
    }
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        // They only live in water that stands still.
        let at = spot(e.context.pos);
        let fits = is_wet(level, at) && self.holds(level, at, None) == Some(true);
        Some(if fits { self.placed(level, at) } else { None })
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        // The game lets it drop, and leaves the water.
        if self.holds(level, spot(e.pos), Some(e.state))? { None } else { level.block_state_id("minecraft:air") }
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        let [x, y, z] = spot(e.pos);
        let above = [x, y + 1, z];
        if *self == Self::Ribbon
            && level.state_property(e.state, "half") == Some("lower")
            && is_wet(level, above)
            && let Some(flow) = level.state_property(e.state, "flow")
            && let Some(top) = level.block_state_id(&format!("{RIBBON}[half=upper,flow={flow},waterlogged=true]"))
        {
            level.set_block(above, top, told());
        }
        if *self == Self::Bell && level.state_property(e.state, "air") != Some("3") {
            level.schedule_block_tick([x, y, z], e.state.block(), CATCHES);
        }
        Flow::Continue
    }
    fn random_tick(&self, level: &mut dyn LevelWriteHost, e: &mut RandomTickEvent) -> Flow {
        let at = spot(e.pos);
        match self {
            Self::Bud if level.state_property(e.state, "lit") == Some("false") => {
                if roll(level, OPENS) == 0 {
                    set(level, at, e.state, "lit", "true");
                }
            }
            Self::Bud if roll(level, GROWS) == 0 => grow(level, at),
            Self::Bell => catch(level, at, e.state),
            _ => {}
        }
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        if *self == Self::Bell {
            catch(level, spot(e.pos), e.state);
        }
        Flow::Continue
    }
    fn use_without_item(&self, h: &mut dyn ServerHost, e: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let click = e.click;
        let who = h.player(click.player)?;
        let level = who.entity().level(h)?;
        if who.is_spectator(h)? || !who.may_interact(h, click.pos)? {
            return None;
        }
        let next = match self {
            Self::Bud if level.block_property(h, click.pos, "lit")? == "true" => format!("{BUD}[lit=false,waterlogged=true]"),
            Self::Bell => {
                let air: u8 = level.block_property(h, click.pos, "air")?.parse().ok()?;
                format!("{BELL}[air={},waterlogged=true]", air.checked_sub(1)?)
            }
            _ => return None,
        };
        // Nobody wastes a breath.
        if !breath::take(h, who) {
            return Some(InteractionResult::Consume);
        }
        if matches!(self, Self::Bell) {
            crate::achievements::earn(h, who, "deepwild:breath");
        }
        let next = h.block_state_id(&next)?;
        level.set_block(h, click.pos, next, told()).ok()?;
        let middle = click.pos.map(|v| f64::from(v) + 0.5);
        level.play_sound(h, "minecraft:block.bubble_column.bubble_pop", middle, SoundSource::Blocks, 1., 0.8);
        if let Some(keys) = KEYS.get() {
            level.send_particles(h, &ParticleOptions::simple(keys.bubble), None, middle, [0.25; 3], 0.05, 12);
        }
        Some(InteractionResult::SuccessServer)
    }
}
fn set(level: &mut dyn LevelWriteHost, at: Pos, state: BlockState, key: &str, value: &str) {
    if let Some(next) = level.state_with_property(state, key, value) {
        level.set_block(at, next, told());
    }
}
/// A bell catches the small bubbles that seep out of the rock.
fn catch(level: &mut dyn LevelWriteHost, at: Pos, state: BlockState) {
    let air: u8 = level.state_property(state, "air").and_then(|air| air.parse().ok()).unwrap_or(3);
    if air < 3 {
        set(level, at, state, "air", &(air + 1).to_string());
    }
}
/// The bud climbs on, until the kelp is as long as it gets in this place.
fn grow(level: &mut dyn LevelWriteHost, at @ [x, y, z]: Pos) {
    let long = (1..40).take_while(|n| name(level, [x, y - n, z]) == Some(KELP)).count() as i32;
    let most = 10 + (mix([x, 0, z]) % 22) as i32;
    if long >= most || !(1..3).all(|up| is_wet(level, [x, y + up, z])) {
        return;
    }
    let stem = level.block_state_id(&format!("{KELP}[root={},waterlogged=true]", long == 0));
    let bud = level.block_state_id(&format!("{BUD}[lit=true,waterlogged=true]"));
    if let (Some(stem), Some(bud)) = (stem, bud) {
        level.set_block([x, y + 1, z], bud, BlockUpdateFlags::CLIENTS);
        level.set_block(at, stem, told());
    }
}

/// A chimney with an open mouth blows bubbles up to the surface.
struct Vent;
impl Vent {
    fn blow(level: &mut dyn LevelWriteHost, [x, y, z]: Pos) {
        let Some(rising) = level.block_state_id(&format!("{RISING}[drag=false]")) else { return };
        let source = level.block_state_id(&format!("{WATER}[level=0]"));
        for up in 1..160 {
            let at = [x, y + up, z];
            if level.block_state(at) != source {
                break;
            }
            level.set_block(at, rising, BlockUpdateFlags::CLIENTS);
        }
    }
}
#[mod_api::horizon_part]
impl BlockPart for Vent {
    fn state_for_placement(&self, level: &dyn LevelHost, e: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let [x, y, z] = spot(e.context.pos);
        let open = matches!(name(level, [x, y + 1, z]), Some(WATER | RISING));
        Some(level.block_state_id(&format!("{VENT}[open={open},axis=y]")))
    }
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        level.schedule_block_tick(spot(e.pos), e.state.block(), 20);
        Flow::Continue
    }
    fn update_shape(&self, level: &mut dyn LevelTicksHost, e: &mut UpdateShapeEvent) -> Option<BlockState> {
        if e.direction == Direction::Up && level.state_block(e.neighbour) == Some(WATER) {
            level.schedule_block_tick(spot(e.pos), e.state.block(), 20);
        }
        None
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        if level.state_property(e.state, "open") == Some("true") {
            Self::blow(level, spot(e.pos));
        }
        Flow::Continue
    }
}
/// Belongs to `block_animate_tick`: the black smoke of the chimneys.
pub fn animate(h: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
    let Some(Keys { smoke, .. }) = KEYS.get().filter(|keys| e.state.block() == keys.vent) else { return };
    if h.block_state_string(e.state).is_none_or(|state| !state.contains("open=true")) {
        return;
    }
    for _ in 0..3 {
        let [a, b, up] = [(); 3].map(|()| f64::from(e.random.next_float()));
        let at = [f64::from(e.pos[0]) + 0.2 + 0.6 * a, f64::from(e.pos[1]) + 1.05, f64::from(e.pos[2]) + 0.2 + 0.6 * b];
        h.add_particle(&ParticleOptions::simple(*smoke), at, [(a - 0.5) * 0.04, 0.1 + 0.12 * up, (b - 0.5) * 0.04]);
    }
}
