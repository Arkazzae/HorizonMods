mod achievements;
mod claws;
mod companions;
mod descent;
mod escape;
mod hunt;
mod inferno;
mod mob_models;
mod nbt;
mod realm;
pub mod server_activity;
mod suspended;
mod tear;
mod visions;
use mob_models::dread;
use mod_api::*;
const MOD_ID: &str = "heknockstwice";
#[derive(Default)]
struct HeKnocksTwice;

#[mod_api::horizon_mod]
impl Hooks for HeKnocksTwice {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        realm::register(r);
        let _ = r.register_setting(SettingSpec::choice(
            "dread",
            "setting.heknockstwice.dread",
            ["full", "reduced", "off"].map(|v| format!("setting.heknockstwice.{v}")),
            0,
        ));
        companions::register(r, cx, "heknockstwice");
    }
    fn level_load(&self, host: &mut dyn ServerHost, e: &mut LevelLoadEvent) {
        if realm::is_realm(e.dimension)
            && let Some(l) = host.level(e.dimension)
        {
            l.set_world_border_center(host, [8192., 8192.]);
            l.set_world_border_size(host, 8192., 0);
        }
    }
    fn server_tick(&self, host: &mut dyn ServerHost, e: &mut ServerTickEvent<'_>) {
        if matches!(
            e.phase,
            ServerTickPhase::ServerTickStart {
                world_running: true
            }
        ) {
            escape::service(host);
        }
    }
    fn player_logged_in(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        escape::reconnect(e.player);
    }
    fn living_death(&self, host: &mut dyn ServerHost, e: &mut LivingDeathEvent<'_>) -> Flow {
        escape::dies(host, e)
    }
    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        if realm::is_realm(e.from) && !realm::is_realm(e.to) {
            escape::returned(host, e.player);
        }
    }
    fn entity_travel_to_dimension(
        &self,
        host: &mut dyn ServerHost,
        e: &mut EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        if realm::is_realm(e.dimension) && !escape::admitted(host, e.entity, e.dimension) {
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn level_tick_post(&self, host: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            match e.level.dimension().id(host).as_deref() {
                Some(id) if realm::is_realm(id) => {
                    escape::tick(host, e.level, id);
                    hunt::tick(host, e.level, true);
                }
                Some("minecraft:overworld") => hunt::tick(host, e.level, false),
                _ => {}
            }
        }
    }
    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        hunt::joined(e.entity, e.kind);
        Flow::Continue
    }
    fn block_break_progress_update(
        &self,
        host: &mut dyn ServerHost,
        e: &mut BlockBreakProgressUpdateEvent<'_>,
    ) {
        if matches!(e.progress, 0 | 4 | 8) {
            hunt::mining(host, e.player, e.pos);
        }
    }
    fn player_bed_leave(&self, host: &mut dyn ServerHost, e: &mut PlayerBedLeaveEvent<'_>) {
        if let Some(p) = host.player(e.player) {
            hunt::wake(host, p, e.pos);
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        escape::reset();
        hunt::reset();
    }
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for name in [
            "perch",
            "doubt",
            "bridge",
            "intruder",
            "pursuit",
            "later",
            "giant",
            "blink",
            "paralysis",
            "mimic",
            "logout",
            "postman",
            "watch",
            "sack",
            "inside",
            "valley",
            "out",
            "stop",
            "observe",
            "visit",
            "stalk",
            "ambush",
            "feint",
            "steps",
            "knock",
            "roof",
            "smile",
            "shade",
            "ceiling",
            "letter",
            "reflection",
            "peek",
            "passenger",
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
                "later" | "giant" | "mimic" if escape::preview(host, p, action) => {}
                _ => {
                    if !hunt::start(host, p, action, true) {
                        let _ = p.tell(host, Text::translate("heknockstwice.no_place", vec![]));
                    }
                }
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
    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        suspended::fold::declare(event);
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, "heknockstwice");
        mob_models::load_clips(host);
        suspended::fold::load(host);
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        mob_models::load_clips(host);
        suspended::fold::load(host);
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        mob_models::client_tick(host);
        dread::tick(host);
        visions::tick(host);
        suspended::tick(host);
        mob_models::tracks::tick(host);
        companions::tick(host, "heknockstwice");
    }
    fn movement_input(&self, host: &dyn ClientHost, event: &mut MovementInputEvent) {
        visions::hold(host, event);
    }
    fn render_player_pre(&self, _: &dyn ClientHost, e: &mut RenderPlayerPreEvent<'_>) -> Flow {
        if !e.who.local && visions::hidden(e.player.id) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn render_name_tag(&self, _: &dyn ClientHost, e: &mut RenderNameTagEvent<'_>) {
        if visions::hidden(e.entity_id) {
            e.visible = false;
        }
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
        visions::reset();
        suspended::reset();
        mob_models::tracks::reset();
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        mob_models::frame(host);
    }
    fn submit_custom_geometry(&self, host: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
        mob_models::censor(host, e);
        mob_models::portals(host, e);
        visions::draw(host, e);
        suspended::draw(host, e);
        mob_models::tracks::draw(e);
    }
}
