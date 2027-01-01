use crate::{
    Packet, TO_SERVER,
    fight::{Fight, Phase},
    gear,
    menu::{Action, Menu},
    reel::{Reel, ReelChunk},
    server_activity::fallen,
    wire::*,
};
use mod_api::*;
use std::sync::{LazyLock, Mutex};

static UI: LazyLock<Mutex<Ui>> = LazyLock::new(Default::default);
#[derive(Default)]
struct Ui {
    view: crate::line::HandView,
    stage: u8,
    scene: u8,
    anchor: [f64; 3],
    hook: Option<(u32, usize)>,
    rendered: Option<[f64; 3]>,
    tip: Option<[f64; 3]>,
    swing: f32,
    cast: u32,
    fight: Option<Fight>,
    look: crate::panel::Look,
    /// How far the line bends the rod, and seconds left of a nibble.
    bend: f32,
    nibble: f32,
    /// The bobber as it was last drawn.
    float: Option<[f64; 3]>,
    light: crate::bobber::Light,
    reel: Reel,
    elapsed: f32,
    card: Option<(String, u16, bool, bool)>,
    ttl: f32,
    pressed: bool,
    repeat: f32,
    physical: bool,
    claimed: bool,
    sound: Option<&'static str>,
    menu: Option<Menu>,
    notify_close: bool,
    open: bool,
    action: Option<Action>,
    size: [f32; 2],
}
pub fn track_view(rotation: [f32; 2]) {
    UI.lock().unwrap().view.track(rotation)
}
pub fn reset() {
    *UI.lock().unwrap() = Ui::default()
}
pub fn closed() {
    let mut ui = UI.lock().unwrap();
    ui.notify_close = ui.menu.take().is_some();
}
pub fn receive(bytes: &[u8]) -> Option<()> {
    let mut r = Reader(bytes);
    let tag = r.u8()?;
    if tag == RECORDS {
        return crate::plaque::receive(r.0);
    }
    let mut ui = UI.lock().unwrap();
    match tag {
        BOOK | BOARD | BENCH => {
            let mut menu = Menu::read(tag, &mut r)?;
            if tag != BOOK {
                crate::album::cancel()
            }
            // Holding the key asks again while the album is still opening.
            ui.open |= ui.menu.is_none();
            if let Some(old) = &ui.menu {
                menu.follow(old)
            }
            ui.menu = Some(menu);
            return Some(());
        }
        NIBBLE => {
            ui.nibble = 0.8;
            ui.sound = Some("minecraft:entity.fishing_bobber.splash");
            return Some(());
        }
        LAUNCH => {
            let pole = r.u8()? as usize;
            ui.scene = crate::catalog::POLES.get(pole)?.scene;
            ui.hook = Some((r.u32()?, pole));
            ui.light = crate::bobber::Light::default();
            ui.rendered = None;
            ui.tip = None;
        }
        WAIT => {
            ui.scene = r.u8()?;
            for v in &mut ui.anchor {
                *v = f64::from_bits(r.u64()?);
            }
            ui.fight = None;
            ui.sound = Some("minecraft:entity.fishing_bobber.throw");
        }
        BITE => {
            ui.scene = r.u8()?;
            ui.cast = r.u32()?;
            ui.fight = Some(Fight::new(r.setup()?));
            ui.look = crate::panel::Look::new();
            ui.sound = Some("minecraft:entity.fishing_bobber.splash");
        }
        WIN => {
            ui.card = Some((r.text()?, r.u16()?, r.u8()? != 0, r.u8()? != 0));
            ui.sound = Some("minecraft:entity.experience_orb.pickup");
            ui.ttl = 3.0;
        }
        LOST | SNAP => {
            ui.sound = Some("minecraft:entity.fishing_bobber.retrieve");
            ui.ttl = 1.6;
        }
        STOP => {}
        _ => return None,
    }
    if matches!(tag, WIN | LOST | SNAP | STOP) {
        ui.hook = None;
        ui.float = None;
        ui.swing = 0.;
        ui.rendered = None
    }
    ui.stage = tag;
    Some(())
}
fn send(host: &mut dyn ClientHost, w: Writer) {
    if let Some(up) = TO_SERVER.get() {
        let _ = up.send(host, &Packet { data: w.0 });
    }
}
pub fn input(host: &mut dyn ClientHost, e: &mut InteractionKeyMappingTriggeredEvent) -> Flow {
    if e.key != InteractionKey::Use {
        return Flow::Continue;
    }
    // Lifeline stops this click, maybe after us: no throw may be drawn for it.
    if let Some(me) = host.local_player()
        && fallen(host, me.uuid())
    {
        return Flow::Continue;
    }
    let mut ui = UI.lock().unwrap();
    let press = e.attempt == InteractionAttempt::Press;
    if ui.stage == BITE || ui.stage == STRIKE || ui.claimed {
        ui.pressed |= press;
        ui.claimed |= press;
        ui.repeat = 0.28;
        e.swing_hand = false;
        return Flow::Cancel;
    }
    if host
        .local_player()
        .and_then(|p| LivingRef::new(p.entity()).equipment(host, EquipmentSlot::MainHand))
        .is_some_and(|s| gear::rod(&s.item().id(host).to_string()).is_some())
    {
        if !press {
            e.swing_hand = false;
            return Flow::Cancel;
        }
        if host.camera_type().is_first_person() {
            e.swing_hand = false;
            crate::hold::thrown();
        }
    }
    Flow::Continue
}
fn chunk(id: u32, c: ReelChunk) -> Writer {
    let mut w = Writer(vec![CHUNK]);
    w.u32(id);
    w.u32(c.from);
    w.u8(c.count);
    w.u64(c.held);
    w
}
pub fn frame(host: &mut dyn ClientHost, dt: f32) {
    // Frames keep coming while the server is paused, so the fight has to wait too.
    if host.local_player().is_none() || host.is_paused() {
        return;
    }
    let mut guard = UI.lock().unwrap();
    let ui = &mut *guard;
    let open = ui.open && !crate::album::opening();
    ui.open &= !open;
    let action = ui.action.take();
    let sound = ui.sound.take();
    let mut out = Vec::new();
    if std::mem::take(&mut ui.notify_close) {
        out.push(Writer(vec![CLOSE]))
    }
    if ui.ttl > 0. {
        ui.ttl -= dt;
        if ui.ttl <= 0. && matches!(ui.stage, WIN | LOST | SNAP) {
            ui.stage = STOP;
            ui.card = None
        }
    }
    if ui.claimed || ui.stage == STRIKE {
        let down = host.current_screen().is_none()
            && host.mapping_physical_down("key.use").ok().flatten() == Some(true);
        ui.physical = (ui.physical || down) && ui.claimed;
        ui.repeat = (ui.repeat - dt).max(0.);
        ui.claimed &= if ui.physical {
            down
        } else {
            ui.repeat > 0. && host.current_screen().is_none()
        };
    }
    let pressed = std::mem::take(&mut ui.pressed);
    if ui.stage == BITE && pressed {
        ui.stage = STRIKE;
        ui.elapsed = 0.;
        ui.reel = Reel::default();
        let mut w = Writer(vec![STRIKE]);
        w.u32(ui.cast);
        out.push(w)
    }
    ui.nibble = (ui.nibble - dt).max(0.);
    ui.load(dt);
    if ui.stage == STRIKE
        && let Some(f) = &mut ui.fight
    {
        ui.look.step(f, dt);
        ui.elapsed += dt * 60.;
        while ui.elapsed >= 1. && f.end.is_none() {
            ui.elapsed -= 1.;
            let held = ui.claimed || pressed;
            if let Some(c) = ui.reel.push(held) {
                out.push(chunk(ui.cast, c))
            }
            f.step(held);
            if f.end.is_some()
                && let Some(c) = ui.reel.flush()
            {
                out.push(chunk(ui.cast, c))
            }
        }
    }
    drop(guard);
    if let Some(id) = sound {
        host.play_local_sound(&SoundPlay::ui(id), 0);
    }
    if open && host.mod_screen() != Some("angler") {
        host.mod_screen_open("angler");
        crate::album::shown();
    }
    match action {
        Some(Action::Close) => host.mod_screen_close("angler"),
        Some(Action::Submit(w)) => out.push(w),
        Some(Action::Sound(id)) => {
            host.play_local_sound(&SoundPlay::ui(id), 0);
        }
        _ => {}
    }
    for packet in out {
        send(host, packet)
    }
}
pub fn screen(h: &dyn ClientHost, d: &mut dyn DrawContext, mouse: [f32; 2]) {
    if h.mod_screen() != Some("angler") {
        return;
    }
    let mut ui = UI.lock().unwrap();
    ui.size = d.size();
    if let Some(m) = &mut ui.menu {
        m.draw(h, d, mouse)
    }
}
pub fn click(h: &dyn ClientHost, mouse: [f32; 2]) -> Flow {
    if h.mod_screen() != Some("angler") {
        return Flow::Continue;
    }
    let mut ui = UI.lock().unwrap();
    let size = ui.size;
    if let Some(m) = &mut ui.menu {
        ui.action = m.click(size, mouse);
        return Flow::Cancel;
    }
    Flow::Continue
}
pub fn scroll(h: &dyn ClientHost, by: f32) -> Flow {
    if h.mod_screen() != Some("angler") || by == 0. {
        return Flow::Continue;
    }
    if let Some(m) = &mut UI.lock().unwrap().menu {
        m.scroll(by);
    }
    Flow::Cancel
}
pub fn tr(h: &dyn ClientHost, key: &str) -> String {
    h.translate(&format!("gui.angler.{key}"))
        .unwrap_or_else(|| key.to_owned())
}
pub fn name(h: &dyn ClientHost, id: &str) -> String {
    let key = id.replace(':', ".");
    h.translate(&format!("item.{key}"))
        .or_else(|| h.translate(&format!("block.{key}")))
        .unwrap_or_else(|| id.to_owned())
}
pub fn icon(h: &dyn ClientHost, d: &mut dyn DrawContext, id: &str, at: [f32; 2], size: f32) {
    if let Some(k) = Identifier::parse(id).ok().and_then(|id| h.item_key(&id)) {
        d.item(k, at, size);
    }
}
pub fn draw(h: &dyn ClientHost, d: &mut dyn DrawContext) {
    let ui = UI.lock().unwrap();
    let [w, height] = d.size();
    let mid = (w / 2.).floor();
    let y = (height - 72.).max(15.);
    let centered = |d: &mut dyn DrawContext, text: &str, y: f32, color: u32| {
        let x = (mid - d.text_width(text) / 2.).floor();
        d.text(text, [x, y], color, true);
    };
    match ui.stage {
        WAIT => {
            d.sprite(
                &format!("angler:float_{}", ui.scene),
                [0., 0., 16., 16.],
                [mid - 8., y - 20., 16., 16.],
                None,
            );
            centered(d, &tr(h, "wait"), y, 0xffeeeeee)
        }
        BITE => {
            d.text_scaled("!", [mid - 4., height / 2. - 42.], 0xffffe66c, true, 3.);
            centered(d, &tr(h, "bite"), y, 0xffffda5a)
        }
        STRIKE => {
            if let Some(f) = &ui.fight {
                // Whole pixels, or the lights would miss their places on the frame.
                let y = (height - 137.).floor();
                crate::panel::draw(d, ui.scene, f, &ui.look, [mid - 150., y]);
                let danger = f.tension > 0.74
                    || matches!(
                        f.phase,
                        Phase::Warning | Phase::Dive | Phase::Jerk | Phase::BreakAway | Phase::Snag
                    ) && f.tension > 0.24;
                let (key, colour) = if f.slip > 0.25 {
                    ("slack", 0xff9fc4e8)
                } else if danger {
                    ("release", 0xffffa083)
                } else {
                    ("reel", 0xffffffff)
                };
                centered(d, &tr(h, key), y - 10., colour);
            }
        }
        WIN => {
            if let Some((id, mm, new, best)) = &ui.card {
                d.fill([mid - 108., y - 24., 216., 38.], 0xdd131421);
                icon(h, d, id, [mid - 102., y - 18.], 24.);
                let text = if *mm == 0 {
                    name(h, id)
                } else {
                    format!("{} · {:.1} cm", name(h, id), *mm as f32 / 10.)
                };
                d.text(&text, [mid - 72., y - 16.], 0xffffffff, true);
                d.text(
                    &tr(
                        h,
                        if *best {
                            "record"
                        } else if *new {
                            "new"
                        } else {
                            "catch"
                        },
                    ),
                    [mid - 72., y - 3.],
                    0xffffda74,
                    true,
                );
            }
        }
        LOST | SNAP => centered(
            d,
            &tr(h, if ui.stage == SNAP { "snap" } else { "lost" }),
            y,
            0xffffad88,
        ),
        _ => {}
    }
}

pub fn tooltip(h: &dyn ClientHost, e: &mut ItemTooltipEvent<'_>) {
    let id = e.stack.item().id(h).to_string();
    if let Some(i) = gear::rod(&id) {
        let pole = &crate::catalog::POLES[i];
        if pole.stage > 0 {
            e.lines.push((
                Text::translate(format!("gui.angler.gate{}", pole.stage), vec![]),
                0xffedc166,
            ))
        }
        let parts = gear::levels(e.stack);
        for (i, n) in parts.iter().enumerate() {
            if *n > 0 {
                e.lines.push((
                    Text::literal(format!("{} +{n}", name(h, crate::rules::PARTS[i]))),
                    0xff83e7cf,
                ))
            }
        }
    } else if id == "angler:bait" {
        e.lines
            .push((Text::translate("gui.angler.hint", vec![]), 0xffedc166))
    }
}

/// The swing with which the world has drawn the line, when it is out. The next frame uses the one of this hand.
pub fn swung(e: &RenderHandEvent<'_, '_>) -> Option<f32> {
    let mut ui = UI.lock().unwrap();
    let active = ui.hook.is_some();
    let swing = ui.swing;
    if e.render.hand == Hand::Main {
        ui.swing = if active { e.render.swing } else { 0. };
    }
    active.then_some(swing)
}
pub fn view() -> crate::line::HandView {
    UI.lock().unwrap().view
}
pub fn float_at() -> Option<[f64; 3]> {
    UI.lock().unwrap().float
}

/// What goes on at the end of the line, for the rod in the hand.
#[derive(Clone, Copy, Default)]
pub struct Pull {
    /// How far the rod is bent, 0 to about 1.2.
    pub bend: f32,
    pub nibbles: f32,
    pub bites: bool,
    pub fights: bool,
    /// The line is wound in, or runs out.
    pub reels: bool,
    pub runs: bool,
    /// How much it trembles, 0 to about 4, and how near it is to snapping, 0 to 1.
    pub trembles: f32,
    pub strain: f32,
}
impl Ui {
    fn live(&self) -> Option<&Fight> {
        self.fight
            .as_ref()
            .filter(|f| self.stage == STRIKE && f.end.is_none())
    }
    /// The rod follows the tension of the line.
    fn load(&mut self, dt: f32) {
        let (goal, rate) = match (self.stage, self.live()) {
            (_, Some(f)) => {
                let jerk = if f.phase == Phase::Jerk {
                    (f.time as f32 * 40.).sin() * 0.06
                } else {
                    0.
                };
                ((0.12 + f.tension as f32 * 0.95).min(1.15) + jerk, 16.)
            }
            (BITE, _) => (0.3, 8.),
            (WAIT, _) if self.nibble > 0. => (0.12, 8.),
            _ => (0.06, 8.),
        };
        self.bend += (goal - self.bend) * (1. - (-dt * rate).exp());
    }
}
pub fn pull() -> Pull {
    let ui = UI.lock().unwrap();
    let live = ui.live();
    let strain = live.map_or(0., |f| f.tension as f32 - crate::tuning::YELLOW_FROM as f32);
    Pull {
        bend: ui.bend,
        nibbles: if ui.stage == WAIT && ui.nibble > 0. {
            (ui.nibble * 15.).sin().abs()
        } else {
            0.
        },
        bites: ui.stage == BITE,
        fights: live.is_some(),
        reels: live.is_some() && ui.claimed,
        runs: live.is_some_and(|f| !ui.claimed && f.pull > 0.4),
        trembles: if strain > 0. { 1. + strain * 5. } else { 0. },
        strain: live.map_or(0., |f| ((f.tension as f32 - 0.62) / 0.38).clamp(0., 1.)),
    }
}

/// The bobber is thrown, or stands in lava or the void without the game's own hook.
pub fn line_out(h: &dyn ClientHost) -> bool {
    UI.lock().unwrap().hook.is_some() || h.client_session().client_fishing_hook().is_some()
}

// Replace only the hook identified by the server, never another player's.
// Capture the frame's interpolated transform before the world overlay.
pub fn hook(e: &mut RenderNonLivingPreEvent<'_>) -> Flow {
    let mut ui = UI.lock().unwrap();
    if ui.hook.is_some_and(|(id, _)| id == e.entity.id)
        && let Some(t) = e.draw.entity_transform()
    {
        ui.rendered = Some(t.position_at(e.entity.partial));
        return Flow::Cancel;
    }
    Flow::Continue
}

pub fn rod_tip(h: &dyn ClientHost, e: &RenderPlayerPostEvent<'_>) {
    let mut ui = UI.lock().unwrap();
    if ui.hook.is_some() {
        ui.tip = crate::line::third_person(h, e);
    }
}

pub fn float(h: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
    if e.stage != RenderLevelStage::AfterLevel {
        return;
    }
    let mut ui = UI.lock().unwrap();
    let Some((_, pole)) = ui.hook else { return };
    let stage = ui.stage;
    let swing = ui.swing;
    let tip = ui.tip.take();
    let rendered = ui.rendered.take();
    let at = if stage != LAUNCH && matches!(ui.scene, 1 | 2 | crate::rules::ACID) {
        ui.anchor
    } else if let Some(pos) = rendered {
        pos
    } else {
        return;
    };
    ui.float = Some(at);
    let tick = e.view.game_time as f64 + f64::from(e.view.partial_tick);
    let light = ui.light.sample(h, at, tick);
    drop(ui);
    let start = if h.camera_type().is_first_person() {
        crate::line::first_person(h, e.view.camera, swing)
    } else {
        tip
    };
    crate::bobber::draw(e, pole, at, stage, start, light)
}
