//! Trailbound for Horizon 26.4.1.
mod achievements;
pub mod back_slot;
mod bag;
mod beds;
mod boards;
mod chalk;
mod controls;
mod crystal;
mod editor;
mod landing;
mod meeting;
mod packs;
pub mod server_activity;
mod stroke;
mod symbols;

mod panel;
mod picker;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
const MOD_ID: &str = "trailbound";
type Pos = [i32; 3];

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
fn ours(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    stack
        .item()
        .id(host)
        .to_string()
        .strip_prefix("trailbound:")
        .map(str::to_owned)
}
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}
fn say(host: &mut dyn ServerHost, p: PlayerRef, key: &str, args: Vec<Text>) {
    let _ = p.action_bar(
        host,
        Text::translate(format!("message.trailbound.{key}"), args),
    );
}
fn sound(host: &mut dyn ServerHost, l: LevelRef, at: [f64; 3], id: &str) {
    l.play_sound(host, id, at, SoundSource::Players, 0.8, 1.);
}

// This model extends into the next block. Check both placement orders,
// including the secondary blocks of beds, doors and tall plants.
fn needs_headroom(id: &str) -> bool {
    id == "trailbound:trail_pole"
}
fn obstructed(host: &dyn ServerHost, event: &EntityPlaceEvent) -> bool {
    let Some(level) = event.placer.and_then(|e| e.level(host)) else {
        return false;
    };
    let blocked = |p: BlockPos, state: BlockState| {
        let below = [p.x, p.y - 1, p.z];
        if level
            .block(host, below)
            .is_some_and(|b| needs_headroom(&b.id(host).to_string()))
        {
            return true;
        }
        let Some(id) = host.block_state_string(state) else {
            return false;
        };
        if !needs_headroom(id.split('[').next().unwrap_or_default()) {
            return false;
        }
        let above = [p.x, p.y + 1, p.z];
        level.block(host, above).is_none_or(|b| {
            !matches!(
                b.id(host).to_string().as_str(),
                "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" | "minecraft:light"
            )
        })
    };
    match &event.placement {
        Placement::Multi(blocks) => blocks.iter().any(|b| blocked(b.pos, b.state)),
        _ => blocked(event.pos, event.state),
    }
}

enum Deed {
    Equip(Hand),
    HeldPack(Hand),
    GroundPack(Pos),
    Pack,
    RollUp(Pos),
    Crystal(Hand, Option<Pos>),
    CrystalChoice(panel::Decision),
    Mark(Hand, Pos, Pos),
    Save(chalk::Page),
    Picture(Pos, Option<u8>, bool),
    Dye(Hand, Pos),
}
// Host inventory writes must run after the game's own item use finishes.
static ACTIONS: Mutex<Vec<(u128, Deed)>> = Mutex::new(Vec::new());
fn queue(player: u128, action: Deed) {
    let mut q = lock(&ACTIONS);
    if q.iter().filter(|(who, _)| *who == player).count() < 8 && q.len() < 512 {
        q.push((player, action))
    }
}

fn pending_actions(host: &mut dyn ServerHost, players: &[PlayerRef]) -> Vec<(u128, Deed)> {
    let mut actions: Vec<_> = lock(&ACTIONS)
        .extract_if(.., |(id, _)| players.iter().any(|p| p.uuid() == *id))
        .collect();
    // A lethal hit can land between a click and this level's post-tick.
    // Consume stale requests now so they cannot reopen a menu after rescue.
    actions.retain(|(id, action)| match action {
        Deed::Pack | Deed::Equip(_) | Deed::HeldPack(_) | Deed::GroundPack(_) => {
            !server_activity::fallen(host, *id)
        }
        _ => true,
    });
    actions
}

#[test]
fn a_fall_cancels_pending_pack_actions_without_replaying_them_after_rescue() {
    use mod_api::{prelude::PlayersHost, testing::FakeHost};

    let mut host = FakeHost::new();
    host.registries.loaded("lifeline");
    let status = AttachmentType {
        namespace: "lifeline",
        name: "status",
        default: || (),
        codec: None,
        sync: false,
        copy_on_death: false,
    };
    host.join(31, 51);
    let players = [host.player(31).unwrap()];
    queue(31, Deed::Equip(Hand::Main));
    queue(31, Deed::HeldPack(Hand::Off));
    queue(31, Deed::GroundPack([1, 2, 3]));
    queue(31, Deed::Pack);
    server_activity::mark(&mut host, &status, 31, true);
    assert!(pending_actions(&mut host, &players).is_empty());
    server_activity::mark(&mut host, &status, 31, false);
    assert!(pending_actions(&mut host, &players).is_empty());
    server_activity::mark(&mut host, &server_activity::RESCUE, 31, true);
    queue(31, Deed::Pack);
    let actions = pending_actions(&mut host, &players);
    assert!(matches!(actions.as_slice(), [(31, Deed::Pack)]));
}

#[derive(PayloadCodec)]
struct OpenPack {
    key: u8,
}
static PACK: OnceLock<ToServer<OpenPack>> = OnceLock::new();
struct Milestone;
#[mod_api::horizon_part]
impl BlockPart for Milestone {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        e: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = e.click;
        if c.stack.is_some() || c.hand != Hand::Main {
            return None;
        }
        let l = host.player(c.player)?.entity().level(host)?;
        let facing = l.block_property(host, c.pos, "facing")?;
        let n = l
            .block_property(host, c.pos, "distance")?
            .parse::<u8>()
            .ok()?;
        let state = host.block_state_id(&format!(
            "trailbound:milestone[distance={},facing={facing}]",
            1 + n % 9
        ))?;
        l.set_block(host, c.pos, state, BlockUpdateFlags::CLIENTS)
            .ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

#[derive(Default)]
struct Trailbound;
#[mod_api::horizon_mod]
impl Hooks for Trailbound {
    fn data_pack_files(&self, _: &mut dyn ServerHost, e: &mut DataPackFilesEvent<'_>) {
        achievements::root(e);
    }
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        beds::register(r);
        packs::register(r);
        chalk::register(r);
        crystal::register(r);
        panel::register(r);
        picker::register(r);
        boards::register(r);
        for setting in editor::settings() {
            let _ = r.register_setting(setting);
        }
        let stone = r.block_key("trailbound:milestone");
        r.block_part(stone, Milestone);
        r.register_key_mapping(
            KeyRegistration::new("pack", controls::PACK)
                .label("key.trailbound.pack")
                .category("key.categories.trailbound")
                .context(KeyConflictContext::InGame),
        );
        let mut handlers = r.payload_handlers();
        let mut view = handlers.registrar("1");
        let up =
            view.play_to_server_typed::<OpenPack>(PayloadId("trailbound:pack".into()), |_, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?;
                queue(player.uuid(), Deed::Pack);
                Ok(())
            });
        let _ = PACK.set(up);
    }
    fn register_commands(&self, _: &mut dyn ServerHost, e: &mut RegisterCommandsEvent<'_>) {
        meeting::commands(e)
    }
    fn run_mod_command(&self, h: &mut dyn ServerHost, e: &mut RunModCommandEvent<'_>) -> Flow {
        meeting::command(h, e.command)
    }
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let (host, server): (&dyn Host, bool) = match host {
            HostSide::Client(h) => (h, false),
            HostSide::Server(h) => (h, true),
        };
        if event
            .click
            .stack
            .and_then(|s| ours(host, s))
            .is_some_and(|id| chalk::color(&id).is_some())
        {
            *event.use_block = TriState::False;
            return Flow::Continue;
        }
        beds::click(host, server, event)
    }
    fn right_click_item(&self, host: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
        let (h, server): (&dyn Host, bool) = match host {
            HostSide::Client(h) => (h, false),
            HostSide::Server(h) => (h, true),
        };
        if let Some(id) = ours(h, e.click.stack)
            && packs::Pack::from_id(&id).is_some()
        {
            if server {
                let equip = h
                    .entity(e.click.player_entity_id as u32)
                    .and_then(|p| p.is_shift_key_down(h))
                    == Some(true);
                queue(
                    e.click.player,
                    if equip {
                        Deed::Equip(e.click.hand)
                    } else {
                        Deed::HeldPack(e.click.hand)
                    },
                )
            }
            *e.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        let HostSide::Server(h) = host else { return };
        let l = event.level;
        let players = l.online_players(h).unwrap_or_default();
        chalk::cleanup(h, l);
        for (id, action) in pending_actions(h, &players) {
            let Some(p) = players.iter().copied().find(|p| p.uuid() == id) else {
                continue;
            };
            if p.is_spectator(h) != Some(false) || p.entity().is_alive(h) != Some(true) {
                continue;
            }
            match action {
                Deed::Pack => packs::access(h, p),
                Deed::Equip(hand) => packs::put_on(h, l, p, hand),
                Deed::HeldPack(hand) => packs::held(h, p, hand),
                Deed::GroundPack(pos) => packs::ground::access(h, p, pos),
                Deed::RollUp(pos) => beds::roll_up(h, l, p, pos),
                Deed::CrystalChoice(decision) => panel::apply(h, p, decision),
                Deed::Crystal(hand, pos) => crystal::activate(h, l, p, hand, pos),
                Deed::Mark(hand, pos, face) => chalk::mark(h, l, p, hand, pos, face),
                Deed::Save(page) => chalk::save(h, l, p, page),
                Deed::Picture(pos, picture, left) => boards::show(h, l, p, pos, picture, left),
                Deed::Dye(hand, pos) => boards::dye_marker(h, l, p, hand, pos),
            }
        }
        for &player in &players {
            packs::refresh(h, player);
            packs::ground::tick(h, player);
        }
        beds::tick(h, l, &players);

        crystal::tick(h, l, &players);
    }
    fn crafting_recipe_choice(&self, _: &dyn LoopContext, e: &mut CraftingRecipeChoiceEvent<'_>) {
        boards::arrow_recipe(e);
    }
    fn chunk_load(&self, _: &mut dyn ServerHost, e: &mut ChunkLoadEvent<'_>) {
        if !e.new {
            chalk::reindex(e.dimension)
        }
    }
    fn chunk_unload(&self, _: &mut dyn ServerHost, e: &mut ChunkUnloadEvent<'_>) {
        chalk::reindex(e.dimension)
    }
    fn block_changed(&self, _: &dyn LevelHost, event: &mut BlockChangedEvent) {
        chalk::changed(event)
    }
    fn block_drops(&self, _: &dyn LevelHost, e: &mut BlockDropsEvent<'_>) -> Flow {
        // A confirmed player break can precede the chunk's first index pass.
        if e.breaker.is_some() {
            chalk::removed(e.dimension, e.pos);
        }
        Flow::Continue
    }
    fn entity_place(&self, host: &mut dyn ServerHost, e: &mut EntityPlaceEvent) -> Flow {
        if obstructed(host, e) {
            return Flow::Cancel;
        }
        beds::placed(host, e)
    }
    fn player_set_spawn(&self, host: &mut dyn ServerHost, e: &mut PlayerSetSpawnEvent<'_>) -> Flow {
        beds::sets_spawn(host, e);
        Flow::Continue
    }
    fn living_drops(&self, h: &mut dyn ServerHost, e: &mut LivingDropsEvent<'_>) -> Flow {
        back_slot::drop_equipped(h, e);
        Flow::Continue
    }
    fn player_logged_in(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        if let Some(p) = h.player(e.player) {
            beds::joined(h, p);
            packs::refresh(h, p);
            packs::welcome(h, p)
        }
    }
    fn sleep_finished_time(
        &self,
        h: &mut dyn ServerHost,
        e: &mut SleepFinishedTimeEvent<'_>,
    ) -> Flow {
        beds::morning(h, e.dimension);
        Flow::Continue
    }
    fn player_logged_out(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedOutEvent<'_>) {
        lock(&ACTIONS).retain(|(who, _)| *who != e.player);
        meeting::left(h, e.player);
        crystal::cancel(h, e.player);
        chalk::left(e.player);
        packs::ground::leave(e.player);
    }
    fn level_save(&self, h: &mut dyn ServerHost, _: &mut LevelSaveEvent<'_>) {
        beds::save(h)
    }
    fn server_stopping(&self, h: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        beds::save(h)
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        lock(&ACTIONS).clear();
        beds::closed();
        packs::ground::closed();
        chalk::closed();
        meeting::closed();
        crystal::closed();
    }
    fn client_setup(&self, h: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        controls::setup(h);
    }
    fn item_tooltip(&self, h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
        controls::tooltip(h, e);
    }
    fn client_tick_post(&self, h: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if h.consume_click(MOD_ID, "pack")
            && h.current_screen().is_none()
            && let Some(player) = h.local_player()
            && packs::shortcut_available(h, player.uuid())
            && let Some(up) = PACK.get()
        {
            let _ = up.send(h, &OpenPack { key: 1 });
        }
        packs::client(h);
        chalk::client(h);
        editor::tick(h);
        panel::tick(h);
        picker::tick(h);
    }
    fn client_level_load(&self, _: &mut dyn ClientHost, _: &mut ClientLevelLoadEvent<'_>) {
        crystal::activation::reset();
        chalk::reset();
        panel::closed();
        picker::closed();
        editor::closed()
    }
    fn render_hand(&self, h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) -> Flow {
        crystal::activation::hand(h, e.render);
        Flow::Continue
    }
    fn gui_render_post(&self, h: &dyn ClientHost, e: &mut GuiRenderPostEvent<'_>) {
        crystal::activation::sparks(h, e);
    }
    fn render_living_pre(&self, host: &dyn ClientHost, e: &mut RenderLivingPreEvent<'_>) -> Flow {
        beds::watch_sleeper(host, e.entity);
        Flow::Continue
    }
    fn living_model_posed(&self, _: &dyn LoopContext, e: &mut LivingModelPosedEvent<'_>) {
        beds::pose_sleeper(e)
    }
    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterEntityLayersEvent<'_>,
    ) {
        packs::layers(e)
    }
    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        e: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        stroke::register(e);
    }
    fn submit_custom_geometry(&self, h: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
        chalk::draw(h, e);
    }
    fn screen_render_post(&self, h: &dyn ClientHost, e: &mut ScreenRenderPostEvent<'_>) {
        if h.mod_screen() == Some(MOD_ID)
            && !panel::draw(h, e.draw, e.screen.mouse)
            && !picker::draw(h, e.draw, e.screen.mouse)
        {
            editor::draw(h, e.draw, e.screen.mouse)
        }
    }
    fn screen_char_typed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() == Some(MOD_ID) && panel::rename::character(h, e.c) {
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
        if h.mod_screen() == Some(MOD_ID)
            && (panel::key(h, e.key, e.modifiers) || editor::key(e.key, e.modifiers))
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn screen_mouse_button_pressed_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if !panel::press(h, e.screen.mouse, e.button, e.modifiers)
            && !picker::press(e.screen.mouse, e.button)
        {
            editor::press(e.screen.mouse, e.button);
        }
        Flow::Cancel
    }
    fn screen_mouse_scrolled_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() == Some(MOD_ID) && panel::scroll(e.scroll[1]) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn screen_mouse_dragged_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if !panel::rename::drag(h, e.screen.mouse, e.button) {
            editor::drag(e.screen.mouse);
        }
        Flow::Cancel
    }
    fn screen_mouse_button_released_pre(
        &self,
        h: &dyn ClientHost,
        e: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if h.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if !panel::rename::release(h, e.button) {
            editor::release(e.screen.mouse);
        }
        Flow::Cancel
    }
    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        panel::closed();
        picker::closed();
        editor::closed()
    }
}
