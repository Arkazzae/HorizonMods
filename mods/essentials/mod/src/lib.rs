//! Essentials for Horizon. All authority and persistent state live on the host.
mod admin;
mod commands;
mod compat;
mod config;
mod harvest;
mod inventory;
mod landing;
pub mod mob_rates;
mod mobs;
mod panel;
pub mod server_activity;
mod storage;
mod store;
mod travel;
use commands::Pending;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use store::Profile;
use travel::{To, Travel};

use config::*;
use mod_api::*;
use std::sync::{Mutex, RwLock};
use store::Store;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Bad(&'static str, &'static str);
type Result<T = ()> = std::result::Result<T, Bad>;
const INVALID: Bad = Bad(
    "Invalid arguments. See /essentials help.",
    "Błędne argumenty. Zobacz /essentials help.",
);
const DENIED: Bad = Bad(
    "Unavailable or permission denied.",
    "Opcja niedostępna lub brak uprawnień.",
);
const MISSING: Bad = Bad("Player unavailable.", "Gracz niedostępny.");
const PLAYER: Bad = Bad("Players only.", "Tylko dla graczy.");

#[derive(Clone, Copy, Default)]
struct Lang(bool);
impl Lang {
    fn t<'a>(self, en: &'a str, pl: &'a str) -> &'a str {
        if self.0 { pl } else { en }
    }
    fn error(self, e: Bad) -> &'static str {
        self.t(e.0, e.1)
    }
}

#[derive(Clone, Copy)]
struct Actor {
    player: Option<PlayerRef>,
    lang: Lang,
}
fn base(h: &dyn ServerHost, p: PlayerRef) -> &'static str {
    if p.is_singleplayer_owner(h) || p.permission_level(h).unwrap_or(0) >= 3 {
        "admin"
    } else {
        "player"
    }
}
impl Actor {
    fn id(self) -> Option<u128> {
        self.player.map(|p| p.uuid())
    }
    fn label(self, h: &dyn ServerHost) -> String {
        self.player.map_or_else(
            || "console".into(),
            |p| format!("{} ({:032x})", p.name(h).unwrap_or_default(), p.uuid()),
        )
    }
    fn allows(self, h: &dyn ServerHost, c: &Settings, k: &str) -> bool {
        if matches!(k, "config" | "access" | "history")
            && self
                .player
                .is_some_and(|p| p.is_singleplayer_owner(h) || p.permission_level(h) == Some(4))
        {
            return true;
        }
        self.player.map_or_else(
            || c.commands.get(k).is_none_or(|r| r.enabled),
            |p| c.allows(p.uuid(), base(h, p), k),
        )
    }
    fn require(self, h: &dyn ServerHost, c: &Settings, k: &str) -> Result {
        if self.allows(h, c, k) {
            Ok(())
        } else {
            Err(DENIED)
        }
    }
    fn who(self) -> Result<PlayerRef> {
        self.player.ok_or(PLAYER)
    }
}

struct Session {
    recovery: compat::Recovery,
    lifeline: bool,
    jobs: Vec<inventory::Job>,
    harvests: HashMap<u128, harvest::Harvest>,
    storage: storage::State,
    automatic: Vec<u128>,
    travel: Travel,
    languages: HashMap<u128, Lang>,
    drafts: HashMap<Option<u128>, Pending>,
    levels: mobs::Levels,
    serial: u64,
    tick: u64,

    store: Store,
}
impl Session {
    fn open(h: &dyn ServerHost) -> Result<Self> {
        let dir = h.world_dir().ok_or(store::IO)?.join("essentials");
        Ok(Self {
            store: Store::open_world(dir, h.is_loaded("trailbound"))?,
            recovery: Default::default(),
            lifeline: h.is_loaded("lifeline"),
            jobs: vec![],
            harvests: Default::default(),
            storage: Default::default(),
            automatic: vec![],
            travel: Travel::default(),
            languages: HashMap::new(),
            drafts: HashMap::new(),
            levels: Default::default(),
            serial: store::now().saturating_mul(1000),
            tick: 0,
        })
    }
    fn cfg(&self) -> &Settings {
        self.store.settings()
    }
}

// Teleport and sleep hooks can be re-entered while the server is processing a
// command. Publish committed rules separately so those hooks never wait for it.
#[derive(Default)]
struct Essentials {
    session: Mutex<Option<Session>>,
    hurt: Mutex<HashSet<u32>>,
    policy: RwLock<Option<Settings>>,
}
impl Essentials {
    fn takeover(&self, h: &dyn ServerHost) -> bool {
        matches!(h.dist(), Dist::DedicatedServer)
            && self
                .policy
                .read()
                .unwrap()
                .as_ref()
                .is_some_and(|c| c.takeover)
    }
    fn join(&self, h: &mut dyn ServerHost, id: u128) {
        if let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            if let Ok(p) = s.store.profile(id) {
                s.languages.insert(id, Lang(p.polish));
            }
            if let Some(p) = h.player(id)
                && let Some(d) = p.dimension(h)
                && !s.cfg().entry(id, base(h, p), &d.to_string())
            {
                let _ = travel::evacuate(h, s.cfg(), vec![p]);
            }
        }
    }
    fn leave(&self, h: &mut dyn ServerHost, id: u128) {
        if let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            s.travel.leave(h, id);
            s.jobs.retain(|j| !j.involves(id));
            s.harvests.remove(&id);
            s.storage.close(id);
            s.storage.hinted.remove(&id);
            s.drafts
                .retain(|issuer, d| *issuer != Some(id) && !d.concerns(id));
            s.languages.remove(&id);
        }
    }

    fn publish(&self, c: &Settings) {
        *self.policy.write().unwrap_or_else(|e| e.into_inner()) = Some(c.clone());
    }
    fn start(&self, h: &dyn ServerHost) {
        let Ok(mut guard) = self.session.try_lock() else {
            return;
        };
        if guard.is_some() {
            return;
        }
        if let Ok(world) = Session::open(h) {
            self.publish(world.cfg());
            *guard = Some(world);
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Essentials {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        travel::register(r);
    }
    fn register_commands(&self, h: &mut dyn ServerHost, e: &mut RegisterCommandsEvent<'_>) {
        self.start(h);
        commands::register(e, self.takeover(h));
    }
    fn replace_vanilla_commands(
        &self,
        h: &mut dyn ServerHost,
        e: &mut ReplaceVanillaCommandsEvent<'_>,
    ) {
        self.start(h);
        if self.takeover(h) {
            e.roots.extend(["tp".into(), "teleport".into()]);
        }
    }
    fn run_mod_command(&self, h: &mut dyn ServerHost, e: &mut RunModCommandEvent<'_>) -> Flow {
        commands::dispatch(self, h, e)
    }
    fn living_damage_post(&self, _: &mut dyn LevelRandomHost, e: &mut LivingDamagePostEvent<'_>) {
        if e.kind == "minecraft:player"
            && let Ok(id) = u32::try_from(e.entity)
        {
            self.hurt.lock().unwrap().insert(id);
        }
    }
    fn player_destroyed_block(&self, h: &mut dyn ServerHost, e: &mut PlayerDestroyedBlockEvent) {
        // The extra breaks run with this lock held. Their own notifications
        // cannot enqueue another harvest.
        if let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            s.harvest(h, e);
        }
    }
    fn container_click(&self, _: &mut dyn ServerHost, e: &mut ContainerClickEvent<'_>) -> Flow {
        if e.carried.is_none() {
            self.storage_click(e.player, e.window, e.slot, e.button, e.mode);
        }
        Flow::Continue
    }
    fn menu_clicked(&self, _: &mut dyn ServerHost, e: &mut MenuClickedEvent) {
        self.storage_click(e.uuid, e.window, e.slot, e.button, e.mode);
    }
    fn player_container_open(&self, h: &mut dyn ServerHost, e: &mut PlayerContainerOpenEvent<'_>) {
        if (e.menu.starts_with("minecraft:generic_9x") || e.menu == "minecraft:shulker_box")
            && let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
            && let Some(p) = h.player(e.player)
            && s.cfg().allows(e.player, base(h, p), "storage")
            && s.storage.hinted.insert(e.player)
        {
            let _ = p.action_bar(
                h,
                Text::literal(s.lang(e.player).t(
                    "Right-click outside the window with an empty cursor to sort or move stacks.",
                    "Kliknij PPM poza oknem z pustym kursorem, aby sortować lub przenosić stosy.",
                )),
            );
        }
    }
    fn player_container_close(
        &self,
        _: &mut dyn ServerHost,
        e: &mut PlayerContainerCloseEvent<'_>,
    ) {
        if let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            s.storage.close(e.player);
        }
    }
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = host
            && let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            if s.lifeline {
                s.recovery.scan(h);
            }
            s.travel.activity.scan(h);
            s.share_mobs(h, event.level);
            s.inventory_tick(h, event.level);
            s.harvest_tick(h, event.level);
            s.storage_tick(h, event.level);
        }
    }
    fn level_unload(&self, _: &mut dyn ServerHost, e: &mut LevelUnloadEvent<'_>) {
        if let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            s.recovery.unload(e.dimension);
            s.travel.activity.unload(e.dimension);
            s.levels.unload(e.dimension);
        }
    }
    fn player_spawn_location(&self, h: &mut dyn ServerHost, e: &mut PlayerSpawnLocationEvent<'_>) {
        let dim = match *e.level {
            LevelDimension::Nether => NETHER,
            LevelDimension::End => END,
            _ => return,
        };
        let role = if h.pre_login_permission_level(e.player).unwrap_or(0) >= 3 {
            "admin"
        } else {
            "player"
        };
        let denied = self
            .policy
            .read()
            .unwrap()
            .as_ref()
            .is_some_and(|c| !c.entry(e.player, role, dim));
        if denied
            && let Ok(lock) = self.session.try_lock()
            && let Some(s) = lock.as_ref()
            && let Ok(safe) = travel::evac_point(h, s.cfg())
        {
            *e.level = LevelDimension::Overworld;
            *e.position = safe.pos;
            [e.yaw, e.pitch] = safe.rotation;
        }
    }
    fn server_tick(&self, h: &mut dyn ServerHost, e: &mut ServerTickEvent<'_>) {
        if !matches!(
            e.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            return;
        }
        let Ok(mut lock) = self.session.try_lock() else {
            return;
        };
        let Some(s) = lock.as_mut() else { return };
        let hurt = std::mem::take(&mut *self.hurt.lock().unwrap());
        s.tick = s.tick.wrapping_add(1);
        s.schedule_backups(h);
        s.travel.tick(h, s.store.settings(), &hurt, &s.languages);
        if s.tick.is_multiple_of(20) {
            s.drafts.retain(|_, d| d.until > Instant::now());
            if s.cfg().nether != Gate::Open || s.cfg().end != Gate::Open {
                for p in travel::excluded(h, s.cfg()) {
                    if p.entity().is_alive(h) != Some(true) {
                        continue;
                    }
                    if travel::evacuate(h, s.cfg(), vec![p]).is_err() {
                        let l = s.lang(p.uuid());
                        let _ = p.disconnect(
                            h,
                            Text::literal(l.t(
                                "Dimension closed. Ask the host to check spawn.",
                                "Wymiar zamknięty. Poproś administratora o sprawdzenie spawnu.",
                            )),
                        );
                    }
                }
            }
        }
    }
    fn player_logged_in(&self, h: &mut dyn ServerHost, e: &mut PlayerLoggedInEvent<'_>) {
        self.join(h, e.player)
    }
    fn player_respawned(&self, h: &mut dyn ServerHost, e: &mut PlayerRespawnedEvent<'_>) {
        self.join(h, e.player)
    }
    fn player_leaving(&self, h: &mut dyn ServerHost, e: &mut PlayerLeavingEvent<'_>) {
        self.leave(h, e.player)
    }
    fn player_died(&self, h: &mut dyn ServerHost, e: &mut PlayerDiedEvent<'_>) {
        self.leave(h, e.player)
    }

    fn server_started(&self, h: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        self.start(h);
        if self.policy.read().unwrap().is_none() {
            eprintln!(
                "[Essentials] Check the world folder and essentials/settings.json. Commands unavailable."
            );
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        self.hurt.lock().unwrap().clear();
        self.session
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        self.policy
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .take();
    }
    #[listener(receive_cancelled)]
    fn finalize_spawn(&self, h: &dyn Host, e: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if let Some(c) = self.policy.read().unwrap().as_ref() {
            mobs::finalize(h, &c.mobs, e);
        }
        if e.cancelled {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn mob_spawn_position_check(&self, h: &dyn Host, e: &mut MobSpawnPositionCheckEvent<'_>) {
        if let Some(c) = self.policy.read().unwrap().as_ref() {
            mobs::generated(h, &c.mobs, e);
        }
    }
    fn potential_spawns(&self, _: &dyn Host, e: &mut PotentialSpawnsEvent<'_>) -> Flow {
        if let Some(c) = self.policy.read().unwrap().as_ref() {
            mobs::potential(&c.mobs, e);
        }
        Flow::Continue
    }
    fn player_spawn_phantoms(
        &self,
        h: &mut dyn ServerHost,
        e: &mut PlayerSpawnPhantomsEvent<'_>,
    ) -> Option<PhantomSpawnResult> {
        let policy = self.policy.read().unwrap();
        mobs::phantoms(h, &policy.as_ref()?.mobs, e)
    }
    fn sleepers_needed(&self, _: &dyn Host, e: &mut SleepersNeededEvent<'_>) {
        if let Some(c) = self.policy.read().unwrap().as_ref() {
            e.needed = c.sleep.needed(e.active, e.needed);
        }
    }
    fn entity_travel_to_dimension(
        &self,
        h: &mut dyn ServerHost,
        e: &mut EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        let Some(p) = LivingRef::new(e.entity).player(h) else {
            return Flow::Continue;
        };
        if p.dimension(h)
            .is_some_and(|id| id.to_string() == e.dimension)
        {
            return Flow::Continue;
        }
        if self
            .policy
            .read()
            .unwrap()
            .as_ref()
            .is_some_and(|c| !c.entry(p.uuid(), base(h, p), e.dimension))
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
