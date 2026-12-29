//! Never infer an empty slot from the sparse inventory API. The full snapshot
//! call fails if even one item cannot be converted.
use crate::*;
use commands::{Edit, find};
use panel::Panel;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use store::{IO, STALE};

const SLOTS: usize = 41;
const INVALID_STACK: Bad = Bad(
    "Inventory contains an unsupported or missing item.",
    "Ekwipunek zawiera nieobsługiwany lub brakujący przedmiot.",
);
const BUSY: Bad = Bad(
    "Player must be online and alive, with containers closed and an empty cursor.",
    "Gracz musi być online, żywy, z zamkniętym kontenerem i pustym kursorem.",
);
const ABORT: Bad = Bad(
    "Restore aborted. Inventory unchanged.",
    "Przywracanie przerwane. Ekwipunek bez zmian.",
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
struct Item {
    id: String,
    count: u32,
    snbt: String,
}
type Slots = Vec<Option<Item>>;
#[derive(Serialize, Deserialize, PartialEq, Clone)]
struct CopyData {
    number: u64,
    time: u64,
    actor: String,
    label: String,
    slots: Slots,
}
#[derive(Serialize, Deserialize)]
struct Archive {
    version: u32,
    world: String,
    target: String,
    sequence: u64,
    copies: Vec<CopyData>,
    undo: Option<CopyData>,
}
impl Archive {
    fn path(db: &Store, id: u128) -> PathBuf {
        db.dir.join(format!("inventory/{id:032x}.json"))
    }
    fn load(db: &Store, id: u128) -> Result<Self> {
        let target = format!("{id:032x}");
        let path = Self::path(db, id);
        let world = db.world().to_owned();
        if !path.try_exists().map_err(|_| IO)? {
            return Ok(Self {
                version: 1,
                world,
                target,
                sequence: 0,
                copies: vec![],
                undo: None,
            });
        }
        let bytes = std::fs::read(path).map_err(|_| IO)?;
        let data: Self = ::serde_json::from_slice(&bytes).map_err(|_| IO)?;
        if data.version != 1
            || data.world != world
            || data.target != target
            || data
                .all()
                .any(|snap| snap.slots.len() != SLOTS || snap.number > data.sequence)
        {
            return Err(IO);
        }
        Ok(data)
    }
    fn all(&self) -> impl Iterator<Item = &CopyData> {
        self.undo.iter().chain(self.copies.iter().rev())
    }
    fn get(&self, number: u64) -> Result<&CopyData> {
        self.all().find(|s| s.number == number).ok_or(STALE)
    }
    fn append(
        &mut self,
        db: &Store,
        id: u128,
        actor: String,
        label: String,
        slots: Slots,
        undo: bool,
    ) -> Result<u64> {
        self.sequence = self.sequence.checked_add(1).ok_or(IO)?;
        let number = self.sequence;
        let copy = CopyData {
            number,
            time: store::now(),
            actor,
            label,
            slots,
        };
        if undo {
            self.undo = Some(copy)
        } else {
            self.copies.push(copy);
            self.copies
                .drain(..self.copies.len().saturating_sub(db.settings().copies));
        }
        store::write(&Self::path(db, id), self)?;
        Ok(number)
    }
}

// The SDK omits missing or malformed children from contained_stacks.
// Refuse the entire copy if even one stored entry would disappear.
fn validate_contents(
    h: &dyn ServerHost,
    stack: &ItemStack,
    depth: u8,
    budget: &mut usize,
) -> Result {
    let Some(patch) = stack.components() else {
        return Ok(());
    };
    let mut count = 0;
    for key in ["minecraft:container", "minecraft:bundle_contents"] {
        match patch.as_nbt().get(&key.into()) {
            Some(Tag::List(entries)) if entries.len() <= 256 => count += entries.len(),
            None => {}
            _ => return Err(INVALID_STACK),
        }
    }
    if count == 0 {
        return Ok(());
    }
    if depth >= 64 || count > *budget {
        return Err(INVALID_STACK);
    }
    *budget -= count;
    let children = stack.contained_stacks(h);
    if children.len() != count {
        return Err(INVALID_STACK);
    }
    for child in children {
        validate_contents(h, &child, depth + 1, budget)?;
    }
    Ok(())
}

fn encode(h: &dyn ServerHost, stack: &ItemStack) -> Result<Item> {
    validate_contents(h, stack, 0, &mut 65536)?;
    let snbt = h.item_to_snbt(stack).ok_or(INVALID_STACK)?;
    let check = h.item_from_snbt(&snbt).ok_or(INVALID_STACK)?;
    if check.item() != stack.item()
        || check.count() != stack.count()
        || check.damage() != stack.damage()
        || !check.same_components(stack)
    {
        return Err(INVALID_STACK);
    }
    Ok(Item {
        id: stack.item().id(h).to_string(),
        count: stack.count(),
        snbt,
    })
}
fn decode(h: &dyn ServerHost, slots: &Slots) -> Result<Vec<Option<ItemStack>>> {
    if slots.len() != SLOTS {
        return Err(INVALID_STACK);
    }
    slots
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|saved| {
                    let stack = h.item_from_snbt(&saved.snbt).ok_or(INVALID_STACK)?;
                    if encode(h, &stack)? != *saved {
                        return Err(INVALID_STACK);
                    }
                    Ok(stack)
                })
                .transpose()
        })
        .collect()
}
fn capture(h: &mut dyn ServerHost, p: PlayerRef) -> Result<Slots> {
    compat::available(h, p.uuid())?;
    compat::outside_encounter(&p.dimension(h).ok_or(BUSY)?.to_string())?;
    let menu = p.container_menu(h).ok_or(BUSY)?;
    if p.entity().is_alive(h) != Some(true)
        || menu.container_id(h) != Some(0)
        || !matches!(menu.carried(h), Some(None))
    {
        return Err(BUSY);
    }
    let view = h
        .server_player_inventory(p.uuid(), PlayerInventoryKind::Player)
        .map_err(|_| INVALID_STACK)?;
    if !view.online || view.slots.len() != SLOTS {
        return Err(BUSY);
    }
    view.slots
        .iter()
        .map(|stack| stack.as_ref().map(|i| encode(h, i)).transpose())
        .collect()
}
// Worn stacks live outside vanilla slots. Recreating one in the player's
// main inventory could also duplicate every item inside a backpack.
fn protect_worn(worn: &[String], before: &Slots, after: &Slots) -> Result {
    for id in worn {
        let mut existing = before
            .iter()
            .flatten()
            .filter(|s| s.id == *id)
            .collect::<Vec<_>>();
        for proposed in after.iter().flatten().filter(|s| s.id == *id) {
            let i = existing
                .iter()
                .position(|old| *old == proposed)
                .ok_or(compat::WORN)?;
            existing.swap_remove(i);
        }
    }
    Ok(())
}

fn diff(current: &Slots, target: &Slots, l: Lang) -> String {
    let desc = |s: &Option<Item>| {
        s.as_ref()
            .map_or_else(|| "—".into(), |i| format!("{} ×{}", i.id, i.count))
    };
    let mut lines = vec![];
    for (i, (a, b)) in current.iter().zip(target).enumerate() {
        if a == b {
            continue;
        }
        let (old, new) = (desc(a), desc(b));
        let change = if old == new {
            l.t("components changed", "zmienione dane")
        } else {
            &new
        };
        lines.push(format!("#{i} · {old} → {change}"));
    }
    if lines.is_empty() {
        l.t("No changes.", "Brak zmian.").into()
    } else {
        lines.join("\n")
    }
}
// Use the same transaction wrapper in the failure-injection test and in-game.
fn replace<H: ServerHost + ?Sized, T>(
    h: &mut H,
    items: Vec<T>,
    mut write: impl FnMut(&mut H, u32, T) -> Result,
) -> Result {
    if items.len() != SLOTS {
        return Err(ABORT);
    }
    h.transaction(|h, _| {
        for (index, stack) in items.into_iter().enumerate() {
            write(h, index as u32, stack)?;
        }
        Ok(())
    })
}

pub struct Restore {
    pub target: u128,
    before: Slots,
    snapshot: CopyData,
}
enum Operation {
    Save(String),
    List,
    Preview(u64),
    Review(u64),
    Restore(Box<Restore>),
}
impl Operation {
    fn permission(&self) -> &'static str {
        match self {
            Self::Save(_) => "save",
            Self::List | Self::Preview(_) => "inspect",
            Self::Review(_) | Self::Restore(_) => "restore",
        }
    }
}
pub struct Job {
    issuer: Option<u128>,
    target: u128,
    operation: Operation,
}
impl Job {
    pub fn involves(&self, id: u128) -> bool {
        self.issuer == Some(id) || self.target == id
    }
}
fn tell(h: &mut dyn ServerHost, a: Actor, msg: impl AsRef<str>) {
    if let Some(p) = a.player {
        let _ = p.tell(h, Text::literal(msg.as_ref()));
    } else {
        commands::reply(h, msg);
    }
}
impl Session {
    pub fn inventory(&mut self, h: &mut dyn ServerHost, a: Actor, args: &[&str]) -> Result {
        let [verb, who, rest @ ..] = args else {
            return Err(INVALID);
        };
        let operation = match (*verb, rest) {
            ("save", []) => Operation::Save("manual".into()),
            ("save", [label]) => Operation::Save(name(label)?),
            ("list", []) => Operation::List,
            ("preview", [id]) => Operation::Preview(id.parse().map_err(|_| INVALID)?),
            ("restore", [id]) => Operation::Review(id.parse().map_err(|_| INVALID)?),
            _ => return Err(INVALID),
        };
        a.require(h, self.cfg(), operation.permission())?;
        let p = find(h, who)?;
        self.submit(h, a, p.uuid(), operation)
    }
    pub fn restore(&mut self, h: &mut dyn ServerHost, a: Actor, plan: Box<Restore>) -> Result {
        a.require(h, self.cfg(), "restore")?;
        self.submit(h, a, plan.target, Operation::Restore(plan))
    }
    fn submit(&mut self, h: &mut dyn ServerHost, a: Actor, target: u128, op: Operation) -> Result {
        if a.id() == Some(target)
            || (a.player.is_some()
                && h.player(target)
                    .and_then(|p| p.dimension(h))
                    .is_some_and(|d| d.to_string() != h.dimension()))
        {
            // During a command the submitter is swapped into the game. Wait
            // until the host can read their real container and cursor again.
            if self.jobs.iter().any(|j| j.issuer == a.id()) {
                return Err(BUSY);
            }
            self.jobs.push(Job {
                issuer: a.id(),
                target,
                operation: op,
            });
            return Ok(());
        }
        self.execute_inventory(h, a, target, op)
    }
    fn execute_inventory(
        &mut self,
        h: &mut dyn ServerHost,
        a: Actor,
        id: u128,
        op: Operation,
    ) -> Result {
        let permission = op.permission();
        a.require(h, self.cfg(), permission)?;
        let actor = a.label(h);
        let result = self.do_inventory(h, a, id, op);
        if let Err(why) = result {
            let _ = self
                .store
                .audit(actor, format!("{permission} {id:032x} · {}", why.0));
        }
        result
    }
    fn do_inventory(
        &mut self,
        h: &mut dyn ServerHost,
        a: Actor,
        id: u128,
        op: Operation,
    ) -> Result {
        let p = h.player(id).ok_or(MISSING)?;
        let name = p.name(h).ok_or(MISSING)?;
        let l = a.lang;
        let actor = a.label(h);
        let mut archive = Archive::load(&self.store, id)?;
        match op {
            Operation::Save(label) => {
                let slots = capture(h, p)?;
                let n = archive.append(&self.store, id, actor.clone(), label, slots, false)?;
                self.store
                    .audit(actor, format!("save {name} {id:032x} #{n}"))?;
                tell(h, a, format!("{} {name} #{n}", l.t("Saved", "Zapisano")));
            }
            Operation::List => {
                let mut panel = Panel::new(
                    &name,
                    l.t("Select a copy to compare.", "Wybierz kopię do porównania."),
                );
                for copy in archive.all() {
                    panel.add(
                        format!("#{} · {} · {}", copy.number, copy.label, copy.time),
                        format!("inv preview {name} {}", copy.number),
                    );
                }
                if archive.all().next().is_none() {
                    panel.body = l.t("No copies yet.", "Brak kopii.").into();
                }
                panel.show(h, a)?;
            }
            Operation::Preview(n) | Operation::Review(n) => {
                a.require(h, self.cfg(), "inspect")?;
                let copy = archive.get(n)?;
                decode(h, &copy.slots)?;
                let before = capture(h, p)?;
                let worn = compat::worn(h, id)?;
                let safeguard = self
                    .recovery
                    .check(h, id)
                    .and_then(|_| protect_worn(&worn, &before, &copy.slots));
                let mut info = format!(
                    "{name} #{n} · {} · {} · {}\n{}",
                    copy.label,
                    copy.time,
                    copy.actor,
                    diff(&before, &copy.slots, l)
                );
                if !worn.is_empty() {
                    info.push_str(&format!(
                        "\n{} {}",
                        l.t(
                            "Equipped items stay in place ·",
                            "Założone przedmioty pozostaną na miejscu ·"
                        ),
                        worn.join(", ")
                    ));
                }
                if let Err(why) = safeguard {
                    info.push_str(&format!("\n{}", l.error(why)));
                }
                if matches!(op, Operation::Review(_)) {
                    safeguard?;
                    let warn=l.t("Replaces all 41 slots. Check graves and storage for duplicates first.","Zastąpi 41 slotów. Sprawdź najpierw, czy przedmioty nie są w grobie lub skrzyniach.");
                    let plan = Restore {
                        target: id,
                        snapshot: copy.clone(),
                        before,
                    };
                    return self.preview(
                        h,
                        a,
                        &format!("{warn}\n{info}"),
                        Edit::Restore(Box::new(plan)),
                    );
                }
                let mut panel = Panel::new(&name, info);
                if safeguard.is_ok() && a.allows(h, self.cfg(), "restore") {
                    panel.add(
                        l.t("Review restore", "Sprawdź przywracanie"),
                        format!("inv restore {name} {n}"),
                    );
                }
                panel.add(
                    l.t("All copies", "Wszystkie kopie"),
                    format!("inv list {name}"),
                );
                panel.show(h, a)?;
            }
            Operation::Restore(plan) => {
                a.require(h, self.cfg(), "inspect")?;
                let n = plan.snapshot.number;
                if archive.get(n)? != &plan.snapshot || capture(h, p)? != plan.before {
                    return Err(STALE);
                }
                self.recovery.check(h, id)?;
                protect_worn(&compat::worn(h, id)?, &plan.before, &plan.snapshot.slots)?;
                let items = decode(h, &plan.snapshot.slots)?;
                let backup = archive.append(
                    &self.store,
                    id,
                    actor.clone(),
                    "undo".into(),
                    plan.before,
                    true,
                )?;
                let summary = format!("restore {name} {id:032x} #{n} · undo #{backup}");
                self.store
                    .audit(actor.clone(), format!("begin {summary}"))?;
                replace(h, items, |h, index, item| {
                    p.set_inventory_slot(h, index, item).map_err(|_| ABORT)
                })?;
                if self.store.audit(actor, format!("ok {summary}")).is_err() {
                    eprintln!("[Essentials] Restore succeeded, audit write failed for {summary}");
                }
                tell(
                    h,
                    a,
                    format!(
                        "{} {name} #{n} · {} #{backup}",
                        l.t("Restored", "Przywrócono"),
                        l.t("Undo", "Cofnij")
                    ),
                );
            }
        }
        Ok(())
    }
    pub fn schedule_backups(&mut self, h: &dyn ServerHost) {
        let interval = self.cfg().interval;
        if interval == 0 {
            self.automatic.clear();
            return;
        }
        if self.tick.is_multiple_of(u64::from(interval) * 1200) {
            self.automatic = h
                .players()
                .server_players()
                .iter()
                .map(|p| p.uuid())
                .collect();
        }
    }
    pub fn inventory_tick(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        for job in std::mem::take(&mut self.jobs) {
            if h.player(job.target)
                .is_some_and(|p| p.entity().level(h) != Some(level))
            {
                self.jobs.push(job);
                continue;
            }
            let Some(actor) = job.issuer.and_then(|id| h.player(id)) else {
                continue;
            };
            let a = Actor {
                player: Some(actor),
                lang: self.lang(actor.uuid()),
            };
            if let Err(e) = self.execute_inventory(h, a, job.target, job.operation) {
                tell(h, a, a.lang.error(e));
            }
        }
        // Spread disk writes across ticks and skip busy or unchanged inventories.
        if let Some(index) = self.automatic.iter().position(|id| {
            h.player(*id)
                .is_some_and(|p| p.entity().level(h) == Some(level))
        }) && let id = self.automatic.swap_remove(index)
            && let Some(p) = h.player(id)
        {
            let mut save = || -> Result {
                let slots = capture(h, p)?;
                let mut archive = Archive::load(&self.store, id)?;
                if archive.copies.last().is_some_and(|s| s.slots == slots) {
                    return Ok(());
                }
                let n = archive.append(
                    &self.store,
                    id,
                    "server".into(),
                    "auto".into(),
                    slots,
                    false,
                )?;
                self.store
                    .audit("server".into(), format!("save {id:032x} #{n}"))
            };
            if let Err(e) = save()
                && matches!(e, IO | INVALID_STACK)
            {
                eprintln!("[Essentials] Snapshot {id:032x}: {}", e.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{prelude::ItemsHost, testing::FakeHost};
    #[test]
    fn rejects_a_missing_item_inside_a_backpack() {
        let mut h = FakeHost::new();
        let pack = Identifier::parse("trailbound:caver_backpack").unwrap();
        let food = Identifier::parse("foodandfestivities:borscht").unwrap();
        h.registries.resolve_items([pack.clone(), food]).unwrap();
        let filled = |id: &str| {
            let mut item = ItemStack::of(h.item_key(&pack).unwrap());
            let inside = Tag::compound([("id", Tag::String(id.into())), ("count", Tag::Int(1))]);
            let entry = Tag::compound([("slot", Tag::Int(0)), ("item", inside)]);
            item.apply_components(&Compound::from([(
                "minecraft:container".into(),
                Tag::List(vec![entry]),
            )]))
            .unwrap();
            item
        };
        assert_eq!(
            validate_contents(&h, &filled("foodandfestivities:borscht"), 0, &mut 100),
            Ok(())
        );
        assert_eq!(
            validate_contents(&h, &filled("missing:food"), 0, &mut 100),
            Err(INVALID_STACK)
        );
    }
    #[test]
    fn late_slot_failure_rolls_back_earlier_writes() {
        let mut h = FakeHost::new();
        let item = Identifier::parse("minecraft:stone").unwrap();
        h.registries.resolve_items([item.clone()]).unwrap();
        let stone = ItemStack::of(h.item_key(&item).unwrap());
        let p = h.players.join(8, 21, h.level.level());
        p.slots.insert(0, stone.clone());
        let result = replace(&mut h, vec![(); SLOTS], |h, i, _| {
            if i == 40 {
                return Err(ABORT);
            }
            h.players.get_mut(8).unwrap().slots.remove(&(i as i32));
            Ok(())
        });
        assert_eq!(result, Err(ABORT));
        assert_eq!(h.players.get(8).unwrap().slots.get(&0), Some(&stone));
    }
    #[test]
    fn recovery_copy_survives_retention_and_does_not_cross_worlds() {
        let root = std::env::temp_dir().join(format!(
            "essentials-inv-{}-{}",
            std::process::id(),
            store::now()
        ));
        let mut db = Store::open(root.join("a")).unwrap();
        let settings = Settings {
            copies: 1,
            ..Default::default()
        };
        db.apply(0, settings, "owner".into(), "limit".into())
            .unwrap();
        let mut history = Archive::load(&db, 7).unwrap();
        let mut slots = vec![None; SLOTS];
        slots[40] = Some(Item {
            id: "minecraft:shield".into(),
            count: 1,
            snbt: "{id:'minecraft:shield',components:{'minecraft:damage':4}}".into(),
        });
        let first = history
            .append(&db, 7, "host".into(), "first".into(), slots.clone(), false)
            .unwrap();
        let undo = history
            .append(&db, 7, "host".into(), "undo".into(), slots.clone(), true)
            .unwrap();
        history
            .append(
                &db,
                7,
                "server".into(),
                "auto".into(),
                vec![None; SLOTS],
                false,
            )
            .unwrap();
        let db = Store::open(root.join("a")).unwrap();
        let history = Archive::load(&db, 7).unwrap();
        assert!(history.get(first).is_err());
        assert_eq!(history.get(undo).unwrap().slots, slots);
        let b = Store::open(root.join("b")).unwrap();
        std::fs::create_dir_all(b.dir.join("inventory")).unwrap();
        std::fs::copy(Archive::path(&db, 7), Archive::path(&b, 7)).unwrap();
        assert!(Archive::load(&b, 7).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn preview_shows_cleared_slots_and_component_only_changes() {
        let mut before = vec![None; SLOTS];
        before[4] = Some(Item {
            id: "minecraft:bow".into(),
            count: 1,
            snbt: "old".into(),
        });
        before[36] = before[4].clone();
        let mut after = before.clone();
        after[4].as_mut().unwrap().snbt = "new".into();
        after[36] = None;
        let msg = diff(&before, &after, Lang(false));
        assert!(msg.contains("#4 · minecraft:bow ×1 → components changed"));
        assert!(msg.contains("#36 · minecraft:bow ×1 → —"));
    }
}

#[cfg(test)]
mod equipment_tests {
    use super::*;
    #[test]
    fn a_worn_pack_cannot_be_recreated_but_an_existing_spare_can_move() {
        let pack = Item {
            id: "trailbound:caver_backpack".into(),
            count: 1,
            snbt: "{components:{container:[{count:3}]}}".into(),
        };
        let worn = vec![pack.id.clone()];
        let empty = vec![None; SLOTS];
        let mut slots = empty.clone();
        slots[6] = Some(pack);
        assert_eq!(protect_worn(&worn, &empty, &slots), Err(compat::WORN));
        let mut moved = slots.clone();
        moved.swap(6, 7);
        assert!(protect_worn(&worn, &slots, &moved).is_ok());
        moved[7].as_mut().unwrap().snbt = "different contents".into();
        assert_eq!(protect_worn(&worn, &slots, &moved), Err(compat::WORN));
    }
}
