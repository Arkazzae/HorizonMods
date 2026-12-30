use crate::{MOD_ID, ours, packs::Pack};
use mod_api::*;

pub const PACK: &str = "key.keyboard.b";

// Only resolve a collision between the two defaults. A saved pack binding
// (including the old U), a modifier or a rebound emote wheel takes precedence.
fn emote_key(bindings: &[RegisteredKeyBind]) -> Option<&'static str> {
    let default_b = |owner: &str, id: &str| {
        bindings.iter().any(|b| {
            b.owner == owner
                && b.id == id
                && b.key == PACK
                && b.default_key == PACK
                && b.modifiers == 0
                && b.default_modifiers == 0
        })
    };
    if !default_b(MOD_ID, "pack") || !default_b("", "key.emote") {
        return None;
    }
    [
        "key.keyboard.y",
        "key.keyboard.j",
        "key.keyboard.u",
        "key.keyboard.comma",
        "key.keyboard.period",
        "key.keyboard.left.bracket",
        "key.keyboard.right.bracket",
        "key.keyboard.semicolon",
        "key.keyboard.apostrophe",
    ]
    .into_iter()
    .find(|key| bindings.iter().all(|b| b.key != *key))
}

pub fn setup(h: &mut dyn ClientHost) {
    if let Some(key) = emote_key(&h.all_keybinds()) {
        h.set_keybind("", "key.emote", key, 0);
    }
}

pub fn tooltip(h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
    if ours(h, e.stack).and_then(|id| Pack::from_id(&id)).is_none() {
        return;
    }
    let Some((key, mods)) = h.mod_key(MOD_ID, "pack") else {
        return;
    };
    let mut button = Text::literal("");
    for (bit, label) in [(2, "Ctrl + "), (4, "Alt + "), (1, "Shift + ")] {
        if mods.bits & bit != 0 {
            button = button.append(Text::literal(label));
        }
    }
    button = button.append(match key.strip_prefix("key.keyboard.") {
        Some(letter) if letter.len() == 1 => Text::literal(letter.to_uppercase()),
        _ => Text::translate(key, vec![]),
    });
    e.lines.push((
        Text::translate("tip.trailbound.worn", vec![button.clone(), button]),
        0xffaaaaaa,
    ));
}

#[test]
fn the_wheel_moves_only_for_default_bindings_and_skips_used_keys() {
    let binding = |owner: &str, id: &str, key: &str| {
        let mut b = RegisteredKeyBind::default();
        b.owner = owner.into();
        b.id = id.into();
        b.key = key.into();
        b.default_key = key.into();
        b
    };
    let mut keys = vec![
        binding(MOD_ID, "pack", PACK),
        binding("", "key.emote", PACK),
    ];
    assert_eq!(emote_key(&keys), Some("key.keyboard.y"));
    keys.push(binding("other", "action", "key.keyboard.y"));
    assert_eq!(emote_key(&keys), Some("key.keyboard.j"));
    keys[0].modifiers = 1;
    assert_eq!(emote_key(&keys), None);
    keys[0].modifiers = 0;
    keys[0].key = "key.keyboard.u".into();
    assert_eq!(emote_key(&keys), None);
    keys[0].key = PACK.into();
    keys[1].key = "key.keyboard.g".into();
    assert_eq!(emote_key(&keys), None);
}
