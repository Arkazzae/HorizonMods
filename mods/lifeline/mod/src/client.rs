use crate::{
    MOD_ID, config, distance, lock, message,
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
    let mut c = lock(&CLIENT);
    c.me = own;
    c.shown = shown;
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

pub fn outline(event: &mut EntityOutlineEvent<'_>) {
    let c = lock(&CLIENT);
    if c.outline
        && event.kind == "minecraft:player"
        && let Some(s) = c.shown.get(&event.entity_id)
    {
        *event.outline = Some(c.color(s));
    }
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
        if c.marker == 2 {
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

const SHADE: u32 = 0xdc10151d;
const WHITE: u32 = 0xffffffff;

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    let c = lock(&CLIENT);
    let [w, h] = d.size();
    let x = w / 2.;
    if !c.shown.is_empty()
        && !c.shown.contains_key(&c.me)
        && host.setting_bool("compass").unwrap_or(true)
    {
        crate::compass::draw(host, d, &c.shown, c.me, c.pulse, c.ticks, |s| c.color(s));
    }
    if let Some(s) = c.shown.get(&c.me) {
        let y = (h * 0.25).round();
        let color = c.color(s) | 0xff000000;
        d.fill([x - 111., y - 7., 222., 55.], 0xba10151d);
        let key = if s.by.is_some() {
            "being_revived"
        } else {
            "waiting"
        };
        line(
            host,
            d,
            &message(key, vec![Text::literal(s.seconds.to_string())]),
            y,
            WHITE,
        );
        bar(d, [x - 76., y + 14., 152., 5.], fraction(s), color);
        let (key, _) = host.mod_key(MOD_ID, "give_up").unwrap_or_default();
        let button = match key.strip_prefix("key.keyboard.") {
            Some(short) if short.len() == 1 => Text::literal(short.to_uppercase()),
            _ => Text::translate(key, Vec::new()),
        };
        line(
            host,
            d,
            &message("give_up", vec![button]),
            y + 26.,
            0xffd5dae0,
        );
        if c.giving > 0 {
            bar(
                d,
                [x - 32., y + 39., 64., 2.],
                c.giving as f32 / GIVE_UP as f32,
                c.waiting | 0xff000000,
            );
        }
    } else if let Some(s) = c.shown.values().find(|s| s.by == Some(c.me)) {
        bar(
            d,
            [x - 32., h / 2. + 14., 64., 3.],
            fraction(s),
            c.helping | 0xff000000,
        );
    }
}
fn line(host: &dyn ClientHost, draw: &mut dyn DrawContext, text: &Text, y: f32, colour: u32) {
    let Ok(text) = host.text_string(text) else {
        return;
    };
    let x = ((draw.size()[0] - draw.text_width(&text)) / 2.0).round();
    draw.text(&text, [x, y.round()], colour, true);
}

fn bar(draw: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], full: f32, colour: u32) {
    draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], SHADE);
    draw.fill([x, y, w * full.clamp(0.0, 1.0), h], colour);
}
pub fn pose(event: &mut LivingModelPosedEvent<'_>) {
    if !event.layer.starts_with("minecraft:player") {
        return;
    }
    let c = lock(&CLIENT);
    let Some(down) = c.shown.get(&event.entity.id) else {
        return;
    };
    let seconds = event.entity.age / 20.0;
    let slow = (seconds * 1.2 * std::f32::consts::TAU / 6.0 * 5.0).sin();
    // up in the air and to the side, or on the friend's shoulder
    let (raised, aside) = if down.by.is_some() {
        (-110.0, -10.0)
    } else {
        (-172.0 + slow * 10.0, -12.0 - slow * 16.0)
    };
    // where the part hangs, and how it is turned: x, y, z in degrees
    let parts: [(&str, [f32; 3], [f32; 3]); 5] = [
        ("body", [0.0, 13.37, 8.34], [-44.0, 0.0, 0.0]),
        ("right_arm", [-5.0, 14.81, 6.95], [raised, 0.0, aside]),
        ("left_arm", [5.0, 14.81, 6.95], [-78.0, 0.0, 26.0]),
        ("right_leg", [-1.9, 22.0, 0.0], [-90.0, 7.0, 0.0]),
        ("left_leg", [1.9, 22.0, 0.0], [-90.0, -9.0, 0.0]),
    ];
    if let Some(mut head) = event.model.pose_by_name("head") {
        (head.x, head.y, head.z) = (0.0, 13.37, 8.34);
        let _ = event.model.set_pose_by_name("head", head);
    }
    for (name, at, turned) in parts {
        let Some(mut pose) = event.model.pose_by_name(name) else {
            continue;
        };
        [pose.x, pose.y, pose.z] = at;
        [pose.x_rot, pose.y_rot, pose.z_rot] = turned.map(f32::to_radians);
        let _ = event.model.set_pose_by_name(name, pose);
    }
}
