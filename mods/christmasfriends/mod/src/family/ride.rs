use super::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Default, PayloadCodec)]
struct Keys {
    forward: f32,
    strafe: f32,
    jump: bool,
}
static INPUT: Mutex<Keys> = Mutex::new(Keys {
    forward: 0.,
    strafe: 0.,
    jump: false,
});
static SEND: OnceLock<ToServer<Keys>> = OnceLock::new();
static RIDERS: Mutex<BTreeMap<u128, (u32, i64, Keys)>> = Mutex::new(BTreeMap::new());
pub(super) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel =
        view.play_to_server_typed::<Keys>(PayloadId(format!("{MOD_ID}:movement")), |keys, cx| {
            let p = cx.player().map_err(|e| format!("{e:?}"))?;
            let h = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if p.entity().vehicle(h).is_none() {
                crate::field::jump(h, p, keys.jump);
                return Ok(());
            }
            if keys.forward.is_finite()
                && keys.strafe.is_finite()
                && let Some(e) = p.entity().vehicle(h)
                && kind(h, e) == RAPTOR
                && let Some(now) = e.level(h).and_then(|l| l.game_time(h))
            {
                RIDERS.lock().unwrap().insert(p.uuid(), (e.id(), now, keys));
            }
            Ok(())
        });
    let _ = SEND.set(channel);
}
fn controls(h: &dyn ClientHost) -> bool {
    h.local_player()
        .is_some_and(|p| match p.entity().vehicle(h) {
            Some(v) => kind(h, v) == RAPTOR,
            None => crate::field::wearing_boots(h, p.entity()),
        })
}
pub fn input(h: &dyn ClientHost, e: &MovementInputEvent) {
    if controls(h) {
        *INPUT.lock().unwrap() = Keys {
            forward: e.forward,
            strafe: e.strafe,
            jump: e.jump,
        };
    }
}
pub fn client_tick(h: &mut dyn ClientHost) {
    if !controls(h) {
        return;
    }
    let keys = std::mem::take(&mut *INPUT.lock().unwrap());
    // On foot only send a held climb key. The server expires it on release.
    if !keys.jump
        && h.local_player()
            .and_then(|p| p.entity().vehicle(h))
            .is_none()
    {
        return;
    }
    if let Some(send) = SEND.get() {
        let _ = send.send(h, &keys);
    }
}
fn movement(k: Keys, yaw: f64, speed: f64) -> [f64; 2] {
    let (x, z) = (k.strafe as f64, k.forward as f64);
    let scale = speed / x.hypot(z).max(1.);
    let (sin, cos) = yaw.to_radians().sin_cos();
    [(x * cos - z * sin) * scale, (z * cos + x * sin) * scale]
}
fn drive(h: World, e: EntityRef, p: PlayerRef, now: i64, k: Keys) -> Option<()> {
    let tags = e.tags(h)?;
    if !tagged(&tags, "cff_saddle") || owner(&tags) != Some(p.uuid()) || young(&tags, now) {
        p.entity().stop_riding(h);
        return None;
    }
    let yaw = p.entity().rotation(h)?[0];
    e.set_rotation(h, yaw, 0.);
    let _ = e.set_body_yaw(h, yaw);
    let [x, y, z] = e.velocity(h)?;
    let ground = e.on_ground(h)?;
    let air = tagged(&tags, "cff_leaping");
    if !ground && air {
        let d = x.hypot(z);
        if d > 0.1 && e.horizontal_collision(h) == Some(false) {
            e.set_velocity(h, [x / d * 0.43, y, z / d * 0.43]);
        }
        return Some(());
    }
    let leap = ground
        && !air
        && k.jump
        && k.forward > 0.5
        && x.hypot(z) > 0.105
        && !active(&tags, "cff_recover_", now);
    if ground && air {
        e.remove_tag(h, "cff_leaping");
        animate(h, e, "", now);
        write(h, e, "cff_recover_", now + 80);
    }
    if leap {
        e.add_tag(h, "cff_leaping");
        animate(h, e, "jump", now);
    }
    let [dx, dz] = movement(k, yaw as f64, if leap { 0.43 } else { 0.32 });
    e.set_velocity(h, [dx, if leap { 0.54 } else { y }, dz]);
    Some(())
}
pub(super) fn tick(h: World, l: LevelRef, now: i64) {
    if RIDERS.lock().unwrap().is_empty() {
        return;
    }
    for p in l.online_players(h).unwrap_or_default() {
        let Some((id, sent, keys)) = RIDERS.lock().unwrap().get(&p.uuid()).copied() else {
            continue;
        };
        if (0..=6).contains(&(now - sent))
            && let Some(e) = p.entity().vehicle(h)
            && id == e.id()
            && kind(h, e) == RAPTOR
        {
            drive(h, e, p, now, keys);
        } else {
            RIDERS.lock().unwrap().remove(&p.uuid());
        }
    }
}
#[test]
fn analog_and_diagonal_controls_are_bounded() {
    for k in [1., 2., -3., f32::MAX] {
        let [x, z] = movement(
            Keys {
                forward: k,
                strafe: k,
                jump: true,
            },
            45.,
            0.43,
        );
        assert!(x.hypot(z) <= 0.43001);
    }
}
pub(super) fn reset() {
    RIDERS.lock().unwrap().clear();
}
