//! Deepwild for Horizon 26.4.1.
mod achievements;
mod block_timers;
mod capling;
mod cave;
mod claims;
mod companions;
mod crystal;
mod echo;
mod flora;
mod garden;
mod grey;
mod ground;
mod halls;
mod lurker;
mod meals;
mod mob_models;
pub mod mob_rates;
mod mobs;
mod models;
mod nbt;
mod oasis;
mod ore_sight;
mod pill_bug;
mod place;
pub mod server_activity;
mod scolopendra;
mod sloth;
mod snail;
mod snatcher;
mod springs;
mod wardrobe;
mod warrens;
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
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, ID);
        flora::register(r);
        garden::register(r);
        halls::register(r);
        crystal::register(r);
        freeze::crevasse::register(r);
        meals::register(r);
        oasis::register(r, cx);
        ore_sight::register(r);
        springs::register(r);
        warrens::register(r);
        grey::register(r);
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
        let glacier = freeze::halls::Halls::new(r, freeze, fern);
        r.register_feature_type("glacier_halls", vec![], glacier);
        r.register_feature_type("deep_freeze", vec![], freeze);
    }
    fn finalize_spawn(&self, _: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if [lurker::ID, snatcher::ID, snail::ID, capling::ID, pill_bug::ID, sloth::ID, scolopendra::ID].contains(&&*e.kind)
            || warrens::bug(&e.kind)
            || oasis::fauna::is_own(&e.kind)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_join_level(&self, h: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        lurker::join(e.entity, e.kind);
        snatcher::join(e.entity, e.kind);
        snail::join(e.entity, e.kind);
        capling::join(e.entity, e.kind);
        pill_bug::join(e.entity, e.kind);
        warrens::join(e.entity, e.kind);
        sloth::join(e.entity, e.kind);
        oasis::fauna::joined(e.entity, e.kind);
        if scolopendra::join(h, e) { Flow::Continue } else { Flow::Cancel }
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        lurker::leave(e.entity);
        snatcher::leave(e.entity);
        snail::leave(e.entity);
        capling::leave(e.entity);
        pill_bug::leave(e.entity);
        warrens::leave(e.entity);
        sloth::leave(e.entity);
        scolopendra::leave(e.entity);
        oasis::fauna::left(e.entity);
    }
    fn lightning_strike(&self, h: &mut dyn ServerHost, e: &mut LightningStrikeEvent<'_>) -> Flow {
        oasis::strike(h, e);
        Flow::Continue
    }
    fn projectile_impact(&self, h: &mut dyn ServerHost, e: &mut ProjectileImpactEvent<'_>) -> Flow {
        lurker::impact(h, e);
        Flow::Continue
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        lurker::drops(h, e);
        snatcher::drops(h, e);
        snail::drops(h, e);
        capling::drops(h, e);
        pill_bug::drops(h, e);
        warrens::drops(h, e);
        sloth::drops(h, e);
        scolopendra::drops(h, e);
        oasis::fauna::drops(h, e);
        // The game asks for drops even while the world has none.
        if e.kind.starts_with("deepwild:")
            && let Some(level) = h.entity(e.entity).and_then(|mob| mob.level(h))
            && level.game_rule(h, "minecraft:mob_drops") == Ok(Some(GameRuleValue::Bool(false)))
        {
            e.drops.clear();
        }
        Flow::Continue
    }
    fn living_experience_drop(&self, _: &mut dyn ServerHost, e: &mut LivingExperienceDropEvent<'_>) -> Flow {
        warrens::experience(e);
        Flow::Continue
    }
    fn entity_interact(
        &self,
        side: HostSide<'_>,
        e: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(h) = side else { return None };
        snatcher::interact(h, e)
            .or_else(|| snail::interact(h, e))
            .or_else(|| pill_bug::interact(h, e))
            .or_else(|| warrens::interact(h, e))
            .or_else(|| sloth::interact(h, e))
            .or_else(|| oasis::fauna::interact(h, e))
    }
    fn add_pack_finders(&self, _: HostSide<'_>, e: &mut AddPackFindersEvent<'_>) {
        halls::solid::offer(e.packs);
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
        scolopendra::view::register(e);
        mob_models::register(e)
    }
    fn register_particle_providers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterParticleProvidersEvent<'_>,
    ) {
        springs::providers(e.providers);
        halls::spores::providers(e.providers);
        warrens::providers(e.providers)
    }
    fn block_animate_tick(&self, host: &mut dyn ClientHost, e: &mut BlockAnimateTickEvent<'_>) {
        springs::animate(host, e);
        halls::spores::animate(host, e);
        grey::animate(e);
        warrens::animate(host, e)
    }
    fn client_particle_added(&self, _: &dyn LoopContext, e: &mut ClientParticleAddedEvent<'_>) -> Flow {
        warrens::hold(e)
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        warrens::release(host);
        mob_models::client_tick(host);
        snatcher::swallow::client_tick(host);
        scolopendra::view::client_tick(host);
        grey::client_tick(host);
        halls::spores::client_tick(host);
        ore_sight::client_tick(host);
        companions::tick(host, ID)
    }
    fn movement_input(&self, host: &dyn ClientHost, e: &mut MovementInputEvent) {
        warrens::steer(host, e)
    }
    fn render_fog(&self, host: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
        warrens::murk(host, e)
    }
    fn register_fluid_models(&self, _: &RegistrationContext, e: &mut RegisterFluidModelsEvent<'_>) {
        warrens::looks(e)
    }
    fn register_gui_layers(&self, _: &RegistrationContext, e: &mut RegisterGuiLayersEvent<'_>) {
        halls::spores::layers(e.layers);
        snatcher::swallow::layers(e.layers);
        scolopendra::view::layers(e.layers)
    }
    fn gui_layer_draw(&self, _: &dyn ClientHost, e: &mut GuiLayerDrawEvent<'_>) {
        halls::spores::draw(e.layer, e.draw);
        snatcher::swallow::draw(e.layer, e.draw);
        scolopendra::view::draw(e.layer, e.draw)
    }
    fn mod_post_effects(&self, _: &dyn ClientHost, e: &mut ModPostEffectsEvent<'_>) {
        grey::effects(e)
    }
    fn camera_shake(&self, _: &dyn ClientHost, e: &mut CameraShakeEvent<'_>) {
        snatcher::swallow::shake(e);
        scolopendra::view::shake(e)
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        halls::spores::reset();
        warrens::reset_feelers();
        snatcher::swallow::reset();
        scolopendra::view::reset();
        grey::reset();
        ore_sight::reset()
    }
    fn render_non_living_pre(&self, _: &dyn ClientHost, e: &mut RenderNonLivingPreEvent<'_>) -> Flow {
        scolopendra::view::body(e)
    }
    fn render_level_stage(&self, _: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
        ore_sight::draw(e)
    }
    fn chunk_load(&self, _: &mut dyn ServerHost, e: &mut ChunkLoadEvent<'_>) {
        claims::loaded(e)
    }
    fn player_destroyed_block(&self, h: &mut dyn ServerHost, e: &mut PlayerDestroyedBlockEvent) {
        flora::draft(h, e);
        halls::mold::broken(h, e);
        freeze::crevasse::whale::broken(h, e);
        warrens::broke(h, e);
    }
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = side {
            claims::tick(h, e.level);
            oasis::tick(h, e.level);
            lurker::tick(h, e.level);
            snatcher::tick(h, e.level);
            snail::tick(h, e.level);
            capling::tick(h, e.level);
            pill_bug::tick(h, e.level);
            warrens::tick(h, e.level);
            sloth::tick(h, e.level);
            scolopendra::tick(h, e.level);
            block_timers::tick(h, e.level, |state| flora::advance(state).or_else(|| warrens::advance(state)));
        }
    }
    fn player_tick_post(&self, side: HostSide<'_>, e: &mut PlayerTickPostEvent) {
        if let HostSide::Server(h) = side {
            flora::nearby(h, e.player);
            meals::tick(h, e.player);
            springs::bathe(h, e.player);
            halls::mold::step(h, e.player);
            warrens::burn(h, e.player);
            warrens::startle(h, e.player);
            warrens::follow(h, e.player);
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
        if oasis::fauna::floats(e.kind, &e.source.damage_type) {
            return Flow::Cancel;
        }
        if springs::soft_landing(e) || sloth::unharmed(e) || scolopendra::unharmed(e) {
            return Flow::Cancel;
        }
        meals::damage(e);
        snail::damage(e);
        pill_bug::damage(e);
        warrens::damage(e);
        Flow::Continue
    }
    fn attack_entity(&self, h: &mut dyn ServerHost, e: &mut AttackEntityEvent<'_>) -> Flow {
        warrens::strike(h, e);
        Flow::Continue
    }
    fn sweep_attack(&self, side: HostSide<'_>, e: &mut SweepAttackEvent<'_>) -> Flow {
        if let HostSide::Server(h) = side
            && warrens::sweep(h).is_some()
        {
            e.sweeping = false;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn right_click_block(&self, side: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(h) = side
            && warrens::click(h, e.click).is_some()
        {
            *e.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }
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
        halls::clear();
        oasis::clear();
        springs::clear();
        lurker::clear();
        snatcher::clear();
        snail::clear();
        capling::clear();
        pill_bug::clear();
        warrens::clear();
        sloth::clear();
        scolopendra::clear();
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
