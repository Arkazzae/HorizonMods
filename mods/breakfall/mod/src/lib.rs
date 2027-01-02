//! Host-only harvesting. Player actions and short-lived visual effects have
//! different lifetimes: a player can leave while their tree is still falling.
mod crops;
mod effects;
pub mod harvest_access;
mod options;
mod physics;
pub mod server_activity;
mod tree;
mod vein;

use glam::DVec3;
use mod_api::*;
use options::Feature;
use std::collections::HashMap;
use std::sync::Mutex;

type Pos = [i32; 3];

fn center(pos: Pos) -> DVec3 {
    DVec3::from_array(pos.map(f64::from)) + 0.5
}

enum Kind {
    Tree(String),
    Crops,
    Ore(vein::Wave),
}

impl Kind {
    fn feature(&self) -> Feature {
        match self {
            Self::Tree(_) => Feature::Trees,
            Self::Crops => Feature::Crops,
            Self::Ore(_) => Feature::Veins,
        }
    }
}

struct Job {
    cut: Cut,
    kind: Kind,
}

struct Cut {
    level: LevelRef,
    origin: Pos,
    original: BlockState,
    eye: DVec3,
    tool: ItemKey,
    slot: usize,
}

fn available(h: &mut dyn ServerHost, player: PlayerRef, feature: Feature) -> bool {
    use server_activity::{CRYSTAL, RESCUE, RIDE};
    let id = player.uuid();
    let dim = h.dimension();
    if dim == "heknockstwice:krampus_realm" || dim.starts_with("heknockstwice:solitude/") {
        return false;
    }
    for flag in [&RESCUE, &CRYSTAL, &RIDE] {
        if h.is_loaded(flag.namespace) && flag.has(h, Holder::Player(id)) != Ok(false) {
            return false;
        }
    }
    feature.enabled(h, player)
}

fn ready(h: &dyn ServerHost, p: PlayerRef) -> bool {
    matches!(
        p.game_mode(h),
        Some(GameMode::Survival | GameMode::Adventure)
    ) && p.entity().is_shift_key_down(h) == Some(false)
        && p.entity().is_alive(h) == Some(true)
}

impl Job {
    fn start(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) -> Option<(u128, Self)> {
        let meta = h.block_states();
        let name = meta.name(e.state.block()).ok()?;
        let mut origin = e.pos;
        let (kind, tag, suffix) = if let Some(species) = tree::wood(name)
            && e.state.property(&meta, "axis") == Ok(Some("y"))
        {
            (Kind::Tree(species.to_owned()), "minecraft:axes", "_axe")
        } else if let Some(foot) = crops::foot(h, e.state, e.pos) {
            origin = foot;
            (Kind::Crops, "minecraft:hoes", "_hoe")
        } else {
            (
                Kind::Ore(vein::Wave::new(e.pos, vein::ore(name)?)),
                "minecraft:pickaxes",
                "_pickaxe",
            )
        };
        let p = h.acting_player()?;
        let tool = LivingRef::new(p.entity()).hand_item(h, Hand::Main)?.item();
        let tagged = Identifier::parse(tag)
            .ok()
            .and_then(|id| h.tags().key(&id))
            .and_then(|key| h.tags().is_in_tag(tool, key))
            == Some(true);
        if (!tagged && !tool.id(h).ends_with(suffix))
            || !ready(h, p)
            || p.has_correct_tool_for_drops(h, e.state) != Some(true)
            || !available(h, p, kind.feature())
        {
            return None;
        }
        Some((
            p.uuid(),
            Self {
                kind,
                cut: Cut {
                    level: p.entity().level(h)?,
                    origin,
                    original: e.state,
                    eye: p.entity().eye_position(h)?.into(),
                    slot: p.selected_slot(h)?,
                    tool,
                },
            },
        ))
    }
}
impl Cut {
    fn equipped(&self, h: &dyn ServerHost, p: PlayerRef) -> bool {
        p.selected_slot(h) == Some(self.slot)
            && LivingRef::new(p.entity())
                .hand_item(h, Hand::Main)
                .map(|s| s.item())
                == Some(self.tool)
    }

    // Never synthesize loot or repair a tool. Each extra block runs through
    // the same protection, enchantment, wear and XP hooks as the first.
    fn mine(&self, h: &mut dyn ServerHost, p: PlayerRef, pos: Pos) -> bool {
        self.equipped(h, p)
            && p.may_interact(h, pos) == Some(true)
            && p.destroy_block(h, pos, false)
    }
}
impl Job {
    fn tick(&mut self, h: &mut dyn ServerHost, id: u128, fx: &mut effects::Effects) -> bool {
        let Some(p) = h.player(id) else { return false };
        if p.entity().level(h) != Some(self.cut.level)
            || !ready(h, p)
            || !self.cut.equipped(h, p)
            || !available(h, p, self.kind.feature())
            || p.entity()
                .position(h)
                .is_none_or(|at| center(self.cut.origin).distance_squared(at.into()) > 100.)
        {
            return false;
        }
        match &mut self.kind {
            Kind::Tree(species) => tree::fell(h, p, &self.cut, species, fx),
            Kind::Crops => crops::harvest(h, p, &self.cut),
            Kind::Ore(wave) => return wave.tick(h, p, &self.cut, fx),
        }
        false
    }
}

#[derive(Default)]
struct Scene {
    jobs: HashMap<u128, Job>,
    effects: effects::Effects,
}

#[derive(Default)]
struct Breakfall {
    scenes: Mutex<HashMap<String, Scene>>,
}

impl Breakfall {
    fn leave(&self, id: u128) {
        if let Ok(mut scenes) = self.scenes.try_lock() {
            for scene in scenes.values_mut() {
                scene.jobs.remove(&id);
            }
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Breakfall {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        effects::register(r);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, e: &mut RegisterCommandsEvent<'_>) {
        options::register(e);
    }
    fn run_mod_command(&self, h: &mut dyn ServerHost, e: &mut RunModCommandEvent<'_>) -> Flow {
        options::run(h, e)
    }
    fn player_destroyed_block(&self, h: &mut dyn ServerHost, e: &mut PlayerDestroyedBlockEvent) {
        // Nested destroy_block notifications arrive with the lock already held.
        if let Ok(mut scenes) = self.scenes.try_lock()
            && let Some((id, job)) = Job::start(h, e)
        {
            scenes
                .entry(h.dimension().into())
                .or_default()
                .jobs
                .insert(id, job);
        }
    }

    // Let vanilla charge the initial tool wear and Essentials publish any
    // changes to access rights before continuing an ore wave.
    #[listener(priority = -100)]
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = side
            && let Ok(mut scenes) = self.scenes.try_lock()
            && let Some(scene) = scenes.get_mut(h.dimension())
        {
            scene.effects.tick(h, e.level);
            scene
                .jobs
                .retain(|&id, job| job.cut.level == e.level && job.tick(h, id, &mut scene.effects));
            scene.effects.finish_cracks(h, e.level);
        }
    }

    fn player_changed_dimension(
        &self,
        _: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        self.leave(e.player);
    }
    fn player_leaving(&self, _: &mut dyn ServerHost, e: &mut PlayerLeavingEvent<'_>) {
        self.leave(e.player);
    }
    fn player_died(&self, _: &mut dyn ServerHost, e: &mut PlayerDiedEvent<'_>) {
        self.leave(e.player);
    }
    fn level_unload(&self, h: &mut dyn ServerHost, e: &mut LevelUnloadEvent<'_>) {
        if let Ok(mut scenes) = self.scenes.try_lock()
            && let Some(mut scene) = scenes.remove(e.dimension)
        {
            scene.effects.clear(h);
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        self.scenes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
}
