use mod_api::*;
use std::sync::OnceLock;

mod achievements;
mod bag;
mod block_timers;
mod companions;
mod diet;
mod flask;
mod garden;
mod generated;
mod journal;
mod kitchen;
mod larder;
mod meals;
mod menu;
mod moved;
mod pizza;
mod pot;
mod sips;
mod workbench;

const ID: &str = "foodandfestivities";
static SMOKE: OnceLock<(ParticleKey, Vec<BlockKey>)> = OnceLock::new();

struct Recipe {
    station: &'static str,
    /// Its tab on the stove.
    job: usize,
    slots: [&'static [&'static str]; 9],
    output: &'static str,
    count: u32,
    returns: &'static [&'static str],
    /// It stays in the pot on the stove, until somebody takes a serving.
    pot: bool,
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
        flask::register(r);
        garden::register(r);
        journal::register(r);
        larder::register(r);
        moved::register(r);
        pizza::register(r);
        pot::register(r);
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
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        companions::setup(h, ID);
    }
    fn server_started(&self, h: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        self.server.start(h);
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        moved::close();
    }
    fn use_item_on_block(&self, side: HostSide<'_>, e: &mut UseItemOnBlockEvent<'_>) -> Flow {
        match side {
            HostSide::Client(h) => [pot::predict, garden::predict, pizza::predict, kitchen::predict]
                .iter()
                .map(|predict| predict(h, e))
                .find(|flow| *flow != Flow::Continue)
                .unwrap_or(Flow::Continue),
            HostSide::Server(_) => Flow::Continue,
        }
    }
    fn chunk_load(&self, _: &mut dyn ServerHost, e: &mut ChunkLoadEvent<'_>) {
        moved::loaded(e);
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
            moved::tick(h, e.level);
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
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        garden::forage(host, event);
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
        let level = host.local_player().and_then(|p| p.entity().level(host));
        let covered = level.is_some_and(|level| pot::look(host, level, pot::above(event.pos)).is_some());
        let [x, y, z] = event.pos.map(f64::from);
        let at = [
            x + 0.35 + 0.3 * f64::from(event.random.next_float()),
            y + if covered { 1.4 } else { 1.04 },
            z + 0.5,
        ];
        host.add_particle(&ParticleOptions::simple(*smoke), at, [0.0, 0.034, 0.0]);
    }
}
