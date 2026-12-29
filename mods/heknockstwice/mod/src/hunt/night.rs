//! Cooldowns follow the Overworld calendar, even when the player sleeps.
use crate::{MOD_ID, achievements::earn, nbt};
use mod_api::{
    AttachmentCodec, AttachmentType, Compound, Holder, LevelRef, PlayerRef, ServerHost, Tag,
};

static REST: AttachmentType<i64> = AttachmentType {
    namespace: MOD_ID,
    name: "quiet_until",
    default: || 0,
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |n| Ok(Compound::from([("night".into(), Tag::Long(*n))])),
        decode: |data| nbt::long(data, "night"),
    }),
};
pub fn rest(host: &mut dyn ServerHost, p: PlayerRef, nights: i64) {
    let Some(day) = host
        .level("minecraft:overworld")
        .and_then(|l| l.day_time(host))
    else {
        return;
    };
    let next = day.div_euclid(24000) + 1 + nights;
    let holder = Holder::Player(p.uuid());
    let old = REST
        .get_existing(host, holder)
        .ok()
        .flatten()
        .unwrap_or_default();
    let _ = REST.set(host, holder, old.max(next));
}

// One step per distinct night with a successful natural encounter. A skipped
// night, a debug command or a failed spawn cannot raise the danger level.
static HISTORY: AttachmentType<[i64; 2]> = AttachmentType {
    namespace: MOD_ID,
    name: "nights_seen",
    default: || [-1, 0],
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |v| {
            Ok(Compound::from([
                ("last".into(), Tag::Long(v[0])),
                ("stage".into(), Tag::Long(v[1])),
            ]))
        },
        decode: |v| Ok([nbt::long(v, "last")?, nbt::long(v, "stage")?.clamp(0, 6)]),
    }),
};

fn next(history: [i64; 2], day: i64) -> [i64; 2] {
    [
        day.max(history[0]),
        (history[1] + i64::from(day > history[0])).min(6),
    ]
}

fn history(host: &mut dyn ServerHost, p: PlayerRef) -> [i64; 2] {
    HISTORY
        .get_existing(host, Holder::Player(p.uuid()))
        .ok()
        .flatten()
        .unwrap_or([-1, 0])
}

// The morning after somebody was at the door. A death forgets it.
static MORNING: AttachmentType<i64> = AttachmentType {
    namespace: MOD_ID,
    name: "knock_survived_at",
    default: || 0,
    copy_on_death: false,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |n| Ok(Compound::from([("time".into(), Tag::Long(*n))])),
        decode: |data| nbt::long(data, "time"),
    }),
};

/// The first morning after this time of the calendar.
fn morning(time: i64) -> i64 {
    (time - 23000).div_euclid(24000) * 24000 + 47000
}

pub fn knocked(host: &mut dyn ServerHost, l: LevelRef, p: PlayerRef) {
    if let Some(time) = l.day_time(host) {
        let _ = MORNING.set(host, Holder::Player(p.uuid()), morning(time));
    }
}

pub fn dawn(host: &mut dyn ServerHost, l: LevelRef, now: i64) {
    if now % 100 != 0 {
        return;
    }
    let Some(time) = l.day_time(host) else { return };
    for p in host.players().server_players() {
        let holder = Holder::Player(p.uuid());
        if let Ok(Some(morning)) = MORNING.get_existing(host, holder)
            && time >= morning
            && p.entity().is_alive(host) == Some(true)
        {
            let _ = MORNING.remove(host, holder);
            earn(host, p, "heknockstwice:knock");
        }
    }
}

fn pick(n: u64, stage: i64) -> &'static str {
    let roll = n % 100;
    match stage {
        0 | 1 => match roll {
            0..=49 => "steps",
            50..=74 => "knock",
            _ => "roof",
        },
        2 => match roll {
            0..=29 => "steps",
            30..=54 => "mimic",
            55..=77 => "smile",
            _ => "reflection",
        },
        3 => match roll {
            0..=34 => "peek",
            35..=59 => "shade",
            60..=84 => "observe",
            _ => "passenger",
        },
        4 => match roll {
            0..=29 => "visit",
            30..=54 => "stalk",
            55..=74 => "blink",
            _ => "ceiling",
        },
        5 => match roll {
            0..=29 => "intruder",
            30..=54 => "logout",
            55..=79 => "mimic",
            _ => "visit",
        },
        _ => match roll {
            0..=6 => "steps",
            7..=11 => "knock",
            12..=16 => "roof",
            17..=24 => "mimic",
            25..=29 => "smile",
            30..=34 => "shade",
            35..=38 => "peek",
            39..=42 => "reflection",
            43..=46 => "passenger",
            47..=49 => "ceiling",
            50..=54 => "blink",
            55..=59 => "logout",
            60..=64 => "observe",
            65..=69 => "stalk",
            70..=77 => "letter",
            78..=83 => "visit",
            84..=89 => "intruder",
            90..=91 => "sack",
            92..=93 => "ambush",
            94 => "feint",
            _ => "postman",
        },
    }
}
fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn quiet(host: &mut dyn ServerHost, p: PlayerRef, day: i64) -> bool {
    REST.get_existing(host, Holder::Player(p.uuid()))
        .ok()
        .flatten()
        .unwrap_or(0)
        > day.div_euclid(24000)
}
pub fn wake(host: &mut dyn ServerHost, p: PlayerRef, pos: [i32; 3]) {
    let Some(l) = host.level("minecraft:overworld") else {
        return;
    };
    let day = l.day_time(host).unwrap_or_default();
    if p.entity().level(host) != Some(l)
        || p.is_creative(host) != Some(false)
        || p.is_spectator(host) != Some(false)
        || super::busy(p)
        || quiet(host, p, day)
        || mix(p.uuid() as u64 ^ (day / 24000) as u64) % 8 != 0
    {
        return;
    }
    if history(host, p)[1] >= 3 {
        crate::visions::wake(host, l, p, pos);
    }
}
pub fn roll(host: &mut dyn ServerHost, l: LevelRef, now: i64) {
    if now % 1200 != 0 {
        return;
    }
    let day = l.day_time(host).unwrap_or_default();
    if !(13500..22500).contains(&day.rem_euclid(24000)) {
        return;
    }
    let seed = l.seed(host).unwrap_or_default() as u64;
    for p in host.players().server_players() {
        let e = p.entity();
        let n = mix(seed ^ p.uuid() as u64 ^ (now / 1200) as u64);
        if n % 8 != 0
            || e.level(host) != Some(l)
            || e.is_alive(host) != Some(true)
            || p.is_creative(host) != Some(false)
            || p.is_spectator(host) != Some(false)
            || super::busy(p)
        {
            continue;
        }
        if quiet(host, p, day) || mod_api::LivingRef::new(e).is_sleeping(host) == Some(true) {
            continue;
        }
        let old = history(host, p);
        let progress = next(old, day.div_euclid(24000));
        let event = if old[1] == 5 && progress[1] == 6 {
            "letter"
        } else {
            pick(n >> 3, progress[1])
        };
        if super::start(host, p, event, false) || super::start(host, p, "steps", false) {
            let _ = HISTORY.set(host, Holder::Player(p.uuid()), progress);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skipping_days_does_not_skip_the_intro() {
        let first = next([-1, 0], 143);
        assert_eq!(next(first, 143), [143, 1]);
        assert_eq!(next(first, 152), [152, 2]);
        assert_eq!(next([201, 6], 203), [203, 6]);
        for n in 0..100 {
            assert!(matches!(pick(n, 1), "steps" | "knock" | "roof"));
            for stage in 1..6 {
                assert!(!matches!(
                    pick(n, stage),
                    "sack" | "postman" | "feint" | "ambush"
                ));
            }
        }
    }
    #[test]
    fn a_night_ends_at_the_next_dawn() {
        assert_eq!(morning(13500), 23000);
        assert_eq!(morning(22999), 23000);
        assert_eq!(morning(23000), 47000);
        assert_eq!(morning(5 * 24000 + 18000), 5 * 24000 + 23000);
    }
    #[test]
    fn one_in_ten_rolls_is_dangerous() {
        assert_eq!(
            (0..100)
                .filter(|&n| matches!(pick(n, 6), "postman" | "sack" | "ambush" | "feint"))
                .count(),
            10
        );
    }
}
