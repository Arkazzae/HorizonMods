use crate::{MOD_ID, nbt, realm};
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, Holder, LevelRef, PlayerRef, ServerHost, Tag, Text,
};

const LIMIT: i64 = 7 * 60 * 20;
#[derive(Clone, Debug, PartialEq)]
struct Ticket {
    dimension: String,
    home: [f64; 3],
    end: Option<i64>,
}

static TICKET: AttachmentType<Option<Ticket>> = AttachmentType {
    namespace: MOD_ID,
    name: "return",
    default: || None,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |value| {
            let Some(t) = value else {
                return Ok(Compound::new());
            };
            let mut out =
                Compound::from([("dimension".into(), Tag::String(t.dimension.as_str().into()))]);
            if let Some(end) = t.end {
                out.insert("end".into(), Tag::Long(end));
            }
            for (k, v) in ["x", "y", "z"].into_iter().zip(t.home) {
                out.insert(k.into(), Tag::Long(v.to_bits() as i64));
            }
            Ok(out)
        },
        decode: |data| {
            let Ok(dimension) = nbt::text(data, "dimension") else {
                return Ok(None);
            };
            let n = |k| nbt::long(data, k).map(|v| f64::from_bits(v as u64));
            Ok(Some(Ticket {
                dimension,
                home: [n("x")?, n("y")?, n("z")?],
                end: nbt::long(data, "end").ok(),
            }))
        },
    }),
};

fn read(host: &mut dyn ServerHost, p: PlayerRef) -> Option<Ticket> {
    TICKET
        .get_existing(host, Holder::Player(p.uuid()))
        .ok()
        .flatten()
        .flatten()
}

pub fn enter(host: &mut dyn ServerHost, p: PlayerRef, valley: bool, captured: Option<[f64; 3]>) {
    let e = p.entity();
    let Some(dimension) = e.level(host).and_then(|l| l.dimension().id(host)) else {
        return;
    };
    let Some(home) = captured.or_else(|| e.position(host)) else {
        return;
    };
    let dest = realm::mark(if valley { "arrival" } else { "in_0" });
    let rot = Some([if valley { 180. } else { 90. }, 0.]);
    if dimension == realm::DIM {
        e.teleport_to(host, dest, rot);
        return;
    }
    let ticket = Ticket {
        dimension: dimension.to_string(),
        home,
        end: None,
    };
    if TICKET
        .set(host, Holder::Player(p.uuid()), Some(ticket))
        .is_err()
    {
        return;
    }
    e.stop_riding(host);
    e.reset_fall_distance(host);
    e.teleport_to_level(host, realm::DIM, dest, rot);
    let _ = p.tell(host, Text::translate("heknockstwice.hint", vec![]));
}

pub fn leave(host: &mut dyn ServerHost, p: PlayerRef) {
    let Some(t) = read(host, p) else { return };
    if p.entity()
        .level(host)
        .and_then(|l| l.dimension().id(host))
        .as_deref()
        != Some(realm::DIM)
    {
        return;
    }
    p.entity().reset_fall_distance(host);
    p.entity()
        .teleport_to_level(host, &t.dimension, t.home, None);
    crate::hunt::rest(host, p, 2);
    crate::dread::moment(host, p, None, 0);
    let _ = TICKET.set(host, Holder::Player(p.uuid()), None);
    let _ = p.action_bar(host, Text::translate("heknockstwice.back", vec![]));
}

fn seconds(end: i64, now: i64) -> i64 {
    (end - now + 19).max(0) / 20
}
fn near([x, y, z]: [f64; 3], [a, b, c]: [f64; 3], r: f64) -> bool {
    (y - b).abs() < 2. && (x - a).hypot(z - c) < r
}

pub fn tick(host: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(host) else { return };
    for p in host.players().server_players() {
        let e = p.entity();
        if e.level(host) != Some(l) || e.is_alive(host) != Some(true) {
            continue;
        }
        let Some(mut t) = read(host, p) else { continue };
        let end = if let Some(end) = t.end {
            end
        } else {
            t.end = Some(now + LIMIT);
            if TICKET.set(host, Holder::Player(p.uuid()), Some(t)).is_err() {
                leave(host, p);
                continue;
            }
            crate::dread::moment(host, p, None, now + LIMIT);
            now + LIMIT
        };
        let left = seconds(end, now);
        if left == 0 {
            if p.is_creative(host) == Some(true) || p.is_spectator(host) == Some(true) {
                leave(host, p);
            } else {
                e.hurt(host, "minecraft:generic_kill", f32::MAX, None, None);
            }
            continue;
        }
        // The first grace period gives the player time to land and read the hint.
        // Never start a second chase while the previous hunter is still present.
        let elapsed = LIMIT - (end - now);
        let interval = if left > 60 { 1100 } else { 600 };
        if elapsed >= 400
            && (elapsed - 400) % interval == 0
            && !crate::hunt::busy(p)
            && p.is_spectator(host) == Some(false)
            && p.is_creative(host) == Some(false)
        {
            crate::hunt::start(host, p, "pursuit", false);
        }
        if (end - now) % 20 == 0 {
            let time = Text::literal(format!("{}:{:02}", left / 60, left % 60));
            let _ = p.action_bar(host, Text::translate("heknockstwice.time", vec![time]));
        }
        let Some(at) = e.position(host) else { continue };
        if at[1] < 955. {
            e.reset_fall_distance(host);
            e.teleport_to(host, realm::mark("arrival"), Some([180., 0.]));
            continue;
        }
        if at[0] < 8704. {
            if near(at, realm::mark("way_home"), 2.3) {
                leave(host, p);
            }
            continue;
        }
        if at[1] > 978. {
            e.reset_fall_distance(host);
        }
        let room = if at[0] < 9172. {
            0
        } else if at[0] < 9270. {
            1
        } else {
            2
        };
        const WAYS: [[&str; 3]; 3] = [
            ["way_0_0", "way_0_1", "way_0_2"],
            ["way_1_0", "way_1_1", "way_1_2"],
            ["way_2_0", "way_2_1", "way_2_2"],
        ];
        if WAYS[room].iter().any(|id| near(at, realm::mark(id), 1.1)) {
            let dest = ["in_1", "in_2", "arrival"][room];
            e.reset_fall_distance(host);
            e.teleport_to(
                host,
                realm::mark(dest),
                Some([if room == 2 { 180. } else { -90. }, 0.]),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_tick() {
        assert_eq!(seconds(LIMIT, 0), 420);
        assert_eq!(seconds(LIMIT, 8399), 1);
        assert_eq!(seconds(LIMIT, 8400), 0);
    }
    #[test]
    fn survives_reload() {
        let codec = TICKET.codec.as_ref().unwrap();
        let t = Some(Ticket {
            dimension: "minecraft:overworld".into(),
            home: [2.5, 72., -5.3],
            end: Some(87654),
        });
        assert_eq!((codec.decode)(&(codec.encode)(&t).unwrap()).unwrap(), t);
    }
}
