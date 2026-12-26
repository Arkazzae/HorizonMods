use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Plaque {
    pub about: String,
    pub title: Title,
    pub line: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Title {
    Unknown,
    Bar,
    Name(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Show,
    Learn,
    Unknown,
    Hide,
}

impl Mode {
    pub fn from_choice(index: Option<u32>) -> Self {
        match index {
            Some(1) => Self::Learn,
            Some(2) => Self::Unknown,
            Some(3) => Self::Hide,
            _ => Self::Show,
        }
    }
}

pub const EXAMPLES: &str = "# One exception per line. Rejoin to reload.\n\
# block minecraft:stone hide\n\
# block minecraft:diamond_ore learn\n\
# entity minecraft:creeper ???\n\
# entity minecraft:cow show\n";

pub fn rules(text: &str) -> BTreeMap<String, Mode> {
    let mut rules = BTreeMap::new();
    for line in text.lines() {
        let mut fields = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace();
        let (Some(kind @ ("block" | "entity")), Some(id), Some(mode), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let mode = match mode {
            "show" => Mode::Show,
            "learn" => Mode::Learn,
            "???" => Mode::Unknown,
            "hide" => Mode::Hide,
            _ => continue,
        };
        rules.insert(format!("{kind} {id}"), mode);
    }
    rules
}

#[derive(Default)]
pub struct Discovery {
    known: BTreeSet<String>,
    focus: String,
    ticks: u32,
}

impl Discovery {
    pub fn load(text: &str) -> Self {
        Self {
            known: text.lines().map(str::to_owned).collect(),
            ..Self::default()
        }
    }

    pub fn save(&self) -> String {
        self.known
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn reset(&mut self) {
        self.ticks = 0;
        self.focus.clear();
    }

    // Only the transition to a learned name needs a write.
    pub fn observe(&mut self, key: &str, mode: Mode, delay: u32) -> (Mode, bool) {
        if mode != Mode::Learn || self.known.contains(key) {
            self.reset();
            return (
                if mode == Mode::Learn {
                    Mode::Show
                } else {
                    mode
                },
                false,
            );
        }
        if self.focus != key {
            self.reset();
            self.focus.push_str(key);
        }
        self.ticks += 1;
        if self.ticks < delay {
            return (Mode::Unknown, false);
        }
        self.known.insert(key.to_owned());
        self.reset();
        (Mode::Show, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Mode::*;

    #[test]
    fn overrides_are_scoped_by_kind_and_ignore_comments() {
        assert!(rules(EXAMPLES).is_empty());
        let r = rules(
            "block mod:test learn # hold\nentity mod:test ???\nblock mod:a hide\nblock mod:b show\nblock mod:a bad\nentity mod:q show extra",
        );
        assert_eq!(r.len(), 4);
        assert_eq!(r["block mod:test"], Learn);
        assert_eq!(r["entity mod:test"], Unknown);
        assert_eq!(r["block mod:a"], Hide);
        assert_eq!(r["block mod:b"], Show);
    }

    #[test]
    fn switching_target_or_opening_a_screen_resets_progress() {
        let mut d = Discovery::default();
        for key in ["a", "b", "a"] {
            assert_eq!(d.observe(key, Learn, 2), (Unknown, false));
        }
        d.reset();
        assert_eq!(d.observe("a", Learn, 2), (Unknown, false));
        assert_eq!(d.observe("a", Learn, 2), (Show, true));
        assert_eq!(d.observe("a", Learn, 2), (Show, false));
    }

    #[test]
    fn discoveries_survive_reload_but_respect_mask_and_hide() {
        let mut d = Discovery::default();
        d.observe("block mod:a", Learn, 1);
        d.observe("entity mod:b", Learn, 1);
        let mut saved = Discovery::load(&d.save());
        for mode in [Hide, Unknown] {
            assert_eq!(saved.observe("block mod:a", mode, 1), (mode, false));
        }
        assert_eq!(saved.observe("entity mod:b", Learn, 2), (Show, false));
        assert_eq!(saved.observe("entity mod:a", Learn, 2), (Unknown, false));
    }

    #[test]
    fn only_discovery_mode_saves_names() {
        let mut d = Discovery::default();
        for mode in [Show, Hide, Unknown] {
            assert_eq!(d.observe("block mod:a", mode, 1), (mode, false));
        }
        assert_eq!(d.save(), "");
    }
}
