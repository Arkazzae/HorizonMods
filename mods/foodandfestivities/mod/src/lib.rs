use mod_api::*;
use std::sync::OnceLock;

mod achievements;
mod block_timers;
mod companions;
mod diet;
mod flask;
mod garden;
mod generated;
mod household;
mod journal;
mod kitchen;
mod larder;
mod meals;
mod menu;
mod pantry;
mod pantry_parts;
mod stores;
mod swing;

use pantry_parts::PARTS;

const ID: &str = "foodandfestivities";
static SMOKE: OnceLock<(ParticleKey, Vec<BlockKey>)> = OnceLock::new();

struct Recipe {
    station: &'static str,
    slots: [&'static [&'static str]; 9],
    output: &'static str,
    count: u32,
    returns: &'static [&'static str],
}

#[derive(Default)]
struct FoodAndFestivities {
    server: meals::Server,
}

#[mod_api::horizon_mod]
impl Hooks for FoodAndFestivities {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        companions::register(r, cx, ID);
        garden::register(r);
        journal::register(r);
        larder::register(r);
        stores::register(r);
        pantry::register(r);
        let mut heated = Vec::new();
        for &station in generated::STATIONS {
            let id = format!("{ID}:{station}");
            let key = r.block_key(&id);
            r.block_part(key, kitchen::Bench(station));
            r.menu_part(&id, menu::Panel(station));
            if kitchen::uses_heat(station) {
                heated.push(key);
            }
        }
        let _ = SMOKE.set((r.particle_key("minecraft:smoke"), heated));
    }
    fn standalone_models(&self, _: &RegistrationContext, e: &mut StandaloneModelsEvent<'_>) {
        e.models.extend(PARTS.iter().map(|part| part.to_string()));
    }
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(h, ID);
        household::load(h, PARTS);
    }
    fn client_resources_reloaded(
        &self,
        h: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        household::load(h, PARTS);
    }
    fn server_started(&self, h: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        self.server.start(h);
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        stores::close();
        pantry::close();
    }
    fn use_item_on_block(&self, side: HostSide<'_>, e: &mut UseItemOnBlockEvent<'_>) -> Flow {
        match side {
            HostSide::Client(h) => stores::predict(h, e),
            HostSide::Server(_) => Flow::Continue,
        }
    }
    fn break_block(&self, h: &mut dyn ServerHost, e: &mut BreakBlockEvent<'_>) -> Flow {
        stores::breaks(h, e).unwrap_or(Flow::Continue)
    }
    fn player_container_open(&self, h: &mut dyn ServerHost, e: &mut PlayerContainerOpenEvent<'_>) {
        if let Some(pos) = e.pos {
            pantry::lid(h, e.dimension, pos, e.player, true);
        }
    }
    fn player_container_close(
        &self,
        h: &mut dyn ServerHost,
        e: &mut PlayerContainerCloseEvent<'_>,
    ) {
        if let Some(pos) = e.pos {
            pantry::lid(h, e.dimension, pos, e.player, false);
        }
    }
    fn player_logged_in(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        self.server.restore(h, e.player);
        meals::welcome(h, e.player);
    }
    fn player_respawned(&self, h: &mut dyn ServerHost, e: &mut PlayerRespawnedEvent<'_>) {
        self.server.restore(h, e.player);
    }
    fn player_changed_dimension(
        &self,
        h: &mut dyn ServerHost,
        e: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        self.server.restore(h, e.player);
    }
    fn level_tick_post(&self, side: HostSide<'_>, e: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = side {
            self.server.check_rewards(h, e.level);
            pantry::tick(h, e.level);
            stores::tick(h, e.level);
            block_timers::tick(h, e.level, |state| {
                (state.starts_with("foodandfestivities:") && state.contains("warm=hot"))
                    .then(|| (state.replace("warm=hot", "warm=cold"), 0))
            });
        }
    }
    fn player_logged_out(&self, _: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        self.server.leave(e.player);
    }
    fn living_entity_use_item_tick(
        &self,
        side: HostSide<'_>,
        e: &mut LivingEntityUseItemTickEvent<'_>,
    ) -> Flow {
        if e.entity.is_none()
            && e.duration == 1
            && let HostSide::Server(h) = side
        {
            self.server.before(h, e.stack);
        }
        Flow::Continue
    }
    fn living_entity_use_item_finish(
        &self,
        side: HostSide<'_>,
        e: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        if e.entity.is_none()
            && let HostSide::Server(h) = side
        {
            self.server.eat(h, e.stack);
            flask::finish(h, e);
        }
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        companions::tick(h, ID);
        journal::tick(h);
    }
    fn client_level_unload(&self, _: &mut dyn ClientHost, _: &mut ClientLevelUnloadEvent<'_>) {
        journal::reset();
        larder::reset();
        household::reset();
        swing::reset();
    }
    fn item_tooltip(&self, h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
        journal::tooltip(h, e);
    }
    fn render_gui_post(&self, h: &dyn ClientHost, e: &mut RenderGuiPostEvent<'_>) {
        journal::toast(h, e);
    }
    fn screen_render_post(&self, h: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        if h.mod_screen() == Some(ID) {
            journal::draw(h, e.draw, e.screen.mouse);
        }
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() == Some(ID) && e.button == 0 {
            journal::press(e.screen.mouse);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn screen_key_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() == Some(ID) && journal::key(e.key) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn screen_mouse_scrolled_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() == Some(ID) && e.scroll[1] != 0. {
            journal::scroll(e.scroll[1]);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        garden::drops(level, event);
        Flow::Continue
    }
    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        let Some((smoke, heated)) = SMOKE.get() else {
            return;
        };
        if !heated.contains(&event.state.block())
            || event.random.next_float() > 0.48
            || !host
                .block_state_string(event.state)
                .is_some_and(|s| s.contains("warm=hot"))
        {
            return;
        }
        let [x, y, z] = event.pos.map(f64::from);
        let at = [
            x + 0.35 + 0.3 * f64::from(event.random.next_float()),
            y + 1.04,
            z + 0.5,
        ];
        host.add_particle(&ParticleOptions::simple(*smoke), at, [0.0, 0.034, 0.0]);
    }
}
