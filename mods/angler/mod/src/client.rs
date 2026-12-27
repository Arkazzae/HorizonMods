use crate::{
    Packet, TO_SERVER,
    fight::{Fight, Phase},
    gear,
    menu::{Action, Menu},
    reel::{Reel, ReelChunk},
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
            let menu = Menu::read(tag, &mut r)?;
            if tag != BOOK {
                crate::album::cancel()
            }
            // Holding the key asks again while the album is still opening.
            ui.open |= ui.menu.is_none();
            ui.menu = Some(menu);
            return Some(());
        }
        REJECT => {
            if let Some(menu) = &mut ui.menu {
                menu.status = "invalid"
            }
            return Some(());
        }
        NIBBLE => {
            ui.sound = Some("minecraft:entity.fishing_bobber.splash");
            return Some(());
        }
        LAUNCH => {
            let pole = r.u8()? as usize;
            ui.scene = crate::catalog::POLES.get(pole)?.scene;
            ui.hook = Some((r.u32()?, pole));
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
    let mut ui = UI.lock().unwrap();
    let press = e.attempt == InteractionAttempt::Press;
    if ui.stage == BITE || ui.stage == STRIKE || ui.claimed {
        ui.pressed |= press;
        ui.claimed |= press;
        ui.repeat = 0.28;
        e.swing_hand = false;
        return Flow::Cancel;
    }
    if !press
        && host
            .local_player()
            .and_then(|p| LivingRef::new(p.entity()).equipment(host, EquipmentSlot::MainHand))
            .is_some_and(|s| gear::rod(&s.item().id(host).to_string()).is_some())
    {
        e.swing_hand = false;
        return Flow::Cancel;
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
    if ui.stage == STRIKE
        && let Some(f) = &mut ui.fight
    {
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
        Some(Action::Fit(w)) => out.push(w),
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
    if let Some(m) = &ui.menu {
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
                let x = mid - 150.;
                let y = height - 137.;
                d.sprite(
                    &format!("angler:fight_{}", ui.scene),
                    [0., 0., 300., 94.],
                    [x, y, 300., 94.],
                    None,
                );
                for i in 0..20 {
                    let t = (i as f64 + 0.4) * 0.055;
                    let col = if t < 0.18 {
                        0xff439ff1
                    } else if t < 0.74 {
                        0xff4dd87b
                    } else if t < 0.88 {
                        0xfffbbd36
                    } else {
                        0xfffe5153
                    };
                    let left = x + 12. + (i as f32 * 14.2).round();
                    d.fill([left, y + 8., 6., 8.], 0xff15111b);
                    d.fill(
                        [left + 1., y + 9., 4., 6.],
                        if t <= f.tension { col } else { 0xff484451 },
                    );
                }
                let danger = f.tension > 0.74
                    || matches!(
                        f.phase,
                        Phase::Warning | Phase::Dive | Phase::Jerk | Phase::BreakAway | Phase::Snag
                    ) && f.tension > 0.24;
                let fx = 34. + (f.distance as f32 * 196.).round();
                let fy = 43. + (12. * f.pull as f32 + (f.time as f32 * 4.).sin() * 3.).round();
                for i in 0..32 {
                    let q = i as f32 / 32.;
                    d.fill(
                        [
                            x + 20. + ((fx - 20.) * q).round(),
                            y + 16. + ((fy - 16.) * q + q * (1. - q) * 20.).round(),
                            ((fx - 20.) / 32.).ceil().max(1.),
                            2.,
                        ],
                        0xfffff1cb,
                    )
                }
                if f.setup.glints && f.distance < 0.4 {
                    d.text("+", [x + fx + 8., y + fy - 18.], 0xffffe580, true)
                }
                let unit = 1. + f.setup.class as u8 as f32 * 0.33;
                for (i, n) in [2, 4, 5, 6, 7, 7, 7, 6, 5, 4, 3, 2, 4, 6, 8]
                    .into_iter()
                    .enumerate()
                {
                    let a = (n as f32 * unit).round();
                    d.fill(
                        [
                            x + fx + (i as f32 * unit * 1.6).floor(),
                            y + fy - a,
                            (unit * 1.6).ceil(),
                            a * 2.,
                        ],
                        0xff090e1f,
                    )
                }
                d.fill(
                    [x + fx + 4., y + fy - 2., 2., 2.],
                    if danger { 0xffff6448 } else { 0xffeefbee },
                );
                let progress = (1. - f.distance as f32).clamp(0., 1.);
                d.fill([x + 9., y + 84., 282., 3.], 0xcc161720);
                d.fill([x + 9., y + 84., 282. * progress, 3.], 0xff8ef3bf);
                centered(
                    d,
                    &tr(h, if danger { "release" } else { "reel" }),
                    y + 72.,
                    if danger { 0xffffa083 } else { 0xffffffff },
                );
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

pub fn hand(h: &dyn ClientHost, e: &mut RenderHandEvent<'_, '_>) {
    if e.render.hand != Hand::Main {
        return;
    }
    let mut ui = UI.lock().unwrap();
    let view = ui.view;
    let active = ui.hook.is_some();
    let swing = ui.swing;
    ui.swing = if active { e.render.swing } else { 0. };
    drop(ui);
    crate::line::hand(h, e, view, active.then_some(swing))
}

pub fn line_out(h: &dyn ClientHost, stack: &ItemStack) -> bool {
    let pole = gear::rod(&stack.item().id(h).to_string());
    UI.try_lock()
        .is_ok_and(|ui| ui.hook.is_some_and(|(_, i)| Some(i) == pole))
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
    let at = if stage != LAUNCH && matches!(ui.scene, 1 | 2) {
        ui.anchor
    } else if let Some(pos) = rendered {
        pos
    } else {
        return;
    };
    drop(ui);
    let start = if h.camera_type().is_first_person() {
        crate::line::first_person(h, e.view.camera, swing)
    } else {
        tip
    };
    crate::bobber::draw(e, pole, at, stage, start)
}
