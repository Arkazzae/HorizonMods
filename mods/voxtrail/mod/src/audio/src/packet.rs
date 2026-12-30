//! The bytes of voice packets and the guard against repeated ones. Encryption is in the glue.
//!
//! Outside: `kind u8 | session u32 | counter u64`, little endian, sent in the open but signed. Inside: the body.
//! Everything read here comes from outside and may be garbage: reading never panics, it answers with `None`.

use std::collections::VecDeque;

use crate::state::Condition;
use crate::tuning::{ENDS_AT_ONCE, FRAMES_AT_ONCE, FRAMES_PER_SECOND, OPUS_LONGEST, TUNNEL_WAITS};

/// The part in front that isn't encrypted.
pub const HEADER: usize = 13;
/// The longest packet either side accepts, header and signature included.
pub const LONGEST: usize = 1200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Client: "do you hear me?" Server: "yes". Also keeps the way open.
    Hello,
    /// Client to server: [`Spoken`].
    Spoken,
    /// Server to client: [`Heard`].
    Heard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub kind: Kind,
    pub session: u32,
    /// Grows by one with every packet of a direction and is never used twice with one key.
    pub counter: u64,
}

/// How hard somebody speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Effort {
    Whisper,
    #[default]
    Talk,
    Shout,
}

/// The way a voice comes to the ear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Way {
    /// Through the air, from where the speaker stands.
    #[default]
    Air,
    /// Direct monitoring without spatial processing.
    Wire,
}

/// Where a speaker's face points, exact to a degree and a half.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facing {
    yaw: i8,
    pitch: i8,
}

impl Facing {
    /// To +z.
    pub const SOUTH: Self = Self { yaw: 0, pitch: 0 };

    /// From degrees as in the game: yaw 0 looks to +z and 90 to -x, pitch 90 looks down.
    pub fn new(yaw: f32, pitch: f32) -> Self {
        // The first cast makes 0 of what isn't a number, the second goes round and round.
        let turn = (yaw.rem_euclid(360.0) / 360.0 * 256.0).round() as i32 as i8;
        Self { yaw: turn, pitch: (pitch / 90.0 * 127.0).round() as i8 }
    }

    /// Whether the mouth points at a place: 1 straight at it, -1 the other way.
    pub fn towards(self, mouth: [f64; 3], place: [f64; 3]) -> f32 {
        let d: [f32; 3] = std::array::from_fn(|i| (place[i] - mouth[i]) as f32);
        let far = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        if far < 0.01 {
            return 1.0;
        }
        let (sin, cos) = (f32::from(self.yaw) / 256.0 * std::f32::consts::TAU).sin_cos();
        let (down, level) = (f32::from(self.pitch) / 127.0 * std::f32::consts::FRAC_PI_2).sin_cos();
        ((-sin * level * d[0] - down * d[1] + cos * level * d[2]) / far).clamp(-1.0, 1.0)
    }
}

/// One frame from the one who speaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spoken<'a> {
    pub seq: u16,
    pub effort: Effort,
    /// The last frame before a pause.
    pub last: bool,
    pub opus: &'a [u8],
}

/// One frame for the one who listens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard<'a> {
    /// The network id of the speaker's entity.
    pub speaker: u32,
    pub seq: u16,
    pub effort: Effort,
    pub last: bool,
    pub way: Way,
    pub condition: Condition,
    /// Blocks at which the voice fades out.
    pub reach: u8,
    /// The speaker's mouth, exact to 1/16 of a block even at the world border.
    pub at: [f64; 3],
    pub facing: Facing,
    pub opus: &'a [u8],
}

impl Header {
    pub fn write(self) -> [u8; HEADER] {
        let mut out = [0; HEADER];
        out[0] = match self.kind {
            Kind::Hello => 1,
            Kind::Spoken => 2,
            Kind::Heard => 3,
        };
        out[1..5].copy_from_slice(&self.session.to_le_bytes());
        out[5..].copy_from_slice(&self.counter.to_le_bytes());
        out
    }

    /// From the front of a whole packet.
    pub fn read(packet: &[u8]) -> Option<Self> {
        let mut bytes = Bytes(packet);
        let kind = match bytes.take::<1>()? {
            [1] => Kind::Hello,
            [2] => Kind::Spoken,
            [3] => Kind::Heard,
            _ => return None,
        };
        Some(Self { kind, session: u32::from_le_bytes(bytes.take()?), counter: u64::from_le_bytes(bytes.take()?) })
    }
}

/// The body of [`Kind::Hello`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hello {
    /// The server's answer has a number that belongs to the address it goes to, and the client gives it back: it really is
    /// there, and the line is open in both directions. 0 before the first answer.
    pub proof: u32,
}

impl Hello {
    pub fn write(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.proof.to_le_bytes());
    }

    pub fn read(body: &[u8]) -> Option<Self> {
        Some(Self { proof: u32::from_le_bytes(body.try_into().ok()?) })
    }
}

const LAST: u8 = 1 << 2;
const WIRE: u8 = 1 << 3;
/// Steps of a position in one block.
const STEPS: f64 = 16.0;
/// Only Heard can have wide coordinates. Old readers reject the unknown flag
/// before any position bytes could be passed to the audio decoder.
const WIDE: u8 = 1 << 4;

fn flags(effort: Effort, last: bool, way: Way) -> u8 {
    let effort = match effort {
        Effort::Whisper => 0,
        Effort::Talk => 1,
        Effort::Shout => 2,
    };
    effort | if last { LAST } else { 0 } | if way == Way::Wire { WIRE } else { 0 }
}

fn read_flags(byte: u8) -> Option<(Effort, bool, Way)> {
    let effort = match byte & !(LAST | WIRE) {
        0 => Effort::Whisper,
        1 => Effort::Talk,
        2 => Effort::Shout,
        _ => return None,
    };
    Some((effort, byte & LAST != 0, if byte & WIRE != 0 { Way::Wire } else { Way::Air }))
}

/// Only the last frame before a pause may come without sound.
fn sound_fits(opus: &[u8], last: bool) -> bool {
    opus.len() <= OPUS_LONGEST && (last || !opus.is_empty())
}

impl<'a> Spoken<'a> {
    /// Appends the body to `out`.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.push(flags(self.effort, self.last, Way::Air));
        out.extend_from_slice(self.opus);
    }

    pub fn read(body: &'a [u8]) -> Option<Self> {
        let mut bytes = Bytes(body);
        let seq = u16::from_le_bytes(bytes.take()?);
        let [byte] = bytes.take()?;
        let (effort, last, Way::Air) = read_flags(byte)? else { return None };
        sound_fits(bytes.0, last).then_some(Self { seq, effort, last, opus: bytes.0 })
    }
}

impl<'a> Heard<'a> {
    /// The end of an utterance that stops with this frame, without sound of its own.
    pub fn end(&self) -> Heard<'static> {
        let Heard { speaker, seq, effort, way, condition, reach, at, facing, .. } = *self;
        Heard { speaker, seq, effort, last: true, way, condition, reach, at, facing, opus: &[] }
    }

    /// Appends the body to `out`.
    pub fn write(&self, out: &mut Vec<u8>) {
        let at = self.at.map(|v| (v * STEPS).round() as i32);
        let wide = at.iter().any(|&v| i16::try_from(v).is_err());
        out.extend_from_slice(&self.speaker.to_le_bytes());
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.push(flags(self.effort, self.last, self.way) | if wide { WIDE } else { 0 });
        out.extend_from_slice(&self.condition.0.to_le_bytes());
        out.push(self.reach);
        for v in at {
            if wide {
                out.extend_from_slice(&v.to_le_bytes());
            } else {
                out.extend_from_slice(&(v as i16).to_le_bytes());
            }
        }
        out.extend([self.facing.yaw, self.facing.pitch].map(|turn| turn as u8));
        out.extend_from_slice(self.opus);
    }

    pub fn read(body: &'a [u8]) -> Option<Self> {
        let mut bytes = Bytes(body);
        let speaker = u32::from_le_bytes(bytes.take()?);
        let seq = u16::from_le_bytes(bytes.take()?);
        let [byte] = bytes.take()?;
        let wide = byte & WIDE != 0;
        let (effort, last, way) = read_flags(byte & !WIDE)?;
        let condition = Condition(u16::from_le_bytes(bytes.take()?));
        let [reach] = bytes.take()?;
        let mut at = [0; 3];
        for v in &mut at {
            *v = if wide { i32::from_le_bytes(bytes.take()?) } else { i32::from(i16::from_le_bytes(bytes.take()?)) };
        }
        if wide && at.iter().all(|&v| i16::try_from(v).is_ok()) {
            return None;
        }
        let at = at.map(|v| f64::from(v) / STEPS);
        let [yaw, pitch] = bytes.take::<2>()?.map(|turn| turn as i8);
        let (facing, opus) = (Facing { yaw, pitch }, bytes.0);
        sound_fits(opus, last).then_some(Self { speaker, seq, effort, last, way, condition, reach, at, facing, opus })
    }
}

/// Takes pieces off the front.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (front, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*front)
    }
}

/// Bodies that wait for the next tick on the game's connection.
#[derive(Clone, Debug, Default)]
pub struct Waiting(VecDeque<Waits>);

#[derive(Clone, Debug)]
struct Waits {
    speaker: u32,
    last: bool,
    body: Vec<u8>,
}

impl Waiting {
    /// When too many of one speaker wait, their oldest is thrown away, but not the end of an utterance (`last`) while
    /// there is another. Nobody loses a word because others speak at the same time.
    pub fn push(&mut self, speaker: u32, body: Vec<u8>, last: bool) {
        let theirs = || self.0.iter().enumerate().filter(|(_, waits)| waits.speaker == speaker);
        if theirs().count() >= TUNNEL_WAITS
            && let Some((oldest, _)) = theirs().find(|(_, waits)| !waits.last).or_else(|| theirs().next())
        {
            self.0.remove(oldest);
        }
        self.0.push_back(Waits { speaker, last, body });
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Everything that waits, one by one.
    pub fn take(&mut self) -> impl Iterator<Item = Vec<u8>> {
        self.0.drain(..).map(|waits| waits.body)
    }

    /// Everything that waits, as one payload for [`unpack`].
    pub fn pack(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        for body in self.take() {
            let len = u16::try_from(body.len()).unwrap_or(0);
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&body[..usize::from(len)]);
        }
        out
    }
}

/// The bodies that [`Waiting::pack`] put together. Ends at the first piece that is cut off.
pub fn unpack(mut packed: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        let (len, rest) = packed.split_first_chunk()?;
        let (body, rest) = rest.split_at_checked(usize::from(u16::from_le_bytes(*len)))?;
        packed = rest;
        Some(body)
    })
}

/// Remembers the counters of the packets that came, so that none counts twice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Window {
    highest: u64,
    /// Bit `n`: the packet `n` before the highest came.
    seen: u128,
}

impl Window {
    /// Neither repeated nor too old to tell.
    pub fn is_new(&self, counter: u64) -> bool {
        match self.highest.checked_sub(counter) {
            None => true,
            Some(back) => back < u64::from(u128::BITS) && self.seen >> back & 1 == 0,
        }
    }

    /// Later than everything before it.
    pub fn is_latest(&self, counter: u64) -> bool {
        counter > self.highest || self.seen == 0
    }

    /// Notes a packet that is new. Only for one whose signature is right, or anybody could shut the window.
    pub fn note(&mut self, counter: u64) {
        if let Some(ahead) = counter.checked_sub(self.highest) {
            self.seen = u32::try_from(ahead).ok().and_then(|n| self.seen.checked_shl(n)).unwrap_or(0) | 1;
            self.highest = counter;
        } else {
            let back = self.highest - counter;
            self.seen |= u32::try_from(back).ok().and_then(|n| 1u128.checked_shl(n)).unwrap_or(0);
        }
    }
}

/// Lets through as many packets as one voice needs and no more.
#[derive(Clone, Copy, Debug)]
pub struct Limit {
    left: f32,
    /// Seconds on the clock of whoever asks.
    at: f64,
}

impl Limit {
    pub const fn new(now: f64) -> Self {
        Self { left: FRAMES_AT_ONCE, at: now }
    }

    /// Whether another packet passes. The end of an utterance (`last`) still does when the others don't.
    pub fn fits(&mut self, now: f64, last: bool) -> bool {
        let passed = (now - self.at).max(0.0) as f32;
        self.at = now;
        self.left = (self.left + passed * FRAMES_PER_SECOND).min(FRAMES_AT_ONCE);
        let fits = self.left >= if last { 1.0 - ENDS_AT_ONCE } else { 1.0 };
        // Those that don't pass cost nothing: after a hitch the voice is back at once.
        self.left -= if fits { 1.0 } else { 0.0 };
        fits
    }
}

#[cfg(test)]
mod tests {
    use crate::rng::Rng;

    use super::*;

    const HEARD: Heard = Heard {
        speaker: 4_000_000_000,
        seq: 65_535,
        effort: Effort::Shout,
        last: false,
        way: Way::Wire,
        condition: Condition(0x3FF),
        reach: 72,
        at: [-2048.0, 967.5, 1234.0625],
        facing: Facing { yaw: -128, pitch: 127 },
        opus: &[1, 2, 3],
    };

    #[test]
    fn a_face_points_where_the_player_looks() {
        let (mouth, close) = ([10.0, 64.0, -5.0], |a: f32, b: f32| assert!((a - b).abs() < 0.03, "{a} is not {b}"));
        // yaw, pitch and a place straight ahead: south, west, north, east, down, up, and many times round
        for (yaw, pitch, [x, y, z]) in [
            (0.0, 0.0, [0.0, 0.0, 9.0]),
            (90.0, 0.0, [-9.0, 0.0, 0.0]),
            (180.0, 0.0, [0.0, 0.0, -9.0]),
            (-90.0, 0.0, [9.0, 0.0, 0.0]),
            (30.0, 90.0, [0.0, -9.0, 0.0]),
            (30.0, -90.0, [0.0, 9.0, 0.0]),
            (-3510.0, 0.0, [-9.0, 0.0, 0.0]),
        ] {
            let facing = Facing::new(yaw, pitch);
            close(facing.towards(mouth, [mouth[0] + x, mouth[1] + y, mouth[2] + z]), 1.0);
            close(facing.towards(mouth, [mouth[0] - x, mouth[1] - y, mouth[2] - z]), -1.0);
        }
        close(Facing::new(0.0, 0.0).towards(mouth, [20.0, 64.0, -5.0]), 0.0);
        assert_eq!(Facing::new(f32::NAN, f32::INFINITY).towards(mouth, mouth), 1.0);
    }

    fn written(write: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut out = Vec::new();
        write(&mut out);
        out
    }

    #[test]
    fn what_is_written_is_read() {
        let header = Header { kind: Kind::Spoken, session: 0xDEAD_BEEF, counter: u64::MAX - 1 };
        assert_eq!(Header::read(&header.write()), Some(header));
        assert_eq!(Heard::read(&written(|o| HEARD.write(o))), Some(HEARD));
        for effort in [Effort::Whisper, Effort::Talk, Effort::Shout] {
            for last in [false, true] {
                let spoken = Spoken { seq: 7, effort, last, opus: &[9; OPUS_LONGEST] };
                assert_eq!(Spoken::read(&written(|o| spoken.write(o))), Some(spoken));
            }
        }
        for hello in [Hello { proof: 0 }, Hello { proof: 0xDEAD_BEEF }] {
            assert_eq!(Hello::read(&written(|o| hello.write(o))), Some(hello));
        }
    }

    #[test]
    fn compact_packets_stay_compatible_and_every_axis_can_cross_both_edges() {
        let legacy = written(|o| HEARD.write(o));
        assert_eq!(&legacy[6..18], &[10, 255, 3, 72, 0, 128, 120, 60, 33, 77, 128, 127]);
        for axis in 0..3 {
            for value in [-2048.0, -2048.0625, -29_999_999.9375, 29_999_999.9375, 2048.0, 2047.9375, 0.0] {
                let mut packet = HEARD;
                packet.at[axis] = value;
                let bytes = written(|o| packet.write(o));
                let wide = !(-2048.0..2048.0).contains(&value);
                assert_eq!(bytes.len(), legacy.len() + if wide { 6 } else { 0 });
                assert_eq!(read_flags(bytes[6]).is_none(), wide);
                assert_eq!(Heard::read(&bytes), Some(packet));
                if wide {
                    assert!((0..=24).all(|n| Heard::read(&bytes[..n]).is_none()));
                    assert!(Spoken::read(&bytes[4..]).is_none());
                }
            }
        }
    }

    #[test]
    fn nearby_players_hear_each_other_far_from_spawn_in_both_directions() {
        use crate::dsp::ear::{Arrival, Head};
        use crate::reach::{Person, hears};
        let person = |at| Person {
            at, dimension: "minecraft:overworld", condition: Condition::NONE, spectator: false, facing: Facing::SOUTH,
        };
        for (a, b) in [
            ([-2248.34, -32.0, -452.94], [-2249.68, -32.0, -449.35]),
            ([-2428.38, 88.0, -286.77], [-2423.85, 88.0, -287.12]),
            ([0.0, 90.0, 2400.0], [0.0, 90.0, 2402.0]),
        ] {
            for (ear, mouth) in [(a, b), (b, a)] {
                let effort = Effort::Talk;
                let contact = hears(&person(ear), &person(mouth), effort, 1.0).unwrap();
                let packet = Heard { at: mouth, effort, way: contact.way, reach: contact.reach as u8, ..HEARD };
                let bytes = written(|o| packet.write(o));
                let received = Heard::read(&bytes).unwrap();
                let head = Head { at: ear, ..Head::default() };
                let arrival = Arrival::air(&head, received.at, received.reach.into(), 1.0, 20_000.0, received.at);
                assert!(arrival.gain > 0.0);
                assert!(received.at.into_iter().zip(mouth).all(|(a, b)| (a - b).abs() <= 0.5 / STEPS));
            }
        }
    }

    #[test]
    fn sound_has_a_length() {
        let bytes = |last, opus: &[u8]| written(|o| Spoken { seq: 0, effort: Effort::Talk, last, opus }.write(o));
        assert!(Spoken::read(&bytes(false, &[])).is_none());
        assert!(Spoken::read(&bytes(true, &[])).is_some());
        assert!(Spoken::read(&bytes(true, &[0; OPUS_LONGEST + 1])).is_none());
        const { assert!(HEADER + 24 + OPUS_LONGEST + 16 <= LONGEST) };
    }

    #[test]
    fn garbage_is_refused_quietly() {
        let mut rng = Rng::new(24);
        let good = written(|o| HEARD.write(o));
        for len in 0..good.len() {
            let cut = &good[..len];
            assert!(Heard::read(cut).is_none_or(|h| h.last || !h.opus.is_empty()), "{len}");
            let _ = (Header::read(cut), Spoken::read(cut), Hello::read(cut));
        }
        for _ in 0..200_000 {
            let bytes: Vec<u8> = (0..rng.below(40)).map(|_| rng.next_u64() as u8).collect();
            if let Some(header) = Header::read(&bytes) {
                assert_eq!(header.write(), bytes[..HEADER]);
            }
            if let Some(spoken) = Spoken::read(&bytes) {
                assert_eq!(written(|o| spoken.write(o)), bytes);
            }
            if let Some(heard) = Heard::read(&bytes) {
                assert_eq!(written(|o| heard.write(o)), bytes);
            }
            let _ = Hello::read(&bytes);
            let taken: usize = unpack(&bytes).map(|body| body.len() + 2).sum();
            assert!(taken <= bytes.len());
        }
    }

    #[test]
    fn several_bodies_travel_together() {
        let bodies: [&[u8]; 3] = [b"one", b"", b"three"];
        let mut waiting = Waiting::default();
        bodies.iter().for_each(|b| waiting.push(0, b.to_vec(), false));
        let mut packed = waiting.pack();
        assert!(waiting.is_empty() && waiting.pack().is_empty());
        assert_eq!(unpack(&packed).collect::<Vec<_>>(), bodies);
        packed.pop();
        assert_eq!(unpack(&packed).count(), 2);
        assert_eq!(unpack(&[255, 255, 1]).count(), 0);
    }

    #[test]
    fn what_waits_too_long_is_thrown_away_but_not_the_end_of_an_utterance() {
        let mut waiting = Waiting::default();
        for n in 0..100 {
            waiting.push(0, vec![n], n == 3 || n == 99);
        }
        let packed = waiting.pack();
        let left: Vec<u8> = unpack(&packed).map(|body| body[0]).collect();
        assert_eq!(left.len(), TUNNEL_WAITS);
        assert_eq!((left[0], left[1], left[TUNNEL_WAITS - 1]), (3, 100 - TUNNEL_WAITS as u8 + 1, 99));
        (0..100).for_each(|n| waiting.push(0, vec![n], true));
        assert_eq!(unpack(&waiting.pack()).count(), TUNNEL_WAITS);
    }

    #[test]
    fn voices_at_the_same_time_take_no_room_from_each_other() {
        // A hitch of the server as long as one voice survives, with three of them.
        let mut waiting = Waiting::default();
        for n in 0..TUNNEL_WAITS as u8 {
            (1..=3).for_each(|speaker| waiting.push(speaker.into(), vec![speaker, n], false));
        }
        // One of them goes on, another has stopped with an end that has to arrive.
        waiting.push(2, vec![2, 100], true);
        (101..200).for_each(|n| waiting.push(3, vec![3, n], false));
        let packed = waiting.pack();
        let of = |speaker| unpack(&packed).filter(move |b| b[0] == speaker).map(|b| b[1]).collect::<Vec<_>>();
        let all: Vec<u8> = (0..TUNNEL_WAITS as u8).collect();
        assert_eq!(of(1), all, "the others cost this one nothing");
        assert_eq!(of(2), [&all[1..], &[100]].concat(), "its own oldest goes, and the end stays");
        assert_eq!(of(3), (200 - TUNNEL_WAITS as u8..200).collect::<Vec<_>>());
    }

    #[test]
    fn no_packet_counts_twice() {
        let mut window = Window::default();
        let mut take = |counter| {
            let new = window.is_new(counter);
            if new {
                window.note(counter);
            }
            new
        };
        assert!(take(0) && !take(0));
        assert!(take(1) && take(5) && take(3) && take(2));
        assert!(!take(1) && !take(3) && !take(5) && take(4));
        assert!(take(1000) && take(873) && !take(872), "128 packets back is too old");
        assert!(take(u64::MAX) && !take(u64::MAX) && !take(1001));
    }

    #[test]
    fn a_mixed_up_line_lets_every_packet_in_once() {
        let mut rng = Rng::new(5);
        let mut sent: Vec<u64> = (1..5000).collect();
        for crowd in sent.chunks_mut(60) {
            for i in 1..crowd.len() {
                crowd.swap(i, rng.below(i + 1));
            }
        }
        let mut window = Window::default();
        let mut came = 0;
        for &counter in sent.iter().chain(&sent) {
            if window.is_new(counter) {
                window.note(counter);
                came += 1;
            }
        }
        assert_eq!(came, 4999);
    }

    #[test]
    fn only_the_newest_packet_is_the_latest() {
        let mut window = Window::default();
        assert!(window.is_latest(0));
        window.note(10);
        assert!(!window.is_latest(10) && !window.is_latest(9) && window.is_latest(11));
    }

    #[test]
    fn one_voice_passes_and_a_flood_does_not() {
        let mut limit = Limit::new(100.0);
        let mut passes = |now| limit.fits(now, false);
        assert!((0..5000).all(|n| passes(100.0 + f64::from(n) * 0.02)));
        let passed = (0..100_000).filter(|n| passes(200.0 + f64::from(*n) * 0.0001)).count();
        let most = FRAMES_AT_ONCE + 10.0 * FRAMES_PER_SECOND;
        assert!(passed as f32 <= most + 1.0, "{passed}");
        assert!(!passes(0.0), "a clock that jumps back gives nothing away");
    }

    #[test]
    fn the_end_of_an_utterance_passes_when_the_rest_is_too_much() {
        let mut limit = Limit::new(0.0);
        assert_eq!((0..500).filter(|_| limit.fits(0.0, false)).count(), FRAMES_AT_ONCE as usize);
        assert_eq!((0..500).filter(|_| limit.fits(0.0, true)).count(), ENDS_AT_ONCE as usize);
        assert!(limit.fits(1.0, false), "and it is forgotten after a second");
    }
}
