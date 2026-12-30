use crate::*;
use mod_api::text::TextClick;
use travel::Request;

pub fn reply(h: &mut dyn ServerHost, msg: impl AsRef<str>) {
    let _ = h.commands().feedback(Text::literal(msg.as_ref()));
}
pub fn find(h: &dyn ServerHost, name: &str) -> Result<PlayerRef> {
    h.players()
        .server_players()
        .into_iter()
        .find(|p| p.name(h).is_some_and(|s| s.eq_ignore_ascii_case(name)))
        .ok_or(MISSING)
}
fn button(label: &str, cmd: String) -> Text {
    let mut t = Text::literal(format!(" [{label}]"));
    t.style.color = Some("aqua".into());
    t.style.click = Some(TextClick::RunCommand(cmd));
    t
}

pub fn register(e: &mut RegisterCommandsEvent<'_>, takeover: bool) {
    for root in ["essentials", "qol"] {
        e.commands.push(Command::new(root));
        for verb in [
            "help", "lang", "admin", "config", "access", "history", "apply", "tp", "tphere", "inv",
            "sort", "storage",
        ] {
            e.commands
                .push(Command::new(&format!("{root} {verb} [args:text]")));
        }
    }
    for &root in ACTIONS.iter().chain(OPTIONS) {
        if root != "tp" {
            e.commands
                .push(Command::new(&format!("{root} [args:text]")));
        }
    }
    if takeover {
        for root in ["tp", "teleport"] {
            e.commands
                .push(Command::new(&format!("{root} <args:text>")));
        }
    }
}
pub fn dispatch(plugin: &Essentials, h: &mut dyn ServerHost, e: &RunModCommandEvent<'_>) -> Flow {
    let Some(root) = e.command.literals.first().map(String::as_str) else {
        return Flow::Continue;
    };
    let verb = match root {
        "qol" | "essentials" => e.command.literals.get(1).map_or("help", String::as_str),
        "tp" | "teleport" if plugin.takeover(h) => "tp",
        "tp" | "teleport" => return Flow::Continue,
        k if ACTIONS.contains(&k) || OPTIONS.contains(&k) => k,
        _ => return Flow::Continue,
    };
    let args = match e.command.argument("args") {
        Some(CommandArgumentValue::String(raw)) => raw.split_whitespace().collect::<Vec<_>>(),
        _ => vec![],
    };
    let mut lang = Lang::default();
    let result = (|| {
        let mut guard = plugin.session.try_lock().map_err(|_| store::STALE)?;
        let s = guard.as_mut().ok_or(store::IO)?;
        // Authority belongs to the source, never to an entity selected by execute as.
        let player = match e.source {
            CommandSource::Console { permission } if permission.level() >= 3 => None,
            CommandSource::Player { player, .. } if e.command.player() == Some(*player) => {
                Some(*player)
            }
            _ => return Err(DENIED),
        };
        if let Some(p) = player {
            lang = s.lang(p.uuid());
        }
        let a = Actor { player, lang };
        let revision = s.store.revision();
        let takeover = s.cfg().takeover;
        let result = s.run(h, a, verb, &args);
        if revision != s.store.revision() {
            plugin.publish(s.cfg());
            if takeover != s.cfg().takeover {
                h.commands().refresh_commands();
            }
        }
        result
    })();
    if let Err(why) = result {
        let _ = h.mod_command_fail(Text::literal(lang.error(why)));
    }
    Flow::Cancel
}
pub(super) enum Edit {
    Restore(Box<inventory::Restore>),
    EnableSleep(i32),
    Home {
        old: Profile,
        new: Profile,
        permission: String,
    },
    Rules(Box<admin::RuleChange>),
}
pub(super) struct Pending {
    pub until: Instant,
    token: u64,
    revision: u64,
    edit: Edit,
}
impl Pending {
    pub fn concerns(&self, id: u128) -> bool {
        matches!(&self.edit,Edit::Restore(plan) if plan.target==id)
    }
    fn verify(&self, token: u64, revision: u64) -> Result {
        if self.until <= Instant::now() || self.revision != revision || self.token != token {
            Err(store::STALE)
        } else {
            Ok(())
        }
    }
}
impl Session {
    pub fn lang(&self, id: u128) -> Lang {
        self.languages.get(&id).copied().unwrap_or_default()
    }
    pub(super) fn token(&mut self) -> u64 {
        self.serial = self.serial.wrapping_add(1);
        self.serial
    }
    pub fn preview(&mut self, h: &mut dyn ServerHost, a: Actor, msg: &str, edit: Edit) -> Result {
        let token = self.token();
        let revision = self.store.revision();
        self.drafts.insert(
            a.id(),
            Pending {
                token,
                revision,
                until: Instant::now() + Duration::from_secs(60),
                edit,
            },
        );
        panel::confirm(h, a, msg, token);
        let cmd = format!("/essentials apply {token}");
        let mut t = Text::literal(format!("{msg}\n{cmd}"));
        t = t.append(button(a.lang.t("Apply", "Zastosuj"), cmd));
        if let Some(p) = a.player {
            let _ = p.tell(h, t);
        } else {
            let _ = h.commands().feedback(t);
        }
        Ok(())
    }
    fn apply(&mut self, h: &mut dyn ServerHost, a: Actor, code: &str) -> Result {
        if code == "cancel" {
            self.drafts.remove(&a.id());
            return Ok(());
        }
        let token = code.parse::<u64>().map_err(|_| INVALID)?;
        let id = a.id();
        let draft = self.drafts.get(&id).ok_or(store::STALE)?;
        draft.verify(token, self.store.revision())?;
        let draft = self.drafts.remove(&id).ok_or(store::STALE)?;
        match draft.edit {
            Edit::Restore(plan) => return self.restore(h, a, plan),
            Edit::EnableSleep(old) => self.enable_sleep(h, a, old)?,
            Edit::Home {
                old,
                new,
                permission,
            } => {
                let id = id.ok_or(PLAYER)?;
                a.require(h, self.cfg(), &permission)?;
                if old != self.store.profile(id)? {
                    return Err(store::STALE);
                }
                self.store.save_profile(id, &new)?;
            }
            Edit::Rules(change) => self.commit_rules(h, a, draft.revision, *change)?,
        }
        reply(h, a.lang.t("Applied.", "Zastosowano."));
        Ok(())
    }
    fn run(&mut self, h: &mut dyn ServerHost, a: Actor, k: &str, args: &[&str]) -> Result {
        let l = a.lang;
        let one = || match args {
            [arg] => Ok(*arg),
            _ => Err(INVALID),
        };
        match k {
            "storage" | "sort" => {
                a.require(h, self.cfg(), "storage")?;
                return self.storage.request(a.who()?.uuid(), k, args);
            }
            "inv" => return self.inventory(h, a, args),
            "admin" | "access" | "history" | "config" => return self.admin(h, a, k, args),
            "help" => {
                let mut lines = vec!["Essentials · /essentials lang en|pl · /qol".into()];
                if a.allows(h, self.cfg(), "storage") {
                    lines.push(l.t(
                        "/qol sort · /qol storage · Right-click outside the inventory or chest with an empty cursor for sorting and transfers.",
                        "/qol sort · /qol storage · Kliknij PPM poza oknem ekwipunku lub skrzyni z pustym kursorem, aby sortować i przenosić."
                    ).into());
                }
                if a.allows(h, self.cfg(), "treecapitator") {
                    lines.push(
                        l.t(
                            "TreeCapitator · Chop a trunk with an axe. Sneak to cut one log.",
                            "TreeCapitator · Zetnij pień siekierą. Kucnij, by ściąć jedną kłodę.",
                        )
                        .into(),
                    );
                }
                if a.allows(h, self.cfg(), "cropcapitator") {
                    lines.push(l.t("CropCapitator · Break a ripe crop with a hoe for a 5×5 harvest. Sneak for one plant.", "CropCapitator · Zniszcz dojrzałą uprawę motyką, aby zebrać plony z pola 5×5. Kucnij, by zebrać jedną roślinę.").into());
                }
                for &key in ACTIONS.iter().chain(OPTIONS) {
                    if !a.allows(h, self.cfg(), key) {
                        continue;
                    }
                    let r = &self.cfg().commands[key];
                    let label = if key == "tp" { "essentials tp" } else { key };
                    let info = if ACTIONS.contains(&key) {
                        format!(
                            " · {} {}s · {} {}s",
                            l.t("delay", "start"),
                            r.delay,
                            l.t("cooldown", "przerwa"),
                            r.cooldown
                        )
                    } else {
                        String::new()
                    };
                    lines.push(format!("/{label}{info}"));
                }
                lines.push(format!(
                    "{} {} · TPA {}s",
                    l.t("Homes", "Domy"),
                    self.cfg().homes,
                    self.cfg().ttl
                ));
                if ["config", "access", "inspect", "save", "restore", "history"]
                    .iter()
                    .any(|key| a.allows(h, self.cfg(), key))
                {
                    lines.push("/essentials admin · /essentials config · /essentials access · /essentials inv".into());
                }
                reply(h, lines.join("\n"));
                return Ok(());
            }
            "lang" => {
                let id = a.who()?.uuid();
                let mut profile = self.store.profile(id)?;
                profile.polish = match one()? {
                    "pl" => true,
                    "en" => false,
                    _ => return Err(INVALID),
                };
                self.store.save_profile(id, &profile)?;
                self.languages.insert(id, Lang(profile.polish));
                reply(h, self.lang(id).t("English", "Polski"));
                return Ok(());
            }
            "apply" => return self.apply(h, a, one()?),
            _ => a.require(h, self.cfg(), k)?,
        }
        if k == "tp" || k == "tphere" {
            let coord = |x: &&str| {
                x.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && v.abs() < 30_000_000.)
                    .ok_or(INVALID)
            };
            let (mover, to) = match args {
                [who] if k == "tphere" => (find(h, who)?, To::Player(a.who()?.uuid())),
                [who] if k == "tp" => (a.who()?, To::Player(find(h, who)?.uuid())),
                [who, target] if k == "tp" => (find(h, who)?, To::Player(find(h, target)?.uuid())),
                [who, x, y, z] if k == "tp" => {
                    let p = find(h, who)?;
                    (
                        p,
                        To::Point(Place {
                            pos: [coord(x)?, coord(y)?, coord(z)?],
                            ..travel::here(h, p)?
                        }),
                    )
                }
                _ => return Err(INVALID),
            };
            return self.travel.start(h, self.store.settings(), a, k, mover, to);
        }
        let p = a.who()?;
        let id = p.uuid();
        if matches!(k, "sethome" | "setwarp" | "setspawn" | "tpa" | "tpahere") {
            self.travel.activity.traveler(h, p)?;
        }
        match k {
            "tpa" | "tpahere" | "tpaccept" | "tpdeny" | "tpcancel" | "tptoggle" => {
                return self.request(h, a, k, args);
            }
            "afk" if args.is_empty() => {
                if self.travel.afk.remove(&id).is_some() {
                    p.set_sleep_ignored(h, false);
                    reply(h, l.t("Active", "Aktywny"));
                } else {
                    let at = travel::here(h, p)?;
                    if p.sleep_ignored(h) != Some(false) || !p.set_sleep_ignored(h, true) {
                        return Err(DENIED);
                    }
                    self.travel.afk.insert(id, at);
                    reply(h, "AFK");
                }
            }
            "setspawn" | "setwarp" | "delwarp" => {
                let mut next = self.cfg().clone();
                let summary = if k == "setspawn" && args.is_empty() {
                    let at = travel::here(h, p)?;
                    if at.dimension != OVERWORLD {
                        return Err(INVALID);
                    }
                    next.spawn = Some(at.clone());
                    travel::evac_point(h, &next)?;
                    format!("spawn → {:?}", at.pos)
                } else if k == "setwarp" {
                    let n = name(one()?)?;
                    let at = travel::here(h, p)?;
                    next.warps.insert(n.clone(), at.clone());
                    format!("{k} {n} → {} {:?}", at.dimension, at.pos)
                } else if k == "delwarp" {
                    let n = name(one()?)?;
                    next.warps.remove(&n).ok_or(INVALID)?;
                    format!("{k} {n}")
                } else {
                    return Err(INVALID);
                };
                return self.rules(h, a, next, k, summary);
            }
            "homes" | "warps" if args.is_empty() => {
                let list = if k == "homes" {
                    self.store
                        .profile(id)?
                        .homes
                        .into_keys()
                        .collect::<Vec<_>>()
                } else {
                    self.cfg().warps.keys().cloned().collect()
                };
                reply(h, format!("/{k} · {}", list.join(", ")));
            }
            "home" | "sethome" | "delhome" => {
                let n = if args.is_empty() && k != "delhome" {
                    "default".into()
                } else {
                    name(one()?)?
                };
                let old = self.store.profile(id)?;
                let mut new = old.clone();
                let exists = old.homes.contains_key(&n);
                if k == "home" {
                    let target = old.homes.get(&n).ok_or(INVALID)?.clone();
                    return self
                        .travel
                        .start(h, self.store.settings(), a, k, p, To::Point(target));
                }
                if k == "delhome" {
                    new.homes.remove(&n).ok_or(INVALID)?;
                } else {
                    if !exists && old.homes.len() >= usize::from(self.cfg().homes) {
                        return Err(Bad("Home limit reached.", "Osiągnięto limit domów."));
                    }
                    new.homes.insert(n.clone(), travel::here(h, p)?);
                }
                if exists {
                    return self.preview(
                        h,
                        a,
                        &format!("{k} {n}?"),
                        Edit::Home {
                            old,
                            new,
                            permission: k.into(),
                        },
                    );
                }
                self.store.save_profile(id, &new)?;
                reply(h, format!("{} {n}", l.t("Home saved", "Zapisano dom")));
            }
            "spawn" | "back" | "warp" => {
                let to = match k {
                    "spawn" if args.is_empty() => travel::spawn(h, self.cfg())?,
                    "back" if args.is_empty() => {
                        self.travel.back.get(&id).cloned().ok_or(INVALID)?
                    }
                    "warp" => self
                        .cfg()
                        .warps
                        .get(&name(one()?)?)
                        .cloned()
                        .ok_or(INVALID)?,
                    _ => return Err(INVALID),
                };
                return self
                    .travel
                    .start(h, self.store.settings(), a, k, p, To::Point(to));
            }
            _ => return Err(INVALID),
        }
        Ok(())
    }
    fn request(&mut self, h: &mut dyn ServerHost, a: Actor, k: &str, args: &[&str]) -> Result {
        let p = a.who()?;
        let id = p.uuid();
        let l = a.lang;
        let now = Instant::now();
        self.travel.requests.retain(|q| q.expires > now);
        match (k, args) {
            ("tptoggle", []) => {
                let mut profile = self.store.profile(id)?;
                profile.quiet = !profile.quiet;
                self.store.save_profile(id, &profile)?;
                if profile.quiet {
                    self.travel.requests.retain(|q| q.to != id);
                }
                reply(
                    h,
                    if profile.quiet {
                        l.t("Requests off", "Prośby wyłączone")
                    } else {
                        l.t("Requests on", "Prośby włączone")
                    },
                );
            }
            ("tpcancel", []) => {
                let i = self
                    .travel
                    .requests
                    .iter()
                    .position(|q| q.from == id)
                    .ok_or(store::STALE)?;
                self.travel.requests.remove(i);
                reply(h, l.t("Request cancelled.", "Anulowano prośbę."));
            }
            ("tpa" | "tpahere", [who]) => {
                self.travel.available(Some(id), k)?;
                let target = find(h, who)?;
                self.travel.activity.traveler(h, target)?;
                let to = target.uuid();
                if to == id
                    || self.store.profile(to)?.quiet
                    || self.travel.requests.iter().any(|q| q.from == id)
                    || !self.cfg().allows(to, base(h, target), "tpaccept")
                {
                    return Err(DENIED);
                }
                let here = k == "tpahere";
                let ttl = self.cfg().ttl;
                let token = self.token();
                let lang = self.lang(to);
                let name = p.name(h).ok_or(MISSING)?;
                let (from_name, to_name) = if here {
                    (*who, name.as_str())
                } else {
                    (name.as_str(), *who)
                };
                let msg = Text::literal(format!("TPA · {from_name} → {to_name} · {ttl}s"))
                    .append(button(
                        lang.t("Accept", "Akceptuj"),
                        format!("/tpaccept {name} {token}"),
                    ))
                    .append(button(
                        lang.t("Deny", "Odrzuć"),
                        format!("/tpdeny {name} {token}"),
                    ));
                target.tell(h, msg).map_err(|_| MISSING)?;
                self.travel.requests.push(Request {
                    from: id,
                    to,
                    here,
                    token,
                    expires: now + Duration::from_secs(ttl.into()),
                });
                reply(h, l.t("Request sent.", "Wysłano prośbę."));
            }
            ("tpaccept" | "tpdeny", [])
            | ("tpaccept" | "tpdeny", [_])
            | ("tpaccept" | "tpdeny", [_, _]) => {
                let from = args
                    .first()
                    .map(|n| find(h, n).map(|p| p.uuid()))
                    .transpose()?;
                let token = args
                    .get(1)
                    .map(|t| t.parse::<u64>().map_err(|_| INVALID))
                    .transpose()?;
                let q = self.travel.answer(id, from, token, now)?;
                let sender = h.player(q.from).ok_or(MISSING)?;
                let lang = self.lang(q.from);
                if k == "tpdeny" {
                    let _ = sender.tell(
                        h,
                        Text::literal(lang.t("Request denied.", "Prośba odrzucona.")),
                    );
                    return Ok(());
                }
                let actor = Actor {
                    player: Some(sender),
                    lang,
                };
                let (key, mover, to) = if q.here {
                    ("tpahere", p, q.from)
                } else {
                    ("tpa", sender, id)
                };
                self.travel
                    .start(h, self.store.settings(), actor, key, mover, To::Player(to))?;
            }
            _ => return Err(INVALID),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn confirmation_cannot_be_reused_after_revision_change_or_timeout() {
        let mut d = Pending {
            token: 11,
            until: Instant::now() + Duration::from_secs(3),
            revision: 3,
            edit: Edit::Home {
                old: Profile::default(),
                new: Profile::default(),
                permission: "delhome".into(),
            },
        };
        assert_eq!(d.verify(11, 3), Ok(()));
        assert_eq!(d.verify(10, 3), Err(store::STALE));
        assert_eq!(d.verify(11, 4), Err(store::STALE));
        d.until = Instant::now();
        assert_eq!(d.verify(11, 3), Err(store::STALE));
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;
    use mod_api::testing::FakeHost;

    fn console(plugin: &Essentials, h: &mut FakeHost, verb: &str, args: &str) {
        let command = CommandInvocation::new(
            vec!["essentials".into(), verb.into()],
            vec![CommandArgument::new(
                "args".into(),
                CommandArgumentValue::String(args.into()),
            )],
            h.level.level().dimension(),
            [0.; 3],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let mut event = RunModCommandEvent {
            command: &command,
            source: &source,
            cancelled: false,
        };
        assert_eq!(plugin.run_mod_command(h, &mut event), Flow::Cancel);
    }

    #[test]
    fn console_edit_changes_sleep_only_on_apply_and_survives_restart() {
        let mut h = FakeHost::new();
        let dir = std::env::temp_dir().join(format!(
            "essentials-host-{}-{}",
            std::process::id(),
            store::now()
        ));
        h.world_dir = Some(dir.clone());
        let plugin = Essentials::default();
        plugin.start(&h);
        let needed = |h: &FakeHost| {
            let mut e = SleepersNeededEvent {
                dimension: OVERWORLD,
                percentage: 100,
                active: 5,
                needed: 5,
            };
            plugin.sleepers_needed(h, &mut e);
            e.needed
        };
        console(&plugin, &mut h, "config", "sleep 30%");
        assert_eq!(needed(&h), 5);
        let token = plugin.session.lock().unwrap().as_ref().unwrap().drafts[&None].token;
        console(&plugin, &mut h, "apply", &token.to_string());
        assert_eq!(needed(&h), 2);
        plugin.session.lock().unwrap().take();
        plugin.policy.write().unwrap().take();
        plugin.start(&h);
        assert_eq!(needed(&h), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
