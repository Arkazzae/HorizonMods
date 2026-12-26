use crate::{
    claws::Claws,
    escape,
    mob_models::{self, Crossing},
};
use mod_api::{Compound, EntityRef, LevelRef, LivingRef, PlayerRef, ServerHost, Tag};
use std::sync::Mutex;

const KIND: &str = "heknockstwice:krampus";
struct Hunt {
    id: u32,
    who: u128,
    postman: bool,
    started: i64,
    claws: Claws,
    carrying: Option<Carry>,
}
struct Carry {
    since: i64,
    base: [f64; 3],
    heading: f32,
    home: [f64; 3],
}
static HUNTS: Mutex<Vec<Hunt>> = Mutex::new(Vec::new());
static ARRIVALS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub fn reset() {
    HUNTS.lock().unwrap().clear();
    ARRIVALS.lock().unwrap().clear();
}
pub fn joined(id: u32, kind: &str) {
    if kind == KIND {
        ARRIVALS.lock().unwrap().push(id);
    }
}
pub fn stop(host: &mut dyn ServerHost, p: PlayerRef) {
    let h = {
        let mut all = HUNTS.lock().unwrap();
        all.iter()
            .position(|h| h.who == p.uuid())
            .map(|i| all.swap_remove(i))
    };
    if let Some(h) = h
        && let Some(e) = host.entity(h.id)
    {
        e.discard(host);
    }
}
fn ground(host: &dyn ServerHost, l: LevelRef, [x, y, z]: [f64; 3]) -> Option<[f64; 3]> {
    for d in [0., 1., -1., 2., -2., 3., -3., -4.] {
        let y = y.floor() + d;
        if l.has_collisions(
            host,
            [x - 0.7, y + 0.02, z - 0.7, x + 0.7, y + 3.22, z + 0.7],
        ) == Some(false)
            && l.has_collisions(
                host,
                [x - 0.3, y - 0.4, z - 0.3, x + 0.3, y - 0.01, z + 0.3],
            ) == Some(true)
        {
            return Some([x, y, z]);
        }
    }
    None
}

fn window(host: &dyn ServerHost, l: LevelRef, [x, y, z]: [f64; 3]) -> Option<[f64; 3]> {
    for [dx, dz] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
        for i in 1..=7 {
            let at = [x + dx * i as f64, y + 1.6, z + dz * i as f64].map(|v| v.floor() as i32);
            let Some(name) = l
                .block_state(host, at)
                .and_then(|s| host.block_state_string(s))
            else {
                break;
            };
            let id = name.split('[').next()?;
            if id.ends_with("air") {
                continue;
            }
            if id.ends_with("glass") || id.ends_with("glass_pane") {
                let outside = [
                    at[0] as f64 + 0.5 + dx * 1.48,
                    y,
                    at[2] as f64 + 0.5 + dz * 1.48,
                ];
                if let Some(p) = ground(host, l, outside) {
                    return Some(p);
                }
            }
            break;
        }
    }
    None
}

pub fn start(host: &mut dyn ServerHost, p: PlayerRef, postman: bool, manual: bool, watch: bool) {
    let player = p.entity();
    let Some(l) = player.level(host) else { return };
    if l.dimension().id(host).as_deref() != Some("minecraft:overworld") {
        return;
    }
    let Some([x, y, z]) = player.position(host) else {
        return;
    };
    let [dx, _, dz] = player.view_vector(host).unwrap_or([0., 0., 1.]);
    let angle = dx.atan2(dz) + if manual { 0. } else { std::f64::consts::PI };
    let dist = if manual { 6. } else { 15. };
    let Some(at) = postman
        .then(|| window(host, l, [x, y, z]))
        .flatten()
        .or_else(|| {
            (0..12).find_map(|i| {
                let a = angle + i as f64 * std::f64::consts::PI / 6.;
                ground(host, l, [x + dist * a.sin(), y, z + dist * a.cos()])
            })
        })
    else {
        return;
    };
    stop(host, p);
    let data = Compound::from([("NoAI".into(), Tag::Byte(1))]);
    let Some(id) = host.summon(l.dimension_id(), KIND, at, data) else {
        return;
    };
    let Some(e) = host.entity(id) else { return };
    if let Some(m) = host.mob(e) {
        m.set_no_ai(host, true);
        m.set_navigation_ticks(host, true);
    }
    face(host, e, (at[0] - x).atan2(z - at[2]).to_degrees() as f32);
    let _ = mob_models::look(host, e, |look| {
        look.skin = if postman { "postman" } else { "sack" }.into()
    });
    let _ = mob_models::play(host, e, "stare");
    HUNTS.lock().unwrap().push(Hunt {
        id,
        who: p.uuid(),
        postman,
        started: l.game_time(host).unwrap_or(0),
        claws: {
            let mut claws = Claws::default();
            claws.watch_once = watch;
            claws
        },
        carrying: None,
    });
}

fn face(host: &mut dyn ServerHost, e: EntityRef, yaw: f32) {
    e.set_rotation(host, yaw, 0.);
    let _ = e.set_body_yaw(host, yaw);
    e.set_head_yaw(host, yaw);
}
fn advance(
    host: &mut dyn ServerHost,
    l: LevelRef,
    h: &mut Hunt,
    e: EntityRef,
    p: PlayerRef,
    now: i64,
) -> bool {
    let player = p.entity();
    let Some(at) = e.position(host) else {
        return false;
    };
    let Some(target) = player.position(host) else {
        return false;
    };
    let age = now - h.started;
    let dx = target[0] - at[0];
    let dz = target[2] - at[2];
    let dist = dx.hypot(dz);
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    if let Some(carry) = &mut h.carrying {
        let step = now - carry.since;
        let heading = carry.heading;
        let wait = if h.postman { 55 } else { 24 };
        if step <= wait + 16
            && (player.level(host) != Some(l)
                || player.is_alive(host) != Some(true)
                || p.is_creative(host) != Some(false)
                || p.is_spectator(host) != Some(false)
                || player.vehicle(host).is_none_or(|v| v.id() != h.id)
                    && !player.start_riding(host, e, true))
        {
            return false;
        }
        if step == 0 {
            return true;
        }
        let (sin, cos) = f64::from(heading).to_radians().sin_cos();

        if step < 55 && h.postman {
            face(host, e, heading);
            let _ = mob_models::play(host, e, "walk");
            e.set_velocity(host, [-0.14 * sin, 0., 0.14 * cos]);
        }

        if step == wait {
            carry.base = at;
            let center = [at[0] - 2.4 * sin, at[2] + 2.4 * cos];
            let _ = mob_models::look(host, e, |look| {
                look.into_tear = Some(Crossing {
                    start: now + 18,
                    original: if h.postman { heading } else { heading - 180. },
                    heading,
                    plane_yaw: heading,
                    center: center.map(|v| v as f32),
                    approach: 2.4,
                })
            });
            let _ = mob_models::play(host, e, "fit");
            e.set_velocity(host, [0.; 3]);
        }
        if step == wait + 16 {
            player.stop_riding(host);
            escape::enter(host, p, false, Some(carry.home));
        }
        if step > wait + 18 {
            // The plane masks each bone as it crosses. Keep the centre of the seam still.
            let distance = (step - wait - 18) as f64 * 0.16;
            let base = carry.base;
            let position = [base[0] - distance * sin, base[1], base[2] + distance * cos];
            e.teleport_to(host, position, Some([heading, 0.]));
        }
        return step < wait + 46;
    }
    if age > 2400
        || dist > 70.
        || player.level(host) != Some(l)
        || player.is_alive(host) != Some(true)
        || p.is_spectator(host) == Some(true)
    {
        return false;
    }
    if h.postman && h.claws.tick(host, l, e, now, Some(target), age > 32) {
        return true;
    }
    face(host, e, yaw);
    if age < 32 {
        return true;
    }
    if dist < 1.85
        && (target[1] - at[1]).abs() < 1.55
        && LivingRef::new(e).has_line_of_sight(host, player) == Some(true)
        && p.is_creative(host) == Some(false)
    {
        if let Some(m) = host.mob(e) {
            m.stop(host);
        }
        if player.start_riding(host, e, true) {
            if h.postman {
                let _ = mob_models::look(host, e, |l| l.wears = Some(vec!["sack".into()]));
            }
            let _ = mob_models::play(host, e, "attack");
            crate::dread::moment(host, p, Some(e.id()), now);
            h.carrying = Some(Carry {
                since: now,
                base: at,
                heading: yaw + 180.,
                home: target,
            });
        }
    } else if age % 5 == 0 {
        if let Some(m) = host.mob(e) {
            let _ = m.move_to(host, target, 1.35);
        }
        if mob_models::playing(host, e) != "chase" {
            let _ = mob_models::play(host, e, "chase");
        }
    }
    true
}

pub fn tick(host: &mut dyn ServerHost, l: LevelRef) {
    let now = l.game_time(host).unwrap_or(0);
    let pending = std::mem::take(&mut *ARRIVALS.lock().unwrap());
    // Encounters last one session. Remove stranded entities after a world reload.
    for id in pending {
        if !HUNTS.lock().unwrap().iter().any(|h| h.id == id)
            && let Some(e) = host.entity(id)
        {
            e.discard(host);
        }
    }
    let day = l.day_time(host).unwrap_or(0);
    let night = (13500..22500).contains(&(day % 24000));
    if night && now % 1200 == 0 {
        for p in host.players().server_players() {
            let roll = (p.uuid() as u64 ^ (now / 1200) as u64).wrapping_mul(0x9e3779b97f4a7c15);
            if roll >> 61 == 0
                && p.is_creative(host) == Some(false)
                && p.is_spectator(host) == Some(false)
                && p.entity().is_alive(host) == Some(true)
                && !HUNTS.lock().unwrap().iter().any(|h| h.who == p.uuid())
            {
                start(host, p, roll & 3 != 0, false, false);
            }
        }
    }
    let mut list = std::mem::take(&mut *HUNTS.lock().unwrap());
    if list.is_empty() {
        return;
    }
    let players = host.players().server_players();
    list.retain_mut(|h| {
        let Some(e) = host.entity(h.id) else {
            return false;
        };
        if e.is_alive(host) != Some(true) {
            return false;
        }
        if let Some(&p) = players.iter().find(|p| p.uuid() == h.who)
            && advance(host, l, h, e, p, now)
        {
            return true;
        }
        e.discard(host);
        false
    });
    HUNTS.lock().unwrap().extend(list);
}
