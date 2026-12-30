//! Wardrobe is cosmetic. Weatherfront can read the equipped places when present.
mod achievements;
pub mod back_slot;
mod companions;
mod creative;
mod look;
mod model;
mod outfits;
mod slots;
#[cfg(test)]
mod wardrobe;

use mod_api::*;
use slots::Place;
use std::sync::{Mutex, MutexGuard, PoisonError};

const MOD_ID: &str = "wardrobe";

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Action {
    Equip(Hand),
    Creative(Place, Option<&'static str>),
}
static ACTIONS: Mutex<Vec<(u128, Action)>> = Mutex::new(Vec::new());
fn queue(id: u128, action: Action) {
    let mut pending = lock(&ACTIONS);
    if pending.len() < 512 && pending.iter().filter(|(who, _)| *who == id).count() < 8 {
        pending.push((id, action));
    }
}

#[derive(Default)]
struct Wardrobe;
#[mod_api::horizon_mod]
impl Hooks for Wardrobe {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        slots::register(r, cx.mods().get("trailbound").is_some());
        creative::register(r);
        companions::register(r, cx, MOD_ID);
    }
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(h, MOD_ID)
    }
    fn item_tooltip(&self, h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
        let id = e.stack.item().id(h).to_string();
        let Some(garment) = model::find(&id) else {
            return;
        };
        // An assembled outfit deliberately shares its jacket's inventory icon.
        let hint = if !garment.layers.is_empty() {
            "tooltip.wardrobe.outfit"
        } else if garment.slot.equipped() == Place::Outfit {
            "tooltip.wardrobe.piece"
        } else if garment.slot.equipped() == Place::Back && h.is_loaded("trailbound") {
            "tooltip.wardrobe.back"
        } else {
            ""
        };
        if !hint.is_empty() {
            e.lines.push((Text::translate(hint, vec![]), 0xffaaaaaa));
        }
        if !h.is_loaded("weatherfront")
            && garment.slot.equipped() != Place::Back
            && id != "wardrobe:reindeer_antlers"
        {
            let text = Text::translate("tooltip.wardrobe.weatherfront", vec![]);
            e.lines.push((text, 0xffaaaaaa));
        }
    }
    fn right_click_item(&self, side: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        let (h, server): (&dyn Host, bool) = match side {
            HostSide::Server(h) => (h, true),
            HostSide::Client(h) => (h, false),
        };
        if slots::identify(h, e.click.stack).is_none() {
            return Flow::Continue;
        }
        if server {
            queue(e.click.player, Action::Equip(e.click.hand));
        }
        *e.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        let HostSide::Server(h) = side else { return };
        let players = e.level.online_players(h).unwrap_or_default();
        let pending: Vec<_> = lock(&ACTIONS)
            .extract_if(.., |(id, _)| players.iter().any(|p| p.uuid() == *id))
            .collect();
        for (id, action) in pending {
            let Some(p) = players.iter().copied().find(|p| p.uuid() == id) else {
                continue;
            };
            if p.is_spectator(h) != Some(false) || p.entity().is_alive(h) != Some(true) {
                continue;
            }
            match action {
                Action::Equip(hand) => slots::equip(h, p, hand),
                Action::Creative(slot, desired) => slots::creative(h, p, slot, desired),
            }
        }
        for player in players {
            look::refresh(h, player)
        }
    }
    fn player_logged_in(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        if let Some(p) = h.player(e.player) {
            slots::migrate(h, p);
            look::welcome(h, p);
        }
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        lock(&ACTIONS).retain(|(who, _)| *who != e.player);
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        lock(&ACTIONS).clear();
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        creative::send(h);
        look::client(h);
        companions::tick(h, MOD_ID);
    }
    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        look::clear();
        creative::clear();
    }
    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityLayersEvent<'_>,
    ) {
        look::layers(e)
    }
    fn render_arm(&self, h: &dyn ClientHost, e: &mut RenderArmEvent<'_>) -> Flow {
        look::arm(h, e);
        Flow::Continue
    }
    fn screen_render_foreground(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenRenderForegroundEvent<'_>,
    ) {
        creative::render(h, e)
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        creative::pressed(h, e)
    }
}
