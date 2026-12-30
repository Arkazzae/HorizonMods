//! Server-side inventory controls. Clicks and commands run with the player
//! swapped out of the guest menu table. Resolve live slots on the level tick.
use crate::*;
use panel::Panel;
use store::STALE;

const WORN: &str = "trailbound:worn_pack";
const BUSY: Bad = Bad(
    "Use an empty cursor in your inventory, a chest, barrel or backpack.",
    "Opróżnij kursor i otwórz ekwipunek, skrzynię, beczkę lub plecak.",
);
const REFUSED: Bad = Bad(
    "Storage changed or refused the operation. Nothing moved.",
    "Zawartość zmieniła się lub pojemnik odrzucił operację. Nic nie przeniesiono.",
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Area {
    Main,
    Container,
    Pack,
    Shulker,
}
impl Area {
    fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Main => l.t("Inventory", "Ekwipunek"),
            Self::Container => l.t("Open storage", "Pojemnik"),
            Self::Pack => l.t("Worn pack", "Założony plecak"),
            Self::Shulker => l.t("Held box", "Shulker w dłoni"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Panel,
    Sort(Area),
    Route(Area, Area),
    Move(Area, Area, bool),
}

struct Dialog {
    token: u64,
    until: Instant,
    menu: MenuRef,
    extra: Option<(Area, ItemPlace, ItemResource)>,
    buttons: Vec<Action>,
}

enum Request {
    Command(Action),
    Shortcut(i32, i32, Action),
    Button(Dialog, Action),
}

#[derive(Default)]
pub struct State {
    requests: HashMap<u128, Request>,
    dialogs: HashMap<u128, Dialog>,
    pub hinted: HashSet<u128>,
}

impl State {
    pub fn close(&mut self, id: u128) {
        self.requests.remove(&id);
        self.dialogs.remove(&id);
    }

    pub fn request(&mut self, id: u128, verb: &str, args: &[&str]) -> Result {
        let request = match (verb, args) {
            ("sort", []) => Request::Command(Action::Sort(Area::Main)),
            ("storage", []) => Request::Command(Action::Panel),
            ("storage", [token, index]) => {
                let token = token.parse::<u64>().map_err(|_| INVALID)?;
                let index = index.parse::<usize>().map_err(|_| INVALID)?;
                let dialog = self.dialogs.get(&id).ok_or(STALE)?;
                if dialog.token != token || dialog.until <= Instant::now() {
                    return Err(STALE);
                }
                let action = *dialog.buttons.get(index).ok_or(INVALID)?;
                Request::Button(self.dialogs.remove(&id).ok_or(STALE)?, action)
            }
            _ => return Err(INVALID),
        };
        self.requests.insert(id, request);
        Ok(())
    }
}

// The server receives an empty outside click as THROW and the hotbar keys
// as SWAP. Only a swap with the very same slot is a shortcut. Ordinary
// clicks, including drops from the cursor, keep their vanilla behaviour.
fn shortcut(window: i32, slot: i32, button: i32, mode: i32) -> Option<Action> {
    match (mode, slot, button) {
        (4, -999, 1) => Some(Action::Panel),
        (2, 36, 0) if window == 0 => Some(Action::Sort(Area::Main)),
        (2, 36..=82, 0 | 1) if window > 0 && (slot - button) % 9 == 0 => {
            Some(Action::Sort(if button == 0 {
                Area::Main
            } else {
                Area::Container
            }))
        }
        _ => None,
    }
}

fn matches_hotbar(action: Action, backing: Option<MenuSlotBacking>) -> bool {
    matches!(
        (action, backing),
        (Action::Sort(Area::Main), Some(MenuSlotBacking::Player(0)))
            | (
                Action::Sort(Area::Container),
                Some(MenuSlotBacking::Player(1))
            )
    )
}

fn main_slot(backing: MenuSlotBacking) -> bool {
    matches!(backing, MenuSlotBacking::Player(9..=35))
}

impl Essentials {
    pub fn storage_click(&self, id: u128, window: i32, slot: i32, button: i32, mode: i32) {
        if let Some(action) = shortcut(window, slot, button, mode)
            && let Ok(mut lock) = self.session.try_lock()
            && let Some(s) = lock.as_mut()
        {
            s.storage
                .requests
                .entry(id)
                .or_insert(Request::Shortcut(window, slot, action));
        }
    }
}

struct View {
    menu: MenuRef,
    main: Vec<ItemPlace>,
    container: Vec<ItemPlace>,
    extra: Option<(Area, ItemPlace, ItemResource)>,
    portable: Vec<ItemPlace>,
}

fn ordinary_storage(backing: MenuSlotBacking) -> bool {
    matches!(
        backing,
        MenuSlotBacking::BlockEntity { .. }
            | MenuSlotBacking::Ender(_)
            | MenuSlotBacking::Place(MenuSlotPlace::ModItem {
                provider: WORN | "trailbound:held_pack" | "trailbound:placed_pack",
                ..
            })
    )
}

fn extra(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    open_worn: bool,
) -> Option<(Area, ItemPlace, ItemResource)> {
    if !open_worn && h.is_loaded("trailbound") {
        let at = ItemPlace::Mod {
            provider: WORN,
            key: p.entity().id().into(),
        };
        if let Some(stack) = at.stack(h)
            && stack.item().id(h).starts_with("trailbound:")
            && stack.count() == 1
            && at.capability(h, &ITEM_ITEMS).is_some()
        {
            return Some((Area::Pack, at, ItemResource::of(&stack)));
        }
    }
    // A held vanilla box provides a second storage even without Trailbound.
    // Use the physical hotbar slot so creative hand semantics cannot apply.
    let at = ItemPlace::PlayerSlot {
        player: p.uuid(),
        slot: p.selected_slot(h)? as i32,
    };
    let stack = at.stack(h)?;
    let id = stack.item().id(h);
    (stack.count() == 1 && id.starts_with("minecraft:") && id.ends_with("shulker_box"))
        .then(|| (Area::Shulker, at, ItemResource::of(&stack)))
}

impl View {
    fn read(h: &mut dyn ServerHost, p: PlayerRef, menu: MenuRef) -> Result<Self> {
        if !matches!(menu.carried(h), Some(None)) {
            return Err(BUSY);
        }
        let count = menu.slot_count(h).ok_or(BUSY)?;
        let size = match menu.kind(h).ok_or(BUSY)?.as_deref() {
            None if menu.container_id(h) == Some(0) => 0,
            Some(
                "minecraft:generic_9x1"
                | "minecraft:generic_9x2"
                | "minecraft:generic_9x3"
                | "minecraft:generic_9x4"
                | "minecraft:generic_9x5"
                | "minecraft:generic_9x6"
                | "minecraft:shulker_box",
            ) if (45..=90).contains(&count) => count - 36,
            _ => return Err(BUSY),
        };
        let mut main = Vec::new();
        let mut container = Vec::new();
        let mut open_worn = false;
        for slot in 0..count {
            let backing = menu.slot_backing(h, slot).ok_or(BUSY)?;
            let place = ItemPlace::MenuSlot { menu, slot };
            if slot < size {
                if !ordinary_storage(backing) {
                    return Err(BUSY);
                }
                open_worn |= matches!(
                    backing,
                    MenuSlotBacking::Place(MenuSlotPlace::ModItem { provider: WORN, .. })
                );
                container.push(place);
            } else if main_slot(backing) {
                main.push(place);
            }
        }
        if main.len() != 27 {
            return Err(BUSY);
        }
        let extra = extra(h, p, open_worn);
        let mut portable = vec![];
        if let Some((_, parent, _)) = &extra {
            let slots = parent.capability(h, &ITEM_ITEMS).ok_or(BUSY)?.size(h);
            if !(1..=54).contains(&slots) {
                return Err(BUSY);
            }
            portable = (0..slots)
                .map(|slot| {
                    ItemPlace::Strict(Box::new(ItemPlace::Nested {
                        parent: Box::new(parent.clone()),
                        slot,
                    }))
                })
                .collect();
        }
        Ok(Self {
            menu,
            main,
            container,
            extra,
            portable,
        })
    }

    fn places(&self, area: Area) -> Result<&[ItemPlace]> {
        match area {
            Area::Main => Ok(&self.main),
            Area::Container if !self.container.is_empty() => Ok(&self.container),
            _ if self
                .extra
                .as_ref()
                .is_some_and(|(kind, _, _)| *kind == area) =>
            {
                Ok(&self.portable)
            }
            _ => Err(STALE),
        }
    }

    fn areas(&self) -> impl Iterator<Item = Area> {
        [Area::Main, Area::Container, Area::Pack, Area::Shulker]
            .into_iter()
            .filter(|&area| self.places(area).is_ok())
    }
}

fn buttons(areas: &[Area], route: Option<(Area, Area)>, l: Lang) -> Vec<(String, Action)> {
    if let Some((from, to)) = route {
        return vec![
            (
                l.t("Move all", "Przenieś wszystko").into(),
                Action::Move(from, to, false),
            ),
            (
                l.t("Move matching", "Przenieś pasujące").into(),
                Action::Move(from, to, true),
            ),
            (l.t("Back", "Wstecz").into(), Action::Panel),
        ];
    }
    let mut list = Vec::new();
    for &area in areas {
        list.push((
            format!("{} · {}", l.t("Sort", "Sortuj"), area.label(l)),
            Action::Sort(area),
        ));
    }
    for &from in areas {
        for &to in areas {
            if from != to {
                list.push((
                    format!("{} → {}", from.label(l), to.label(l)),
                    Action::Route(from, to),
                ));
            }
        }
    }
    list
}

impl Session {
    fn storage_panel(
        &mut self,
        h: &mut dyn ServerHost,
        p: PlayerRef,
        view: View,
        route: Option<(Area, Area)>,
    ) -> Result {
        let id = p.uuid();
        let l = self.lang(id);
        let token = self.token();
        let mut panel = if let Some((from, to)) = route {
            Panel::new(&format!("{} → {}", from.label(l), to.label(l)),
                l.t("Matching items must have the same properties. Anything that does not fit stays at the source.",
                    "Pasujące przedmioty mają te same właściwości. Nadmiar zostanie w miejscu źródłowym."))
        } else {
            Panel::new(l.t("Storage", "Przedmioty"),
                l.t("Hover over hotbar slot 1 and press 1 to sort your inventory. Use 2 over slot 2 for open storage. The hotbar stays in place.",
                    "Najedź na pole 1 paska i naciśnij 1, by posortować ekwipunek. Użyj 2 nad polem 2 dla pojemnika. Pasek pozostaje bez zmian."))
        };
        let mut dialog = Dialog {
            token,
            until: Instant::now() + Duration::from_secs(60),
            menu: view.menu,
            extra: view.extra.clone(),
            buttons: vec![],
        };
        for (label, action) in buttons(&view.areas().collect::<Vec<_>>(), route, l) {
            panel.add(label, format!("storage {token} {}", dialog.buttons.len()));
            dialog.buttons.push(action);
        }
        if !p.show_dialog(h, &panel.dialog()) {
            return Err(BUSY);
        }
        self.storage.dialogs.insert(id, dialog);
        Ok(())
    }

    pub fn storage_tick(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        if self.tick.is_multiple_of(20) {
            self.storage.dialogs.retain(|_, d| d.until > Instant::now());
        }
        for (id, request) in std::mem::take(&mut self.storage.requests) {
            let Some(p) = h.player(id) else { continue };
            if p.entity().level(h) != Some(level) {
                self.storage.requests.insert(id, request);
                continue;
            }
            let l = self.lang(id);
            if let Err(why) = self.storage_action(h, p, request) {
                let _ = p.tell(h, Text::literal(l.error(why)));
            }
        }
    }

    fn storage_action(&mut self, h: &mut dyn ServerHost, p: PlayerRef, request: Request) -> Result {
        let id = p.uuid();
        let l = self.lang(id);
        let menu = p.container_menu(h).ok_or(BUSY)?;
        if let Request::Shortcut(window, slot, action) = &request {
            if menu.container_id(h) != Some(*window) {
                return Err(STALE);
            }
            if matches!(action, Action::Sort(_))
                && !matches_hotbar(*action, menu.slot_backing(h, *slot as usize))
            {
                return Ok(());
            }
        }
        if p.entity().is_alive(h) != Some(true)
            || p.is_spectator(h) != Some(false)
            || !self.cfg().allows(id, base(h, p), "storage")
        {
            return Err(DENIED);
        }
        let view = View::read(h, p, menu)?;
        let action = match request {
            Request::Command(action) | Request::Shortcut(_, _, action) => action,
            Request::Button(dialog, action) => {
                if dialog.menu != menu
                    || dialog.extra != view.extra
                    || dialog.until <= Instant::now()
                {
                    return Err(STALE);
                }
                action
            }
        };
        compat::available(h, id)?;
        compat::outside_encounter(h.dimension())?;
        let message = match action {
            Action::Panel => return self.storage_panel(h, p, view, None),
            Action::Route(from, to) => return self.storage_panel(h, p, view, Some((from, to))),
            Action::Sort(area) => {
                sort(h, view.places(area)?)?;
                format!("{} · {}", area.label(l), l.t("Sorted", "Posortowano"))
            }
            Action::Move(from, to, matching) => {
                let count = transfer(h, view.places(from)?, view.places(to)?, matching)?;
                format!(
                    "{} → {} · {} {count}",
                    from.label(l),
                    to.label(l),
                    l.t("Moved", "Przeniesiono")
                )
            }
        };
        let _ = p.action_bar(h, Text::literal(message));
        Ok(())
    }
}

// Use the backing handlers directly, including live double chest halves and
// Trailbound's pack filters. Their accepted counts include slot and item caps.
fn totals(h: &mut dyn ServerHost, slots: &[ItemPlace]) -> HashMap<ItemResource, u32> {
    let mut counts = HashMap::new();
    for stack in slots.iter().filter_map(|s| s.stack(h)) {
        *counts.entry(ItemResource::of(&stack)).or_default() += stack.count();
    }
    counts
}

fn sort(h: &mut dyn ServerHost, slots: &[ItemPlace]) -> Result {
    h.transaction(|h, tx| {
        let before = totals(h, slots);
        let mut groups: Vec<Vec<ItemStack>> = vec![];
        for slot in slots {
            let Some(stack) = slot.stack(h) else { continue };
            let resource = ItemResource::of(&stack);
            if slot.extract(h, tx, &resource, stack.count()) != stack.count() {
                return Err(REFUSED);
            }
            if let Some(group) = groups.iter_mut().find(|g| resource.matches(&g[0])) {
                group.push(stack);
            } else {
                groups.push(vec![stack]);
            }
        }
        groups.sort_by_cached_key(|g| g[0].item().id(h));
        let mut index = 0;
        for group in groups {
            // Each offer must itself be a valid stack when it crosses the
            // item-container API, even when the group spans many stacks.
            for stack in group {
                let resource = ItemResource::of(&stack);
                let mut left = stack.count();
                while left > 0 {
                    left -= slots
                        .get(index)
                        .ok_or(REFUSED)?
                        .insert(h, tx, &resource, left);
                    if left > 0 {
                        index += 1;
                    }
                }
            }
            index += 1;
        }
        if totals(h, slots) != before {
            return Err(REFUSED);
        }
        Ok(())
    })
}

fn transfer(
    h: &mut dyn ServerHost,
    from: &[ItemPlace],
    to: &[ItemPlace],
    matching: bool,
) -> Result<u32> {
    h.transaction(|h, tx| {
        let mut source = totals(h, from);
        let mut target = totals(h, to);
        let original: HashSet<_> = target.keys().cloned().collect();
        let mut dest: Vec<_> = to.iter().map(|slot| slot.resource(h)).collect();
        let mut moved = 0;
        for slot in from {
            let Some(stack) = slot.stack(h) else { continue };
            let resource = ItemResource::of(&stack);
            if matching && !original.contains(&resource) {
                continue;
            }
            let mut left = stack.count();
            for empty in [false, true] {
                for (place, held) in to.iter().zip(&mut dest) {
                    if left == 0 {
                        break;
                    }
                    if held.is_none() != empty || held.as_ref().is_some_and(|r| *r != resource) {
                        continue;
                    }
                    let n = place.insert(h, tx, &resource, left);
                    if n > 0 {
                        *held = Some(resource.clone());
                        left -= n;
                    }
                }
            }
            let n = stack.count() - left;
            if n == 0 {
                continue;
            }
            if slot.extract(h, tx, &resource, n) != n {
                return Err(REFUSED);
            }
            let remaining = source.get_mut(&resource).ok_or(REFUSED)?;
            *remaining = remaining.checked_sub(n).ok_or(REFUSED)?;
            *target.entry(resource).or_default() += n;
            moved += n;
        }
        source.retain(|_, count| *count > 0);
        if totals(h, from) != source || totals(h, to) != target {
            return Err(REFUSED);
        }
        Ok(moved)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{prelude::ItemsHost, testing::FakeHost};

    #[test]
    fn only_a_hotbar_self_swap_sorts_and_equipment_is_excluded() {
        assert_eq!(shortcut(0, -999, 1, 4), Some(Action::Panel));
        assert_eq!(shortcut(0, -999, 1, 0), None);
        assert_eq!(shortcut(0, 36, 0, 2), Some(Action::Sort(Area::Main)));
        assert_eq!(shortcut(0, 37, 1, 2), None);
        for size in [9, 18, 27, 54] {
            let inventory = shortcut(1, size + 27, 0, 2).unwrap();
            let container = shortcut(1, size + 28, 1, 2).unwrap();
            assert!(matches_hotbar(inventory, Some(MenuSlotBacking::Player(0))));
            assert!(matches_hotbar(container, Some(MenuSlotBacking::Player(1))));
            assert!(!matches_hotbar(
                inventory,
                Some(MenuSlotBacking::Player(27))
            ));
            assert!(!matches_hotbar(container, Some(MenuSlotBacking::Ender(1))));
        }
        let slots: Vec<_> = (0..=40)
            .filter(|&i| main_slot(MenuSlotBacking::Player(i)))
            .collect();
        assert_eq!(slots, (9..36).collect::<Vec<_>>());
    }

    fn fixture() -> (FakeHost, ItemResource, ItemResource) {
        let mut h = FakeHost::new();
        let ids = ["minecraft:stone", "minecraft:egg"].map(|s| Identifier::parse(s).unwrap());
        h.registries.resolve_items(ids.clone()).unwrap();
        h.registries
            .item_component("minecraft:egg", "minecraft:max_stack_size", Tag::Int(16));
        let [stone, egg] = ids.map(|id| ItemResource::of(&ItemStack::of(h.item_key(&id).unwrap())));
        (h, stone, egg)
    }

    fn chest(h: &mut FakeHost, x: i32, slots: Vec<Option<ItemStack>>) -> Vec<ItemPlace> {
        let pos = [x, 64, 0];
        let count = slots.len();
        h.level
            .block_entity(pos)
            .with_items(count)
            .items
            .as_mut()
            .unwrap()
            .slots = slots;
        (0..count)
            .map(|slot| {
                ItemPlace::Strict(Box::new(ItemPlace::BlockEntity {
                    level: h.level.level(),
                    pos,
                    side: None,
                    slot,
                }))
            })
            .collect()
    }

    #[test]
    fn double_chest_sort_merges_across_halves_and_preserves_distinct_components() {
        let (mut h, stone, egg) = fixture();
        let mut named = stone.to_stack(3).unwrap();
        named
            .apply_components(&Compound::from([(
                "minecraft:custom_name".into(),
                Tag::String("A".into()),
            )]))
            .unwrap();
        let mut worn = stone.to_stack(1).unwrap();
        worn.set_damage(12);
        let mut left = vec![None; 27];
        left[0] = stone.to_stack(50);
        left[10] = Some(named.clone());
        left[21] = egg.to_stack(8);
        let mut right = vec![None; 27];
        right[1] = egg.to_stack(12);
        right[3] = Some(worn.clone());
        right[26] = stone.to_stack(35);
        let mut all = chest(&mut h, 0, left);
        all.extend(chest(&mut h, 1, right));
        let before = totals(&mut h, &all);
        sort(&mut h, &all).unwrap();
        assert_eq!(all[0].stack(&mut h), egg.to_stack(16));
        assert_eq!(all[1].stack(&mut h), egg.to_stack(4));
        assert_eq!(all[2].stack(&mut h), stone.to_stack(64));
        assert_eq!(all[3].stack(&mut h), stone.to_stack(21));
        assert_eq!(all[4].stack(&mut h), Some(named));
        assert_eq!(all[5].stack(&mut h), Some(worn));
        assert!(all[6..].iter().all(|at| at.stack(&mut h).is_none()));
        assert_eq!(totals(&mut h, &all), before);
    }

    #[test]
    fn matching_tops_up_then_fills_gaps_and_keeps_overflow_and_other_items() {
        let (mut h, stone, egg) = fixture();
        let mut changed = egg.to_stack(5).unwrap();
        changed.set_damage(2);
        let a = chest(
            &mut h,
            0,
            vec![
                stone.to_stack(20),
                Some(changed.clone()),
                egg.to_stack(10),
                egg.to_stack(13),
            ],
        );
        let b = chest(&mut h, 1, vec![None, egg.to_stack(14)]);
        assert_eq!(transfer(&mut h, &a, &b, true), Ok(18));
        assert_eq!(a[0].stack(&mut h), stone.to_stack(20));
        assert_eq!(a[1].stack(&mut h), Some(changed));
        assert_eq!(a[2].stack(&mut h), None);
        assert_eq!(a[3].stack(&mut h), egg.to_stack(5));
        assert_eq!(b[0].stack(&mut h), egg.to_stack(16));
        assert_eq!(b[1].stack(&mut h), egg.to_stack(16));
        assert_eq!(transfer(&mut h, &a, &b, false), Ok(0));
    }

    #[test]
    fn two_players_act_on_live_shared_contents_in_server_order() {
        let (mut h, stone, egg) = fixture();
        let a = chest(&mut h, 1, vec![stone.to_stack(18), egg.to_stack(6)]);
        let b = chest(&mut h, 2, vec![None, None]);
        let shared = chest(&mut h, 0, vec![stone.to_stack(60), None, None]);
        assert_eq!(transfer(&mut h, &a, &shared, false), Ok(24));
        sort(&mut h, &shared).unwrap();
        assert_eq!(transfer(&mut h, &shared, &b, false), Ok(70));
        assert_eq!(transfer(&mut h, &shared, &a, false), Ok(14));
        assert!(totals(&mut h, &shared).is_empty());
        assert_eq!(totals(&mut h, &a)[&stone], 14);
        assert_eq!(totals(&mut h, &b)[&stone], 64);
        assert_eq!(totals(&mut h, &b)[&egg], 6);
    }

    #[test]
    fn failed_refill_aborts_before_losing_any_items() {
        let (mut h, stone, _) = fixture();
        let slots = chest(&mut h, 1, vec![stone.to_stack(4), stone.to_stack(8)]);
        h.level
            .block_entity([1, 64, 0])
            .items
            .as_mut()
            .unwrap()
            .limit = 3;
        assert_eq!(sort(&mut h, &slots), Err(REFUSED));
        assert_eq!(slots[0].stack(&mut h), stone.to_stack(4));
        assert_eq!(slots[1].stack(&mut h), stone.to_stack(8));
    }

    #[test]
    fn storage_actions_are_directional_and_never_target_the_same_area() {
        let areas = [Area::Main, Area::Container, Area::Pack];
        for l in [Lang(false), Lang(true)] {
            let entries = buttons(&areas, None, l);
            for &from in &areas {
                assert!(entries.iter().any(|(_, a)| *a == Action::Sort(from)));
                for &to in &areas {
                    assert_eq!(
                        entries.iter().any(|(_, a)| *a == Action::Route(from, to)),
                        from != to
                    );
                    if from != to {
                        let modes = buttons(&areas, Some((from, to)), l);
                        assert_eq!(modes[0].1, Action::Move(from, to, false));
                        assert_eq!(modes[1].1, Action::Move(from, to, true));
                    }
                }
            }
        }
        assert!(!ordinary_storage(MenuSlotBacking::Native(0)));
        assert!(!ordinary_storage(MenuSlotBacking::CraftResult));
        assert!(ordinary_storage(MenuSlotBacking::Place(
            MenuSlotPlace::ModItem {
                provider: WORN,
                key: 42,
                slot: 1
            }
        )));
    }
}
