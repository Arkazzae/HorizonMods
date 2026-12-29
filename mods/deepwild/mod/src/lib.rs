//! Deepwild for Horizon 26.4.1.
mod block_timers;
mod claims;
mod companions;
mod echo;
mod flora;
mod garden;
mod ground;
mod lurker;
mod meals;
mod mob_models;
pub mod mob_rates;
mod mobs;
mod models;
mod nbt;
pub mod server_activity;
mod snail;
mod snatcher;
mod springs;
mod surface;
const MOD_ID: &str = ID;
const ID: &str = "deepwild";
mod freeze;

use mod_api::*;

type Pos = [i32; 3];
const ICE: &str = "deepwild:echo_ice";
const MOSS: &str = "deepwild:frost_moss";
const FLOWER: &str = "deepwild:frost_flower";

#[derive(Default)]
struct Deepwild;

#[mod_api::horizon_mod]
impl Hooks for Deepwild {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, ID);
        flora::register(r);
        garden::register(r);
        springs::register(r);
        for name in flora::ALL {
            let key = r.block_key(name);
            r.block_part(key, flora::Plant(name));
        }
        let ice = r.block_key(ICE);
        let moss = r.block_key(MOSS);
        let flower = r.block_key(FLOWER);
        r.block_part(ice, echo::Ice);
        r.block_part(moss, FrostPlant);
        r.block_part(flower, FrostPlant);
        let fern = r.block_key("deepwild:ice_fern");
        r.block_part(fern, FrostPlant);
        let freeze = freeze::DeepFreeze::new(r, ice, moss, flower);
        let halls = freeze::halls::Halls::new(r, freeze, fern);
        r.register_feature_type("glacier_halls", vec![], halls);
        r.register_feature_type("deep_freeze", vec![], freeze);
    }
    fn finalize_spawn(&self, _: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if [lurker::ID, snatcher::ID, snail::ID].contains(&&*e.kind) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        lurker::join(e.entity, e.kind);
        snatcher::join(e.entity, e.kind);
        snail::join(e.entity, e.kind);
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        lurker::leave(e.entity);
        snatcher::leave(e.entity);
        snail::leave(e.entity);
    }
    fn projectile_impact(&self, h: &mut dyn ServerHost, e: &mut ProjectileImpactEvent<'_>) -> Flow {
        lurker::impact(h, e);
        Flow::Continue
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        lurker::drops(h, e);
        snatcher::drops(h, e);
        snail::drops(h, e);
        Flow::Continue
    }
    fn entity_interact(
        &self,
        side: HostSide<'_>,
        e: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(h) = side else { return None };
        snatcher::interact(h, e).or_else(|| snail::interact(h, e))
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        snatcher::swallow::setup();
        companions::setup(host, ID);
        mob_models::load_clips(host)
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        mob_models::load_clips(host)
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        mob_models::register(e)
    }
    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        springs::providers(e.providers)
    }
    fn block_animate_tick(&self, host: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
        springs::animate(host, e)
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        mob_models::client_tick(host);
        snatcher::swallow::client_tick(host);
        companions::tick(host, ID)
    }
    fn register_gui_layers(&self, _: &RegistrationContext, e: &mut RegisterGuiLayersEvent<'_>) {
        snatcher::swallow::layers(e.layers)
    }
    fn gui_layer_draw(&self, _: &dyn ClientHost, e: &mut GuiLayerDrawEvent<'_>) {
        snatcher::swallow::draw(e.layer, e.draw)
    }
    fn camera_shake(&self, _: &dyn ClientHost, e: &mut CameraShakeEvent<'_>) {
        snatcher::swallow::shake(e)
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        snatcher::swallow::reset()
    }
    fn chunk_load(&self, _: &mut dyn ServerHost, e: &mut ChunkLoadEvent<'_>) {
        claims::loaded(e)
    }
    fn player_destroyed_block(&self, h: &mut dyn ServerHost, e: &mut PlayerDestroyedBlockEvent) {
        flora::draft(h, e)
    }
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = side {
            claims::tick(h, e.level);
            lurker::tick(h, e.level);
            snatcher::tick(h, e.level);
            snail::tick(h, e.level);
            block_timers::tick(h, e.level, flora::advance);
        }
    }
    fn player_tick_post(&self, side: HostSide<'_>, e: &mut PlayerTickPostEvent) {
        if let HostSide::Server(h) = side {
            flora::nearby(h, e.player);
            meals::tick(h, e.player);
            springs::bathe(h, e.player);
        }
    }
    fn living_entity_use_item_finish(
        &self,
        side: HostSide<'_>,
        e: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        if let HostSide::Server(h) = side {
            meals::finish(h, e);
            springs::finish(h, e);
        }
    }
    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        e: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if e.kind == lurker::ID && e.source.damage_type == "minecraft:fall" {
            return Flow::Cancel;
        }
        if springs::soft_landing(e) {
            return Flow::Cancel;
        }
        meals::damage(e);
        snail::damage(e);
        Flow::Continue
    }
    fn right_click_item(&self, side: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(h) = side
            && springs::fill(h, e.click).is_some()
        {
            *e.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        meals::clear(Some(e.player))
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        claims::clear();
        springs::clear();
        lurker::clear();
        snatcher::clear();
        snail::clear();
        meals::clear(None)
    }
}

struct FrostPlant;

fn supported(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> Option<bool> {
    let below = level.block_state([x, y - 1, z])?;
    Some(matches!(
        level.state_block(below)?,
        "minecraft:packed_ice" | "minecraft:blue_ice" | ICE | "minecraft:calcite"
    ))
}

#[mod_api::horizon_part]
impl BlockPart for FrostPlant {
    fn can_survive(&self, level: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        supported(level, e.pos)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if supported(level, e.pos)? {
            None
        } else {
            level.block_state_id("minecraft:air")
        }
    }
}
