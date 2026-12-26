use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use crate::{
    CREAM, Style,
    gaze::Gaze,
    plaque::{self, Discovery, Mode, Plaque, Title},
    tuning,
};
use mod_api::{
    ClientHost, ConfigFileError, ConfigPath, CrosshairTarget, HudMode, LevelRef, LightLayer,
    LivingRef,
};

#[derive(Default)]
pub struct Client {
    pub style: Option<Style>,
    pub color: u32,
    pub opacity: f32,
    pub position: [f32; 2],
    pub now: Option<Plaque>,
    pub gaze: Gaze,
    pub drawn: Option<Instant>,
    rules: BTreeMap<String, Mode>,
    discovery: Discovery,
    file: Option<ConfigPath>,
}

pub fn client() -> MutexGuard<'static, Option<Client>> {
    static CLIENT: Mutex<Option<Client>> = Mutex::new(None);
    CLIENT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn file(host: &dyn ClientHost) -> Option<ConfigPath> {
    let player = host.local_player()?.uuid();
    let server = host.client_session().client_server()?;
    let key = if server.integrated_local {
        format!("world/{}", server.save_folder?)
    } else {
        format!("server/{}", server.address?)
    };
    // Stable filename without putting a server address or path in the directory.
    let hash = key.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    ConfigPath::new(&format!("known/{player:032x}-{hash:016x}.txt")).ok()
}

fn load(host: &dyn ClientHost) -> Client {
    let mut state = Client::default();
    let path = ConfigPath::new("sightline/rules.txt").expect("static config path");
    let config = host.config_files();
    match config.read(&path) {
        Ok(bytes) => state.rules = plaque::rules(&String::from_utf8_lossy(&bytes)),
        Err(ConfigFileError::NotFound) => {
            if let Err(e) = config.write(&path, plaque::EXAMPLES.as_bytes()) {
                eprintln!("sightline: cannot create rules: {e}");
            }
        }
        Err(e) => eprintln!("sightline: cannot load rules: {e}"),
    }
    if let Some(path) = file(host) {
        match host.data_files().read(&path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => state.discovery = Discovery::load(&text),
                Err(e) => {
                    eprintln!("sightline: invalid discovery data: {e}");
                    return state;
                }
            },
            Err(ConfigFileError::NotFound) => (),
            Err(e) => {
                eprintln!("sightline: cannot read discoveries: {e}");
                return state;
            }
        }
        state.file = Some(path);
    }
    state
}

pub fn tick(host: &dyn ClientHost) {
    let Some(level) = host.client_session().client_level() else {
        *client() = None;
        return;
    };
    if host.local_player().is_none() {
        return;
    }
    let mut guard = client();
    let state = guard.get_or_insert_with(|| load(host));
    state.style = match host.setting_choice("style") {
        Some(1) => Some(Style::Ribbon),
        Some(2) => Some(Style::Caption),
        Some(3) => None,
        _ => Some(Style::Frame),
    };
    if state.style.is_none()
        || host.current_screen().is_some()
        || !host.camera_type().is_first_person()
        || host.hud_mode() != HudMode::AllVisible
        || through_spyglass(host)
    {
        state.now = None;
        state.gaze.clear();
        state.discovery.reset();
        return;
    }
    state.color = 0xff000000 | host.setting_color("color").unwrap_or(CREAM);
    state.opacity = host.setting_f64("opacity").unwrap_or(65.) as f32 / 100.;
    state.position = [
        host.setting_f64("horizontal").unwrap_or(50.),
        host.setting_f64("vertical").unwrap_or(0.),
    ]
    .map(|v| v as f32 / 100.);
    state.now = inspect(host, level, state);
    if state.now.is_none() {
        state.discovery.reset();
    }
}

fn inspect(host: &dyn ClientHost, level: LevelRef, state: &mut Client) -> Option<Plaque> {
    let (kind, id, cells, health) = match host.crosshair_target()? {
        CrosshairTarget::Block {
            pos, state, hit, ..
        } => {
            let at = [pos.x, pos.y, pos.z];
            (
                "block",
                state.block().id(host).to_string(),
                [at, std::array::from_fn(|i| at[i] + hit.face[i])],
                None,
            )
        }
        CrosshairTarget::Entity { entity, point, .. } => {
            if host
                .client_entity_flags(entity)
                .is_some_and(|f| f.invisible)
            {
                return None;
            }
            let live = host.client_living_snapshot(entity)?;
            let id = entity.kind(host)?.id(host).to_string();
            if live.alive == Some(false)
                || matches!(id.as_str(), "minecraft:player" | "minecraft:armor_stand")
            {
                return None;
            }
            let at = point.map(|v| v.floor() as i32);
            ("entity", id, [at, at], live.health.zip(live.max_health))
        }
        _ => return None,
    };
    let block = kind == "block";
    let key = if block { "blocks" } else { "mobs" };
    let base = Mode::from_choice(host.setting_choice(key));
    if base == Mode::Hide {
        return None;
    }
    let about = format!("{kind} {id}");
    let mode = state.rules.get(&about).copied().unwrap_or(base);
    let brightness = light(host, level, cells);
    if mode == Mode::Hide
        || (brightness < tuning::DARK && host.setting_bool("dark").unwrap_or(true))
    {
        return None;
    }
    let delay = host.setting_f64("seconds").unwrap_or(2.) as u32 * 20;
    let (visible, learned) = state.discovery.observe(&about, mode, delay);
    if learned
        && let Some(path) = &state.file
        && let Err(e) = host
            .data_files()
            .write(path, state.discovery.save().as_bytes())
    {
        eprintln!("sightline: cannot save discoveries: {e}");
    }
    if visible == Mode::Unknown {
        let title = if host.setting_choice("mask") == Some(1) {
            Title::Bar
        } else {
            Title::Unknown
        };
        return Some(Plaque {
            about,
            title,
            line: None,
        });
    }
    let (namespace, path) = id.split_once(':')?;
    let key = format!("{kind}.{namespace}.{}", path.replace('/', "."));
    let name = host
        .translate(&key)
        .filter(|name| name != &key)
        .unwrap_or_else(|| path.replace(['_', '/'], " "));
    let mut details = Vec::new();
    if block && host.setting_bool("light").unwrap_or(false) {
        let label = host
            .translate("gui.sightline.light")
            .unwrap_or_else(|| "Light".into());
        details.push(format!("{label} {brightness}/15"));
    }
    if let Some((hp, max)) = health
        && host.setting_bool("health").unwrap_or(true)
    {
        details.push(format!("♥ {:.0}/{max:.0}", hp.ceil()));
    }
    if host.setting_bool("id").unwrap_or(false) {
        details.push(id)
    }
    Some(Plaque {
        about,
        title: Title::Name(name),
        line: (!details.is_empty()).then(|| details.join("  ·  ")),
    })
}

fn through_spyglass(host: &dyn ClientHost) -> bool {
    let Some(hand) = host.local_item_use().map(|held| held.hand) else {
        return false;
    };
    let stack = host
        .local_player()
        .and_then(|p| LivingRef::new(p.entity()).hand_item(host, hand));
    stack.is_some_and(|stack| stack.item().id(host) == "minecraft:spyglass")
}

/// The brightest of these cells, with the time of day in it.
fn light(host: &dyn ClientHost, level: LevelRef, cells: [[i32; 3]; 2]) -> u8 {
    let dark = level.get_sky_darken(host).unwrap_or(0);
    let at = |cell| {
        let read = |layer| level.brightness(host, layer, cell).unwrap_or(0);
        read(LightLayer::Block).max(read(LightLayer::Sky) - dark)
    };
    at(cells[0]).max(at(cells[1])).clamp(0, 15) as u8
}
