use crate::*;
use commands::{Edit, find, reply};
use panel::Panel;
const SLEEP: &str = "minecraft:players_sleeping_percentage";

fn vanilla(h: &dyn ServerHost) -> Result<i32> {
    if let Ok(GameRuleValue::Int(n)) = h.game_rule(SLEEP) {
        Ok(n)
    } else {
        Err(INVALID)
    }
}
fn host(h: &dyn ServerHost, a: Actor) -> bool {
    a.player
        .is_none_or(|p| p.is_singleplayer_owner(h) || p.permission_level(h) == Some(4))
}
fn mode(v: bool) -> &'static str {
    if v { "allow" } else { "deny" }
}
fn subject(h: &dyn ServerHost, who: &str) -> Result<u128> {
    let s = who.replace('-', "");
    if s.len() == 32 {
        u128::from_str_radix(&s, 16).map_err(|_| INVALID)
    } else {
        Ok(find(h, who)?.uuid())
    }
}
fn grant_label(v: Option<&bool>) -> &'static str {
    v.map_or("reset", |b| mode(*b))
}
fn summary(c: &Settings) -> String {
    format!(
        "sleep {} · nether {} · end {} · homes {} · TPA {}s · mobs {}",
        c.sleep.label(),
        c.nether.label(),
        c.end.label(),
        c.homes,
        c.ttl,
        match c.mobs.changed() {
            0 => "normal".into(),
            n => format!("{n} changed"),
        }
    )
}

fn guard_changes(h: &dyn ServerHost, a: Actor, old: &Settings, next: &Settings) -> Result {
    if old.roles == next.roles && old.members == next.members {
        return Ok(());
    }
    a.require(h, old, "access")?;
    if host(h, a) {
        return Ok(());
    }
    let p = a.who()?;
    let id = p.uuid();
    let role = base(h, p);
    if old.role(id, role) != next.role(id, role) {
        return Err(DENIED);
    }
    for &k in RIGHTS.iter().chain(ACTIONS).chain(OPTIONS).chain(UTILITIES) {
        if next.grant(id, role, k).0 && !old.grant(id, role, k).0 {
            return Err(DENIED);
        }
    }
    Ok(())
}

pub struct RuleChange {
    settings: Settings,
    permission: String,
    summary: String,
    returning: HashSet<u128>,
    destination: Option<Place>,
}

fn label(l: Lang, key: &str) -> &str {
    match key {
        "ttl" => l.t("TPA lifetime", "Ważność TPA"),
        "homes_limit" => l.t("Home limit", "Limit domów"),
        "takeover" => l.t("Replace /tp", "Przejmij /tp"),
        "enabled" => l.t("Enabled", "Włączone"),
        "cross" => l.t("Cross dimensions", "Między wymiarami"),
        "movement" => l.t("Cancel on move", "Anuluj przy ruchu"),
        "damage" => l.t("Cancel on hit", "Anuluj po trafieniu"),
        "delay" => l.t("Delay", "Opóźnienie"),
        "cooldown" => l.t("Cooldown", "Przerwa"),
        "restricted" => l.t("Permission", "Uprawnienie"),
        "closed" => l.t("Closed", "Zamknięty"),
        "open" => l.t("Open", "Otwarty"),
        "allow" => l.t("Allow", "Zezwól"),
        "deny" => l.t("Deny", "Zabroń"),
        "reset" => l.t("Reset", "Resetuj"),
        "on" => l.t("On", "Wł."),
        "off" => l.t("Off", "Wył."),
        _ => key,
    }
}

impl Session {
    pub fn rules(
        &mut self,
        h: &mut dyn ServerHost,
        a: Actor,
        next: Settings,
        key: &str,
        mut change: String,
    ) -> Result {
        a.require(h, self.cfg(), key)?;
        next.validate()?;
        guard_changes(h, a, self.cfg(), &next)?;
        if next.takeover != self.cfg().takeover
            && next.takeover
            && !matches!(h.dist(), Dist::DedicatedServer)
        {
            return Err(Bad("Dedicated servers only.", "Tylko serwery dedykowane."));
        }
        let affected = travel::excluded(h, &next);
        for &p in &affected {
            self.travel.activity.traveler(h, p)?;
        }
        let count = affected.len();
        let destination = if count > 0
            || (next.nether != Gate::Open && self.cfg().nether != next.nether)
            || (next.end != Gate::Open && self.cfg().end != next.end)
        {
            let at = travel::evac_point(h, &next)?;
            change.push_str(&format!(
                "\n{} {count} → Overworld {:?}",
                a.lang.t("Returning players", "Powracający gracze"),
                at.pos
            ));
            Some(at)
        } else {
            None
        };
        let edit = RuleChange {
            settings: next,
            permission: key.into(),
            summary: change.clone(),
            returning: affected.iter().map(|p| p.uuid()).collect(),
            destination,
        };
        self.preview(h, a, &change, Edit::Rules(Box::new(edit)))
    }
    pub fn commit_rules(
        &mut self,
        h: &mut dyn ServerHost,
        a: Actor,
        revision: u64,
        change: RuleChange,
    ) -> Result {
        let RuleChange {
            settings: next,
            permission: key,
            summary,
            returning,
            destination,
        } = change;
        a.require(h, self.cfg(), &key)?;
        guard_changes(h, a, self.cfg(), &next)?;
        if key == "history" && !host(h, a) {
            return Err(DENIED);
        }
        let excluded = travel::excluded(h, &next);
        for &p in &excluded {
            self.travel.activity.traveler(h, p)?;
        }
        if excluded.iter().map(|p| p.uuid()).collect::<HashSet<_>>() != returning
            || destination.is_some() && Some(travel::evac_point(h, &next)?) != destination
        {
            return Err(store::STALE);
        }
        if self.cfg().spawn != next.spawn {
            travel::evac_point(h, &next)?;
        }
        self.store.apply(revision, next, a.label(h), summary)?;
        // A cancelled relocation is retried by the regular occupancy check.
        let _ = travel::evacuate(h, self.cfg(), excluded);
        Ok(())
    }
    pub fn admin(&mut self, h: &mut dyn ServerHost, a: Actor, k: &str, args: &[&str]) -> Result {
        let l = a.lang;
        let c = self.cfg();
        let allowed = |key| a.allows(h, c, key);
        match k {
            "config" => {
                a.require(h, c, "config")?;
                match args {
                    [] => reply(h, summary(c)),
                    [key] => {
                        let key = mobs::key(h, key)?;
                        reply(h, format!("{key} = {}", c.value(&key)?));
                    }
                    ["sleep_enable", "on"] if vanilla(h)? > 100 => {
                        let n = vanilla(h)?;
                        self.preview(
                            h,
                            a,
                            "players_sleeping_percentage → 100",
                            Edit::EnableSleep(n),
                        )?;
                    }
                    [key, value] => {
                        let key = &mobs::key(h, key)?;
                        let mut next = c.clone();
                        next.edit(key, value)?;
                        let msg = format!("{key} · {} → {}", c.value(key)?, next.value(key)?);
                        return self.rules(h, a, next, "config", msg);
                    }
                    _ => return Err(INVALID),
                }
                return Ok(());
            }
            "access" => return self.access(h, a, args),
            "history" => return self.history(h, a, args),
            "admin" => {}
            _ => return Err(INVALID),
        }
        let menu = match args {
            [] => {
                let world = self
                    .store
                    .dir
                    .parent()
                    .and_then(|p| p.file_name())
                    .unwrap_or_default()
                    .to_string_lossy();
                let mut panel = Panel::new(
                    &world,
                    format!("v{} · {}", self.store.revision(), summary(c)),
                );
                if allowed("config") {
                    panel.add(l.t("Travel", "Podróże"), "admin travel");
                    panel.add(l.t("Sleep", "Sen"), "admin sleep");
                    panel.add(l.t("Dimensions", "Wymiary"), "admin dimensions");
                    panel.add(l.t("Mobs", "Moby"), "admin mobs");
                    panel.add(l.t("Integrations", "Integracje"), "admin integrations");
                }
                if allowed("access") {
                    panel.add(l.t("Access", "Uprawnienia"), "access");
                }
                if allowed("inspect") || allowed("save") || allowed("restore") || allowed("config")
                {
                    panel.add(l.t("Inventory", "Ekwipunek"), "admin inventory");
                }
                if allowed("history") {
                    panel.add(l.t("History", "Historia"), "history");
                    for rec in self.store.history().iter().rev().take(2) {
                        panel.body.push_str(&format!("\n{}", rec.action));
                    }
                }
                if !["config", "access", "inspect", "save", "restore", "history"]
                    .iter()
                    .any(|k| allowed(k))
                {
                    return Err(DENIED);
                }
                panel
            }
            ["integrations"] if allowed("config") => {
                let mut panel = Panel::new(
                    l.t("Integrations", "Integracje"),
                    l.t("Installed integrations", "Zainstalowane integracje"),
                );
                for (id, description) in [
                    (
                        "lifeline",
                        l.t("Rescues and loaded graves", "Ratowanie i wczytane groby"),
                    ),
                    (
                        "trailbound",
                        l.t(
                            "Crystal charging and worn packs",
                            "Ładowanie kryształów i plecaki",
                        ),
                    ),
                    (
                        "breakfall",
                        l.t("Trees, crops and ore veins", "Drzewa, uprawy i żyły rud"),
                    ),
                    ("wardrobe", l.t("Worn clothing", "Założone stroje")),
                    (
                        "snowbound",
                        l.t(
                            "Rides, sleds and mob rates",
                            "Jazda, sanie i częstość mobów",
                        ),
                    ),
                    ("friendsandfoes", l.t("Mob rates", "Częstość mobów")),
                    ("angler", l.t("Mob rates", "Częstość mobów")),
                    ("deepwild", l.t("Mob rates", "Częstość mobów")),
                    ("heknockstwice", l.t("Private realms", "Prywatne wymiary")),
                ] {
                    let installed = if h.is_loaded(id) {
                        l.t("present", "obecny")
                    } else {
                        l.t("absent", "brak")
                    };
                    panel
                        .body
                        .push_str(&format!("\n{id} · {installed} · {description}"));
                }
                panel
            }
            ["mobs", name @ ..] if allowed("config") => self.mobs_panel(h, l, &name.join("_"))?,
            ["travel"] if allowed("config") => {
                let mut panel = Panel::new(
                    l.t("Travel", "Podróże"),
                    l.t(
                        "Choose a command to set its rules.",
                        "Wybierz komendę, aby ustawić jej zasady.",
                    ),
                );
                for &key in &["homes_limit", "ttl", "takeover"] {
                    panel.add(
                        format!("{} · {}", label(l, key), label(l, &c.value(key)?)),
                        format!("admin edit {key}"),
                    );
                }
                for &k in ACTIONS.iter().chain(OPTIONS) {
                    let path = if ACTIONS.contains(&k) {
                        format!("admin travel {k}")
                    } else {
                        format!("admin edit {k}.enabled")
                    };
                    panel.add(
                        format!("/{k} · {}", label(l, &c.value(&format!("{k}.enabled"))?)),
                        path,
                    );
                }
                panel
            }
            ["travel", name] if allowed("config") && ACTIONS.contains(name) => {
                let mut panel = Panel::new(
                    name,
                    l.t(
                        "Time in seconds. Movement and damage cancel a trip when on.",
                        "Czas w sekundach. Włącz ruch lub obrażenia, aby anulowały podróż.",
                    ),
                );
                for &field in FIELDS {
                    let key = format!("{name}.{field}");
                    panel.add(
                        format!("{} · {}", label(l, field), label(l, &c.value(&key)?)),
                        format!("admin edit {key}"),
                    );
                }
                panel
            }
            ["edit", key] if allowed("config") => {
                let value = c.value(key)?;
                let mut panel = Panel::new(key, format!("{key} = {value}"));
                match value.as_str() {
                    "on" | "off" => {
                        if *key == "takeover" {
                            panel.body.push_str(l.t("\nDedicated only. Replaces vanilla /tp and /teleport. Player names and absolute coordinates only.","\nTylko serwer dedykowany. Zastępuje /tp i /teleport. Tylko nazwy graczy i współrzędne bezwzględne."));
                        }
                        for v in ["on", "off"] {
                            panel.add(label(l, v), format!("config {key} {v}"));
                        }
                    }
                    _ => {
                        panel.field(l.t("New value", "Nowa wartość"), &value);
                        panel.add(l.t("Review", "Podgląd"), format!("config {key} $(value)"));
                    }
                }
                panel
            }
            ["sleep"] if allowed("config") => {
                let n = vanilla(h)?;
                let level = a
                    .player
                    .and_then(|p| p.entity().level(h))
                    .or_else(|| h.level(OVERWORLD));
                let count = h
                    .players()
                    .server_players()
                    .iter()
                    .filter(|p| p.entity().level(h) == level && p.counts_for_sleep(h) == Some(true))
                    .count() as i64;
                let needed = c
                    .sleep
                    .needed(count, (count * i64::from(n.max(0)) + 99) / 100);
                let desc = if n > 100 {
                    l.t(
                        "Night skipping disabled by the game rule.",
                        "Reguła gry wyłącza pomijanie nocy.",
                    )
                    .to_owned()
                } else {
                    format!("{} {needed} / {count}", l.t("Needed", "Wymagane"))
                };
                let mut panel =
                    Panel::new(l.t("Sleep", "Sen"), format!("{} · {desc}", c.sleep.label()));
                panel.field(
                    l.t(
                        "Count, percentage or vanilla",
                        "Liczba, procent lub vanilla",
                    ),
                    &c.sleep.label(),
                );
                panel.add(l.t("Review", "Podgląd"), "config sleep $(value)");
                for preset in ["1", "30%", "50%", "100%", "vanilla"] {
                    panel.add(preset, format!("config sleep {preset}"));
                }
                if n > 100 {
                    panel.add(
                        l.t("Enable skipping", "Włącz pomijanie"),
                        "config sleep_enable on",
                    );
                }
                panel
            }
            ["dimensions"] if allowed("config") => {
                let mut panel = Panel::new(
                    l.t("Dimensions", "Wymiary"),
                    format!("Nether · {}\nEnd · {}", c.nether.label(), c.end.label()),
                );
                for value in ["open", "restricted", "closed"] {
                    for dimension in ["nether", "end"] {
                        panel.add(
                            format!("{dimension} · {}", label(l, value)),
                            format!("config {dimension} {value}"),
                        );
                    }
                }
                panel
            }
            ["inventory"] => {
                let mut panel = Panel::new(
                    l.t("Inventory", "Ekwipunek"),
                    l.t(
                        "Backup interval in minutes. Zero disables automatic copies.",
                        "Odstęp w minutach. Zero wyłącza automatyczne kopie.",
                    ),
                );
                if allowed("config") {
                    panel.add(
                        format!("{} · {}", l.t("Copies", "Kopie"), c.copies),
                        "admin edit copies",
                    );
                    panel.add(
                        format!("{} · {}", l.t("Interval", "Odstęp"), c.interval),
                        "admin edit interval",
                    );
                }
                if allowed("inspect") || allowed("save") || allowed("restore") {
                    panel.field(l.t("Online player", "Gracz online"), "");
                    if allowed("save") {
                        panel.add(l.t("Save", "Zapisz"), "inv save $(value)");
                    }
                    if allowed("inspect") {
                        panel.add(l.t("Browse", "Przeglądaj"), "inv list $(value)");
                    }
                } else if !allowed("config") {
                    return Err(DENIED);
                }
                panel
            }
            _ => return Err(DENIED),
        };
        menu.show(h, a)
    }
    fn access(&mut self, h: &mut dyn ServerHost, a: Actor, args: &[&str]) -> Result {
        let c = self.cfg();
        let l = a.lang;
        a.require(h, c, "access")?;
        let title = l.t("Access", "Uprawnienia");
        let mut next = c.clone();
        let msg = match args {
            [] => {
                let mut panel = Panel::new(
                    title,
                    l.t(
                        "Select a role or open a player by name or UUID.",
                        "Wybierz rolę lub podaj nazwę albo UUID gracza.",
                    ),
                );
                panel.field(l.t("Player", "Gracz"), "");
                panel.add(l.t("Open", "Otwórz"), "access player $(value)");
                for role in ROLES {
                    panel.add(*role, format!("access role {role}"));
                }
                return panel.show(h, a);
            }
            ["assign", who, role] if ROLES.contains(role) || *role == "reset" => {
                let id = subject(h, who)?;
                let m = next.members.entry(id).or_default();
                let old = m.role.as_deref().unwrap_or("reset");
                let msg = format!("{who} · role {old} → {role}");
                m.role = (*role != "reset").then(|| role.to_string());
                msg
            }
            [kind, who, rest @ ..] if matches!(*kind, "player" | "role") => {
                let id = if *kind == "player" {
                    Some(subject(h, who)?)
                } else if ROLES.contains(who) {
                    None
                } else {
                    return Err(INVALID);
                };
                let base_role = id
                    .and_then(|i| h.player(i))
                    .map(|p| base(h, p))
                    .unwrap_or("player");
                let grants = if let Some(id) = id {
                    &mut next.members.entry(id).or_default().grants
                } else {
                    next.roles.entry(who.to_string()).or_default()
                };
                if let [key, v] = rest {
                    let before = grant_label(grants.get(*key));
                    change(grants, key, v)?;
                    format!("{kind} {who} · {key} {before} → {v}")
                } else {
                    let mut panel = Panel::new(title, format!("{kind} · {who}"));
                    if let Some(id) = id {
                        panel
                            .body
                            .push_str(&format!(" · {}\n{id:032x}", c.role(id, base_role)));
                    }
                    let prefix = format!("access {kind} {who}");
                    if rest.is_empty() {
                        if id.is_some() {
                            for role in ["player", "moderator", "admin", "reset"] {
                                panel.add(
                                    format!("role · {role}"),
                                    format!("access assign {who} {role}"),
                                );
                            }
                        }
                        for key in RIGHTS.iter().chain(ACTIONS).chain(OPTIONS).chain(UTILITIES) {
                            let label = if let Some(id) = id {
                                let (v, reason) = c.grant(id, base_role, key);
                                let effective = if c.commands.get(*key).is_some_and(|r| !r.enabled)
                                {
                                    "off"
                                } else {
                                    mode(v)
                                };
                                format!("{key} · {effective} ({reason})")
                            } else {
                                format!("{key} · {}", grant_label(grants.get(*key)))
                            };
                            panel.add(label, format!("{prefix} {key}"));
                        }
                    } else if let [key] = rest
                        && known(key)
                    {
                        panel
                            .body
                            .push_str(&format!("\n{key} · {}", grant_label(grants.get(*key))));
                        for v in ["allow", "deny", "reset"] {
                            panel.add(label(l, v), format!("{prefix} {key} {v}"));
                        }
                    } else {
                        return Err(INVALID);
                    }
                    return panel.show(h, a);
                }
            }
            _ => return Err(INVALID),
        };
        self.rules(h, a, next, "access", msg)
    }
    fn history(&mut self, h: &mut dyn ServerHost, a: Actor, args: &[&str]) -> Result {
        a.require(h, self.cfg(), "history")?;
        let l = a.lang;
        let mut menu = Panel::new(l.t("History", "Historia"), summary(self.cfg()));
        match args {
            [] => {
                menu.add(l.t("Activity", "Aktywność"), "history activity");
                for r in self.store.history().iter().rev() {
                    menu.add(
                        format!(
                            "v{} · {}",
                            r.revision,
                            r.action.chars().take(20).collect::<String>()
                        ),
                        format!("history {}", r.revision),
                    );
                }
            }
            ["activity"] => {
                let events = self.store.activity()?;
                for r in events.iter().rev().take(20) {
                    menu.body
                        .push_str(&format!("\n{} · {} · {}", r.time, r.actor, r.action));
                }
            }
            [id] | [id, "restore"] => {
                let revision = id.parse::<u64>().map_err(|_| INVALID)?;
                let r = self
                    .store
                    .history()
                    .iter()
                    .find(|r| r.revision == revision)
                    .ok_or(store::STALE)?;
                let old = r.before.as_ref().ok_or(store::STALE)?;
                if args.len() == 2 {
                    if !host(h, a) {
                        return Err(DENIED);
                    }
                    a.require(h, self.cfg(), "config")?;
                    let msg = format!("v{} → v{revision}\n{}", self.store.revision(), summary(old));
                    return self.rules(h, a, old.clone(), "history", msg);
                }
                menu.body = format!(
                    "{} · {}\n{}\nv{revision} · {}",
                    r.time,
                    r.actor,
                    r.action,
                    summary(old)
                );
                if host(h, a) {
                    menu.add(
                        l.t("Restore revision", "Przywróć wersję"),
                        format!("history {revision} restore"),
                    );
                }
            }
            _ => return Err(INVALID),
        }
        menu.show(h, a)
    }
    pub fn enable_sleep(&self, h: &mut dyn ServerHost, a: Actor, prior: i32) -> Result {
        a.require(h, self.cfg(), "config")?;
        if vanilla(h)? != prior || prior <= 100 {
            return Err(store::STALE);
        }
        let level = h.level(OVERWORLD).ok_or(MISSING)?;
        if !level.set_game_rule(h, SLEEP, GameRuleValue::Int(100)) {
            return Err(INVALID);
        }
        self.store
            .audit(a.label(h), format!("{SLEEP} {prior} → 100"))
    }
}
