mod bridge;
mod door;
mod doubt;
mod gate;
mod mind;
mod night;
mod perch;
mod route;
mod sack;
mod sack_spider;
mod walk;
use mind::{Mind, Phase, distance};
pub use night::{knocked, rest, wake};
use route::{gaze, high};
type Point = [f64; 3];
use crate::{
    achievements::earn,
    claws::Claws,
    escape,
    mob_models::{self, Crossing},
    server_activity::fallen,
};
use mod_api::{Compound, EntityRef, LevelRef, LivingRef, PlayerRef, ServerHost, Tag};
use std::sync::Mutex;

const KIND: &str = "heknockstwice:krampus";
struct Hunt {
    id: u32,
    who: u128,
    postman: bool,
    inside: bool,
    gate: Option<gate::Watch>,
    snare: Option<sack::Snare>,
    rush: Option<i64>,
    entry: Option<door::Entry>,
    visitor: bool,
    started: i64,
    claws: Claws,
    bridge: bridge::Bridge,
    perch: Option<perch::Perch>,
    hang_once: bool,
    doubt: Option<doubt::Doubt>,
    mind: Mind,
    walk: walk::Walk,
    outward: [f64; 2],
    carrying: Option<Carry>,
}
struct Carry {
    since: i64,
    base: [f64; 3],
    heading: f32,
    home: [f64; 3],
}
impl Hunt {
    /// The Postman is after a player who could still get away.
    fn pursues(&self) -> bool {
        self.postman && !self.inside && self.carrying.is_none() && self.mind.pursues()
    }
}
static HUNTS: Mutex<Vec<Hunt>> = Mutex::new(Vec::new());
static ARRIVALS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub fn reset() {
    HUNTS.lock().unwrap().clear();
    ARRIVALS.lock().unwrap().clear();
}
pub fn joined(id: u32, kind: &str) {
    if kind == KIND || kind == door::ID {
        ARRIVALS.lock().unwrap().push(id);
    }
}
pub fn mining(host: &dyn ServerHost, who: u128, pos: [i32; 3]) {
    let mut list = HUNTS.lock().unwrap();
    let Some(h) = list
        .iter_mut()
        .find(|h| h.who == who && h.carrying.is_none())
    else {
        return;
    };
    let Some(e) = host.entity(h.id) else { return };
    let Some(l) = e.level(host) else { return };
    if host.player(who).and_then(|p| p.entity().level(host)) != Some(l) {
        return;
    }
    if let Some((now, at)) = l.game_time(host).zip(e.position(host)) {
        h.mind.mining(now, at, pos.map(|v| v as f64 + 0.5));
    }
}
pub fn busy(p: PlayerRef) -> bool {
    HUNTS.lock().unwrap().iter().any(|h| h.who == p.uuid())
}
pub fn stop(host: &mut dyn ServerHost, p: PlayerRef) {
    crate::visions::clear(host, p);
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
// A lake bed has support and collision-free headroom. Check the occupied cells,
// including flowing fluids and waterlogged blocks, but allow water below a pier.
fn dry([x, y, z]: Point, amount: impl Fn([i32; 3]) -> Option<u8>) -> bool {
    let columns = |v: f64| (v - 0.7).floor() as i32..(v + 0.7).ceil() as i32;
    (y.floor() as i32..(y + 3.2).ceil() as i32)
        .all(|b| columns(x).all(|a| columns(z).all(|c| amount([a, b, c]) == Some(0))))
}

fn ground(host: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> Option<Point> {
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
            && dry([x, y, z], |pos| l.fluid_state(host, pos).map(|f| f.amount))
        {
            return Some([x, y, z]);
        }
    }
    None
}

fn window(host: &dyn ServerHost, l: LevelRef, [x, y, z]: Point, view: Point) -> Option<Point> {
    let mut directions = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
    let alignment = |[dx, dz]: [f64; 2]| dx * view[0] + dz * view[2];
    directions.sort_by(|a, b| alignment(*b).total_cmp(&alignment(*a)));
    for [dx, dz] in directions {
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
                if let Some(p) = ground(host, l, outside)
                    && route::glass(host, l, route::face(p, Phase::Visit), high([x, y, z], 1.62))
                {
                    return Some(p);
                }
            }
            break;
        }
    }
    None
}

pub fn start(host: &mut dyn ServerHost, p: PlayerRef, action: &str, manual: bool) -> bool {
    let player = p.entity();
    if fallen(host, p.uuid()) {
        return false;
    }
    let Some(l) = player.level(host) else {
        return false;
    };
    let inside = matches!(action, "pursuit" | "gate" | "rush");
    let Some(dimension) = l.dimension().id(host) else {
        return false;
    };
    let allowed = if inside {
        crate::realm::owner(&dimension) == Some(p.uuid())
    } else {
        dimension == "minecraft:overworld"
    };
    if !allowed {
        return false;
    }
    let Some(target @ [x, _, z]) = player.position(host) else {
        return false;
    };
    let now = l.game_time(host).unwrap_or_default();
    let view = player.view_vector(host).unwrap_or([0., 0., 1.]);
    let side = if (now as u64 ^ (now / 1200) as u64 ^ p.uuid() as u64) & 1 == 0 {
        1.
    } else {
        -1.
    };
    let window = matches!(action, "visit" | "watch") || action == "postman" && manual;
    let pane = window
        .then(|| self::window(host, l, target, view))
        .flatten();
    let entry = if action == "intruder" {
        let Some(entry) = door::find(host, l, target) else {
            return false;
        };
        Some(entry)
    } else {
        None
    };
    let above = if action == "perch" || (!manual && action == "ceiling") {
        perch::find(host, l, target, view)
    } else {
        None
    };
    if action == "perch" && above.is_none() {
        return false;
    }
    let phase = match action {
        "perch" | "ceiling" if above.is_some() => Phase::Observe,
        "gate" | "doubt" => Phase::Observe,
        "intruder" => Phase::Observe,
        "bridge" | "pursuit" | "rush" => Phase::Chase,
        "visit" if pane.is_none() => return false,
        "visit" => Phase::Visit,
        "postman" | "watch" if pane.is_some() => Phase::Visit,
        "watch" | "observe" => Phase::Observe,
        "stalk" => Phase::Stalk,
        "feint" => Phase::Feint,
        "ambush" => Phase::Ambush,
        "postman" | "sack" => Phase::Chase,
        _ => return crate::visions::start(host, l, p, action, now, side, manual),
    };
    let Some(at) = entry
        .as_ref()
        .map(|d| d.start)
        .or(above)
        .or(pane)
        .or_else(|| {
            if action == "gate" {
                return gate::place(host, l);
            }
            route::place(
                host,
                l,
                target,
                if action == "bridge" {
                    view.map(|v| -v)
                } else {
                    view
                },
                if action == "sack" && !manual {
                    Phase::Ambush
                } else {
                    phase
                },
                manual && !inside && action != "bridge",
                side,
            )
        })
    else {
        return false;
    };
    let postman = action != "sack";
    let watch = matches!(phase, Phase::Observe | Phase::Ambush) || action == "watch";
    stop(host, p);
    let data = Compound::from([("NoAI".into(), Tag::Byte(1))]);
    let kind = if entry.is_some() { door::ID } else { KIND };
    let Some(id) = host.summon(l.dimension_id(), kind, at, data) else {
        return false;
    };
    let Some(e) = host.entity(id) else {
        return false;
    };
    if let Some(m) = host.mob(e) {
        m.set_no_ai(host, true);
        m.set_navigation_ticks(host, true);
    }
    let yaw = (at[0] - x).atan2(z - at[2]).to_degrees() as f32;
    face(host, e, yaw);
    let outward = if (at[0] - x).abs() > (at[2] - z).abs() {
        [(at[0] - x).signum(), 0.]
    } else {
        [0., (at[2] - z).signum()]
    };
    let _ = mob_models::look(host, e, |look| {
        look.skin = if postman { "postman" } else { "sack" }.into()
    });
    let _ = mob_models::play(
        host,
        e,
        if !postman {
            "sack_fold"
        } else if action == "gate" {
            "post_gate"
        } else if entry.is_some() {
            "walk"
        } else {
            "stare"
        },
    );
    if !manual && matches!(phase, Phase::Chase | Phase::Ambush | Phase::Feint) {
        night::rest(host, p, 1);
    }
    let seed = (now as u64 ^ (u64::from(id) << 32))
        .wrapping_mul(0x9e3779b97f4a7c15)
        .rotate_left(17);
    let doubt = action == "doubt"
        || (!manual && matches!(action, "observe" | "stalk" | "ambush") && seed % 3 != 0);
    if above.is_some() {
        e.set_no_gravity(host, true);
    }
    HUNTS.lock().unwrap().push(Hunt {
        perch: above.map(|_| perch::Perch::new(now, yaw, true, seed)),
        hang_once: postman && !matches!(action, "rush" | "gate") && seed % 2 == 0,
        doubt: doubt.then(|| doubt::Doubt::new(seed >> 8, now)),
        id,
        who: p.uuid(),
        postman,
        inside,
        snare: (!postman).then(|| sack::Snare::new(seed, yaw)),
        gate: (action == "gate").then(|| gate::Watch::new(yaw)),
        rush: (action == "rush").then_some(now),
        visitor: entry.is_some(),
        entry,
        started: now,
        bridge: bridge::Bridge::new(now as u64 ^ (u64::from(id) << 32), action == "bridge"),
        mind: Mind::new(phase, target, now, side),
        walk: walk::Walk::new(at, yaw, postman),
        outward,
        claws: {
            let mut claws = Claws::default();
            claws.watch_once = watch;
            claws
        },
        carrying: None,
    });
    true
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
    // Whoever Lifeline keeps on the ground must stay within reach of a friend.
    let down = fallen(host, p.uuid());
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
            && (down
                || player.level(host) != Some(l)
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

        if !h.postman && step == 19 {
            e.play_sound(host, "minecraft:item.bundle.insert", 1.4, 0.5);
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
            if !h.postman {
                earn(host, p, "heknockstwice:sack");
            }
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
    if dist > 70.
        && !down
        && h.pursues()
        && player.level(host) == Some(l)
        && player.is_alive(host) == Some(true)
        && p.is_creative(host) == Some(false)
    {
        earn(host, p, "heknockstwice:lost");
    }
    if down
        || dist > 70.
        || player.level(host) != Some(l)
        || player.is_alive(host) != Some(true)
        || p.is_spectator(host) == Some(true)
    {
        return false;
    }
    if let Some(entry) = &h.entry {
        if let Some(keep) = entry.walk(host, l, e, at, age) {
            return keep;
        }
        e.set_velocity(host, [0.; 3]);
        face(host, e, yaw);
        h.entry = None;
        h.claws.watch_once = true;
        h.mind.since = now;
        h.mind.last = target;
        h.mind.until = now + 95;
    }
    if let Some(watch) = &mut h.gate {
        if watch.wait(host, e, now, at, target, yaw) {
            return true;
        }
        h.gate = None;
        h.rush = Some(now);
        h.claws.watch_once = false;
        h.mind = Mind::new(Phase::Chase, target, now, h.mind.side);
        h.walk.pause(host, e, at);
        let _ = mob_models::play(host, e, "chase");
    }
    if let Some(start) = h.rush {
        let dt = now - start;
        if dt < 38 && dt % 5 == 0 {
            e.play_sound(
                host,
                "minecraft:block.deepslate.step",
                1.3,
                if dt % 10 == 0 { 0.64 } else { 0.8 },
            );
        }
    }
    let mind = &mut h.mind;
    let eye = player.eye_position(host).unwrap_or(high(target, 1.62));
    let face_pos = if h.perch.is_some() {
        high(at, 2.02)
    } else {
        route::face(at, mind.phase)
    };
    let clear = LivingRef::new(e).has_line_of_sight(host, player) == Some(true);
    let visual = clear || mind.phase == Phase::Visit && route::glass(host, l, face_pos, eye);
    let watching = visual
        && player
            .view_vector(host)
            .is_some_and(|v| gaze(eye, v, face_pos) > 0.88);
    let d = distance(at, target);
    let quiet =
        player.is_crouching(host) == Some(true) || player.is_shift_key_down(host) == Some(true);
    let visible = visual
        && (!mind.dangerous
            || mind::sight(
                d,
                l.brightness(
                    host,
                    mod_api::LightLayer::Block,
                    eye.map(|v| v.floor() as i32),
                )
                .unwrap_or(0),
                quiet,
                mind.phase == Phase::Chase,
            ));
    if let Some(snare) = &mut h.snare {
        use sack::Action;
        let sight = sack::Sight {
            visible,
            quiet,
            watching,
            distance: d,
        };
        match snare.watch(age, sight) {
            Action::Leave => return false,
            action @ (Action::Wait | Action::Rise) => {
                if action == Action::Rise {
                    let _ = mob_models::play(host, e, "sack_rise");
                    e.play_sound(host, "minecraft:item.bundle.remove_one", 1.4, 0.52);
                }
                if visible {
                    mind.last = target;
                    mind.seen = now;
                    if age % 3 == 0 || action == Action::Rise {
                        snare.gaze(host, e, yaw);
                    }
                }
                if age == 13 {
                    e.play_sound(host, "minecraft:block.tripwire.click_on", 0.72, 0.55);
                }
                return true;
            }
            _ => {}
        }
    }
    let noise = if !visible && mind.dangerous && d <= 15. {
        let [vx, _, vz] = player.velocity(host).unwrap_or_default();
        let range = mind::hearing(
            vx.hypot(vz),
            quiet,
            player.is_sprinting(host) == Some(true),
            player.on_ground(host) == Some(true),
        );
        (d < range * if clear { 1. } else { 0.65 }).then_some(target)
    } else {
        None
    };
    if let Some(perch) = &mut h.perch {
        match perch.tick(host, l, e, now, at, eye, watching) {
            perch::Action::Hold => return true,
            perch::Action::Vanish => return false,
            perch::Action::Fall => {
                if perch.quiet {
                    mind.enter(Phase::Retreat, now);
                }
                h.claws.drop_from_roof(now);
                h.perch = None;
                let _ = mob_models::play(host, e, "listen");
                return true;
            }
        }
    }
    if let Some(doubt) = &mut h.doubt {
        if let Some(moving) = doubt.moving(now, watching, d < 4.2) {
            if visible {
                mind.last = target;
                mind.seen = now;
            }
            if moving && distance(at, mind.last) > 3. {
                h.walk.step(host, e, mind, at, mind.last, now);
                let _ = mob_models::play(host, e, "walk");
            } else {
                h.walk.pause(host, e, at);
                let _ = mob_models::play(host, e, "post_watch");
                if visible && now % 3 == 0 {
                    let delta =
                        (e.body_yaw(host).unwrap_or(yaw) - yaw + 180.).rem_euclid(360.) - 180.;
                    let pitch = (at[1] + 2.9 - eye[1]).atan2(dist).to_degrees() as f32;
                    let _ = mob_models::look(host, e, |l| l.gaze = [delta as i16, pitch as i16]);
                }
            }
            return true;
        }
        h.doubt = None;
        h.walk.pause(host, e, at);
        mind.enter(
            if mind.dangerous {
                Phase::Ambush
            } else {
                Phase::Hide
            },
            now,
        );
    }
    if h.visitor {
        if now >= mind.until {
            return false;
        }
        if visible {
            mind.last = target
        }
        h.claws.tick(host, l, e, now, Some(mind.last), false);
        return true;
    }
    let before = mind.phase;
    let pursued = h.postman && !h.inside && mind.pursues();
    if !mind.tick(now, at, visible.then_some(target), noise, watching) {
        return false;
    }
    if pursued && mind.phase == Phase::Retreat && p.is_creative(host) == Some(false) {
        earn(host, p, "heknockstwice:lost");
    }
    use Phase::*;
    let phase = mind.phase;
    let elapsed = now - mind.since;
    let chasing = phase == Chase;
    if before != phase || !matches!(phase, Chase | Visit | Observe | Ambush) {
        h.claws.release(host, e);
    }
    if before != phase {
        h.bridge.interrupt();
        h.claws.watch_once = phase == Ambush;
        h.walk.pause(host, e, at);
        if phase == Circle
            && let Some((corner, exit)) = route::facade(host, l, at, h.outward, mind.side)
        {
            mind.goal = Some(corner);
            mind.corner = exit;
        }
    }
    if let Some(snare) = &mut h.snare
        && snare.walking()
        && snare
            .spider
            .tick(host, e, l, now, at, mind, &mut h.walk, visible)
    {
        return true;
    }
    if matches!(phase, Observe | Visit | Ambush) {
        if !h.claws.tick(host, l, e, now, Some(mind.last), false)
            && let Some(m) = host.mob(e)
        {
            m.stop(host);
        }
        return true;
    }
    if chasing && age < 32 && h.rush.is_none() {
        return true;
    }
    if chasing && h.postman && h.claws.tick(host, l, e, now, Some(mind.last), true) {
        h.bridge.interrupt();
        if h.hang_once && h.claws.on_roof(now) && visible && dist > 2.6 {
            h.hang_once = false;
            h.claws.release(host, e);
            let mut hold = perch::Perch::new(now, yaw, false, u64::from(h.id));
            if let perch::Action::Hold = hold.tick(host, l, e, now, at, eye, watching) {
                h.perch = Some(hold);
            }
        }
        h.walk.pause(host, e, at);
        return true;
    }
    if !chasing {
        if phase == Search && elapsed % 40 == 0 && mind.goal.is_none_or(|p| distance(p, at) < 1.65)
        {
            mind.goal = None;
            mind.side = -mind.side;
        }
        if phase == Stalk && elapsed >= 30 && mind.goal.is_some_and(|p| distance(p, at) < 1.25) {
            mind.goal = None;
        }
        if mind.goal.is_none() && phase != Investigate && elapsed % 8 == 0 {
            mind.goal = route::leg(host, l, at, mind.last, phase, mind.side);
        }
        let goal = if phase == Investigate {
            Some(mind.last)
        } else {
            mind.goal
        };
        if let Some(to) = goal
            && distance(at, to) > 1.15
        {
            h.walk.step(host, e, mind, at, to, now);
            if mob_models::playing(host, e) != "walk" {
                let _ = mob_models::play(host, e, "walk");
            }
        } else {
            h.walk.pause(host, e, at);
            if mob_models::playing(host, e) != "listen" {
                let _ = mob_models::play(host, e, "listen");
            }
        }
        return true;
    }
    let can_strike = mind.strike
        && dist < if h.postman { 1.85 } else { 2.15 }
        && (target[1] - at[1]).abs() < 1.55
        && clear
        && p.is_creative(host) == Some(false);
    let strike = if let Some(snare) = &mut h.snare {
        use sack::Action;
        let angle = (yaw - e.body_yaw(host).unwrap_or(yaw) + 180.).rem_euclid(360.) - 180.;
        match snare.bite(now, can_strike, angle.abs() < 65.) {
            Action::Reach => {
                h.walk.pause(host, e, at);
                face(host, e, yaw);
                let _ = mob_models::play(host, e, "sack_reach");
                e.play_sound(host, "minecraft:block.sculk_sensor.clicking", 0.9, 0.6);
                return true;
            }
            Action::Miss => {
                let _ = mob_models::play(host, e, "sack_miss");
                e.play_sound(host, "minecraft:item.bundle.insert", 1.3, 0.55);
                return true;
            }
            Action::Wait => return true,
            Action::Catch => true,
            _ => false,
        }
    } else {
        can_strike
    };
    if strike {
        if let Some(m) = host.mob(e) {
            m.stop(host);
        }
        if h.inside {
            player.hurt(host, "minecraft:mob_attack", 5., Some(e), Some(e));
            return false;
        }
        if player.start_riding(host, e, true) {
            if h.postman {
                let _ = mob_models::look(host, e, |l| l.wears = Some(vec!["sack".into()]));
            } else {
                e.play_sound(host, "minecraft:entity.fox.eat", 1.0, 0.5);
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
    } else if dist < (if h.postman { 0.92 } else { 1.65 }) && clear {
        h.walk.pause(host, e, at);
        if mob_models::playing(host, e) != "listen" {
            let _ = mob_models::play(host, e, "listen");
        }
    } else {
        h.walk.step(host, e, mind, at, mind.last, now);
        if h.postman && h.rush.is_none() && h.bridge.step(host, e, now, at, eye, visible) {
            return true;
        }
        let gait = if h.postman { "chase" } else { "walk" };
        if mob_models::playing(host, e) != gait {
            let _ = mob_models::play(host, e, gait);
        }
    }
    true
}

pub fn tick(host: &mut dyn ServerHost, l: LevelRef, inside: bool) {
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
    if !inside {
        night::roll(host, l, now);
        night::dawn(host, l, now);
    }
    let mut list = std::mem::take(&mut *HUNTS.lock().unwrap());
    if list.is_empty() {
        return;
    }
    let players = host.players().server_players();
    list.retain_mut(|h| {
        if inside != h.inside {
            return true;
        }
        let Some(e) = host.entity(h.id) else {
            return false;
        };
        if e.is_alive(host) != Some(true) {
            return false;
        }
        // A tick in a different private valley cannot end this pursuit.
        if e.level(host) != Some(l) {
            return true;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postman_rejects_lake_beds_but_can_stand_on_the_pier() {
        let water = |[_, y, _]: [i32; 3]| Some(if y <= 62 { 8 } else { 0 });
        for y in [62., 60.] {
            assert!(!dry([-5.37, y, -28.53], water));
        }
        let pier = [-8.5, 64., -33.5];
        assert!(dry(pier, water));
        for wet in [[-9, 64, -34], [-10, 64, -35], [-8, 67, -33]] {
            assert!(!dry(pier, |pos| Some(u8::from(pos == wet))));
        }
        assert!(!dry(pier, |_| None));
    }

    #[test]
    fn placement_checks_the_same_face_as_the_encounter() {
        let at = [-8.5, 64., -33.5];
        assert!(route::face(at, Phase::Chase)[1] > route::face(at, Phase::Visit)[1]);
        assert_eq!(
            route::face(at, Phase::Observe),
            route::face(at, Phase::Chase)
        );
    }
}
