mod client_config;
mod draw;
mod gaze;
mod look;
mod plaque;
mod tuning;

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, GuiLayerDrawEvent, Hooks,
    RegisterGuiLayersEvent, Registrar, RegistrationContext, SettingSpec,
};

#[derive(Default)]
struct Sightline;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Frame,
    Ribbon,
    Caption,
}

const CREAM: u32 = 0xf4efe2;

fn settings() -> Vec<SettingSpec> {
    let mut settings = Vec::new();

    let label = |key: &str| format!("setting.sightline.{key}");
    let mut add = |setting| {
        settings.push(setting);
    };
    add(SettingSpec::choice(
        "style",
        label("style"),
        ["frame", "ribbon", "caption", "off"].map(label),
        0,
    ));
    for (key, default) in [("horizontal", 50.), ("vertical", 0.)] {
        add(SettingSpec::range(key, label(key), 0., 100., 1., default)
            .tooltip(label(&format!("{key}.tip"))));
    }
    add(SettingSpec::color("color", label("color"), CREAM));
    add(SettingSpec::range(
        "opacity",
        label("opacity"),
        0.,
        100.,
        5.,
        65.,
    ));
    add(SettingSpec::choice(
        "mask",
        label("mask"),
        [label("marks"), label("bar")],
        0,
    ));
    for key in ["blocks", "mobs"] {
        add(SettingSpec::choice(
            key,
            label(key),
            ["show", "learn", "unknown", "hide"].map(label),
            0,
        )
        .tooltip(label("discovery")));
    }
    add(
        SettingSpec::range("seconds", label("seconds"), 1., 10., 1., 2.)
            .tooltip(label("discovery")),
    );
    for (key, default) in [
        ("dark", true),
        ("light", false),
        ("health", true),
        ("id", false),
    ] {
        add(SettingSpec::toggle(key, label(key), default));
    }
    settings
}

#[mod_api::horizon_mod]
impl Hooks for Sightline {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in settings() {
            let _ = registrar.register_setting(spec);
        }
    }

    fn setting_changed(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::SettingChangedEvent<'_>,
    ) {
        client_config::sync(host, event.mod_id, settings(), Some(event.key));
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        draw::layers(event.layers);
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        draw::draw(host, event.layer, event.draw);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, "sightline", settings);
        look::tick(host);
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *look::client() = None;
    }
}
