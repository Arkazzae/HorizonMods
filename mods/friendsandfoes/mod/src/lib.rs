mod achievements;
mod boots;
mod burrow;
mod companions;
mod compat;
mod crawl;
mod family;
mod field;
mod mob_models;
pub mod mob_rates;
mod models;
mod nbt;
mod places;
mod raw_fish;
mod rng;
pub mod server_activity;
mod spawn;
mod stalk;
mod species;
mod surface;
mod theft;
mod wildlife;
use mod_api::*;
const MOD_ID: &str = "friendsandfoes";
#[derive(Default)]
struct FriendsAndFoes;
#[mod_api::horizon_mod]
impl Hooks for FriendsAndFoes {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, MOD_ID);
        family::register(r);
        wildlife::whale::register(r);
    }
    fn movement_input(&self, host: &dyn ClientHost, e: &mut MovementInputEvent) {
        family::input(host, e);
    }
    fn right_click_item(&self, host: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(h) = host
            && let Some(result) = family::item(h, e.click).or_else(|| field::item(h, e.click))
        {
            *e.cancellation_result = result;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn right_click_block(&self, host: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(h) = host
            && let Some(result) = family::block(h, e).or_else(|| field::block(h, e))
        {
            *e.cancellation_result = result;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn player_tick_post(&self, host: HostSide<'_>, e: &mut PlayerTickPostEvent) {
        if let HostSide::Server(h) = host {
            field::player(h, e.player);
        }
    }
    fn dispenser_acts(
        &self,
        h: &mut dyn ServerHost,
        e: &mut DispenserActsEvent<'_>,
    ) -> Option<Dispensed> {
        field::dispense(h, e).or_else(|| field::arrows::dispense(h, e))
    }
    fn vanilla_game_event(
        &self,
        h: &mut dyn ServerHost,
        e: &mut VanillaGameEventEvent<'_>,
    ) -> Flow {
        field::vibration(h, e)
    }
    fn anvil_update(&self, host: HostSide<'_>, e: &mut AnvilUpdateEvent<'_>) -> Flow {
        field::repair(host, e);
        Flow::Continue
    }
    fn finalize_spawn(&self, _: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        // Skip the template's loadout roll.
        // The entity still spawns with the attributes declared by its type.
        if species::Kind::from(e.kind).is_some() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn entity_shoot_bow(&self, h: &mut dyn ServerHost, e: &mut EntityShootBowEvent<'_>) {
        field::arrows::shot(h, e.projectile);
    }
    fn hears_projectile_impacts(&self, _: &dyn Host, e: &mut HearsProjectileImpactsEvent) {
        e.hears = true;
    }
    fn projectile_impact(&self, h: &mut dyn ServerHost, e: &mut ProjectileImpactEvent<'_>) -> Flow {
        field::arrows::hit(h, e);
        wildlife::impact(h, e);
        Flow::Continue
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        wildlife::join(e.entity, e.kind);
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        field::leave(e.entity);
        wildlife::leave(e.entity)
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        family::reset();
        wildlife::reset();
        field::reset()
    }
    fn level_tick_post(&self, host: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = host {
            family::tick(h, e.level);
            field::tick(h, e.level);
            wildlife::tick(h, e.level);
        }
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        wildlife::drops(h, e);
        family::drops(h, e);
        Flow::Continue
    }
    fn entity_interact(
        &self,
        host: HostSide<'_>,
        e: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(h) => family::interact(h, e)
                .or_else(|| field::interact(h, e))
                .or_else(|| wildlife::feed(h, e))
                .or_else(|| wildlife::touch(h, e)),
            // Otherwise the game goes on to use the bottle on the water behind the lizard.
            HostSide::Client(h) => {
                wildlife::springback::takes(h, e).then_some(InteractionResult::Success)
            }
        }
    }
    fn standalone_models(&self, _: &RegistrationContext, e: &mut StandaloneModelsEvent<'_>) {
        e.models.push(boots::MODEL.to_owned());
    }
    fn render_player_post(&self, host: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
        boots::draw(host, e);
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        stalk::setup();
        companions::setup(host, MOD_ID);
        boots::load(host);
        mob_models::load_clips(host)
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        boots::load(host);
        mob_models::load_clips(host)
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        mob_models::register(e)
    }
    fn render_non_living_pre(&self, _: &dyn ClientHost, e: &mut RenderNonLivingPreEvent<'_>) -> Flow {
        mob_models::draw_body(e)
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        family::client_tick(host);
        companions::tick(host, MOD_ID);
        mob_models::client_tick(host)
    }
}
