use mod_api::{ConfigFileError, ConfigPath, ServerHost, SettingSpec};
use std::sync::RwLock;

pub const RED: u32 = 0xf25562;
pub const GREEN: u32 = 0x54ddae;

pub fn settings() -> Vec<SettingSpec> {
    let label = |key: &str| format!("setting.lifeline.{key}");
    vec![
        SettingSpec::toggle("compass", label("compass"), true),
        SettingSpec::choice(
            "marker",
            label("marker"),
            ["heart", "bar", "off"].map(label),
            2,
        ),
        SettingSpec::toggle("outline", label("outline"), true),
        SettingSpec::toggle("pulse", label("pulse"), true),
        SettingSpec::color("waiting", label("waiting"), RED),
        SettingSpec::color("helping", label("helping"), GREEN),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub downed: bool,
    pub bodies: bool,
    pub owner_only: bool,
    pub poses: bool,
    pub countdown: u32,
    pub repeat_window: u32,
    pub revive: u32,
    pub health: f32,
    pub shield: u32,
    pub reach: f64,
    pub decay: u32,
    pub burial: u32,
}

const DEFAULT: Rules = Rules {
    downed: true,
    bodies: true,
    owner_only: false,
    poses: true,
    countdown: 1200,
    repeat_window: 6000,
    revive: 100,
    health: 6.,
    shield: 60,
    reach: 3.5,
    decay: 12000,
    burial: 24000,
};
const EXAMPLE: &str = "# Lifeline - restart the world after editing.
downed = true
bodies = true
owner_only = false
poses = true
downed_seconds = 60
# A second fall within this window halves the timer. Zero disables the penalty.
repeat_window_seconds = 300
revive_seconds = 5
revive_health = 6
protection_seconds = 3
reach_blocks = 3.5
# Zero disables this stage and all later stages.
body_seconds = 600
skeleton_seconds = 1200
";

static RULES: RwLock<Rules> = RwLock::new(DEFAULT);
pub fn rules() -> Rules {
    *RULES.read().unwrap_or_else(|e| e.into_inner())
}

pub fn load(host: &dyn ServerHost) {
    let path = ConfigPath::new("lifeline/server.toml").unwrap();
    let files = host.config_files();
    let data = match files.read(&path) {
        Ok(data) => data,
        Err(ConfigFileError::NotFound) => {
            if let Err(e) = files.write(&path, EXAMPLE.as_bytes()) {
                eprintln!("lifeline: cannot create server.toml: {e}");
            }
            EXAMPLE.as_bytes().to_vec()
        }
        Err(e) => {
            eprintln!("lifeline: cannot read server.toml: {e}");
            Vec::new()
        }
    };
    let loaded = parse(&data).unwrap_or_else(|key| {
        eprintln!("lifeline: invalid {key} in server.toml, using defaults with private loot");
        Rules {
            owner_only: true,
            ..DEFAULT
        }
    });
    *RULES.write().unwrap_or_else(|e| e.into_inner()) = loaded;
}

fn parse(data: &[u8]) -> Result<Rules, String> {
    let doc = std::str::from_utf8(data)
        .ok()
        .and_then(|s| s.parse::<toml_edit::DocumentMut>().ok())
        .ok_or("TOML")?;
    let mut r = DEFAULT;
    for (key, v) in doc.iter() {
        let flag = || v.as_bool().ok_or(key);
        let number = |min, max| {
            v.as_float()
                .or_else(|| v.as_integer().map(|n| n as f64))
                .filter(|n| (min..=max).contains(n))
                .ok_or(key)
        };
        let ticks = |min, max| number(min, max).map(|s| (s * 20.).round() as u32);
        match key {
            "downed" => r.downed = flag()?,
            "bodies" => r.bodies = flag()?,
            "owner_only" => r.owner_only = flag()?,
            "poses" => r.poses = flag()?,
            "downed_seconds" => r.countdown = ticks(1., 3600.)?,
            "repeat_window_seconds" => r.repeat_window = ticks(0., 86400.)?,
            "revive_seconds" => r.revive = ticks(0.5, 120.)?,
            "revive_health" => r.health = number(1., 1024.)? as f32,
            "protection_seconds" => r.shield = ticks(0., 300.)?,
            "reach_blocks" => r.reach = number(1., 6.)?,
            "body_seconds" => r.decay = ticks(0., 2_592_000.)?,
            "skeleton_seconds" => r.burial = ticks(0., 2_592_000.)?,
            _ => return Err(key.to_owned()),
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_are_independent_and_times_round_to_ticks() {
        assert_eq!(parse(EXAMPLE.as_bytes()).unwrap(), DEFAULT);
        let r = parse(b"bodies=false\nrevive_seconds=2.5\nowner_only=true").unwrap();
        assert_eq!(
            r,
            Rules {
                bodies: false,
                revive: 50,
                owner_only: true,
                ..DEFAULT
            }
        );
        for invalid in [
            "downed_seconds=0",
            "reach_blocks=nan",
            "revive_seconds=121",
            "poses=1",
            "foo=1",
        ] {
            assert!(parse(invalid.as_bytes()).is_err());
        }
    }
}
