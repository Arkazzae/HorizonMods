mod burrow;
mod compat;
mod crawl;
mod mob_models;
mod models;
mod nbt;
mod rng;
mod spawn;
mod species;
mod surface;
mod theft;
mod wildlife;
use mod_api::*;
const MOD_ID: &str = "christmasfriends";
#[derive(Default)]
struct ChristmasFriends;
#[mod_api::horizon_mod]
impl Hooks for ChristmasFriends {
    fn finalize_spawn(&self, _: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        // Skip the template's loadout roll.
        // The entity still spawns with the attributes declared by its type.
        if species::Kind::from(e.kind).is_some() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn hears_projectile_impacts(&self, _: &dyn Host, e: &mut HearsProjectileImpactsEvent) {
        e.hears = true;
    }
    fn projectile_impact(&self, h: &mut dyn ServerHost, e: &mut ProjectileImpactEvent<'_>) -> Flow {
        wildlife::impact(h, e);
        Flow::Continue
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        wildlife::join(e.entity, e.kind);
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        wildlife::leave(e.entity)
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        wildlife::reset()
    }
    fn level_tick_post(&self, host: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = host {
            wildlife::tick(h, e.level);
        }
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        wildlife::drops(h, e);
        Flow::Continue
    }
    fn entity_interact(
        &self,
        host: HostSide<'_>,
        e: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(h) = host {
            return wildlife::feed(h, e);
        }
        None
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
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
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        mob_models::client_tick(host)
    }
}
