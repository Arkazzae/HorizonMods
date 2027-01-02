use mod_api::*;
mod achievements;
mod backdrop;
mod blur;
mod defaults;
mod hud;
mod keys;
mod layout;
mod media;
mod screen;

#[derive(Default)]
struct FrostUi;
#[mod_api::horizon_mod]
impl Hooks for FrostUi {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        keys::register(registrar);
    }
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
        keys::frame(host);
    }
    fn screen_render_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenRenderPreEvent<'_>,
    ) -> Flow {
        match event.screen.id {
            "advancements" => achievements::draw(host, event),
            "options" | "mod" => keys::draw(host, event),
            _ => screen::draw(host, event),
        }
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if let Some(flow) = keys::press(host, e) {
            return flow;
        }
        match e.screen.id {
            "advancements" => achievements::press(host, e.screen, e.button),
            _ => screen::press(host, e.screen, e.button),
        }
    }
    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        keys::release(host, e.screen).unwrap_or_else(|| achievements::release(e.screen))
    }
    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        keys::drag(host, e.screen).unwrap_or_else(|| achievements::drag(e.screen, e.delta))
    }
    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        let lines = e.scroll[1];
        keys::scroll(host, e.screen, lines).unwrap_or_else(|| achievements::scroll(e.screen, lines))
    }
    fn screen_widgets(&self, host: &dyn ClientHost, e: &mut ScreenWidgetsEvent<'_>) {
        achievements::widgets(host, e);
        keys::widgets(host, e)
    }
    fn screen_widget_click(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenWidgetClickEvent<'_>,
    ) -> Option<bool> {
        achievements::click(host, e).or_else(|| keys::click(host, e))
    }
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if let Some(flow) = keys::key(host, e) {
            return flow;
        }
        match e.screen.id {
            "advancements" => achievements::key(host, e),
            _ => screen::key(host, e),
        }
    }
    fn screen_key_released_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenKeyReleasedPreEvent<'_>,
    ) -> Flow {
        keys::lifted(host, e)
    }
    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        e: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        keys::typed(host, e)
    }
    fn screen_action_pre(&self, host: &dyn ClientHost, e: &mut ScreenActionPreEvent<'_>) -> Flow {
        if let Some(flow) = keys::action(host, e.screen, e.input) {
            return flow;
        }
        match e.screen.id {
            "advancements" => achievements::action(host, e.screen, e.input.action),
            _ => screen::action(host, e),
        }
    }
    fn screen_closing(&self, _: &dyn ClientHost, e: &mut ScreenClosingEvent<'_>) {
        screen::closing(e.screen.id);
        achievements::closing(e.screen.id);
        keys::closing(e.screen.id);
    }
}
