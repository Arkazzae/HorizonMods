mod achievements;
mod companions;
mod voice;

use mod_api::*;

const MOD_ID: &str = "voxtrail";

#[derive(Default)]
struct Voxtrail;

#[mod_api::horizon_mod]
impl Hooks for Voxtrail {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(host, MOD_ID);
    }

    fn register(&self, registrar: &mut dyn Registrar, cx: &RegistrationContext) {
        voice::register(registrar);
        companions::register(registrar, cx, MOD_ID);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            voice::server::tick(host, event.level);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        voice::server::closed();
    }

    fn screen_key_pressed_pre(&self, _: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        voice::keys::screen_key(event.key, event.modifiers);
        Flow::Continue
    }

    fn screen_char_typed_pre(&self, _: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        voice::keys::typed(event.field.is_some());
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        if voice::window::scrolled(host, event.scroll[1]) { Flow::Cancel } else { Flow::Continue }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        voice::server::left(event.player);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        voice::speaker::frame(host);
        voice::keys::frame(host);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        voice::window::draw(host, event.draw, event.screen.mouse);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if voice::window::pressed(host, event.screen.mouse, event.button, event.modifiers & 1 != 0) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        voice::window::released(host, event.screen.mouse);
        Flow::Continue
    }

    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        voice::window::closing();
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        voice::server::joined(host, event.player);
    }

    fn submit_custom_geometry(&self, host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
        voice::hud::shapes(host, event);
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        voice::hud::layers(event.layers);
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        voice::hud::draw(host, event.layer, event.draw);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        voice::client_tick(host);
        companions::tick(host, MOD_ID);
    }

    fn client_player_logging_out(&self, host: &mut dyn ClientHost, _: &mut ClientPlayerLoggingOutEvent) {
        voice::client_left();
        voice::settings::flush(host);
    }

    fn client_block_changed(&self, host: &dyn ClientHost, event: &mut ClientBlockChangedEvent<'_>) {
        voice::room::changed(host, event);
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        voice::sounds::play(event);
    }

    fn render_name_tag(&self, host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        voice::hud::name_tag(host, event);
    }
}
