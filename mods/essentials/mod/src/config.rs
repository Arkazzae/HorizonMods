use crate::harvest_access::{Access, KEYS};
use crate::{
    Bad, INVALID, Result,
    mobs::{Mobs, parse_rate, rate_label},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap as Map;

pub const OVERWORLD: &str = "minecraft:overworld";
pub const NETHER: &str = "minecraft:the_nether";
pub const END: &str = "minecraft:the_end";
pub const ACTIONS: &[&str] = &[
    "home", "spawn", "tpa", "tpahere", "tp", "tphere", "warp", "back",
];
pub const OPTIONS: &[&str] = &[
    "sethome", "delhome", "homes", "setspawn", "setwarp", "delwarp", "warps", "afk", "tpaccept",
    "tpdeny", "tpcancel", "tptoggle",
];
// Passive tools have no command delay or cooldown. Existing worlds inherit
// these permissions without adding entries to their saved command table.
pub const UTILITIES: &[&str] = &[KEYS[0], KEYS[1], KEYS[2], "storage"];
pub const RIGHTS: &[&str] = &[
    "move_others",
    "nether",
    "end",
    "bypass",
    "config",
    "access",
    "inspect",
    "save",
    "restore",
    "history",
];
pub const ROLES: &[&str] = &["player", "moderator", "admin"];
pub const FIELDS: &[&str] = &[
    "enabled", "delay", "cooldown", "cross", "movement", "damage",
];

pub fn known(key: &str) -> bool {
    RIGHTS.contains(&key)
        || ACTIONS.contains(&key)
        || OPTIONS.contains(&key)
        || UTILITIES.contains(&key)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Place {
    pub dimension: String,
    pub pos: [f64; 3],
    pub rotation: [f32; 2],
}
impl Place {
    pub fn valid(&self) -> bool {
        self.pos
            .iter()
            .all(|v| v.is_finite() && v.abs() < 30_000_000.)
            && self.pos[1].abs() < 20_000_000.
            && self.rotation.iter().all(|v| v.is_finite())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Sleep {
    #[default]
    Vanilla,
    Percent(u8),
    Fixed(u16),
}
impl Sleep {
    pub fn needed(&self, active: i64, vanilla: i64) -> i64 {
        match self {
            Self::Vanilla => vanilla,
            Self::Percent(n) => (active * i64::from(*n) + 99) / 100,
            Self::Fixed(n) => i64::from(*n),
        }
        .clamp(1, active.max(1))
    }
    pub fn label(&self) -> String {
        match self {
            Self::Vanilla => "vanilla".into(),
            Self::Percent(n) => format!("{n}%"),
            Self::Fixed(n) => n.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Gate {
    #[default]
    Open,
    Restricted,
    Closed,
}
impl Gate {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Restricted => "restricted",
            Self::Closed => "closed",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rule {
    pub enabled: bool,
    pub delay: u32,
    pub cooldown: u32,
    pub cross: bool,
    pub movement: bool,
    pub damage: bool,
}
impl Rule {
    pub fn value(&self, key: &str) -> Option<String> {
        Some(match key {
            "enabled" => switch(self.enabled),
            "delay" => self.delay.to_string(),
            "cooldown" => self.cooldown.to_string(),
            "cross" => switch(self.cross),
            "movement" => switch(self.movement),
            "damage" => switch(self.damage),
            _ => return None,
        })
    }
}

pub type Grants = Map<String, bool>;
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Member {
    pub role: Option<String>,
    pub grants: Grants,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub sleep: Sleep,
    pub nether: Gate,
    pub end: Gate,
    pub homes: u16,
    pub ttl: u32,
    pub copies: usize,
    pub interval: u32,
    pub takeover: bool,
    pub commands: Map<String, Rule>,
    pub roles: Map<String, Grants>,
    pub members: Map<u128, Member>,
    pub spawn: Option<Place>,
    pub warps: Map<String, Place>,
    /// Added after the first worlds were saved.
    #[serde(default)]
    pub mobs: Mobs,
}

fn switch(v: bool) -> String {
    if v { "on" } else { "off" }.into()
}
fn flag(v: &str) -> Result<bool> {
    match v {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(INVALID),
    }
}
fn number(v: &str, lo: u32, hi: u32) -> Result<u32> {
    v.parse()
        .ok()
        .filter(|n| (lo..=hi).contains(n))
        .ok_or(INVALID)
}
impl Default for Settings {
    fn default() -> Self {
        let commands = ACTIONS
            .iter()
            .chain(OPTIONS)
            .map(|&name| {
                let direct = matches!(name, "tp" | "tphere");
                (
                    name.into(),
                    Rule {
                        enabled: !matches!(
                            name,
                            "warp" | "warps" | "setwarp" | "delwarp" | "back" | "afk"
                        ),
                        delay: if direct { 0 } else { 3 },
                        cooldown: if direct { 0 } else { 30 },
                        cross: direct || name == "spawn",
                        movement: true,
                        damage: true,
                    },
                )
            })
            .collect();
        Self {
            sleep: Sleep::Vanilla,
            nether: Gate::Open,
            end: Gate::Open,
            homes: 3,
            ttl: 60,
            copies: 10,
            interval: 0,
            takeover: false,
            commands,
            roles: Map::new(),
            members: Map::new(),
            spawn: None,
            warps: Map::new(),
            mobs: Mobs::default(),
        }
    }
}

impl Settings {
    // Seed ordinary editable rules once. Installing or removing a companion
    // must never overwrite a host's choices, including explicit role grants.
    pub fn trailbound_defaults(&mut self) {
        self.commands.get_mut("home").unwrap().cooldown = 600;
        for role in ["player", "moderator"] {
            let grants = self.roles.entry(role.into()).or_default();
            for key in ["tpa", "tpahere"] {
                grants.insert(key.into(), false);
            }
        }
    }

    pub fn validate(&self) -> Result {
        if ACTIONS
            .iter()
            .chain(OPTIONS)
            .any(|&k| !self.commands.contains_key(k))
            || self
                .commands
                .values()
                .any(|r| r.delay > 300 || r.cooldown > 86400)
            || !(1..=100).contains(&self.copies)
            || !(1..=100).contains(&self.homes)
            || !(5..=600).contains(&self.ttl)
            || self.interval > 1440
            || matches!(self.sleep, Sleep::Percent(0 | 101..) | Sleep::Fixed(0))
            || self.members.values().any(|m| {
                m.role
                    .as_ref()
                    .is_some_and(|r| !ROLES.contains(&r.as_str()))
            })
            || self
                .spawn
                .as_ref()
                .is_some_and(|p| p.dimension != OVERWORLD || !p.valid())
            || self.warps.values().any(|p| !p.valid())
            || !self.mobs.valid()
        {
            return Err(INVALID);
        }
        Ok(())
    }
    pub fn role<'a>(&'a self, id: u128, base: &'a str) -> &'a str {
        self.members
            .get(&id)
            .and_then(|m| m.role.as_deref())
            .unwrap_or(base)
    }
    pub fn grant(&self, id: u128, base: &str, key: &str) -> (bool, &'static str) {
        self.member_grant(self.members.get(&id), base, key)
    }
    fn member_grant(&self, member: Option<&Member>, base: &str, key: &str) -> (bool, &'static str) {
        if let Some(&v) = member.and_then(|m| m.grants.get(key)) {
            return (v, "UUID");
        }
        let role = member.and_then(|m| m.role.as_deref()).unwrap_or(base);
        if let Some(&v) = self.roles.get(role).and_then(|r| r.get(key)) {
            return (v, "role");
        }
        let privileged = RIGHTS.contains(&key)
            || matches!(key, "tp" | "tphere" | "setspawn" | "setwarp" | "delwarp");
        let allowed = known(key) && (!privileged || (role == "admin" && key != "bypass"));
        (allowed, "default")
    }
    pub fn allows(&self, id: u128, base: &str, key: &str) -> bool {
        self.commands.get(key).is_none_or(|r| r.enabled) && self.grant(id, base, key).0
    }
    pub fn harvest_access(&self) -> Access {
        let grants = |member| {
            ["player", "admin"].map(|role| {
                KEYS.map(|key| {
                    self.commands.get(key).is_none_or(|r| r.enabled)
                        && self.member_grant(member, role, key).0
                })
            })
        };
        (
            grants(None),
            self.members
                .iter()
                .map(|(&id, m)| (id, grants(Some(m))))
                .collect(),
        )
    }
    pub fn entry(&self, id: u128, base: &str, dimension: &str) -> bool {
        let (mode, key) = match dimension {
            NETHER => (self.nether, "nether"),
            END => (self.end, "end"),
            _ => return true,
        };
        mode == Gate::Open
            || (mode == Gate::Restricted && self.allows(id, base, key))
            || self.allows(id, base, "bypass")
    }
    pub fn value(&self, key: &str) -> Result<String> {
        Ok(match key {
            "sleep" => self.sleep.label(),
            "nether" => self.nether.label().into(),
            "end" => self.end.label().into(),
            "homes_limit" => self.homes.to_string(),
            "ttl" => self.ttl.to_string(),
            "copies" => self.copies.to_string(),
            "interval" => self.interval.to_string(),
            "takeover" => switch(self.takeover),
            _ => {
                let (name, field) = key.split_once('.').ok_or(INVALID)?;
                match name {
                    "mob" => rate_label(self.mobs.kind(field)),
                    "mobs" => rate_label(self.mobs.group(field)),
                    _ => self
                        .commands
                        .get(name)
                        .and_then(|r| r.value(field))
                        .ok_or(INVALID)?,
                }
            }
        })
    }
    pub fn edit(&mut self, key: &str, val: &str) -> Result {
        match key {
            "sleep" => {
                self.sleep = if val == "vanilla" {
                    Sleep::Vanilla
                } else if let Some(n) = val.strip_suffix('%') {
                    Sleep::Percent(number(n, 1, 100)? as u8)
                } else {
                    Sleep::Fixed(number(val, 1, 65535)? as u16)
                }
            }
            "nether" | "end" => {
                let mode = match val {
                    "open" => Gate::Open,
                    "restricted" => Gate::Restricted,
                    "closed" => Gate::Closed,
                    _ => return Err(INVALID),
                };
                if key == "end" {
                    self.end = mode
                } else {
                    self.nether = mode
                }
            }
            "homes_limit" => self.homes = number(val, 1, 100)? as u16,
            "ttl" => self.ttl = number(val, 5, 600)?,
            "copies" => self.copies = number(val, 1, 100)? as usize,
            "interval" => self.interval = number(val, 0, 1440)?,
            "takeover" => self.takeover = flag(val)?,
            _ => {
                let (name, field) = key.split_once('.').ok_or(INVALID)?;
                match name {
                    "mob" => {
                        self.mobs.set_kind(field, parse_rate(val)?);
                        return Ok(());
                    }
                    "mobs" => {
                        self.mobs.set_group(field, parse_rate(val)?);
                        return Ok(());
                    }
                    _ => {}
                }
                let rule = self.commands.get_mut(name).ok_or(INVALID)?;
                match field {
                    "enabled" => rule.enabled = flag(val)?,
                    _ if !ACTIONS.contains(&name) => return Err(INVALID),
                    "cross" => rule.cross = flag(val)?,
                    "movement" => rule.movement = flag(val)?,
                    "damage" => rule.damage = flag(val)?,
                    "delay" => rule.delay = number(val, 0, 300)?,
                    "cooldown" => rule.cooldown = number(val, 0, 86400)?,
                    _ => return Err(INVALID),
                }
            }
        }
        Ok(())
    }
}
pub fn change(grants: &mut Grants, key: &str, val: &str) -> Result {
    if !known(key) {
        return Err(INVALID);
    }
    match val {
        "allow" | "deny" => {
            grants.insert(key.into(), val == "allow");
        }
        "reset" => {
            grants.remove(key);
        }
        _ => return Err(INVALID),
    }
    Ok(())
}
pub fn name(s: &str) -> Result<String> {
    if s.is_empty()
        || s.len() > 24
        || !s
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || matches!(x, b'_' | b'-'))
    {
        return Err(Bad(
            "Use 1–24 letters A-Z, digits, _ or -.",
            "Użyj 1–24 liter A-Z, cyfr, _ lub -.",
        ));
    }
    Ok(s.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn harvest_snapshot_matches_live_access_for_roles_and_players() {
        let mut c = Settings::default();
        for key in KEYS {
            assert!(c.allows(1, "player", key));
            change(c.roles.entry("player".into()).or_default(), key, "deny").unwrap();
        }
        c.members.entry(2).or_default().role = Some("moderator".into());
        change(
            &mut c.members.entry(3).or_default().grants,
            "veinminer",
            "allow",
        )
        .unwrap();
        change(
            &mut c.members.entry(0).or_default().grants,
            "cropcapitator",
            "deny",
        )
        .unwrap();
        let rights = c.harvest_access();
        for id in 0..4 {
            for role in ["player", "admin"] {
                for key in KEYS {
                    assert_eq!(
                        crate::harvest_access::allows(&rights, id, role == "admin", key),
                        c.allows(id, role, key)
                    );
                }
            }
        }
        assert!(!crate::harvest_access::allows(&rights, 1, true, "storage"));
    }
    #[test]
    fn sleep_rounds_up_and_caps_fixed_count() {
        assert_eq!(Sleep::Percent(30).needed(5, 5), 2);
        assert_eq!(Sleep::Fixed(9).needed(3, 3), 3);
        assert_eq!(Sleep::Percent(1).needed(0, 0), 1);
    }
    #[test]
    fn worlds_saved_before_mob_rates_still_open() {
        let mut old = serde_json::to_value(Settings::default()).unwrap();
        old.as_object_mut().unwrap().remove("mobs").unwrap();
        let mut c: Settings = serde_json::from_value(old).unwrap();
        assert_eq!(c, Settings::default());
        c.edit("mob.minecraft:zombie", "off").unwrap();
        c.edit("mobs.monster", "150%").unwrap();
        assert_eq!(c.value("mob.minecraft:zombie").unwrap(), "off");
        assert_eq!(c.value("mobs.monster").unwrap(), "150%");
        assert!(c.edit("mobs.monster", "500%").is_err());
        let saved = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&saved).unwrap(), c);
    }
    #[test]
    fn overrides_and_closed_worlds() {
        let mut c = Settings {
            nether: Gate::Restricted,
            ..Default::default()
        };
        change(
            c.roles.entry("moderator".into()).or_default(),
            "nether",
            "allow",
        )
        .unwrap();
        assert!(c.entry(7, "moderator", NETHER));
        change(
            &mut c.members.entry(7).or_default().grants,
            "nether",
            "deny",
        )
        .unwrap();
        assert!(!c.entry(7, "moderator", NETHER));
        c.nether = Gate::Closed;
        assert!(!c.entry(4, "admin", NETHER));
        assert!(c.entry(7, "moderator", OVERWORLD));
        assert!(!c.allows(7, "moderator", "restore"));
        assert!(!c.allows(7, "moderator", "move_others"));
    }
    #[test]
    fn disabled_action_overrides_individual_grant() {
        let mut c = Settings::default();
        change(&mut c.members.entry(5).or_default().grants, "home", "allow").unwrap();
        c.edit("home.enabled", "off").unwrap();
        assert!(!c.allows(5, "admin", "home"));
        assert!(c.edit("sleep", "101%").is_err());
        assert!(c.edit("tp.delay", "301").is_err());
    }
}
