//! Every key binding of the game and its mods: in which order they are listed, which of them get
//! in each other's way, and the changes a player makes to them.
use mod_api::{KeyConflictContext, RegisteredKeyBind};

pub const NONE: &str = "key.keyboard.unknown";
/// Shift, Control and Alt, as the game counts them.
pub const MODIFIERS: [(u32, &str, &str); 3] = [
    (1, "Shift", "shift"),
    (2, "Ctrl", "control"),
    (4, "Alt", "alt"),
];
/// Held together with another key, they show the game's debug information.
const DEBUG: [&str; 2] = ["key.debug.overlay", "key.debug.modifier"];
/// The game's own keys that screens hear as well. The others only act in the world.
const BOTH: [&str; 9] = [
    "key.attack",
    "key.use",
    "key.pickItem",
    "key.inventory",
    "key.drop",
    "key.swapOffhand",
    "key.toggleGui",
    "key.screenshot",
    "key.fullscreen",
];
const SCREENS: [&str; 3] = [
    "key.repeatRecipeOrTrade",
    "key.saveToolbarActivator",
    "key.loadToolbarActivator",
];

pub type Chord = (String, u32);

/// One binding moved from a key to another.
#[derive(Clone, PartialEq, Debug)]
pub struct Edit {
    pub owner: String,
    pub id: String,
    pub from: Chord,
    pub to: Chord,
}
/// What one press of Undo takes back.
pub type Step = Vec<Edit>;

pub struct Bind {
    pub raw: RegisteredKeyBind,
    pub section: usize,
    /// The others that answer to the same key at the same time.
    pub clashes: Vec<usize>,
    /// Only together with the debug key.
    pub debug: bool,
    words: String,
}
impl Bind {
    pub fn changed(&self) -> bool {
        self.raw.key != self.raw.default_key || self.raw.modifiers != self.raw.default_modifiers
    }
    fn is(&self, owner: &str, id: &str) -> bool {
        self.raw.owner == owner && self.raw.id == id
    }
    fn chord(&self) -> Chord {
        (self.raw.key.clone(), self.raw.modifiers)
    }
    fn to(&self, key: &str, modifiers: u32) -> Edit {
        Edit {
            owner: self.raw.owner.clone(),
            id: self.raw.id.clone(),
            from: self.chord(),
            to: (key.into(), modifiers),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    All,
    Clashes,
    Changed,
    Unbound,
}
pub const FILTERS: [Filter; 4] = [
    Filter::All,
    Filter::Clashes,
    Filter::Changed,
    Filter::Unbound,
];

/// How a clash can be solved with one click.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fix {
    /// The other action takes the key this one had before.
    Swap,
    /// The others lose the key.
    Free,
}

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Everywhere,
    World,
    Screens,
    Debug,
}
fn debug(raw: &RegisteredKeyBind) -> bool {
    raw.owner.is_empty() && raw.id.starts_with("key.debug.") && !DEBUG.contains(&&*raw.id)
}
fn scope(raw: &RegisteredKeyBind) -> Scope {
    if debug(raw) {
        return Scope::Debug;
    }
    if raw.owner.is_empty() {
        // The game reports all of its own keys as used everywhere.
        let id = &*raw.id;
        return if SCREENS.contains(&id) {
            Scope::Screens
        } else if BOTH.contains(&id) || DEBUG.contains(&id) || id.starts_with("key.hotbar.") {
            Scope::Everywhere
        } else {
            Scope::World
        };
    }
    match raw.context {
        KeyConflictContext::InGame => Scope::World,
        KeyConflictContext::Gui => Scope::Screens,
        _ => Scope::Everywhere,
    }
}
fn clash(a: &RegisteredKeyBind, b: &RegisteredKeyBind) -> bool {
    let (one, two) = (scope(a), scope(b));
    let meet = one == two
        || one != Scope::Debug
            && two != Scope::Debug
            && (one == Scope::Everywhere || two == Scope::Everywhere);
    // The game itself puts two actions on one key where they never meet.
    let meant = |b: &RegisteredKeyBind| b.owner.is_empty() && b.key == b.default_key;
    let pair = |b: &RegisteredKeyBind| b.owner.is_empty() && DEBUG.contains(&&*b.id);
    a.key != NONE
        && a.key == b.key
        && a.modifiers == b.modifiers
        && meet
        && !(meant(a) && meant(b))
        && !(pair(a) && pair(b))
}

/// Lower case without accents, so that "skroty" finds "skróty".
pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' | 'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'ć' | 'ç' => 'c',
            'ę' | 'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ł' => 'l',
            'ń' | 'ñ' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ś' => 's',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ź' | 'ż' => 'z',
            c => c,
        })
        .collect()
}

#[derive(Default)]
pub struct Book {
    pub binds: Vec<Bind>,
    pub sections: Vec<String>,
}
impl Book {
    /// `categories` are the game's own, in its order, and `name` is what a key is called.
    pub fn new(
        all: Vec<RegisteredKeyBind>,
        categories: &[String],
        name: impl Fn(&str) -> String,
    ) -> Self {
        let rank = |raw: &RegisteredKeyBind| {
            let place = categories.iter().position(|c| *c == raw.category);
            if debug(raw) {
                (3, 0, String::new())
            } else if !raw.owner.is_empty() {
                (1, 0, raw.owner_title.to_lowercase())
            } else if let Some(place) = place {
                (0, place, String::new())
            } else {
                (2, 0, raw.category.clone())
            }
        };
        let mut all: Vec<_> = all.into_iter().map(|raw| (rank(&raw), raw)).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        let mut sections: Vec<String> = vec![];
        let mut last = None;
        let mut binds: Vec<Bind> = vec![];
        for (rank, raw) in all {
            let title = if raw.owner.is_empty() && !raw.category.is_empty() {
                &raw.category
            } else {
                &raw.owner_title
            };
            if last.as_ref() != Some(&rank) {
                sections.push(title.clone());
                last = Some(rank)
            }
            let words = [&raw.label, &raw.owner_title, &raw.category, &name(&raw.key)];
            binds.push(Bind {
                words: words.map(|w| fold(w)).join("\n"),
                section: sections.len() - 1,
                clashes: vec![],
                debug: debug(&raw),
                raw,
            });
        }
        for i in 0..binds.len() {
            binds[i].clashes = (0..binds.len())
                .filter(|&j| i != j && clash(&binds[i].raw, &binds[j].raw))
                .collect()
        }
        Self { binds, sections }
    }
    pub fn find(&self, owner: &str, id: &str) -> Option<usize> {
        self.binds.iter().position(|b| b.is(owner, id))
    }
    pub fn on<'a>(&'a self, key: &'a str) -> impl Iterator<Item = usize> + 'a {
        (0..self.binds.len()).filter(move |&i| self.binds[i].raw.key == key)
    }
    fn passes(&self, filter: Filter, i: usize) -> bool {
        let bind = &self.binds[i];
        match filter {
            Filter::All => true,
            Filter::Clashes => !bind.clashes.is_empty(),
            Filter::Changed => bind.changed(),
            Filter::Unbound => bind.raw.key == NONE,
        }
    }
    pub fn count(&self, filter: Filter) -> usize {
        (0..self.binds.len())
            .filter(|&i| self.passes(filter, i))
            .count()
    }
    pub fn list(&self, filter: Filter, query: &str) -> Vec<usize> {
        let query = fold(query.trim());
        (0..self.binds.len())
            .filter(|&i| self.passes(filter, i))
            .filter(|&i| {
                query
                    .split_whitespace()
                    .all(|w| self.binds[i].words.contains(w))
            })
            .collect()
    }

    /// Puts an action on a key. The game's own actions take no Shift, Control or Alt.
    pub fn bind(&self, i: usize, key: &str, modifiers: u32) -> Step {
        let bind = &self.binds[i];
        let modifiers = if bind.raw.owner.is_empty() || key == NONE {
            0
        } else {
            modifiers & 7
        };
        let edit = bind.to(key, modifiers);
        if edit.from == edit.to {
            vec![]
        } else {
            vec![edit]
        }
    }
    pub fn reset(&self, which: impl Iterator<Item = usize>) -> Step {
        which
            .map(|i| &self.binds[i])
            .filter(|b| b.changed())
            .map(|b| b.to(&b.raw.default_key, b.raw.default_modifiers))
            .collect()
    }
    /// The way out of the clash that `edit` has just caused.
    pub fn fix(&self, edit: &Edit) -> Option<(Fix, Step)> {
        let moved = &self.binds[self.find(&edit.owner, &edit.id)?];
        let (key, modifiers) = &edit.from;
        if let [other] = moved.clashes[..]
            && key != NONE
            && (*modifiers == 0 || !self.binds[other].raw.owner.is_empty())
        {
            let mut there = self.binds[other].raw.clone();
            there.key = key.clone();
            there.modifiers = *modifiers;
            let free =
                (0..self.binds.len()).all(|i| i == other || !clash(&there, &self.binds[i].raw));
            if free {
                return Some((Fix::Swap, vec![self.binds[other].to(key, *modifiers)]));
            }
        }
        let others = moved.clashes.iter().map(|&i| self.binds[i].to(NONE, 0));
        (!moved.clashes.is_empty()).then(|| (Fix::Free, others.collect()))
    }
}
pub fn back(step: &Step) -> Step {
    let turned = |e: &Edit| Edit {
        from: e.to.clone(),
        to: e.from.clone(),
        ..e.clone()
    };
    step.iter().rev().map(turned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(owner: &str, id: &str, key: &str) -> RegisteredKeyBind {
        let mut raw = RegisteredKeyBind::default();
        raw.owner = owner.into();
        raw.owner_title = if owner.is_empty() { "Minecraft" } else { owner }.into();
        raw.id = id.into();
        raw.label = id.into();
        raw.category = if owner.is_empty() { "Movement" } else { "" }.into();
        raw.key = format!("key.keyboard.{key}");
        raw.default_key = raw.key.clone();
        raw
    }
    fn book(all: &[RegisteredKeyBind]) -> Book {
        Book::new(all.to_vec(), &["Movement".into()], |k| k.into())
    }
    fn moved(mut raw: RegisteredKeyBind, to: &str) -> RegisteredKeyBind {
        raw.key = format!("key.keyboard.{to}");
        raw
    }
    /// The same change as the game makes it.
    fn apply(all: &mut [RegisteredKeyBind], step: &Step) {
        for edit in step {
            let raw = all
                .iter_mut()
                .find(|b| b.owner == edit.owner && b.id == edit.id)
                .unwrap();
            (raw.key, raw.modifiers) = edit.to.clone();
        }
    }

    #[test]
    fn keys_clash_only_where_both_are_heard() {
        let stock = [
            key("", "key.pickItem", "m"),
            key("", "key.spectatorHotbar", "m"),
            key("", "key.debug.overlay", "f3"),
            key("", "key.debug.modifier", "f3"),
            key("", "key.inventory", "g"),
            key("", "key.debug.showChunkBorders", "g"),
            key("", "key.forward", "w"),
        ];
        assert_eq!(book(&stock).count(Filter::Clashes), 0);

        // Two mods, or a mod and the game, never agreed on their keys.
        let mut all = stock.to_vec();
        all.push(key("map", "open", "g"));
        let found = book(&all);
        assert_eq!(found.count(Filter::Clashes), 2);
        let open = found.find("map", "open").unwrap();
        let inventory = found.find("", "key.inventory").unwrap();
        assert_eq!(found.binds[open].clashes, [inventory]);
        all[7].modifiers = 2;
        assert_eq!(book(&all).count(Filter::Clashes), 0);

        // A key for screens may also walk in the world, and the other way round.
        all.push(moved(key("", "key.sprint", "ctrl"), "r"));
        all.push(key("", "key.repeatRecipeOrTrade", "r"));
        all[7] = key("map", "sort", "w");
        all[7].context = KeyConflictContext::Gui;
        assert_eq!(book(&all).count(Filter::Clashes), 0);
        all[7].context = KeyConflictContext::InGame;
        assert_eq!(book(&all).count(Filter::Clashes), 2);

        // Unbound actions share no key, and moved debug keys still stay together.
        let none = [
            moved(key("", "key.a", "a"), "unknown"),
            moved(key("", "key.b", "b"), "unknown"),
            moved(key("", "key.debug.overlay", "f3"), "f7"),
            moved(key("", "key.debug.modifier", "f3"), "f7"),
        ];
        assert_eq!(book(&none).count(Filter::Clashes), 0);
        assert_eq!(book(&none).count(Filter::Unbound), 2);
        assert_eq!(book(&none).count(Filter::Changed), 4);
    }

    #[test]
    fn a_swap_gives_the_other_action_the_old_key_and_undo_takes_both_back() {
        let mut all = vec![key("", "key.drop", "q"), key("", "key.swapOffhand", "f")];
        let before = all.clone();
        let now = book(&all);
        let step = now.bind(now.find("", "key.drop").unwrap(), "key.keyboard.f", 2);
        assert_eq!(step[0].to, ("key.keyboard.f".into(), 0));
        apply(&mut all, &step);
        let (fix, more) = book(&all).fix(&step[0]).unwrap();
        assert_eq!(fix, Fix::Swap);
        apply(&mut all, &more);
        assert_eq!(
            [&*all[0].key, &*all[1].key],
            ["key.keyboard.f", "key.keyboard.q"]
        );
        assert_eq!(book(&all).count(Filter::Clashes), 0);
        assert!(book(&all).fix(&step[0]).is_none());
        let both: Step = step.into_iter().chain(more).collect();
        apply(&mut all, &back(&both));
        assert_eq!(all, before);
    }

    #[test]
    fn a_key_is_freed_when_a_swap_is_not_possible() {
        // The old key needs Control, which the game's own action can't ask for.
        let mut all = vec![key("map", "open", "j"), key("", "key.chat", "t")];
        all[0].modifiers = 2;
        let step = book(&all).bind(book(&all).find("map", "open").unwrap(), "key.keyboard.t", 0);
        apply(&mut all, &step);
        let (fix, more) = book(&all).fix(&step[0]).unwrap();
        assert_eq!(fix, Fix::Free);
        apply(&mut all, &more);
        assert_eq!(all[1].key, NONE);

        // Nor can an action without an old key give one away.
        let mut all = vec![
            moved(key("", "key.smoothCamera", "c"), "unknown"),
            key("", "key.chat", "t"),
        ];
        let now = book(&all);
        let step = now.bind(
            now.find("", "key.smoothCamera").unwrap(),
            "key.keyboard.t",
            0,
        );
        apply(&mut all, &step);
        assert_eq!(book(&all).fix(&step[0]).unwrap().0, Fix::Free);
    }

    #[test]
    fn the_list_is_sorted_and_found_by_any_of_its_words() {
        let mut jump = key("", "key.jump", "space");
        jump.label = "Skróty".into();
        let all = [
            key("", "key.debug.profiling", "l"),
            key("zoo", "feed", "z"),
            key("atlas", "open", "k"),
            jump,
        ];
        let found = book(&all);
        let order: Vec<_> = found.binds.iter().map(|b| &*b.raw.id).collect();
        assert_eq!(order, ["key.jump", "open", "feed", "key.debug.profiling"]);
        assert_eq!(found.sections, ["Movement", "atlas", "zoo", "Movement"]);
        assert_eq!(found.list(Filter::All, " skroty MOVE"), [0]);
        assert_eq!(found.list(Filter::All, "keyboard.k"), [1]);
        assert!(found.list(Filter::Changed, "").is_empty());
        assert!(found.reset(0..4).is_empty());
    }
}
