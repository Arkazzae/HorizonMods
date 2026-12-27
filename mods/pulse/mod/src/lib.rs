mod client;
mod client_config;
pub mod columns;
pub mod integration;
mod metrics;
mod pregen;
pub mod rendering;
mod server;
pub use server::take_profile_stop;
pub mod shaders;
pub mod snowline;
pub mod terrain;
pub mod visibility;

use metrics::Sample;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;

fn lock<T>(data: &Mutex<T>) -> MutexGuard<'_, T> {
    data.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
struct Pulse {
    server: Mutex<server::Server>,
    client: client::Client,
    controller: OnceLock<TicketController>,
    channel: OnceLock<ToClient<Sample>>,
}

static LAST: Mutex<Option<(Instant, Sample)>> = Mutex::new(None);

#[mod_api::horizon_mod]
impl Hooks for Pulse {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = self
            .controller
            .set(r.register_ticket_controller_with_footprint(
                "pregen",
                false,
                TicketFootprint::Compact1x1,
            ));
        self.client.register(r);
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("1");
        let _ = self.channel.set(view.play_to_client_typed::<Sample>(
            PayloadId("pulse:summary".into()),
            |sample, _| {
                *lock(&LAST) = Some((Instant::now(), sample));
                Ok(())
            },
        ));
    }
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        server::commands(event.commands);
    }
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("pulse") {
            return Flow::Continue;
        }
        let reply = lock(&self.server).run(host, event.command);
        match reply {
            Ok(lines) => {
                for line in lines {
                    let _ = host.commands().feedback(line);
                }
            }
            Err(key) => {
                let _ = host
                    .commands()
                    .failure(Text::translate(format!("message.pulse.{key}"), Vec::new()));
            }
        }
        Flow::Cancel
    }
    fn server_tick(&self, host: &mut dyn ServerHost, e: &mut ServerTickEvent<'_>) {
        if matches!(
            e.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) && let (Some(ticket), Some(channel)) = (self.controller.get(), self.channel.get())
        {
            lock(&self.server).tick(host, *ticket, channel);
        }
    }
    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        lock(&self.server).open(host);
    }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        lock(&self.server).close(host);
    }
    fn setting_changed(&self, host: &mut dyn ClientHost, e: &mut SettingChangedEvent<'_>) {
        if e.mod_id == "pulse" {
            client_config::sync(host, e.mod_id, client::settings(), Some(e.key));
        }
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        client_config::init(host, "pulse", client::settings);
        self.client.configure(host);
    }
    fn render_frame_post(&self, host: &mut dyn ClientHost, _: &mut RenderFramePostEvent) {
        self.client.frame(host);
    }
    fn register_gui_layers(&self, _: &RegistrationContext, e: &mut RegisterGuiLayersEvent<'_>) {
        e.layers.push(GuiLayer {
            id: client::LAYER.into(),
            placement: GuiLayerPlacement::Above("minecraft:boss_overlay".into()),
        });
    }
    fn gui_layer_draw(&self, host: &dyn ClientHost, e: &mut GuiLayerDrawEvent<'_>) {
        if e.layer == client::LAYER && !host.debug_overlay_visible() {
            self.client.draw(e.draw);
        }
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *lock(&LAST) = None;
        self.client.clear();
    }
}
