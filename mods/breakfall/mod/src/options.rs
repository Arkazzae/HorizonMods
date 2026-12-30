//! A player's preferences can only narrow the host's grants.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Feature {
    Trees,
    Crops,
    Veins,
}
const ALL: [Feature; 3] = [Feature::Trees, Feature::Crops, Feature::Veins];
impl Feature {
    fn command(self) -> &'static str {
        match self {
            Self::Trees => "trees",
            Self::Crops => "crops",
            Self::Veins => "veins",
        }
    }

    fn label(self, pl: bool) -> &'static str {
        match (self, pl) {
            (Self::Trees, false) => "Axe · Fell trees",
            (Self::Crops, false) => "Hoe · Harvest 5×5",
            (Self::Veins, false) => "Pickaxe · Mine veins",
            (Self::Trees, true) => "Siekiera · Ścinanie drzew",
            (Self::Crops, true) => "Motyka · Zbiory 5×5",
            (Self::Veins, true) => "Kilof · Wydobywanie żył",
        }
    }

    fn allowed(self, h: &mut dyn ServerHost, p: PlayerRef) -> bool {
        if !h.is_loaded("essentials") {
            return true;
        }
        let admin = p.is_singleplayer_owner(h) || p.permission_level(h).unwrap_or(0) >= 3;
        let key = harvest_access::KEYS[self as usize];
        // A missing snapshot (old Essentials or unavailable settings) grants nothing.
        harvest_access::ACCESS.with_decoded(h, Holder::Level, |rules| {
            rules.is_some_and(|r| harvest_access::allows(r, p.uuid(), admin, key))
        }) == Ok(true)
    }

    pub fn enabled(self, h: &mut dyn ServerHost, p: PlayerRef) -> bool {
        self.allowed(h, p) && read(h, p).is_some_and(|s| s.enabled[self as usize])
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Settings {
    enabled: [bool; ALL.len()],
    polish: bool,
}

const DEFAULT: Settings = Settings {
    enabled: [true; ALL.len()],
    polish: false,
};
static OPTIONS: AttachmentType<Settings> = AttachmentType {
    namespace: "breakfall",
    name: "options",
    default: || DEFAULT,
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |s| {
            let mut data = Compound::from([("polish".into(), Tag::Byte(s.polish.into()))]);
            for feature in ALL {
                data.insert(
                    feature.command().into(),
                    Tag::Byte(s.enabled[feature as usize].into()),
                );
            }
            Ok(data)
        },
        decode: |data| {
            let mut s = DEFAULT;
            let flag = |name: &str, fallback| match data.get(&name.into()) {
                Some(Tag::Byte(n)) => Ok(*n != 0),
                None => Ok(fallback),
                _ => Err(AttachmentError::Decode),
            };
            s.polish = flag("polish", false)?;
            for feature in ALL {
                s.enabled[feature as usize] = flag(feature.command(), true)?;
            }
            Ok(s)
        },
    }),
};

fn read(h: &mut dyn ServerHost, p: PlayerRef) -> Option<Settings> {
    Some(
        OPTIONS
            .get_existing(h, Holder::Player(p.uuid()))
            .ok()?
            .unwrap_or(DEFAULT),
    )
}

pub(super) fn register(e: &mut RegisterCommandsEvent<'_>) {
    e.commands.push(Command::new("breakfall"));
    for feature in ALL {
        for value in ["on", "off"] {
            e.commands.push(Command::new(&format!(
                "breakfall {} {value}",
                feature.command()
            )));
        }
    }
    for lang in ["pl", "en"] {
        e.commands
            .push(Command::new(&format!("breakfall lang {lang}")));
    }
}

pub(super) fn run(h: &mut dyn ServerHost, e: &RunModCommandEvent<'_>) -> Flow {
    let words = &e.command.literals;
    if words.first().is_none_or(|k| k != "breakfall") {
        return Flow::Continue;
    }
    let fail = |h: &mut dyn ServerHost, msg: &str| {
        let _ = h.mod_command_fail(Text::literal(msg));
        Flow::Cancel
    };
    let p = match e.source {
        CommandSource::Player { player, .. } if e.command.player() == Some(*player) => *player,
        _ => return fail(h, "Players only. / Tylko dla graczy."),
    };
    let Some(mut s) = read(h, p) else {
        return fail(h, "Cannot read settings. / Nie można wczytać ustawień.");
    };
    if let [key, value] = &words[1..] {
        if key == "lang" {
            s.polish = value == "pl";
        } else if let Some(feature) = ALL.into_iter().find(|f| f.command() == key) {
            if value == "on" && !feature.allowed(h, p) {
                return fail(
                    h,
                    if s.polish {
                        "Gospodarz wyłączył tę opcję."
                    } else {
                        "Disabled by the host."
                    },
                );
            }
            s.enabled[feature as usize] = value == "on";
        }
        if OPTIONS.set(h, Holder::Player(p.uuid()), s).is_err() {
            return fail(
                h,
                if s.polish {
                    "Nie można zapisać ustawień."
                } else {
                    "Cannot save settings."
                },
            );
        }
    }
    show(h, p, s);
    Flow::Cancel
}

fn show(h: &mut dyn ServerHost, p: PlayerRef, s: Settings) {
    let pl = s.polish;
    let body = if pl {
        "Kucnij, by zniszczyć tylko jeden blok. Uwaga! Upadające drzewo może przygnieść graczy i moby."
    } else {
        "Sneak to break a single block. Watch out for falling logs! They can crush players and mobs."
    };
    let mut actions = Vec::new();
    let mut chat = String::from(body);
    let mut button = |label: String, command: Option<String>| {
        let mut row = Compound::from([
            ("label".into(), Tag::String(label.as_str().into())),
            ("width".into(), Tag::Int(230)),
        ]);
        chat.push_str(&format!("\n{label}"));
        if let Some(cmd) = command {
            chat.push_str(&format!(" · {cmd}"));
            row.insert(
                "action".into(),
                Tag::compound([
                    ("type", Tag::String("minecraft:run_command".into())),
                    ("command", Tag::String(cmd.as_str().into())),
                ]),
            );
        }
        actions.push(Tag::Compound(row));
    };
    for f in ALL {
        let allowed = f.allowed(h, p);
        let on = s.enabled[f as usize];
        let state = match (pl, allowed, on) {
            (true, false, _) => "Blokada hosta",
            (false, false, _) => "Host disabled",
            (true, true, true) => "Wł.",
            (true, true, false) => "Wył.",
            (false, true, true) => "On",
            (false, true, false) => "Off",
        };
        button(
            format!("{} · {state}", f.label(pl)),
            allowed.then(|| {
                format!(
                    "/breakfall {} {}",
                    f.command(),
                    if on { "off" } else { "on" }
                )
            }),
        );
    }
    if pl {
        button("English".into(), Some("/breakfall lang en".into()));
    } else {
        button("Polski".into(), Some("/breakfall lang pl".into()));
    }
    let dialog = Compound::from([
        ("type".into(), Tag::String("minecraft:multi_action".into())),
        ("title".into(), Tag::String("Breakfall".into())),
        (
            "body".into(),
            Tag::compound([
                ("type", Tag::String("minecraft:plain_message".into())),
                ("contents", Tag::String(body.into())),
            ]),
        ),
        ("columns".into(), Tag::Int(1)),
        ("pause".into(), Tag::Byte(0)),
        ("after_action".into(), Tag::String("close".into())),
        ("actions".into(), Tag::List(actions)),
    ]);
    if !p.show_dialog(h, &dialog) {
        let _ = h.commands().feedback(Text::literal(chat));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_new_options_default_to_enabled() {
        let codec = OPTIONS.codec.as_ref().unwrap();
        let data = Compound::from([("veins".into(), Tag::Byte(0))]);
        let mut s = (codec.decode)(&data).unwrap();
        assert_eq!(s.enabled, [true, true, false]);
        s.polish = true;
        assert_eq!((codec.decode)(&(codec.encode)(&s).unwrap()), Ok(s));
        assert_eq!(
            harvest_access::KEYS[Feature::Trees as usize],
            "treecapitator"
        );
        assert_eq!(harvest_access::KEYS[Feature::Veins as usize], "veinminer");
    }
}
