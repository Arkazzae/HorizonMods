//! Using a book shows the reader's discoveries, even if somebody else crafted it.
use crate::{
    ID,
    diet::{HISTORY, MILESTONES},
    generated::RECIPES,
    meals::{self, Food, Profile},
};
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

const COLUMNS: usize = 6;
const PAGE: usize = COLUMNS * 4;
const TABS: [&str; 5] = ["all", "new", "kitchen", "drinks", "fish"];
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];
const INK: u32 = 0xff442a1d;
const MUTED: u32 = 0xff785234;
const LEAF: u32 = 0xff365339;
const RUST: u32 = 0xff973f2e;
const GOLD: u32 = 0xffffce54;
const PAPER: u32 = 0xffffedc4;

type Point = [f32; 2];
type Rect = [f32; 4];

fn tr(h: &dyn ClientHost, key: &str) -> String {
    h.translate(&format!("journal.{ID}.{key}"))
        .unwrap_or_else(|| key.to_string())
}

struct Entry {
    id: String,
    stack: ItemStack,
    name: String,
    food: Food,
}

// Build once on opening, from this world's registry. The book never turns
// installed items into a hard dependency or removes saved foreign entries.
fn catalog(h: &dyn ClientHost) -> Vec<Entry> {
    let mut list = Vec::new();
    for key in h.item_keys() {
        let stack = ItemStack::of(key);
        let id = key.id(h).to_string();
        if let Some(food) = meals::food(h, &stack, &id) {
            list.push(Entry {
                id,
                name: h.hover_name(&stack),
                stack,
                food,
            });
        }
    }
    list.sort_by(|a, b| {
        let rank = |e: &Entry| !e.id.starts_with("foodandfestivities:");
        rank(a).cmp(&rank(b)).then(a.name.cmp(&b.name))
    });
    list
}

fn fish(id: &str) -> bool {
    id.starts_with("angler:")
        || matches!(
            id,
            "foodandfestivities:carp_feast"
                | "foodandfestivities:baked_fish"
                | "foodandfestivities:burbot_soup"
                | "minecraft:cod"
                | "minecraft:salmon"
                | "minecraft:cooked_salmon"
                | "minecraft:cooked_cod"
                | "minecraft:pufferfish"
                | "minecraft:tropical_fish"
        )
}

// A manually browsable collection. Seasons can later suggest a tab without
// locking the player out of a recipe, even in a world without a calendar.
fn seasonal(id: &str, season: &str) -> bool {
    match season {
        "spring" => matches!(
            id,
            "foodandfestivities:pierogi"
                | "foodandfestivities:mint_candy_drop"
                | "foodandfestivities:strawberry"
                | "foodandfestivities:strawberry_rice"
                | "minecraft:carrot"
                | "minecraft:rabbit_stew"
                | "minecraft:honey_bottle"
        ),
        "summer" => matches!(
            id,
            "foodandfestivities:pineapple"
                | "foodandfestivities:honeyberry_bun"
                | "foodandfestivities:honeyberry"
                | "foodandfestivities:cactus_juice"
                | "foodandfestivities:strawberry_shake"
                | "foodandfestivities:lemonade"
                | "foodandfestivities:tomato"
                | "minecraft:melon_slice"
                | "minecraft:sweet_berries"
        ),
        "autumn" => matches!(
            id,
            "foodandfestivities:syrup_pancakes"
                | "foodandfestivities:sunflower_seeds"
                | "foodandfestivities:baked_fish"
                | "foodandfestivities:corn"
                | "foodandfestivities:roasted_corn"
                | "foodandfestivities:cabbage"
                | "minecraft:pumpkin_pie"
                | "minecraft:apple"
                | "minecraft:mushroom_stew"
        ),
        "winter" => matches!(
            id,
            "foodandfestivities:hot_cocoa"
                | "foodandfestivities:burbot_soup"
                | "foodandfestivities:gingerbread_cookie"
                | "foodandfestivities:borscht"
                | "foodandfestivities:dried_fruit_compote"
                | "foodandfestivities:carp_feast"
                | "foodandfestivities:bigos"
                | "foodandfestivities:cabbage_rolls"
        ),
        _ => false,
    }
}

fn matches_tab(tab: &str, e: &Entry, profile: &Profile) -> bool {
    match tab {
        "all" => true,
        "new" => !profile.diet.tasted.contains(&e.id),
        "kitchen" => RECIPES.iter().any(|r| r.output == e.id),
        "drinks" => e.food.drink,
        "fish" => fish(&e.id),
        _ => seasonal(&e.id, tab),
    }
}

fn hint(h: &dyn ClientHost, id: &str) -> String {
    if let Some(r) = RECIPES.iter().find(|r| r.output == id) {
        return h
            .translate(&format!("block.{ID}.{}", r.station))
            .unwrap_or_default();
    }
    tr(
        h,
        match id {
            "foodandfestivities:dates" => "palm",
            "foodandfestivities:pineapple" => "jungle",
            "foodandfestivities:sunflower_seeds" => "sunflower",
            "foodandfestivities:tomato" => "savanna",
            "foodandfestivities:corn" => "plains",
            "foodandfestivities:cabbage" => "taiga",
            "foodandfestivities:strawberry" => "forest",
            "foodandfestivities:lemon" => "acacia",
            id if fish(id) => "fishing",
            "minecraft:apple" => "oak",
            "minecraft:carrot" | "minecraft:potato" | "minecraft:beetroot" => "village",
            _ => "recipes",
        },
    )
}

#[derive(Default)]
struct Client {
    profile: Option<Profile>,
    toast: u8,
    entries: Vec<Entry>,
    tab: usize,
    page: usize,
    origin: Point,
}

impl Client {
    fn next_tab(&mut self, step: i32) {
        self.tab =
            (self.tab as i32 + step).rem_euclid((TABS.len() + SEASONS.len()) as i32) as usize;
        self.page = 0;
    }
    fn tab_name(&self) -> &'static str {
        TABS.iter()
            .chain(&SEASONS)
            .nth(self.tab)
            .copied()
            .unwrap_or("all")
    }
    fn scroll(&mut self, direction: i32) {
        self.page = self.page.saturating_add_signed(direction as isize);
    }
    fn update(&mut self, profile: Option<Profile>) {
        self.toast = self.toast.saturating_sub(1);
        if let (Some(old), Some(new)) = (&self.profile, &profile)
            && new.rules.rewards
            && new.diet.hearts() > old.diet.hearts()
        {
            self.toast = 54;
        }
        self.profile = profile;
    }
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);
fn client() -> MutexGuard<'static, Option<Client>> {
    CLIENT.lock().unwrap_or_else(|e| e.into_inner())
}

struct Book;

#[mod_api::horizon_part]
impl ItemPart for Book {
    fn use_item(&self, side: HostSide<'_>, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Client(h) = side
            && h.current_screen().is_none()
            && h.mod_screen_open(ID)
        {
            let entries = catalog(h);
            let mut guard = client();
            let state = guard.get_or_insert_with(Client::default);
            state.entries = entries;
            state.page = 0;
        }
        Some(InteractionResult::Consume)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let book = r.item_key("foodandfestivities:food_journal");
    r.item_part(book, Book);
    for setting in ["tooltips", "stars", "toast"] {
        let _ = r.register_setting(SettingSpec::toggle(
            setting,
            format!("setting.{ID}.{setting}"),
            true,
        ));
    }
}

pub fn reset() {
    client().take();
}

pub fn tick(h: &mut dyn ClientHost) {
    if h.local_player().is_none() {
        reset();
        return;
    }
    let profile = meals::local(h);
    client().get_or_insert_with(Client::default).update(profile);
}

fn nutrition(h: &dyn ClientHost, meal: Food, percent: u8) -> String {
    let sat = meal.saturation * f32::from(percent) / 100.;
    format!(
        "{} +{}   {} +{sat:.1}",
        tr(h, "hunger"),
        meal.hunger,
        tr(h, "saturation")
    )
}

fn appetite(h: &dyn ClientHost, percent: u8) -> String {
    format!("{}  {percent}%", tr(h, "appetite"))
}

pub fn tooltip(h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
    let id = crate::kitchen::drunk_as(h, e.stack);
    if !h.setting_bool("tooltips").unwrap_or(true) {
        return;
    }
    let Some(food) = meals::food(h, e.stack, &id) else {
        return;
    };
    let guard = client();
    let Some(profile) = guard.as_ref().and_then(|c| c.profile.as_ref()) else {
        return;
    };
    let pct = profile.percent(&id);
    if !profile.diet.tasted.contains(&id) {
        e.lines.push((Text::literal(tr(h, "untasted")), GOLD));
    }
    if food.hunger > 0 {
        e.lines
            .push((Text::literal(nutrition(h, food, pct)), 0xffb2d489));
        if profile.rules.appetite && food.saturation > 0. {
            e.lines.push((
                Text::literal(appetite(h, pct)),
                if pct < 100 { 0xffffa46b } else { 0xffd8deb8 },
            ));
        }
    }
}

fn star(d: &mut dyn DrawContext, x: f32, y: f32) {
    d.fill([x - 1., y + 1., 7., 3.], INK);
    d.fill([x + 1., y - 1., 3., 7.], INK);
    d.fill([x, y + 2., 5., 1.], GOLD);
    d.fill([x + 2., y, 1., 5.], GOLD);
    d.fill([x + 2., y + 1., 1., 2.], PAPER);
}

/// Whether a dish would be something new for the player.
pub fn untried(id: &str) -> bool {
    let client = client();
    let profile = client.as_ref().and_then(|c| c.profile.as_ref());
    profile.is_some_and(|p| !p.diet.tasted.iter().any(|food| food == id))
}

fn heart(d: &mut dyn DrawContext, x: f32, y: f32, earned: bool) {
    let color = if earned { 0xffc33e32 } else { 0xffbc9c74 };
    for (dy, (dx, w)) in [(0, 3), (0, 7), (0, 7), (1, 5), (2, 3), (3, 1)]
        .into_iter()
        .enumerate()
    {
        d.fill([x + dx as f32, y + dy as f32, w as f32, 1.], color);
    }
    d.fill([x + 4., y, 3., 1.], color);
    if earned {
        d.fill([x + 1., y + 1., 1., 1.], PAPER);
    }
}

pub fn toast(h: &dyn ClientHost, e: &mut RenderGuiPostEvent<'_>) {
    let ticks = client().as_ref().map_or(0, |c| c.toast);
    if ticks == 0 || !h.setting_bool("toast").unwrap_or(true) {
        return;
    }
    let d = &mut *e.draw;
    let message = tr(h, "earned");
    let w = d.text_width(&message) + 27.;
    let (x, y) = e.corners.place(Corner::TopRight, w, 20.);
    let x = x + w * (1. - (ticks.min(54 - ticks) as f32 / 6.).min(1.));
    d.fill([x, y, w, 19.], 0xf137241c);
    d.fill([x, y + 18., w, 1.], GOLD);
    heart(d, x + 6., y + 6., true);
    d.text(&message, [x + 18., y + 5.], PAPER, false);
}

fn within([x, y, w, h]: Rect, [u, v]: Point) -> bool {
    u >= x && v >= y && u < x + w && v < y + h
}
fn navigation([x, y]: Point) -> [Rect; 4] {
    [
        [x + 11., y + 51., 16., 14.],
        [x + 123., y + 51., 16., 14.],
        [x + 11., y + 168., 27., 15.],
        [x + 112., y + 168., 27., 15.],
    ]
}
pub fn press(mouse: Point) {
    let mut guard = client();
    let Some(c) = guard.as_mut() else { return };
    let Some(i) = navigation(c.origin)
        .iter()
        .position(|&rect| within(rect, mouse))
    else {
        return;
    };
    let step = if i % 2 == 0 { -1 } else { 1 };
    if i < 2 {
        c.next_tab(step)
    } else {
        c.scroll(step)
    }
}
pub fn scroll(delta: f64) {
    if let Some(c) = client().as_mut() {
        c.scroll(-delta.signum() as i32);
    }
}
pub fn key(key: &str) -> bool {
    let mut guard = client();
    let Some(c) = guard.as_mut() else {
        return false;
    };
    match key {
        "key.keyboard.left" => c.scroll(-1),
        "key.keyboard.right" => c.scroll(1),
        "key.keyboard.tab" | "key.keyboard.down" => c.next_tab(1),
        "key.keyboard.up" => c.next_tab(-1),
        _ => return false,
    }
    true
}

fn centered(d: &mut dyn DrawContext, text: &str, x: f32, y: f32, max: f32, color: u32) {
    let width = d.text_width(text);
    let scale = (max / width.max(1.)).min(1.);
    d.text_scaled(
        text,
        [(x - width * scale / 2.).round(), y],
        color,
        false,
        scale,
    );
}

fn paper(d: &mut dyn DrawContext, [x, y]: Point) {
    // Layered leather boards, two leaves and the sewn spine.
    d.fill([x, y + 3., 302., 194.], 0x8221120c);
    d.fill([x - 2., y, 304., 194.], 0xff40201d);
    d.fill([x, y + 1., 300., 191.], 0xff994c35);
    for dx in [4., 151.] {
        d.fill([x + dx, y + 6., 145., 184.], 0xff633422);
        d.fill([x + dx, y + 4., 145., 184.], 0xffc69458);
        d.fill([x + dx, y + 3., 145., 182.], 0xffeed19a);
        d.fill([x + dx + 2., y + 4., 141., 180.], PAPER);
        d.fill([x + dx + 5., y + 6., 135., 1.], 0xffedcd90);
    }
    for i in 0..3 {
        let w = (3 - i) as f32 * 2.;
        d.fill([x + 150. - w, y + 4., w * 2., 181.], 0x246e3e22);
    }
    for i in 0..9 {
        d.fill([x + 147., y + 12. + i as f32 * 20., 6., 2.], 0xff68422d);
        d.fill([x + 147., y + 12. + i as f32 * 20., 5., 1.], 0xffd5a35b);
    }
}

pub fn draw(h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: Point) {
    let mut guard = client();
    let Some(c) = guard.as_mut() else { return };
    let [w, height] = d.size();
    let [x, y] = [(w * 0.5 - 150.).floor(), (height * 0.5 - 97.).floor()];
    c.origin = [x, y];
    paper(d, c.origin);
    let Some(profile) = &c.profile else {
        centered(d, &tr(h, "waiting"), x + 75., y + 81., 125., MUTED);
        return;
    };
    let diet = &profile.diet;
    let known = c
        .entries
        .iter()
        .filter(|e| diet.tasted.contains(&e.id))
        .count();
    let count = diet.tasted.len();
    let tab = c.tab_name();
    let filtered: Vec<_> = c
        .entries
        .iter()
        .filter(|e| matches_tab(tab, e, profile))
        .collect();
    let pages = filtered.len().div_ceil(PAGE).max(1);
    c.page = c.page.min(pages - 1);
    let visible = &filtered[(PAGE * c.page)..(PAGE * (c.page + 1)).min(filtered.len())];

    d.fill([x + 3., y + 10., 139., 17.], LEAF);
    d.fill([x + 3., y + 26., 139., 1.], 0xffbc8539);
    centered(d, &tr(h, "title"), x + 73., y + 14., 126., PAPER);
    let total = format!("{known}/{}", c.entries.len());
    d.text(&total, [x + 12., y + 33.], INK, false);
    if profile.rules.rewards {
        for i in 0..MILESTONES.len() {
            heart(d, x + 83. + i as f32 * 12., y + 34., i < diet.hearts());
        }
    }
    let next = MILESTONES.get(diet.hearts()).copied();
    let (progress, goal) = if profile.rules.rewards {
        (count, next.unwrap_or(MILESTONES[MILESTONES.len() - 1]))
    } else {
        (known, c.entries.len().max(1))
    };
    d.fill([x + 12., y + 44., 126., 3.], 0xffd8b27e);
    d.fill(
        [
            x + 12.,
            y + 44.,
            (126. * progress as f32 / goal as f32).min(126.).round(),
            3.,
        ],
        LEAF,
    );
    centered(d, &tr(h, tab), x + 75., y + 54., 90., RUST);
    for (i, rect) in navigation(c.origin).into_iter().enumerate() {
        let [l, t, w, _] = rect;
        let disabled = (i == 2 && c.page == 0) || (i == 3 && c.page + 1 == pages);
        let hot = !disabled && within(rect, mouse);
        d.fill(rect, if hot { RUST } else { 0xffe6c691 });
        centered(
            d,
            if i % 2 == 0 { "<" } else { ">" },
            l + w / 2.,
            t + 3.,
            w,
            if hot {
                PAPER
            } else if disabled {
                0xffb59469
            } else {
                INK
            },
        );
    }
    let cell = |i: usize| {
        [
            x + 12. + (i % COLUMNS) as f32 * 21.,
            y + 70. + (i / COLUMNS) as f32 * 23.,
            20.,
            21.,
        ]
    };
    let mut focus = visible
        .iter()
        .copied()
        .enumerate()
        .find(|(i, _)| within(cell(*i), mouse))
        .map(|(_, e)| e)
        .or_else(|| visible.first().copied());
    centered(
        d,
        &format!("{} / {pages}", c.page + 1),
        x + 75.,
        y + 171.,
        68.,
        MUTED,
    );
    if visible.is_empty() {
        centered(d, &tr(h, "empty"), x + 75., y + 109., 121., MUTED);
    }
    centered(d, &tr(h, "recent"), x + 224., y + 121., 124., INK);
    for i in 0..HISTORY {
        let l = x + 169. + (i % 5) as f32 * 23.;
        let t = y + 135. + (i / 5) as f32 * 22.;
        let rect = [l, t, 20., 20.];
        let hot = within(rect, mouse);
        d.fill(rect, if hot { 0xffe9bd73 } else { 0xffefd7a7 });
        if let Some(id) = diet.recent.iter().rev().nth(i) {
            if let Some(entry) = c.entries.iter().find(|e| e.id == *id) {
                d.item_stack(&entry.stack, [l + 2., t + 2.], 16.);
                if hot {
                    focus = Some(entry);
                }
            } else {
                d.text("?", [l + 7., t + 6.], MUTED, false);
            }
        }
    }
    for (i, entry) in visible.iter().enumerate() {
        let rect = cell(i);
        let [l, t, _, _] = rect;
        let active = focus.is_some_and(|s| s.id == entry.id);
        d.fill(rect, if active { RUST } else { 0xffd9b786 });
        d.fill(
            [l + 1., t + 1., 18., 18.],
            if active { 0xffffce7c } else { 0xfff4ddb3 },
        );
        d.item_stack(&entry.stack, [l + 2., t + 2.], 16.);
        if !diet.tasted.contains(&entry.id) {
            star(d, l + 14., t + 1.);
        }
    }

    let mid = x + 224.;
    let status = if !profile.rules.rewards {
        tr(h, "collection")
    } else if let Some(goal) = next {
        format!("{} {}", tr(h, "next"), goal - count)
    } else {
        tr(h, "complete")
    };
    centered(d, &status, mid, y + 13., 127., RUST);
    d.fill([x + 161., y + 25., 126., 1.], 0xffdeb67e);
    if let Some(entry) = focus {
        let pct = profile.percent(&entry.id);
        d.item_stack(&entry.stack, [mid - 12., y + 29.], 24.);
        centered(d, &entry.name, mid, y + 55., 126., INK);
        centered(d, &hint(h, &entry.id), mid, y + 68., 125., MUTED);
        if entry.food.hunger > 0 {
            centered(d, &nutrition(h, entry.food, pct), mid, y + 81., 125., INK);
            if profile.rules.appetite && entry.food.saturation > 0. {
                centered(
                    d,
                    &appetite(h, pct),
                    mid,
                    y + 93.,
                    125.,
                    if pct < 100 { RUST } else { LEAF },
                );
            }
        }
        let label = if diet.tasted.contains(&entry.id) {
            "tasted"
        } else {
            "untasted"
        };
        centered(d, &tr(h, label), mid, y + 105., 125., LEAF);
    }
    d.fill([x + 161., y + 116., 126., 1.], 0xffdeb67e);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_reward_animation_on_load_respawn_or_with_disabled_rewards() {
        let mut client = Client::default();
        let mut profile = Profile::default();
        for n in 0..5 {
            profile.record(&format!("test:{n}"));
        }
        client.update(Some(profile.clone()));
        assert_eq!(client.toast, 0);
        for n in 5..10 {
            profile.record(&format!("test:{n}"));
        }
        client.update(Some(profile.clone()));
        assert!(client.toast > 0);
        for _ in 0..60 {
            client.update(Some(profile.clone()));
        }
        assert_eq!(client.toast, 0);
        profile.rules.rewards = false;
        for n in 10..20 {
            profile.record(&format!("test:{n}"));
        }
        client.update(Some(profile));
        assert_eq!(client.toast, 0);
    }

    #[test]
    fn categories_wrap_and_reset_paging() {
        let mut client = Client::default();
        client.scroll(2);
        client.next_tab(-1);
        assert_eq!(client.page, 0);
        assert_eq!(client.tab_name(), "winter");
        assert!(seasonal("foodandfestivities:borscht", client.tab_name()));
        assert!(!seasonal("minecraft:melon_slice", client.tab_name()));
        client.next_tab(1);
        assert_eq!(client.tab_name(), "all");
        client.scroll(-1);
        assert_eq!(client.page, 0);
    }

    #[test]
    fn navigation_keeps_buttons_separate_on_the_smallest_screen() {
        let bounds = navigation([10., 23.]);
        for [x, y, w, h] in bounds {
            assert!(x + w <= 320. && y + h <= 240.);
            assert_eq!(
                bounds
                    .iter()
                    .filter(|&&b| within(b, [x + w / 2., y + h / 2.]))
                    .count(),
                1
            );
        }
    }
}
