//! Essentials for Horizon. All authority and persistent state live on the host.
mod config;
mod store;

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
    store: Store,
}
impl Session {
    fn open(h: &dyn ServerHost) -> Result<Self> {
        let dir = h.world_dir().ok_or(store::IO)?.join("essentials");
        Ok(Self {
            store: Store::open(dir)?,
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
    policy: RwLock<Option<Settings>>,
}
impl Essentials {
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
    fn server_started(&self, h: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        self.start(h);
        if self.policy.read().unwrap().is_none() {
            eprintln!(
                "[Essentials] Check the world folder and essentials/settings.json. Commands unavailable."
            );
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        self.session
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        self.policy
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .take();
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
