mod claws;
mod escape;
mod hunt;
mod inferno;
mod mob_models;
mod nbt;
mod realm;
mod tear;
use mob_models::dread;
use mod_api::*;
const MOD_ID: &str = "heknockstwice";
#[derive(Default)]
struct HeKnocksTwice;

#[mod_api::horizon_mod]
impl Hooks for HeKnocksTwice {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        realm::register(r);
        let _ = r.register_setting(SettingSpec::choice(
            "dread",
            "setting.heknockstwice.dread",
            ["full", "reduced", "off"].map(|v| format!("setting.heknockstwice.{v}")),
            0,
        ));
    }
    fn level_load(&self, host: &mut dyn ServerHost, e: &mut LevelLoadEvent) {
        if e.dimension == realm::DIM
            && let Some(l) = host.level(e.dimension)
        {
            l.set_world_border_center(host, [8192., 8192.]);
            l.set_world_border_size(host, 8192., 0);
        }
    }
    fn level_tick_post(&self, host: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            match e.level.dimension().id(host).as_deref() {
                Some(realm::DIM) => escape::tick(host, e.level),
                Some("minecraft:overworld") => hunt::tick(host, e.level),
                _ => {}
            }
        }
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        hunt::joined(e.entity, e.kind);
        Flow::Continue
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        hunt::reset();
    }
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for name in [
            "postman", "watch", "sack", "inside", "valley", "out", "stop",
        ] {
            event.commands.push(Command::op(&format!("hkt {name}"), 2));
        }
    }
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let cmd = event.command;
        if cmd.literals.first().map(String::as_str) != Some("hkt") {
            return Flow::Continue;
        }
        if let Some(p) = cmd.player()
            && let Some(action) = cmd.literals.get(1)
        {
            match action.as_str() {
                "inside" | "valley" => escape::enter(host, p, action == "valley", None),
                "out" => escape::leave(host, p),
                "stop" => hunt::stop(host, p),
                "postman" | "sack" | "watch" => {
                    hunt::start(host, p, action != "sack", true, action == "watch")
                }
                _ => {}
            }
        }
        Flow::Cancel
    }
    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        inferno::register(e);
        dread::register(e);
    }
    fn render_level_stage(&self, host: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
        inferno::draw(host, e);
        dread::draw(host, e);
    }
    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        mob_models::register(e);
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        mob_models::load_clips(host);
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        mob_models::load_clips(host);
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        mob_models::client_tick(host);
        dread::tick(host);
    }
    fn camera_shake(&self, _: &dyn ClientHost, e: &mut CameraShakeEvent<'_>) {
        dread::shake(e);
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        dread::reset();
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        mob_models::frame(host);
    }
    fn submit_custom_geometry(&self, host: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
        mob_models::censor(host, e);
        mob_models::portals(host, e);
    }
}
