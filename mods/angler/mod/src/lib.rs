use mod_api::*;
use std::sync::OnceLock;

#[rustfmt::skip]
mod catalog;
mod achievements;
mod album;
#[allow(dead_code)]
mod arm_pose;
mod bench;
mod bobber;
mod carry;
mod client;
mod companions;
mod fight;
mod fish;
mod habitat;
mod hold;
mod mob_models;
pub mod mob_rates;
mod models;
mod nbt;
mod shoal;
mod surface;
mod wardrobe;
mod waters;
const MOD_ID: &str = "angler";
mod gear;
mod line;
mod menu;
mod panel;
mod plaque;
mod records;
mod reel;
mod rng;
mod rod;
mod rules;
mod server;
pub mod server_activity;
mod tuning;
mod wire;
mod workbench;
mod workshop;

#[derive(PayloadCodec)]
struct Packet {
    data: Vec<u8>,
}
static TO_CLIENT: OnceLock<ToClient<Packet>> = OnceLock::new();
static TO_SERVER: OnceLock<ToServer<Packet>> = OnceLock::new();

#[derive(Default)]
struct Angler;
#[mod_api::horizon_mod]
impl Hooks for Angler {
    fn finalize_spawn(&self, _: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        // Skip the template's loadout roll.
        // The entity still spawns with the attributes declared by its type.
        if shoal::Kind::from(e.kind).is_some() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn entity_join_level(&self, _: &mut dyn ServerHost, e: &mut EntityJoinLevelEvent<'_>) -> Flow {
        shoal::join(e.entity, e.kind);
        Flow::Continue
    }
    fn entity_leave_level(&self, _: &mut dyn ServerHost, e: &mut EntityLeaveLevelEvent<'_>) {
        shoal::leave(e.entity)
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        shoal::drops(h, e);
        Flow::Continue
    }
    fn standalone_models(&self, _: &RegistrationContext, e: &mut StandaloneModelsEvent<'_>) {
        album::declare(e);
        hold::declare(e)
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        album::load(host);
        hold::load(host);
        mob_models::load_clips(host);
        companions::setup(host, MOD_ID)
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        album::load(host);
        hold::load(host);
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
        mob_models::client_tick(host);
        companions::tick(host, MOD_ID)
    }
    fn player_tick_pre(&self, side: HostSide<'_>, e: &mut PlayerTickPreEvent) {
        if let HostSide::Client(h) = side
            && h.local_player() == Some(e.player)
            && let Some(rotation) = e.player.entity().rotation(h)
        {
            client::track_view(rotation);
            album::tick(h);
            hold::tick(h, e.player);
        }
    }
    // Before mods that draw held food, so that the open album can put it away.
    #[listener(priority = 100)]
    fn render_hand(&self, h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        let thrown = client::swung(e);
        for draw in [album::render, hold::helps] {
            if matches!(draw(h, e), Flow::Cancel) {
                return Flow::Cancel;
            }
        }
        hold::render(h, e, thrown)
    }
    fn render_player_post(&self, h: &dyn ClientHost, e: &mut RenderPlayerPostEvent<'_>) {
        if e.who.local && !h.camera_type().is_first_person() {
            client::rod_tip(h, e);
        }
    }
    fn render_non_living_pre(
        &self,
        _: &dyn ClientHost,
        e: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        if e.kind == "minecraft:fishing_bobber" {
            return client::hook(e);
        }
        Flow::Continue
    }
    fn render_level_stage(&self, h: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
        client::float(h, e)
    }
    fn item_tooltip(&self, h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
        client::tooltip(h, e)
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, MOD_ID);
        server::register(r);
        plaque::register(r);
        hold::register(r);
        shoal::encounters::register(r);
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("3");
        let up = view.play_to_server_typed::<Packet>(
            PayloadId("angler:input".into()),
            |packet: Packet, ctx: &mut dyn IPayloadContext| {
                let player = ctx.player().map_err(|e| format!("{e:?}"))?;
                server::receive(player, &packet.data);
                Ok(())
            },
        );
        let down = view.play_to_client_typed::<Packet>(
            PayloadId("angler:catch".into()),
            |packet: Packet, _| {
                client::receive(&packet.data);
                Ok(())
            },
        );
        let _ = TO_CLIENT.set(down);
        let _ = TO_SERVER.set(up);
    }
    fn right_click_item(&self, host: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Client(h) = &host
            && e.click.stack.item().id(*h) == "angler:album"
        {
            album::used(*h, e.click.hand);
            // The click ends here, or the game would go on to use the other hand.
            *e.cancellation_result = InteractionResult::Consume;
            return Flow::Cancel;
        }
        server::item(host, e)
    }
    fn right_click_block(&self, mut host: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(h) = host.reborrow()
            && shoal::encounters::release(h, e.click).is_some()
        {
            *e.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        server::block(host, e)
    }
    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(h) = host {
            return shoal::encounters::interact(h, event);
        }
        None
    }
    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        let h: &dyn Host = match host {
            HostSide::Client(h) => h,
            HostSide::Server(h) => h,
        };
        shoal::encounters::mine(h, event);
        Flow::Continue
    }
    fn player_fish(&self, host: &mut dyn ServerHost, e: &mut PlayerFishEvent<'_>) -> Flow {
        server::hook(host, e)
    }
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e)
    }
    fn player_logged_in(&self, host: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        if let Some(p) = host.player(e.player) {
            server::show_records(host, &[p]);
            records::check_history(host, p, "login");
            server::welcome(host, p)
        }
    }
    fn player_clone(&self, host: &mut dyn ServerHost, e: &mut PlayerCloneEvent<'_>) {
        records::cloned(host, e)
    }
    fn player_changed_dimension(
        &self,
        host: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        if let Some(p) = host.player(e.player) {
            records::check_history(host, p, e.to)
        }
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        server::left(e.player)
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        shoal::reset();
        server::close()
    }
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = side {
            server::tick(host, e.level);
            shoal::tick(host, e.level);
        }
    }
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        e: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        client::input(host, e)
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, e: &mut RenderFramePreEvent) {
        client::frame(host, e.elapsed.as_secs_f32().min(0.25))
    }
    fn register_gui_layers(&self, _: &RegistrationContext, e: &mut RegisterGuiLayersEvent<'_>) {
        e.layers.push(GuiLayer {
            id: "angler:fishing".into(),
            placement: GuiLayerPlacement::AboveAll,
        })
    }
    fn gui_layer_draw(&self, host: &dyn ClientHost, e: &mut GuiLayerDrawEvent<'_>) {
        if e.layer == "angler:fishing" {
            client::draw(host, e.draw)
        }
    }
    fn screen_render_post(&self, host: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        client::screen(host, e.draw, e.screen.mouse)
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        client::click(host, e.screen.mouse)
    }
    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        client::scroll(host, e.scroll[1] as f32)
    }
    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        client::closed()
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::reset();
        album::reset();
        hold::reset();
        plaque::reset()
    }
}
