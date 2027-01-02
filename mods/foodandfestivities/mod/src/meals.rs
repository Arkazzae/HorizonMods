//! The server records only completed uses. The owner sees a copy of the
//! journal and the rules that affected it, never another player's meals.
use crate::{ID, achievements::step, diet::Diet};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules {
    pub appetite: bool,
    pub rewards: bool,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            appetite: true,
            rewards: true,
        }
    }
}

const EXAMPLE: &str = "# Food & Festivities. Restart the world after editing.
# Vary the saturation gained from a meal. Hunger points never change.
appetite = true
# Grant up to five extra hearts. Progress is kept even when off.
rewards = true
";

impl Rules {
    fn parse(text: &str) -> Option<Self> {
        let mut rules = Self::default();
        for line in text.lines() {
            let line = line.split('#').next()?.trim();
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once('=')?;
            let toggle = value.trim().parse().ok()?;
            match key.trim() {
                "appetite" => rules.appetite = toggle,
                "rewards" => rules.rewards = toggle,
                _ => return None,
            }
        }
        Some(rules)
    }

    fn load(host: &dyn ServerHost) -> Self {
        let path = ConfigPath::new("foodandfestivities/server.toml").unwrap();
        let files = host.config_files();
        match files.read(&path) {
            Ok(data) => {
                if let Some(rules) = std::str::from_utf8(&data).ok().and_then(Self::parse) {
                    return rules;
                } else {
                    eprintln!("{ID}: invalid server.toml, using defaults");
                }
            }
            Err(ConfigFileError::NotFound) => {
                if let Err(e) = files.write(&path, EXAMPLE.as_bytes()) {
                    eprintln!("{ID}: cannot create server.toml: {e}");
                }
            }
            Err(e) => eprintln!("{ID}: cannot read server.toml: {e}"),
        }
        Self::default()
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Profile {
    // The attachment is polled each client tick. Share the immutable item IDs
    // between snapshots until the next completed meal.
    pub diet: Arc<Diet>,
    pub rules: Rules,
}
impl Profile {
    pub fn record(&mut self, id: &str) {
        Arc::make_mut(&mut self.diet).record(id);
    }
    pub fn percent(&self, id: &str) -> u8 {
        if self.rules.appetite {
            self.diet.percent(id)
        } else {
            100
        }
    }

    fn save(&self) -> Compound {
        Compound::from([
            ("journal".into(), Tag::ByteArray(self.diet.encode())),
            ("appetite".into(), Tag::Byte(i8::from(self.rules.appetite))),
            ("rewards".into(), Tag::Byte(i8::from(self.rules.rewards))),
        ])
    }

    fn read(data: &Compound) -> Result<Self, AttachmentError> {
        let Some(Tag::ByteArray(bytes)) = data.get(&"journal".into()) else {
            return Err(AttachmentError::Decode);
        };
        let enabled = |key: &str| !matches!(data.get(&key.into()), Some(Tag::Byte(0)));
        Ok(Self {
            diet: Diet::decode(bytes).ok_or(AttachmentError::Decode)?.into(),
            rules: Rules {
                appetite: enabled("appetite"),
                rewards: enabled("rewards"),
            },
        })
    }
}

static JOURNAL: OwnerAttachmentType<Profile> = OwnerAttachmentType::new(
    ID,
    "journal",
    Profile::default,
    AttachmentCodec {
        encode: |p| Ok(p.save()),
        decode: Profile::read,
    },
)
.copy_on_death();

pub fn local(h: &mut dyn ClientHost) -> Option<Profile> {
    let owner = h.local_player()?.uuid();
    JOURNAL.get_existing(h, owner).ok().flatten()
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Food {
    pub hunger: i32,
    pub saturation: f32,
    pub drink: bool,
}

fn number(tag: Option<&Tag>) -> Option<f32> {
    let n = match tag? {
        Tag::Byte(n) => f32::from(*n),
        Tag::Short(n) => f32::from(*n),
        Tag::Int(n) => *n as f32,
        Tag::Long(n) => *n as f32,
        Tag::Float(n) => f32::from_bits(*n),
        Tag::Double(n) => f64::from_bits(*n) as f32,
        _ => return None,
    };
    (n.is_finite() && n >= 0.0).then_some(n)
}

const PIZZA: &str = "foodandfestivities:pizza";

fn classify(id: &str, food: Option<Tag>, consumable: Option<Tag>) -> Option<Food> {
    // Potion variants, milk and reusable creative-only candy cannot farm discoveries.
    if id == "foodandfestivities:everlasting_candy" {
        return None;
    }
    // Nobody eats a whole pizza from the hand.
    let consumable = consumable.or((id == PIZZA).then(|| Tag::Compound(Compound::new())));
    let Tag::Compound(use_data) = consumable? else {
        return None;
    };
    let drink = matches!(use_data.get(&"animation".into()), Some(Tag::String(s)) if s.to_string_lossy() == "drink");
    if id == "foodandfestivities:sulfur_tea" && drink {
        return Some(Food {
            drink,
            ..Food::default()
        });
    }
    let Tag::Compound(data) = food? else {
        return None;
    };
    let hunger = number(data.get(&"nutrition".into()))? as i32;
    let saturation = number(data.get(&"saturation".into())).unwrap_or(0.0);
    Some(Food {
        hunger,
        saturation,
        drink,
    })
}

pub fn food(h: &dyn Host, stack: &ItemStack, id: &str) -> Option<Food> {
    let item = ItemResource::of(stack);
    let value = |key| item.value(h, &ComponentId::new(key)?);
    classify(id, value("minecraft:food"), value("minecraft:consumable"))
}

// Only the last tick of a use stores a snapshot. A cancelled use cannot
// award a discovery, nor can a bowl replacing a stew count as the food.
#[derive(Default)]
pub struct Server {
    rules: Mutex<Rules>,
    before: Mutex<BTreeMap<u128, (ItemKey, f32)>>,
}

fn saturation_after(before: f32, after: f32, level: i32, percent: u8) -> f32 {
    // Only scale the actual gain after vanilla's cap. Subtracting a share
    // of the full item would take existing saturation from a nearly full bar.
    (after + (after - before).max(0.0) * (f32::from(percent) - 100.) / 100.)
        .clamp(0., level.clamp(0, 20) as f32)
}

const MAX_HEALTH: &str = "minecraft:max_health";

fn reward(profile: &Profile, id: &Identifier) -> Option<AttributeModifier> {
    let hearts = profile.diet.hearts();
    (profile.rules.rewards && hearts > 0).then(|| {
        AttributeModifier::new(
            id.clone(),
            (hearts * 2) as f64,
            AttributeOperation::AddValue,
        )
    })
}

fn apply_rewards(h: &mut dyn ServerHost, p: PlayerRef, profile: &Profile) {
    // Never set current health. In particular Lifeline owns the revive amount.
    let living = LivingRef::new(p.entity());
    let id = Identifier::parse("foodandfestivities:diet").unwrap();
    let Some(modifiers) = living.attribute_modifiers(h, MAX_HEALTH) else {
        return;
    };
    let expected = reward(profile, &id);
    if modifiers.iter().find(|m| m.id == id) == expected.as_ref() {
        return;
    }
    if let Some(modifier) = expected {
        living.replace_attribute_modifier(h, MAX_HEALTH, modifier, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(h, MAX_HEALTH, &id);
    }
}

/// Writes a meal down. Returns how much of its saturation counts, in percent.
fn note(h: &mut dyn ServerHost, p: PlayerRef, id: &str, rules: Option<Rules>) -> Option<u8> {
    let uuid = p.uuid();
    let mut profile = JOURNAL.get_existing(h, uuid).ok()?.unwrap_or_default();
    profile.rules = rules.unwrap_or(profile.rules);
    let percent = profile.percent(id);
    let hearts = profile.diet.hearts();
    profile.record(id);
    JOURNAL.set(h, uuid, profile.clone()).ok()?;
    if profile.diet.hearts() != hearts {
        apply_rewards(h, p, &profile);
    }
    tasted(h, p, id, profile.diet.tasted.len());
    Some(percent)
}

/// Feeds a player who eats from a block. The journal keeps the rules of the server since the player joined.
pub fn bite(h: &mut dyn ServerHost, p: PlayerRef, id: &str, hunger: i32, saturation: f32) {
    let percent = note(h, p, id, None).unwrap_or(100);
    // The game doubles the hunger and multiplies it by this.
    let modifier = saturation * f32::from(percent) / 100. / (2 * hunger) as f32;
    p.feed(h, hunger, modifier);
}

/// `id` is food number `count` in the journal.
fn tasted(h: &mut dyn ServerHost, p: PlayerRef, id: &str, count: usize) {
    step(h, p, "foodandfestivities:polar", id);
    for goal in ["foodandfestivities:heart", "foodandfestivities:everything"] {
        step(h, p, goal, &count.to_string());
    }
}

/// Players who kept a journal before these achievements existed get them from it.
pub fn welcome(h: &mut dyn ServerHost, uuid: u128) {
    let Some(p) = h.player(uuid) else { return };
    if let Ok(Some(profile)) = JOURNAL.get_existing(h, uuid) {
        for (i, id) in profile.diet.tasted.iter().enumerate() {
            tasted(h, p, id, i + 1);
        }
    }
}

impl Server {
    pub fn start(&self, h: &dyn ServerHost) {
        *self.rules.lock().unwrap() = Rules::load(h);
        self.before.lock().unwrap().clear();
    }

    pub fn leave(&self, uuid: u128) {
        self.before.lock().unwrap().remove(&uuid);
    }

    pub fn restore(&self, h: &mut dyn ServerHost, uuid: u128) {
        self.leave(uuid);
        let Some(p) = h.player(uuid) else { return };
        self.reconcile(h, p);
    }

    pub fn check_rewards(&self, h: &mut dyn ServerHost, level: LevelRef) {
        // The local respawn path can rebuild the attribute map after the
        // respawn event. Recheck a fresh body, then twice a second. Unlike
        // player tick events this also covers the integrated world's owner.
        for p in level.online_players(h).unwrap_or_default() {
            let entity = p.entity();
            if let Some(age) = entity.tick_count(h)
                && (age <= 2 || age % 10 == 0)
                && entity.is_alive(h) == Some(true)
            {
                self.reconcile(h, p);
            }
        }
    }

    fn reconcile(&self, h: &mut dyn ServerHost, p: PlayerRef) {
        let uuid = p.uuid();
        let Ok(previous) = JOURNAL.get_existing(h, uuid) else {
            return;
        };
        let rules = *self.rules.lock().unwrap();
        let needs_write = previous.as_ref().is_none_or(|old| old.rules != rules);
        let mut profile = previous.unwrap_or_default();
        profile.rules = rules;
        if needs_write && JOURNAL.set(h, uuid, profile.clone()).is_err() {
            return;
        }
        apply_rewards(h, p, &profile);
    }

    pub fn before(&self, h: &dyn ServerHost, stack: &ItemStack) {
        if let Some(p) = h.players().acting_player()
            && let Some(food) = p.food(h)
        {
            self.before
                .lock()
                .unwrap()
                .insert(p.uuid(), (stack.item(), food.saturation));
        }
    }

    pub fn eat(&self, h: &mut dyn ServerHost, stack: &ItemStack) {
        let Some(p) = h.players().acting_player() else {
            return;
        };
        let uuid = p.uuid();
        let snapshot = self.before.lock().unwrap().remove(&uuid);
        let id = crate::kitchen::drunk_as(h, stack);
        let Some(meal) = food(h, stack, &id) else {
            return;
        };
        let rules = *self.rules.lock().unwrap();
        let Some(percent) = note(h, p, &id, Some(rules)) else {
            return;
        };
        if percent != 100
            && meal.saturation > 0.
            && let Some((key, before)) = snapshot
            && key == stack.item()
            && let Some(after) = p.food(h)
            && after.saturation > before
        {
            p.set_saturation(
                h,
                saturation_after(before, after.saturation, after.level, percent),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_config_overrides_both_rules_independently() {
        assert_eq!(Rules::parse(EXAMPLE), Some(Rules::default()));
        assert_eq!(
            Rules::parse("appetite = false # co-op\n"),
            Some(Rules {
                appetite: false,
                rewards: true
            })
        );
        assert_eq!(
            Rules::parse("rewards=false"),
            Some(Rules {
                appetite: true,
                rewards: false
            })
        );
        assert_eq!(Rules::parse("rewards=999"), None);
        assert_eq!(Rules::parse("unknown=false"), None);
    }

    #[test]
    fn respawn_rebuilds_the_same_reward_from_the_saved_journal() {
        let id = Identifier::parse("foodandfestivities:diet").unwrap();
        let mut profile = Profile::default();
        assert_eq!(reward(&profile, &id), None);
        for n in 0..5 {
            profile.record(&format!("test:meal_{n}"));
        }
        let expected = AttributeModifier::new(id.clone(), 2.0, AttributeOperation::AddValue);
        let mut restored = Profile::read(&profile.save()).unwrap();
        assert_eq!(reward(&restored, &id), Some(expected.clone()));
        restored.record("test:meal_0");
        assert_eq!(reward(&restored, &id), Some(expected));
        restored.rules.rewards = false;
        assert_eq!(reward(&restored, &id), None);
    }

    #[test]
    fn disabled_appetite_does_not_clear_history() {
        let mut profile = Profile::default();
        profile.record("minecraft:apple");
        profile.rules.appetite = false;
        assert_eq!(profile.percent("minecraft:apple"), 100);
        let mut read = Profile::read(&profile.save()).unwrap();
        assert_eq!(read, profile);
        read.rules.appetite = true;
        assert_eq!(read.percent("minecraft:apple"), 90);
        assert!(Profile::read(&Compound::new()).is_err());
    }

    #[test]
    fn saturation_never_uses_reserves_or_exceeds_vanilla_limit() {
        assert_eq!(saturation_after(2., 12., 16, 75), 9.5);
        assert_eq!(saturation_after(2., 12., 16, 105), 12.5);
        assert_eq!(saturation_after(19., 20., 20, 105), 20.);
        assert_eq!(saturation_after(5., 5., 12, 60), 5.);
        assert!((saturation_after(19., 20., 20, 60) - 19.6).abs() < 0.0001);
    }

    #[test]
    fn only_food_and_sulfur_tea_count_as_meals() {
        let use_data = Some(Tag::Compound(Compound::from([(
            "animation".into(),
            Tag::String("drink".into()),
        )])));
        assert!(classify("minecraft:potion", None, use_data.clone()).is_none());
        // A pizza is food, though only the one on the table.
        let piece = Some(Tag::Compound(Compound::from([("nutrition".into(), Tag::Int(5))])));
        assert_eq!(classify(PIZZA, piece.clone(), None).map(|meal| (meal.hunger, meal.drink)), Some((5, false)));
        assert!(classify("minecraft:stone", piece, None).is_none());
        assert!(
            classify("foodandfestivities:sulfur_tea", None, use_data.clone())
                .unwrap()
                .drink
        );
        let component = Some(Tag::Compound(Compound::from([
            ("nutrition".into(), Tag::Int(5)),
            ("saturation".into(), Tag::Double(3.2f64.to_bits())),
        ])));
        assert!(
            classify(
                "foodandfestivities:everlasting_candy",
                component.clone(),
                use_data
            )
            .is_none()
        );
        assert!(classify("mod:raw", component.clone(), None).is_none());
        let eat = Some(Tag::Compound(Compound::new()));
        assert_eq!(
            classify("angler:rainbow_trout", component, eat),
            Some(Food {
                hunger: 5,
                saturation: 3.2,
                drink: false
            })
        );
    }
}
