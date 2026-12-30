use crate::server::{MUSKET, RECHARGE, SNOW, SONAR};
use crate::{Gun, Stage, feel, hook, lock};
use mod_api::*;
use std::sync::Mutex;
/// Ticks that a scan lasts.
pub const SCAN: u32 = 200;
/// How far the sonar shows the living, in blocks.
pub const SONAR_REACH: f64 = 48.;
#[derive(Default)]
struct Animation {
    item: String,
    age: u32,
    time: u32,
    shot: Option<(Gun, u32)>,
    scan: u32,
    recharge: u32,
    aim: f32,
    last_aim: f32,
    winding: f32,
    last_winding: f32,
    follow: f32,
    last_follow: f32,
    down: bool,
    kick: f64,
}
static ANIM: Mutex<Option<Animation>> = Mutex::new(None);
pub fn reset() {
    lock(&ANIM).take();
}
pub enum InHands {
    Gun(Gun, feel::Moment),
    Hook {
        chain: bool,
        rope: feel::Rope,
        out: bool,
    },
}
pub fn held(h: &dyn ClientHost) -> Option<String> {
    let stack = h.local_held_stack(Hand::Main)?;
    let id = stack.item().id(h).to_string();
    Some(id.strip_prefix("toysandgadgets:")?.to_owned())
}
/// Racks and shelves of any mod list themselves in this tag to take a tool.
fn on_display(h: &dyn ClientHost) -> bool {
    let Some(CrosshairTarget::Block { pos, .. }) = h.crosshair_target() else {
        return false;
    };
    let level = h.client_session().client_level();
    let state = level.and_then(|level| level.block_state(h, [pos.x, pos.y, pos.z]));
    state.and_then(|state| h.block_in_tag(state.block(), "c:item_displays")) == Some(true)
}
pub fn click(h: &mut dyn ClientHost, mut c: ClickInput) -> Option<ClickInput> {
    let item = held(h).unwrap_or_default();
    let mut changed = false;
    if (c.attack_clicks > 0 || c.attack_down) && hook::attacked() {
        c.attack_clicks = 0;
        c.attack_down = false;
        changed = true
    }
    if (c.use_clicks > 0 || c.use_down) && !on_display(h) {
        let first = {
            let mut m = lock(&ANIM);
            let a = m.get_or_insert_default();
            let first = !a.down || c.use_clicks > 0;
            a.down = true;
            first
        };
        match item.as_str() {
            "grappling_hook" | "chain_grappling_hook" => {
                if first {
                    hook::used(&item)
                }
            }
            "glider" => {
                if first {
                    if h.local_is_on_ground() {
                        crate::server::send(h, crate::server::EQUIP);
                    } else {
                        crate::gear::toggle()
                    }
                }
            }
            "hand_sonar" => {
                if first {
                    crate::server::send(h, SONAR)
                }
            }
            "musket" => {
                if first {
                    crate::server::send(h, MUSKET)
                }
            }
            "snow_launcher" => {
                if first || crate::now(h) % 5 == 0 {
                    crate::server::send(h, SNOW)
                }
            }
            _ => return changed.then_some(c),
        }
        c.use_clicks = 0;
        c.use_down = false;
        changed = true;
    }
    changed.then_some(c)
}
pub fn accepted(action: u8) {
    let mut m = lock(&ANIM);
    let a = m.get_or_insert_default();
    a.kick = match action {
        MUSKET => 4.,
        SNOW => 1.5,
        _ => 0.,
    };
    match action {
        MUSKET => a.shot = Some((Gun::Musket, 0)),
        SNOW => a.shot = Some((Gun::SnowLauncher, 0)),
        SONAR => {
            a.scan = SCAN;
            a.recharge = RECHARGE
        }
        _ => {}
    }
}
pub fn tick(h: &dyn ClientHost) {
    crate::gear::age_remote(h);
    let item = held(h).unwrap_or_default();
    let kick = lock(&ANIM)
        .as_mut()
        .map_or(0., |a| std::mem::take(&mut a.kick));
    if kick > 0.
        && let Some(turn) = h.local_player().and_then(|p| p.entity().rotation(h))
    {
        hook::push(
            crate::maths::direction(crate::heading_of(turn[0]), f64::from(turn[1]).to_radians())
                .map(|x| -kick * x),
        );
    }
    let mut m = lock(&ANIM);
    let a = m.get_or_insert_default();
    if a.item != item {
        a.age = 0;
        a.item = item
    }
    a.age = a.age.saturating_add(1);
    a.time = a.time.wrapping_add(1);
    if let Some((_, age)) = &mut a.shot {
        *age = age.saturating_add(1)
    }
    a.scan = a.scan.saturating_sub(1);
    a.recharge = a.recharge.saturating_sub(1);
    if !h.mapping("key.use").ok().flatten().is_some_and(|k| k.down) {
        a.down = false
    }
    a.last_aim = a.aim;
    let launcher = hook::launcher();
    a.last_follow = a.follow;
    a.follow = (a.follow + if launcher.holds { 0.2 } else { -0.2 }).clamp(0., 0.8);
    a.last_winding = a.winding;
    a.winding = (a.winding + if launcher.out { 0.25 } else { -0.25 }).clamp(0., 1.);
    a.aim = (a.aim
        + if h
            .mapping("key.sneak")
            .ok()
            .flatten()
            .is_some_and(|k| k.down)
        {
            0.2
        } else {
            -0.2
        })
    .clamp(0., 1.);
}
pub fn both_hands(item: &str) -> bool {
    matches!(
        item,
        "grappling_hook" | "chain_grappling_hook" | "musket" | "snow_launcher"
    )
}
fn loading(gun: Gun, mut ticks: f32) -> Option<(Stage, f32)> {
    if ticks < 0. {
        return None;
    }
    for &(stage, duration) in crate::tuning::stages(gun) {
        if ticks < duration as f32 {
            return Some((stage, ticks / duration as f32));
        }
        ticks -= duration as f32;
    }
    None
}
/// Ticks, with the part of the one that is shown.
pub fn clock(partial: f32) -> f64 {
    lock(&ANIM).as_ref().map_or(0., |a| f64::from(a.time)) + f64::from(partial)
}
/// `item` may be one that the hand is still putting away.
pub fn in_hands(item: &str, partial: f32) -> Option<InHands> {
    let m = lock(&ANIM);
    let a = m.as_ref()?;
    let taken = (a.age as f32 + partial) * 0.05;
    let time = (a.time as f32 + partial) * 0.05;
    if let Some(kind) = hook::rope_of(item) {
        let l = hook::launcher();
        let crank = (l.spin[0] + (l.spin[1] - l.spin[0]) * partial as f64).to_degrees() as f32;
        return Some(InHands::Hook {
            chain: kind == crate::Rope::Chain,
            out: l.out,
            rope: feel::Rope {
                shot: (l.fired < 15 && l.out).then_some((l.fired as f32 + partial) * 0.05),
                taken,
                time,
                load: l.load as f32,
                crank,
                follows: feel::mix(a.last_follow, a.follow, partial),
                winds: feel::mix(a.last_winding, a.winding, partial),
                ..Default::default()
            },
        });
    }
    let gun = match item {
        "snow_launcher" => Gun::SnowLauncher,
        "musket" => Gun::Musket,
        _ => return None,
    };
    let ticks = a
        .shot
        .filter(|(g, _)| *g == gun)
        .map(|(_, n)| n as f32 + partial);
    let mut m = gun_moment(gun, ticks);
    m.taken = taken;
    m.time = time;
    m.aim = feel::mix(a.last_aim, a.aim, partial);
    Some(InHands::Gun(gun, m))
}
pub(super) fn gun_moment(gun: Gun, ticks: Option<f32>) -> feel::Moment {
    let load = ticks.and_then(|t| loading(gun, t - 2.));
    let lowered = ticks.map_or(0., |t| {
        feel::ease(t, 1., 5.)
            * (1.
                - feel::ease(
                    t,
                    crate::server::delay(gun) as f32 - 5.,
                    crate::server::delay(gun) as f32,
                ))
    });
    feel::Moment {
        load,
        lowered,
        ready: ticks.is_none_or(|t| t >= crate::server::delay(gun) as f32),
        shot: ticks.map(|t| t * 0.05),
        loaded: ticks.map(|t| (t - crate::server::delay(gun) as f32) * 0.05),
        ..Default::default()
    }
}
pub fn lamps() -> u32 {
    lock(&ANIM)
        .as_ref()
        .map_or(5, |a| (RECHARGE - a.recharge) * 5 / RECHARGE)
}
pub fn scan() -> u32 {
    lock(&ANIM).as_ref().map_or(0, |a| a.scan)
}
/// Seconds since the scan that is still going on was started.
pub fn scanned(partial: f32) -> Option<f32> {
    let left = scan();
    (left > 0).then(|| ((SCAN - left) as f32 + partial) * 0.05)
}
pub fn outline(h: &dyn ClientHost, e: &mut EntityOutlineEvent<'_>) {
    if scan() == 0 {
        return;
    }
    let (Some(p), Some(who)) = (h.local_player(), h.entity(e.entity_id)) else {
        return;
    };
    if who == p.entity() || !crate::lives(h, who) || who.spectator(h) == Some(true) {
        return;
    }
    if let (Some(a), Some(b)) = (p.entity().position(h), who.position(h))
        && hook::distance(a, b) <= SONAR_REACH
    {
        *e.outline = Some(0x55ffdb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_next_shot_waits_for_the_last_animation_frame() {
        for (gun, ticks) in [(Gun::Musket, 42), (Gun::SnowLauncher, 12)] {
            assert_eq!(crate::server::delay(gun), ticks);
            assert!(loading(gun, -0.5).is_none());
            assert!(loading(gun, ticks as f32 - 2.5).is_some());
            assert!(loading(gun, ticks as f32 - 2.).is_none());
        }
    }
}
