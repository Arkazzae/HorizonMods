//! What everybody who sees a scolopendra has to know: the way its head went, how it goes on, and what it is up to. A
//! second entity without a hitbox carries it, because the game leaves out a mob whose own small box is out of sight.
use super::trail::{Key, Trail, V, key};
use mod_api::*;

/// A display that shows nothing of its own. The game asks for its drawing wherever one looks, it can't be hit, and nothing
/// keeps a block out of it.
pub const ID: &str = "minecraft:item_display";
/// The tag that tells it from the displays of players.
pub const MARK: &str = "deepwild.scolopendra";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    /// A row of crystals, with its legs folded.
    #[default]
    Rest,
    /// The legs come out.
    Wake,
    Walk,
    /// The head comes down in front of a face.
    Hang,
    /// It feels for who is there.
    Feel,
    /// Something moved. It listens.
    Freeze,
    /// The head draws back before it strikes.
    Pull,
    /// Around the prey.
    Coil,
    /// It holds the prey and bites.
    Hold,
    /// It lets go.
    Free,
    Die,
}
const MOODS: [Mood; 11] = [
    Mood::Rest,
    Mood::Wake,
    Mood::Walk,
    Mood::Hang,
    Mood::Feel,
    Mood::Freeze,
    Mood::Pull,
    Mood::Coil,
    Mood::Hold,
    Mood::Free,
    Mood::Die,
];
impl Mood {
    /// Whether it has somebody in its coils.
    pub fn holds(self) -> bool {
        matches!(self, Self::Coil | Self::Hold)
    }
}

/// Ticks from the first look to the first bite, from one bite to the next, and how many there are.
pub const LOOKS: i64 = 42;
pub const BITES: i64 = 23;
pub const TIMES: i64 = 3;
/// How many bites there were so many ticks after it got hold of somebody.
pub fn bitten(age: i64) -> i64 {
    ((age - LOOKS).div_euclid(BITES) + 1).clamp(0, TIMES)
}

/// How the head goes along the trail: from a place, so many blocks a tick, to another place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Run {
    pub from: f64,
    pub to: f64,
    /// Zero for a strike, which is fast at first and slow at the end.
    pub pace: f64,
    pub since: i64,
}
/// The pace of a strike: the fastest, the slowest, and how much of what is left it goes in a tick.
const RUSH: [f64; 3] = [0.85, 0.055, 0.25];
impl Run {
    pub fn stay(s: f64) -> Self {
        Self { from: s, to: s, pace: 1., since: 0 }
    }
    pub fn at(self, now: f64) -> f64 {
        let t = (now - self.since as f64).max(0.);
        let all = (self.to - self.from).abs();
        let left = if self.pace > 0. {
            all - self.pace * t
        } else {
            let [top, low, rate] = RUSH;
            let even = all.min((top - low) / rate);
            let slows = t - (all - even) / top;
            if slows < 0. { all - top * t } else { (even + low / rate) * (-rate * slows).exp() - low / rate }
        };
        self.to + (self.from - self.to).signum() * left.max(0.)
    }
    pub fn done(self, now: i64) -> bool {
        self.at(now as f64) == self.to
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub mood: Mood,
    /// Game time at which the mood began.
    pub since: i64,
    pub run: Run,
    pub trail: Trail,
    /// The mob with the head and the health.
    pub mob: u32,
    pub prey: Option<u32>,
    /// It was hit on the head and not done.
    pub hit: bool,
    /// The colour of its crystals, one of `crystal::HUES`.
    pub hue: u8,
}

static BODY: AttachmentType<Body> = AttachmentType {
    namespace: crate::MOD_ID,
    name: "scolopendra",
    default: Body::default,
    codec: Some(AttachmentCodec { encode: |body| Ok(body.encode()), decode: |data| Ok(Body::decode(data).unwrap_or_default()) }),
    copy_on_death: false,
    sync: true,
};

pub fn show(h: &mut dyn ServerHost, e: EntityRef, body: &Body) {
    let _ = BODY.set(h, Holder::Entity(e.id()), body.clone());
}
/// All that the client knows of, by the id of the entity that draws them.
pub fn all(h: &dyn ClientHost) -> Vec<(u32, Body)> {
    let Ok(rows) = h.query(&BODY) else { return Vec::new() };
    let rows = rows.iter().flatten().filter_map(|row| match row.holder {
        AttachmentHolder::Entity(e) => Some((e.id(), row.value.clone())),
        _ => None,
    });
    rows.collect()
}

/// Steps of a block in which the places of a trail are sent.
const FINE: f64 = 256.;
impl Body {
    fn encode(&self) -> Compound {
        let first = self.trail.points().first().map_or([0.; 3], |p| p.at);
        let origin = first.map(|v| v.floor() as i32);
        let mut points = Vec::with_capacity(self.trail.points().len() * 9);
        for Key { at, back } in self.trail.points() {
            for (v, o) in at.iter().zip(origin) {
                points.extend((((v - f64::from(o)) * FINE).round() as i16).to_be_bytes());
            }
            points.extend(back.map(|v| (v * 127.).round() as i8 as u8));
        }
        let float = |v: f64| Tag::Long(v.to_bits() as i64);
        let mut data = Compound::from([
            ("mood".into(), Tag::Byte(MOODS.iter().position(|m| *m == self.mood).unwrap_or_default() as i8)),
            ("since".into(), Tag::Long(self.since)),
            ("from".into(), float(self.run.from)),
            ("to".into(), float(self.run.to)),
            ("pace".into(), float(self.run.pace)),
            ("start".into(), Tag::Long(self.run.since)),
            ("first".into(), Tag::Long(self.trail.first())),
            ("origin".into(), Tag::IntArray(origin.to_vec())),
            ("points".into(), Tag::ByteArray(points)),
            ("mob".into(), Tag::Int(self.mob as i32)),
            ("hit".into(), Tag::Byte(self.hit.into())),
            ("hue".into(), Tag::Byte(self.hue as i8)),
        ]);
        if let Some(prey) = self.prey {
            data.insert("prey".into(), Tag::Int(prey as i32));
        }
        data
    }
    fn decode(data: &Compound) -> Option<Self> {
        let get = |key: &str| data.get(&key.into());
        let long = |key: &str| match get(key) {
            Some(Tag::Long(v)) => Some(*v),
            _ => None,
        };
        let float = |key: &str| long(key).map(|v| f64::from_bits(v as u64)).filter(|v| v.is_finite());
        let byte = |key: &str| match get(key) {
            Some(Tag::Byte(v)) => *v,
            _ => 0,
        };
        let (Some(Tag::IntArray(origin)), Some(Tag::ByteArray(points)), Some(Tag::Int(mob))) = (get("origin"), get("points"), get("mob")) else {
            return None;
        };
        let origin: [i32; 3] = origin.as_slice().try_into().ok()?;
        let points = points.chunks_exact(9).map(|p| {
            let at: V = [0, 1, 2].map(|i| f64::from(origin[i]) + f64::from(i16::from_be_bytes([p[i * 2], p[i * 2 + 1]])) / FINE);
            key(at, [6, 7, 8].map(|i| f64::from(p[i] as i8) / 127.))
        });
        Some(Self {
            mood: *MOODS.get(usize::try_from(byte("mood")).ok()?)?,
            since: long("since")?,
            run: Run { from: float("from")?, to: float("to")?, pace: float("pace")?, since: long("start")? },
            trail: Trail::from_points(long("first")?, points.collect()),
            mob: *mob as u32,
            prey: match get("prey") {
                Some(Tag::Int(id)) => Some(*id as u32),
                _ => None,
            },
            hit: byte("hit") != 0,
            hue: byte("hue").clamp(0, 2) as u8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::trail::{long, sub};
    use super::*;

    #[test]
    fn a_body_arrives_as_it_was_sent() {
        let keys: Vec<Key> = (0..40).map(|i| key([1000.3 + f64::from(i) * 0.5, -31.2, -29_000_000.7 - f64::from(i) * 0.4], [0., -1., 0.])).collect();
        let mut trail = Trail::new(&keys);
        trail.forget(4.);
        let body = Body {
            mood: Mood::Feel,
            since: 77,
            run: Run { from: 9.5, to: 12., pace: 0.15, since: 70 },
            trail,
            mob: 5,
            prey: Some(9),
            hit: true,
            hue: 2,
        };
        let back = Body::decode(&body.encode()).unwrap();
        assert_eq!((back.mood, back.since, back.run, back.mob, back.prey, back.hit, back.hue), (body.mood, 77, body.run, 5, Some(9), true, 2));
        assert_eq!(back.trail.first(), body.trail.first());
        for s in [4., 9.2, 20.] {
            assert!(long(sub(back.trail.at(s).at, body.trail.at(s).at)) < 0.01);
        }
        assert!(Body::decode(&Compound::new()).is_none());
    }

    #[test]
    fn a_head_goes_both_ways_and_stops() {
        let run = Run { from: 10., to: 8., pace: 0.5, since: 100 };
        assert_eq!([99., 100., 102., 200.].map(|t| run.at(t)), [10., 10., 9., 8.]);
        assert!(!run.done(102) && run.done(104));
        assert!(Run::stay(3.).done(0));
    }

    #[test]
    fn a_strike_ends_in_a_second_or_so() {
        let run = Run { from: 5., to: 20., pace: 0., since: 0 };
        let steps: Vec<f64> = (0..40).map(|t| run.at(f64::from(t) + 1.) - run.at(f64::from(t))).collect();
        assert!(steps.windows(2).all(|two| two[1] <= two[0] + 1e-9) && steps[0] < 0.86);
        assert!(!run.done(18) && run.done(32), "{:?}", (run.at(18.), run.at(32.)));
    }

    #[test]
    fn it_bites_three_times() {
        assert_eq!([0, 41, 42, 64, 65, 88, 400].map(bitten), [0, 0, 1, 1, 2, 3, 3]);
    }
}
