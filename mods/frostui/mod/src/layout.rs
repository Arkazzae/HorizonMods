//! Coordinates are in a centred 480 × 270 safe area. Native HUD rows keep
//! their own pixel sizes, so their positions use the available travel instead.
use mod_api::{ClientHost, ConfigFileError, ConfigPath};
use serde::{Deserialize, Deserializer, de::Error};
use std::sync::{
    Arc, LazyLock, RwLock,
    atomic::{AtomicBool, Ordering},
};

use crate::defaults::DEFAULTS;
static ACTIVE: LazyLock<RwLock<Arc<Layout>>> =
    LazyLock::new(|| RwLock::new(Arc::new(parse(DEFAULTS).expect("bundled layout"))));
static RELOAD: AtomicBool = AtomicBool::new(true);

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    version: u8,
    pub winter: bool,
    pub snow: u16,
    pub push: u16,
    pub blur: u8,
    pub landscape: bool,
    #[serde(deserialize_with = "color")]
    pub background: u32,
    pub title: Vec<Widget>,
    pub pause: Vec<Widget>,
    pub hud: Vec<Widget>,
    #[serde(default)]
    pub submenu: Vec<Widget>,
    #[serde(default)]
    pub classic: bool,
    #[serde(default)]
    pub java_title: bool,
    #[serde(default)]
    pub stock: bool,
    #[serde(default)]
    pub stock_pause: bool,
    #[serde(default)]
    pub panorama: bool,
    #[serde(default)]
    pub video: u16,
    #[serde(default)]
    pub images: u8,
    #[serde(default)]
    pub click: bool,
    #[serde(default)]
    pub hover: bool,
    #[serde(default = "default_volume")]
    pub volume: u8,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Widget {
    pub id: String,
    // Override the artwork without changing this widget's action or hit box.
    #[serde(default)]
    pub art: Option<usize>,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub game_label: bool,
    #[serde(default)]
    pub translations: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub splashes: Vec<String>,
    #[serde(default = "yes")]
    pub motion: bool,
    #[serde(default)]
    pub game_splash: bool,
    pub label: String,
    pub en: String,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub size: f32,
    pub visible: bool,
    #[serde(deserialize_with = "color")]
    pub color: u32,
    #[serde(deserialize_with = "color")]
    pub text: u32,
}

fn color<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let value = String::deserialize(d)?;
    let raw = value
        .strip_prefix('#')
        .filter(|s| matches!(s.len(), 6 | 8) && s.bytes().all(|v| v.is_ascii_hexdigit()))
        .ok_or_else(|| D::Error::custom("expected #RRGGBB or #AARRGGBB"))?;
    let rgb = u32::from_str_radix(raw, 16).map_err(D::Error::custom)?;
    Ok(if raw.len() == 6 {
        rgb | 0xff000000
    } else {
        rgb
    })
}

pub fn scale([width, height]: [f32; 2]) -> f32 {
    (width / 480.).min(height / 270.)
}

fn yes() -> bool {
    true
}
fn default_volume() -> u8 {
    50
}

const EXTRA_LANGS: &[&str] = &["de_de", "fr_fr", "es_es", "ja_jp"];
const LOCALE: &str = "frostui.locale";

/// Hands the game every text of Frost UI. A second call for a language would drop what the first
/// one gave, so the other parts only list theirs.
pub fn setup(host: &dyn ClientHost) {
    for &locale in EXTRA_LANGS.iter().chain(["pl_pl", "en_us"].iter()) {
        host.set_translations(locale, &texts(locale));
    }
}
fn texts(locale: &str) -> Vec<(String, String)> {
    // At the title the game language is exposed through translations.
    let mut all = vec![(LOCALE.into(), locale.into())];
    if ["pl_pl", "en_us"].contains(&locale) {
        let polish = locale == "pl_pl";
        all.extend(crate::achievements::texts(polish));
        all.extend(crate::keys::texts(polish))
    }
    all
}

fn game_key(action: &str) -> Option<&'static str> {
    Some(match action {
        "worlds" => "menu.singleplayer",
        "servers" => "menu.multiplayer",
        "realms" => "menu.online",
        "friends" => "gui.friends.open",
        "language" => "options.language",
        "accessibility" => "options.accessibility",
        "keys" => "controls.keybinds",
        "copyright" => "title.credits",
        "create" => "selectWorld.create",
        "options" => "menu.options",
        "quit" => "menu.quit",
        "resume" => "menu.returnToGame",
        "disconnect" => "menu.returnToMenu",
        "back" => "gui.back",
        "heading" => "menu.game",
        _ => return None,
    })
}

impl Widget {
    pub fn image_slot(&self) -> Option<usize> {
        ["image0", "image1", "image2", "image3"]
            .iter()
            .position(|name| *name == self.id)
    }
    fn fallback(&self, code: &str) -> &str {
        match code {
            "pl_pl" if !self.label.is_empty() => &self.label,
            _ => self
                .translations
                .get(code)
                .filter(|s| !s.is_empty())
                .unwrap_or(if self.en.is_empty() {
                    &self.label
                } else {
                    &self.en
                }),
        }
    }

    pub fn native_label(&self, host: &dyn ClientHost) -> Option<String> {
        if self.id == "version" {
            return Some(format!("Minecraft {}", host.game_version()));
        }
        let key = game_key(if self.action.is_empty() {
            &self.id
        } else {
            &self.action
        })?;
        host.translate(key).filter(|s| !s.is_empty() && s != key)
    }

    pub fn localized(&self, host: &dyn ClientHost) -> String {
        if self.game_label
            && let Some(value) = self.native_label(host)
        {
            return value;
        }
        let code = host.translate(LOCALE);
        self.fallback(code.as_deref().unwrap_or("en_us")).into()
    }

    pub fn rect(&self, screen: [f32; 2]) -> [f32; 4] {
        let s = scale(screen);
        [
            (screen[0] - 480. * s) * 0.5 + self.x as f32 * s,
            (screen[1] - 270. * s) * 0.5 + self.y as f32 * s,
            self.w as f32 * s,
            self.h as f32 * s,
        ]
    }
}

fn parse(bytes: &[u8]) -> Result<Layout, String> {
    if bytes.len() > 65536 {
        return Err("layout larger than 64 KiB".into());
    }
    let cfg: Layout = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if cfg.version != 1 || cfg.blur > 10 || cfg.snow > 360 || cfg.push > 100 {
        return Err("unsupported version or effect strength".into());
    }
    if cfg.images > 15 || cfg.video > 72 || cfg.volume > 100 {
        return Err("invalid media settings".into());
    }
    let title_actions = &[
        "worlds",
        "servers",
        "realms",
        "friends",
        "language",
        "accessibility",
        "create",
        "mods",
        "keys",
        "options",
        "quit",
        "vanilla",
        "submenu",
    ][..];
    let submenu_actions = &[
        "worlds", "servers", "create", "mods", "keys", "options", "quit", "vanilla", "back",
    ][..];
    for (page, widgets, actions) in [
        ("title", &cfg.title, title_actions),
        ("submenu", &cfg.submenu, submenu_actions),
        (
            "pause",
            &cfg.pause,
            &["resume", "disconnect", "vanilla"][..],
        ),
        ("hud", &cfg.hud, &[][..]),
    ] {
        let hud = page == "hud";
        if widgets.len() > 32 {
            return Err("too many widgets".into());
        }
        for (i, w) in widgets.iter().enumerate() {
            let splash = !hud && w.id.starts_with("splash-");
            let button = actions.contains(&w.id.as_str()) || (!hud && w.id.starts_with("button-"));
            let known = if hud {
                matches!(w.id.as_str(), "chat" | "boss" | "clock" | "coords")
            } else {
                matches!(w.id.as_str(), "heading" | "subtitle")
                    || (page == "title" && matches!(w.id.as_str(), "version" | "copyright"))
            };
            if !(w
                .image_slot()
                .is_some_and(|slot| cfg.images & (1 << slot) != 0)
                || known
                || button
                || splash
                || w.id.starts_with("text-"))
                || w.art.is_some_and(|slot| {
                    slot >= 4
                        || cfg.images & (1 << slot) == 0
                        || matches!(w.id.as_str(), "chat" | "boss")
                })
                || (!w.action.is_empty() && !(button && actions.contains(&w.action.as_str())))
                || (w.id.starts_with("button-") && w.action.is_empty())
                || (!splash && (w.game_splash || !w.splashes.is_empty()))
                || w.splashes.len() > 32
                || w.translations
                    .keys()
                    .any(|k| !EXTRA_LANGS.contains(&k.as_str()))
                || w.id.len() > 40
                || !w
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
                || (w.id == "chat" && (w.w, w.h, w.visible) != (200, 38, true))
                || (w.id == "boss" && (w.w, w.h) != (182, 15))
                || widgets[..i].iter().any(|a| a.id == w.id)
                || w.w < 8
                || w.h < 8
                || u32::from(w.x) + u32::from(w.w) > 480
                || u32::from(w.y) + u32::from(w.h) > 270
                || !(0.5..=4.).contains(&w.size)
                || [&w.en, &w.label]
                    .iter()
                    .copied()
                    .chain(w.translations.values())
                    .chain(w.splashes.iter())
                    .any(|s| s.chars().count() > 64 || s.chars().any(char::is_control))
            {
                return Err(format!("invalid widget {}", w.id));
            }
        }
    }
    Ok(cfg)
}

pub fn load(host: &dyn ClientHost) {
    if !RELOAD.swap(false, Ordering::Relaxed) {
        return;
    }
    let path = ConfigPath::new("frostui/layout.json").unwrap();
    let files = host.config_files();
    let apply = |layout: Layout| {
        if let Err(reason) = crate::media::load(host, &layout) {
            eprintln!("Frost UI: {reason}. Keeping previous layout.");
            return;
        }
        *ACTIVE.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(layout);
    };
    match files.read(&path) {
        Ok(bytes) => match parse(&bytes) {
            Ok(layout) => apply(layout),
            Err(reason) => eprintln!("Frost UI: {reason}. Keeping previous layout."),
        },
        Err(ConfigFileError::NotFound) => {
            apply(parse(DEFAULTS).expect("bundled layout"));
            if let Err(e) = files.write(&path, DEFAULTS) {
                eprintln!("Frost UI: cannot save defaults: {e}")
            }
        }
        Err(e) => eprintln!("Frost UI: cannot read layout: {e}"),
    }
}

pub fn reload() {
    RELOAD.store(true, Ordering::Relaxed);
}

pub fn current() -> Arc<Layout> {
    Arc::clone(&ACTIVE.read().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_of_the_mod_keeps_its_texts() {
        for (locale, done) in [("pl_pl", "Cofnij"), ("en_us", "Undo")] {
            let all = texts(locale);
            let get = |key: &str| all.iter().find(|t| t.0 == key).map(|t| &*t.1);
            assert_eq!(get("frostui.locale"), Some(locale));
            assert_eq!(get("frostui.keys.undo"), Some(done));
            assert!(all.iter().any(|t| t.0.starts_with("frostui.achievements.")));
        }
        assert_eq!(texts("de_de").len(), 1);
    }
    #[test]
    fn same_safe_area_in_portrait_and_widescreen() {
        let layout = parse(DEFAULTS).unwrap();
        let w = &layout.title[0];
        for screen in [[320., 240.], [1920., 1080.], [700., 240.], [240., 400.]] {
            let [x, y, width, height] = w.rect(screen);
            assert!((x + width * 0.5 - screen[0] * 0.5).abs() < 0.001);
            assert!(y >= 0. && y + height <= screen[1]);
        }
        assert_eq!(w.color, 0);
        assert_eq!(w.text, 0xffffffff);
        assert!(layout.java_title && layout.stock && layout.stock_pause && layout.panorama);
        assert!(!layout.winter);
    }
    #[test]
    fn reject_invalid_imports() {
        let mut v: serde_json::Value = serde_json::from_slice(DEFAULTS).unwrap();
        for (key, value) in [
            ("id", "quit"),
            ("id", "shell"),
            ("x", "480"),
            ("color", "#zzz"),
        ] {
            let mut bad = v.clone();
            bad["title"][0][key] = if key == "x" { 480.into() } else { value.into() };
            assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err());
        }
        v["snow"] = 361.into();
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }

    #[test]
    fn old_layouts_and_custom_actions() {
        let mut v: serde_json::Value = serde_json::from_slice(DEFAULTS).unwrap();
        for field in [
            "stock",
            "stock_pause",
            "classic",
            "java_title",
            "panorama",
            "images",
            "volume",
            "click",
            "hover",
            "video",
            "submenu",
        ] {
            v.as_object_mut().unwrap().remove(field);
        }
        let read = |v: &serde_json::Value| parse(&serde_json::to_vec(v).unwrap());
        assert!(!read(&v).unwrap().stock);
        assert!(!read(&v).unwrap().java_title);
        let mut item = v["title"][0].clone();
        item["id"] = "button-next".into();
        item["action"] = "submenu".into();
        item["translations"] = serde_json::json!({"ja_jp":"次へ"});
        v["title"][0] = item.clone();
        let layout = read(&v).unwrap();
        assert_eq!(layout.title[0].fallback("ja_jp"), "次へ");
        assert_eq!(layout.title[0].fallback("xx"), "Minecraft");
        v["pause"][0] = item;
        assert!(read(&v).is_err());
    }

    #[test]
    fn title_only_controls_and_decorations() {
        let mut v: serde_json::Value = serde_json::from_slice(DEFAULTS).unwrap();
        v["title"] = serde_json::json!([v["title"][0]]);
        let read = |v: &serde_json::Value| parse(&serde_json::to_vec(v).unwrap());
        for id in [
            "realms",
            "friends",
            "language",
            "accessibility",
            "version",
            "copyright",
        ] {
            v["title"][0]["id"] = id.into();
            assert!(read(&v).unwrap().java_title);
            for other in ["pause", "submenu", "hud"] {
                let mut bad = v.clone();
                bad[other] = serde_json::json!([v["title"][0]]);
                assert!(read(&bad).is_err());
            }
            if matches!(id, "version" | "copyright") {
                let mut bad = v.clone();
                bad["title"][0]["action"] = "quit".into();
                assert!(read(&bad).is_err());
            }
        }
        v["title"][0]["id"] = "button-shortcut".into();
        v["title"][0]["action"] = "language".into();
        assert!(read(&v).is_ok());
        v["title"][0]["action"] = "options:arbitrary".into();
        assert!(read(&v).is_err());
    }

    #[test]
    fn artwork_requires_a_declared_image_slot() {
        let mut v: serde_json::Value = serde_json::from_slice(DEFAULTS).unwrap();
        v["images"] = 8.into();
        for (slot, valid) in [(0, false), (3, true), (4, false), (63, false)] {
            v["title"][0]["art"] = slot.into();
            assert_eq!(parse(&serde_json::to_vec(&v).unwrap()).is_ok(), valid);
        }
    }
    #[test]
    fn rejects_bad_splashes_images_and_media() {
        let mut v: serde_json::Value = serde_json::from_slice(DEFAULTS).unwrap();
        for (k, n) in [("images", 16), ("volume", 101), ("video", 73)] {
            let mut bad = v.clone();
            bad[k] = n.into();
            assert!(parse(&serde_json::to_vec(&bad).unwrap()).is_err());
        }
        v["title"][0]["id"] = "image2".into();
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
        v["images"] = 4.into();
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_ok());
        v["title"][0]["id"] = "splash-extra".into();
        v["title"][0]["splashes"] = serde_json::json!(vec!["x"; 33]);
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
}
