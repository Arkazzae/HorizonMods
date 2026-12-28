use mod_api::*;
mod backdrop;
mod blur;
mod defaults;
mod hud;
mod layout;
mod media;
mod screen;

#[derive(Default)]
struct FrostUi;
#[mod_api::horizon_mod]
impl Hooks for FrostUi {
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        layout::setup(host);
        screen::setup(host);
    }
    fn menu_background(&self, host: &dyn ClientHost, event: &mut MenuBackgroundEvent<'_>) {
        blur::inventory(host, event, layout::current().blur);
    }
    fn customize_chat_overlay(
        &self,
        _: &mut dyn ClientHost,
        event: &mut CustomizeChatOverlayEvent,
    ) {
        hud::chat(event)
    }
    fn customize_boss_event_progress(
        &self,
        host: &dyn ClientHost,
        event: &mut CustomizeBossEventProgressEvent<'_>,
    ) -> Flow {
        hud::boss(host, event)
    }
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        hud::draw(host, event.draw)
    }
    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        layout::load(host);
        media::frame(host);
        screen::frame(host);
    }
    fn screen_render_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenRenderPreEvent<'_>,
    ) -> Flow {
        screen::draw(host, event)
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        screen::press(host, e.screen, e.button)
    }
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        screen::key(host, e)
    }
    fn screen_action_pre(&self, host: &dyn ClientHost, e: &mut ScreenActionPreEvent<'_>) -> Flow {
        screen::action(host, e)
    }
    fn screen_closing(&self, _: &dyn ClientHost, e: &mut ScreenClosingEvent<'_>) {
        screen::closing(e.screen.id);
    }
}
