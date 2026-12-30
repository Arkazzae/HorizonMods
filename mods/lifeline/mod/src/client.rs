use crate::{
    MOD_ID, config, distance, hud, lock, message,
    rescue::GIVE_UP,
    wire::{self, STATUS, Status},
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const LAYER: &str = "lifeline:rescue";
static CLIENT: LazyLock<Mutex<Client>> = LazyLock::new(Default::default);
#[derive(Default)]
struct Client {
    me: u32,
    shown: HashMap<u32, Status>,
    rising: HashMap<u32, u8>,
    swim: HashMap<u32, [f32; 2]>,
    first_person: bool,
    target: Option<u32>,
    holding: Option<u32>,
    giving: u32,
    ticks: u32,
    marker: usize,
    pulse: bool,
    outline: bool,
    waiting: u32,
    helping: u32,
    yaw: f32,
}
impl Client {
    fn update(&mut self, next: HashMap<u32, Status>) {
        self.rising.retain(|id, ticks| {
            *ticks += 1;
            *ticks < crate::avatar::RISE && !next.contains_key(id)
        });
        for (&id, s) in &self.shown {
            if s.by.is_some() && !next.contains_key(&id) {
                self.rising.insert(id, 0);
            }
        }
        self.shown = next;
    }

    fn outline(&self, camera: CameraType, id: u32) -> Option<u32> {
        if !self.outline || (id == self.me && camera.is_first_person()) {
            return None;
        }
        self.shown.get(&id).map(|s| self.color(s))
    }

    fn color(&self, status: &Status) -> u32 {
        if status.by.is_some() {
            self.helping
        } else {
            self.waiting
        }
    }
}
pub fn clear() {
    *lock(&CLIENT) = Client::default();
}
pub fn waiting() -> bool {
    let c = lock(&CLIENT);
    c.shown.contains_key(&c.me)
}
pub fn down(id: u32) -> bool {
    lock(&CLIENT).shown.contains_key(&id)
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(me) = host.local_player() else {
        clear();
        return;
    };
    let own = me.entity().id();
    let mut shown = HashMap::new();
    if let Ok(rows) = host.query(&STATUS) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Player(p) = row.holder
                && row.value.seconds > 0
            {
                shown.insert(p.entity().id(), row.value.clone());
            }
        }
    }
    let fallen = shown.contains_key(&own);
    let target = match host.crosshair_target() {
        Some(CrosshairTarget::Entity { entity, .. }) if !fallen && !shown.is_empty() => shown
            .get(&entity.id())
            .filter(|s| {
                entity
                    .position(host)
                    .zip(me.entity().position(host))
                    .is_some_and(|(a, b)| distance(a, b) <= s.reach)
            })
            .map(|_| entity.id()),
        _ => None,
    };
    let holding = target.filter(|_| {
        host.mapping("key.use")
            .ok()
            .flatten()
            .is_some_and(|k| k.down)
    });
    let give = fallen && host.is_down(MOD_ID, "give_up");
    // Only track swim interpolation on models with a stale death roll.
    let mut swim = std::mem::take(&mut lock(&CLIENT).swim);
    swim.retain(|&id, [old, now]| {
        let Some(entity) = host.entity(id) else {
            return false;
        };
        *old = *now;
        let delta = if entity.pose(host) == Some("swimming") {
            0.09
        } else {
            -0.09
        };
        *now = (*now + delta).clamp(0., 1.);
        *old > 0. || *now > 0.
    });
    let mut c = lock(&CLIENT);
    c.swim = swim;
    c.first_person = host.camera_type().is_first_person();
    c.me = own;
    c.update(shown);
    c.target = target;
    c.ticks = c.ticks.wrapping_add(1);
    c.marker = host.setting_choice("marker").unwrap_or(2) as usize;
    c.pulse = host.setting_bool("pulse").unwrap_or(true);
    c.outline = host.setting_bool("outline").unwrap_or(true);
    c.waiting = host.setting_color("waiting").unwrap_or(config::RED);
    c.helping = host.setting_color("helping").unwrap_or(config::GREEN);
    c.yaw = host.camera().map_or(0., |camera| camera.yaw);
    c.giving = if give { c.giving.saturating_add(1) } else { 0 };
    let before = std::mem::replace(&mut c.holding, holding);
    let give_up = c.giving == GIVE_UP;
    let refresh = before != holding || c.ticks.is_multiple_of(3);
    drop(c);
    if give_up {
        wire::send(host, wire::GIVE_UP, 0);
    } else if let Some(id) = holding
        && refresh
    {
        wire::send(host, wire::HELP, id);
    } else if holding.is_none() && before.is_some() {
        wire::send(host, wire::RELEASE, 0);
    }
}

pub fn outline(camera: CameraType, event: &mut EntityOutlineEvent<'_>) {
    if event.kind == "minecraft:player"
        && let Some(color) = lock(&CLIENT).outline(camera, event.entity_id)
    {
        *event.outline = Some(color);
    }
}

pub fn swim(id: u32, swimming: bool, partial: f32) -> f32 {
    let mut c = lock(&CLIENT);
    let [old, now] = *c.swim.entry(id).or_insert([f32::from(swimming); 2]);
    old + partial * (now - old)
}

pub fn stance(id: u32, partial: f32) -> Option<(bool, f32)> {
    let c = lock(&CLIENT);
    if let Some(s) = c.shown.get(&id) {
        return Some((s.by.is_some(), 0.));
    }
    c.rising
        .get(&id)
        .map(|&elapsed| (true, f32::from(elapsed) + partial))
}

// Rows of a seven-pixel heart, bottom up. Each span becomes one narrow box.
const HEART: [(f32, f32); 8] = [
    (-0.5, 0.5),
    (-1.5, 1.5),
    (-2.5, 2.5),
    (-3.5, 3.5),
    (-3.5, 3.5),
    (-3.5, 3.5),
    (-2.5, -0.5),
    (0.5, 2.5),
];
fn fraction(s: &Status) -> f32 {
    (if s.by.is_some() {
        s.progress
    } else {
        s.percent
    }) as f32
        / 100.
}

pub struct Marker;
impl EntityRenderLayer for Marker {
    fn submit(
        &self,
        entity: &EntityRenderState,
        _: Option<&PosedParts>,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let c = lock(&CLIENT);
        let Some(s) = c.shown.get(&entity.id) else {
            return Ok(());
        };
        if c.marker == 2 || (entity.id == c.me && c.first_person) {
            return Ok(());
        }
        let rgb = c.color(s);
        let pulse = if c.pulse && s.by.is_none() {
            1. + 0.14 * (entity.age * 0.36).sin().max(0.).powi(4)
        } else {
            1.
        };
        d.push();
        d.translate([0., 1.62, 0.]);
        d.rotate_about([0., 1., 0.], entity.yaw - c.yaw, [0.; 3]);
        let faces = [Some(CubeFace::new("block/white_concrete").with_uv([0., 0., 16., 16.])); 6];
        if c.marker == 0 {
            d.push();
            d.scale([pulse; 3]);
            for (row, (x, end)) in HEART.into_iter().enumerate() {
                let y = row.min(6) as f32;
                d.cube([x, y, -0.5], [end, y + 1., 0.5], faces, rgb);
            }
            d.pop();
        }
        d.cube([-6., -2.5, -0.4], [6., -1., 0.4], faces, 0x231e25);
        let width = 11. * fraction(s);
        if width > 0. {
            d.cube([-5.5, -2.25, -0.5], [-5.5 + width, -1.25, 0.5], faces, rgb);
        }
        d.pop();
        Ok(())
    }
}

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    let c = lock(&CLIENT);
    if c.shown.is_empty() {
        return;
    }
    let h = d.size()[1];
    let caption = |d: &mut dyn DrawContext, text: Text, y, icon| {
        if let Ok(text) = host.text_string(&text) {
            hud::caption(d, &text, y, icon);
        }
    };
    let icon = |s: &Status| {
        let helping = s.by.is_some();
        let flash = !helping && hud::flash(c.pulse, c.ticks, s.percent);
        Some((c.color(s), helping, flash))
    };
    if let Some(s) = c.shown.get(&c.me) {
        let y = (h * 0.22).round();
        let key = if s.by.is_some() {
            "being_revived"
        } else {
            "waiting"
        };
        caption(
            d,
            message(key, vec![Text::literal(s.seconds.to_string())]),
            y,
            icon(s),
        );
        hud::bar(d, y + 13., 182., fraction(s), c.color(s));
        if let Some((key, mods)) = host.mod_key(MOD_ID, "give_up") {
            let button = hud::shortcut(key, mods.bits);
            caption(d, message("give_up", vec![button]), y + 25., None);
        }
        if c.giving > 0 {
            hud::bar(d, y + 38., 92., c.giving as f32 / GIVE_UP as f32, c.waiting);
        }
        return;
    }
    if host.setting_bool("compass").unwrap_or(true) {
        crate::compass::draw(host, d, &c.shown, c.me, c.pulse, c.ticks, |s| c.color(s));
    }
    let y = (h / 2.).floor() + 15.;
    if let Some(s) = c.shown.values().find(|s| s.by == Some(c.me)) {
        let percent = Text::literal(format!("{}%", s.progress));
        caption(d, message("reviving", vec![percent]), y, icon(s));
        hud::bar(d, y + 13., 92., fraction(s), c.helping);
    } else if let Some(s) = c.target.and_then(|id| c.shown.get(&id)) {
        if s.by.is_some() {
            caption(
                d,
                message("being_revived", vec![Text::literal(s.seconds.to_string())]),
                y,
                icon(s),
            );
        } else if let Ok(Some(key)) = host.mapping("key.use") {
            caption(d, message("help", vec![key.label]), y, icon(s));
        }
    }
}

#[test]
fn first_person_keeps_the_countdown_but_only_outlines_others() {
    let mut c = Client {
        me: 1,
        outline: true,
        waiting: config::RED,
        helping: config::GREEN,
        ..Default::default()
    };
    for by in [None, Some(3)] {
        let status = Status {
            seconds: 52,
            by,
            ..Default::default()
        };
        c.update(HashMap::from([(1, status.clone()), (2, status)]));
        assert_eq!(c.shown[&1].seconds, 52);
        let color = if by.is_some() {
            config::GREEN
        } else {
            config::RED
        };
        assert_eq!(c.outline(CameraType::FirstPerson, 1), None);
        assert_eq!(c.outline(CameraType::ThirdPersonBack, 1), Some(color));
        assert_eq!(c.outline(CameraType::FirstPerson, 2), Some(color));
    }
    c.update(HashMap::new());
    assert_eq!(c.outline(CameraType::FirstPerson, 2), None);
    assert_eq!(c.rising.get(&2), Some(&0));
    for _ in 0..crate::avatar::RISE {
        c.update(HashMap::new());
    }
    assert!(c.rising.is_empty());
}
