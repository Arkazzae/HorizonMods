//! The voice server, inside the game's server: one UDP port, or the game's connection for those it can't reach.
//!
//! A frame is handled where it comes in: on the thread of the port, or on the game's network thread of a player without
//! UDP. The game thread only brings the places of the players once a tick and takes along what has to go through the
//! game's connection. Who speaks is known by the key or by the connection, never by what a packet says.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use crate::{MOD_ID, achievements::earn};
use mod_api::{ConfigFileError, ConfigPath, Dist, LevelRef, PlayerRef, ServerHost};
use voxtrail_audio::deeds::Deeds;
use voxtrail_audio::line::{Place, Port, Reply, game_address, game_port};
use voxtrail_audio::packet::{Facing, Header, Heard, Hello, Kind, LONGEST, Limit, Spoken, Waiting, Window, unpack};
use voxtrail_audio::reach::{Person, hears};
use voxtrail_audio::tuning::{RANGE, TUNNEL_WAITS};

use super::crypt::{Key, random};
use super::protocol::{FromClient, FromServer, Someone, Welcome};
use voxtrail_audio::state::Condition;

const SETTINGS: &str = "voice-server.toml";
const SETTINGS_TEXT: &str = "\
# Voice chat of this server. Czat glosowy tego serwera.
# UDP port; 0 = the number of the game's own port. Port UDP; 0 = ten sam numer co port gry.
voice_port = 0
# Another address for voice, if it needs one. Inny adres dla glosu, jesli jest potrzebny.
voice_host = \"\"
# How far voices carry, 0.5 to 2; 1 = talking is heard 40 blocks away. Zasieg glosow; 1 = rozmowe slychac z 40 blokow.
voice_range = 1
";
/// Seconds between two looks at the port, and between two tries to open one that is taken.
const LOOK_EVERY: f64 = 1.0;
const OPEN_AGAIN: f64 = 10.0;

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);
/// The range has changed and has to be written into the file.
static KEEP: AtomicBool = AtomicBool::new(false);
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// For the game's tick, which waits for nobody: what it brings may be one tick late.
fn try_state() -> Option<MutexGuard<'static, State>> {
    match STATE.try_lock() {
        Ok(state) => Some(state),
        Err(TryLockError::Poisoned(state)) => Some(state.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

fn now() -> f64 {
    START.elapsed().as_secs_f64()
}

#[derive(Default)]
struct State {
    seats: HashMap<u128, Seat>,
    /// Grows with every change in who is here.
    version: u32,
    door: Option<Door>,
    look_at: f64,
    /// The server's own file, once it was read.
    place: Option<Place>,
}

/// The open port.
struct Door {
    wanted: Port,
    /// 0 when it couldn't be opened.
    port: u16,
    stop: Arc<AtomicBool>,
}

impl Drop for Door {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// A player on this server.
struct Seat {
    /// The player's own game has voice chat switched on.
    wants: bool,
    session: Option<Session>,
    greeted: f64,
    /// Belongs to the player, not to the session, so that a new session gives nothing extra.
    limit: Limit,
    number: u32,
    name: String,
    person: Option<Person>,
    /// The [`State::version`] the player was told.
    knows: u32,
    deeds: Deeds,
}

struct Session {
    number: u32,
    from_client: Key,
    to_client: Key,
    sent: u64,
    window: Window,
    reply: Reply<(Arc<UdpSocket>, SocketAddr)>,
    /// Frames for the next tick, for a player without UDP.
    waiting: Waiting,
    /// By speaker: the end to send if the player walks away in the middle of an utterance.
    hears: HashMap<u32, Heard<'static>>,
}

/// A packet that goes out once the lock is gone.
struct Letter {
    socket: Arc<UdpSocket>,
    to: SocketAddr,
    packet: Vec<u8>,
}

impl Letter {
    fn send(self) {
        let _ = self.socket.send_to(&self.packet, self.to);
    }
}

impl Seat {
    fn new() -> Self {
        Self {
            wants: false,
            session: None,
            greeted: f64::NEG_INFINITY,
            limit: Limit::new(now()),
            number: 0,
            name: String::new(),
            person: None,
            knows: 0,
            deeds: Deeds::default(),
        }
    }
}

impl Session {
    fn seal(&mut self, kind: Kind, write: impl FnOnce(&mut Vec<u8>)) -> Option<Vec<u8>> {
        self.sent += 1;
        self.to_client.seal(Header { kind, session: self.number, counter: self.sent }, write)
    }

    fn hand(&mut self, heard: &Heard) -> Option<Letter> {
        if let Some((socket, to)) = self.reply.to().cloned() {
            return self.seal(Kind::Heard, |out| heard.write(out)).map(|packet| Letter { socket, to, packet });
        }
        let mut body = Vec::with_capacity(128);
        heard.write(&mut body);
        self.waiting.push(heard.speaker, body, heard.last);
        None
    }

    /// Passes a frame on; `None` for one that is out of reach. Then the player gets the end of what they heard so far,
    /// at the place where they heard it last.
    fn follow(&mut self, speaker: u32, seq: u16, heard: Option<Heard>) -> Option<Letter> {
        let before = self.hears.remove(&speaker);
        let Some(heard) = heard else { return self.hand(&Heard { seq, ..before? }) };
        if !heard.last {
            self.hears.insert(speaker, heard.end());
        }
        self.hand(&heard)
    }
}

impl State {
    /// Writes a frame down for everybody who hears it.
    fn pass_on(&mut self, from: u128, spoken: &Spoken) -> Vec<Letter> {
        let Some(Seat { person: Some(speaker), number, .. }) = self.seats.get(&from) else { return Vec::new() };
        let (speaker, number) = (*speaker, *number);
        let range = self.place.as_ref().map_or(1.0, |place| place.range);
        let others = self.seats.iter_mut().filter(|(player, _)| **player != from);
        let mut farthest: Option<f64> = None;
        let letters = others
            .filter_map(|(_, seat)| {
                let listener = seat.person.as_ref()?;
                let heard = hears(listener, &speaker, spoken.effort, range).map(|contact| Heard {
                    speaker: number,
                    seq: spoken.seq,
                    effort: spoken.effort,
                    last: spoken.last,
                    way: contact.way,
                    condition: contact.condition,
                    reach: contact.reach.round() as u8,
                    at: speaker.at.map(|v| v as f32),
                    facing: speaker.facing,
                    opus: spoken.opus,
                });
                let session = seat.session.as_mut()?;
                if heard.is_some() {
                    let away: f64 = (0..3).map(|i| (listener.at[i] - speaker.at[i]).powi(2)).sum();
                    farthest = Some(away.sqrt().max(farthest.unwrap_or_default()));
                }
                session.follow(number, spoken.seq, heard)
            })
            .collect();
        if let (Some(blocks), Some(seat)) = (farthest, self.seats.get_mut(&from)) {
            seat.deeds.heard(spoken.effort, blocks);
        }
        letters
    }

    /// New keys and a new number for everybody, after the port has changed.
    fn greet_again(&mut self) {
        for seat in self.seats.values_mut() {
            seat.session = None;
            seat.greeted = f64::NEG_INFINITY;
        }
    }

    fn greet(&mut self, player: u128) -> Option<FromServer> {
        let (to_server, to_client) = (random()?, random()?);
        let number = u32::from_le_bytes(random()?);
        if self.seats.values().any(|s| s.session.as_ref().is_some_and(|s| s.number == number)) {
            return None;
        }
        let seat = self.seats.get_mut(&player)?;
        seat.session = Some(Session {
            number,
            from_client: Key::new(&to_server),
            to_client: Key::new(&to_client),
            sent: 0,
            window: Window::default(),
            reply: Reply::new(),
            waiting: Waiting::default(),
            hears: HashMap::new(),
        });
        seat.greeted = now();
        self.version += 1;
        Some(FromServer::Welcome(Welcome {
            session: number as i32,
            to_server: to_server.to_vec(),
            to_client: to_client.to_vec(),
            port: self.door.as_ref().map_or(0, |d| d.port),
            host: self.place.as_ref().and_then(|p| p.host.clone()).unwrap_or_default(),
        }))
    }

    /// The player never got this message. Without a welcome they would stay mute for good, and without the list nobody
    /// would have a name, so both are said again; a frame would come too late.
    fn missed(&mut self, player: u128, message: &FromServer) {
        let Some(seat) = self.seats.get_mut(&player) else { return };
        match message {
            FromServer::Welcome(lost) if seat.session.as_ref().is_some_and(|s| s.number == lost.session as u32) => {
                seat.session = None;
                self.version += 1;
            }
            FromServer::Everybody(_) => seat.knows = self.version.wrapping_sub(1),
            FromServer::Welcome(_) | FromServer::Frames(_) => {}
        }
    }

    fn others(&self, than: u128) -> Vec<Someone> {
        let here = self.seats.iter().filter(|(player, seat)| **player != than && seat.session.is_some());
        here.map(|(player, seat)| Someone {
            number: seat.number as i32,
            player: player.to_le_bytes().to_vec(),
            name: seat.name.clone(),
        })
        .collect()
    }

    /// Brings a player's place and name; the answer is what the player has to be told.
    fn bring(&mut self, player: u128, number: u32, name: String, person: Person) -> Vec<FromServer> {
        let mut out = Vec::new();
        let Some(seat) = self.seats.get_mut(&player) else { return out };
        seat.person = Some(person);
        if seat.number != number || seat.name != name {
            seat.number = number;
            seat.name = name;
            self.version += 1;
        }
        if seat.wants && seat.session.is_none() && now() - seat.greeted >= 1.0 {
            out.extend(self.greet(player));
        }
        let version = self.version;
        let Some(seat) = self.seats.get_mut(&player) else { return out };
        let Some(session) = &mut seat.session else { return out };
        session.reply.step(now());
        let mut waiting = std::mem::take(&mut session.waiting);
        if seat.knows != version {
            seat.knows = version;
            out.push(FromServer::Everybody(self.others(player)));
        }
        if !waiting.is_empty() {
            out.push(FromServer::Frames(waiting.pack()));
        }
        out
    }
}

/// Hands a frame to everybody who hears it, in range. Nothing is sent under the lock.
fn deliver(mut state: MutexGuard<State>, from: u128, spoken: &Spoken) {
    let letters = state.pass_on(from, spoken);
    drop(state);
    letters.into_iter().for_each(Letter::send);
}

/// Frames through the game's connection. The client had `sent` so many packets over UDP by then.
fn tunnelled(player: u128, number: u32, sent: u64, packed: &[u8]) {
    // Of a session before this one the count means nothing.
    let of_this = |session: &&mut Session| session.number == number;
    if let Some(session) = state().seats.get_mut(&player).and_then(|seat| seat.session.as_mut()).filter(of_this) {
        session.reply.through_the_game(sent);
    }
    for body in unpack(packed).take(TUNNEL_WAITS) {
        let mut state = state();
        let Some(seat) = state.seats.get_mut(&player).filter(|s| s.session.is_some()) else { return };
        let Some(spoken) = Spoken::read(body) else { return };
        if seat.limit.fits(now(), spoken.last) {
            deliver(state, player, &spoken);
        }
    }
}

/// A message through the game's connection, on its network thread.
pub fn receive(player: u128, message: FromClient) {
    match message {
        FromClient::Frames { session, sent, bodies } => tunnelled(player, session as u32, sent as u64, &bodies),
        FromClient::Enter => {
            let mut state = state();
            let seat = state.seats.entry(player).or_insert_with(Seat::new);
            seat.wants = true;
            seat.session = None;
        }
        FromClient::Leave => {
            let mut state = state();
            if let Some(seat) = state.seats.get_mut(&player) {
                seat.wants = false;
                seat.session = None;
                state.version += 1;
            }
        }
    }
}

/// A number that only somebody at this address can know, so that nobody has the voices sent to a stranger.
fn proof(from: SocketAddr, session: u32) -> u32 {
    static SECRET: OnceLock<RandomState> = OnceLock::new();
    SECRET.get_or_init(RandomState::new).hash_one((from, session)) as u32 | 1
}

/// A packet from the port, on its thread. What isn't sealed with the key of its session is met with silence.
fn packet(socket: &Arc<UdpSocket>, bytes: &mut [u8], from: SocketAddr) {
    let Some(header) = Header::read(bytes) else { return };
    let mut state = state();
    let of_session = |seat: &Seat| seat.session.as_ref().is_some_and(|s| s.number == header.session);
    let Some((&player, seat)) = state.seats.iter_mut().find(|(_, seat)| of_session(seat)) else { return };
    let Some(session) = &mut seat.session else { return };
    if !session.window.is_new(header.counter) {
        return;
    }
    let Some(body) = session.from_client.open(header, bytes) else { return };
    let latest = session.window.is_latest(header.counter);
    session.window.note(header.counter);
    match header.kind {
        Kind::Hello => {
            let Some(hello) = Hello::read(body).filter(|_| seat.limit.fits(now(), true)) else { return };
            let proof = proof(from, header.session);
            if latest && hello.proof == proof {
                session.reply.shown((socket.clone(), from), header.counter, now());
            }
            let answer = session.seal(Kind::Hello, |out| Hello { proof }.write(out));
            drop(state);
            if let Some(packet) = answer {
                Letter { socket: socket.clone(), to: from, packet }.send();
            }
        }
        Kind::Spoken => {
            let Some(spoken) = Spoken::read(body) else { return };
            if latest && session.reply.to().is_some_and(|(_, to)| *to == from) {
                session.reply.heard(now());
            }
            // Only packets that are really theirs count, so nobody can use up somebody else's limit.
            if seat.limit.fits(now(), spoken.last) {
                deliver(state, player, &spoken);
            }
        }
        Kind::Heard => {}
    }
}

fn listen(socket: &Arc<UdpSocket>, stop: &AtomicBool) {
    const TOO_LONG: i32 = 10040;
    let mut bytes = [0; LONGEST + 1];
    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut bytes) {
            Ok((len, from)) if len <= LONGEST => packet(socket, &mut bytes[..len], from),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            // Windows reports here that somebody we sent to is gone, and packets that are too long.
            Err(e) if e.kind() == ErrorKind::ConnectionReset || e.raw_os_error() == Some(TOO_LONG) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// Sockets for everybody, IPv4 and IPv6, on one port; 0 is any.
fn bind(port: u16) -> io::Result<Vec<UdpSocket>> {
    let six = UdpSocket::bind((Ipv6Addr::UNSPECIFIED, port));
    let port = six.as_ref().ok().and_then(|s| s.local_addr().ok()).map_or(port, |a| a.port());
    match (UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)), six) {
        (Ok(four), six) => Ok([Some(four), six.ok()].into_iter().flatten().collect()),
        // Except on Windows, the socket for IPv6 has taken IPv4 along.
        (Err(_), Ok(six)) if !cfg!(windows) => Ok(vec![six]),
        (Err(error), _) => Err(error),
    }
}

/// `only`: see [`Place::only`].
fn open(wanted: Port, only: Option<IpAddr>) -> io::Result<Door> {
    let sockets = match wanted {
        Port::Alone => vec![UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?],
        Port::Fixed(port) => match only {
            Some(only) => vec![UdpSocket::bind((only, port))?],
            None => bind(port)?,
        },
        Port::Typed { port, .. } => bind(port).or_else(|_| bind(0))?,
    };
    let port = sockets.first().map_or(Ok(0), |s| s.local_addr().map(|a| a.port()))?;
    let door = Door { wanted, port, stop: Arc::default() };
    for socket in sockets {
        socket.set_read_timeout(Some(Duration::from_millis(250)))?;
        socket.set_write_timeout(Some(Duration::from_millis(5)))?;
        let (socket, stop) = (Arc::new(socket), door.stop.clone());
        std::thread::Builder::new().name("voice server".into()).spawn(move || listen(&socket, &stop))?;
    }
    Ok(door)
}

/// The file of whoever runs the server; made if there is none yet. A dedicated server's own port and address are known, too.
fn read_place(host: &dyn ServerHost) -> Place {
    let mut place = Place::default();
    if let Ok(path) = ConfigPath::new(&format!("{MOD_ID}/{SETTINGS}")) {
        match host.config_files().read(&path) {
            Ok(bytes) => match std::str::from_utf8(&bytes).ok().and_then(Place::read) {
                Some(settings) => place = settings,
                None => eprintln!("{MOD_ID}: invalid {SETTINGS}, using defaults"),
            },
            Err(ConfigFileError::NotFound) => {
                if let Err(error) = host.config_files().write(&path, SETTINGS_TEXT.as_bytes()) {
                    eprintln!("{MOD_ID}: cannot create {SETTINGS}: {error:?}");
                }
            }
            Err(error) => eprintln!("{MOD_ID}: cannot read {SETTINGS}: {error:?}"),
        }
    }
    if host.dist() == Dist::DedicatedServer {
        let properties = std::fs::read_to_string(host.instance_dir().join("server.properties")).unwrap_or_default();
        place.port = place.port.or_else(|| Some(game_port(std::env::args(), &properties)));
        place.only = game_address(&properties);
    }
    place
}

/// What the reach of every voice in this game's own world is multiplied by.
pub fn range() -> f32 {
    state().place.as_ref().map_or(1.0, |place| place.range)
}

/// Changes it at once, for everybody. [`keep_range`] writes it down.
pub fn set_range(range: f32) {
    // Before the file was read there is nothing to change yet.
    if let Some(place) = &mut state().place {
        place.range = range.clamp(RANGE[0], RANGE[1]);
    }
}

pub fn keep_range() {
    KEEP.store(true, Ordering::Relaxed);
}

/// Writes the range into the file, in which the rest stays as it is.
fn write_range(host: &dyn ServerHost) {
    let Some(range) = state().place.as_ref().map(|place| place.range) else { return };
    let Ok(path) = ConfigPath::new(&format!("{MOD_ID}/{SETTINGS}")) else { return };
    let Ok(file) = host.config_files().read(&path) else { return };
    let Ok(file) = std::str::from_utf8(&file) else { return };
    if Place::read(file).is_some_and(|p| p.range == range) {
        return;
    }
    let Some(new) = Place::with_range(file, range) else {
        eprintln!("{MOD_ID}: cannot save voice range in invalid {SETTINGS}");
        return;
    };
    if let Err(error) = host.config_files().write(&path, new.as_bytes()) {
        eprintln!("{MOD_ID}: the range of voices can't be written down: {error:?}");
    }
}

fn wanted(host: &dyn ServerHost, place: &Place, current: Option<Port>) -> Port {
    if !host.server_is_published() {
        return Port::Alone;
    }
    if let Some(port) = place.port {
        return Port::Fixed(port);
    }
    let players = host.players().server_players().into_iter();
    let guests = players.filter_map(|p| {
        let here =
            p.address(host).and_then(|a| a.parse::<IpAddr>().ok()).is_none_or(|a| a.to_canonical().is_loopback());
        Some((p.connect_address(host)?.port, !here))
    });
    current.unwrap_or(Port::Alone).for_guests(guests)
}

/// Opens the port, and another one when the world is opened to others.
fn look_after_the_door(host: &dyn ServerHost) {
    let (place, current) = {
        let Some(mut state) = try_state() else { return };
        if now() < state.look_at || state.seats.is_empty() {
            return;
        }
        state.look_at = now() + LOOK_EVERY;
        (state.place.clone(), state.door.as_ref().map(|d| (d.wanted, d.port)))
    };
    let place = place.unwrap_or_else(|| read_place(host));
    let wanted = wanted(host, &place, current.map(|(wanted, _)| wanted));
    let online: Vec<u128> = host.players().server_players().into_iter().map(PlayerRef::uuid).collect();
    let stays = current.is_some_and(|(before, port)| port != 0 && same_port(before, wanted));
    let door = (!stays).then(|| open(wanted, place.only));
    let Some(mut state) = try_state() else { return };
    state.place = Some(place);
    let before = state.seats.len();
    state.seats.retain(|player, _| online.contains(player));
    if state.seats.len() != before {
        state.version += 1;
    }
    match door {
        None => {
            if let Some(door) = &mut state.door {
                door.wanted = wanted;
            }
        }
        Some(Ok(door)) => {
            if wanted != Port::Alone {
                eprintln!("{MOD_ID}: voice chat listens on UDP port {}", door.port);
            }
            state.door = Some(door);
            state.greet_again();
        }
        Some(Err(error)) => {
            state.look_at = now() + OPEN_AGAIN;
            if current.is_none_or(|(before, _)| before != wanted) {
                eprintln!("{MOD_ID}: voice chat goes through the game's connection, no UDP port: {error}");
                state.door = Some(Door { wanted, port: 0, stop: Arc::default() });
                state.greet_again();
            }
        }
    }
}

fn same_port(a: Port, b: Port) -> bool {
    match (a, b) {
        (Port::Typed { port: a, .. }, Port::Typed { port: b, .. }) => a == b,
        _ => a == b,
    }
}

pub fn joined(_: &mut dyn ServerHost, player: u128) {
    let mut state = state();
    state.seats.entry(player).or_insert_with(Seat::new);
    // A guest has typed the port.
    state.look_at = 0.0;
}

pub fn left(player: u128) {
    let mut state = state();
    if state.seats.remove(&player).is_some() {
        state.version += 1;
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    look_after_the_door(host);
    if KEEP.swap(false, Ordering::Relaxed) {
        write_range(host);
    }
    let dimension = level.dimension_id();
    let here: Vec<_> = host
        .players()
        .server_players()
        .into_iter()
        .filter(|p| p.entity().level(host) == Some(level))
        .filter_map(|p| {
            let condition = Condition::NONE.with(Condition::UNDER_WATER, p.entity().is_under_water(host) == Some(true));
            let at = p.entity().eye_position(host).map(|[x, y, z]| [x, y - 0.15, z])?;
            let spectator = p.is_spectator(host) == Some(true);
            let facing = p.entity().rotation(host).map_or(Facing::SOUTH, |[yaw, pitch]| Facing::new(yaw, pitch));
            let person = Person { at, facing, dimension, condition, spectator };
            Some((p, p.name(host).unwrap_or_default(), person))
        })
        .collect();
    if here.is_empty() {
        return;
    }
    let messages: Vec<_> = {
        let Some(mut state) = try_state() else { return };
        here.into_iter()
            .map(|(player, name, person)| {
                let messages = state.bring(player.uuid(), player.entity().id(), name, person);
                let deeds = state.seats.get_mut(&player.uuid()).map(|seat| std::mem::take(&mut seat.deeds.done));
                (player, messages, deeds.unwrap_or_default())
            })
            .collect()
    };
    for (player, messages, deeds) in messages {
        for id in deeds {
            earn(host, player, id);
        }
        for message in messages {
            if !super::protocol::tell(host, player, &message) {
                state().missed(player.uuid(), &message);
            }
        }
    }
}

pub fn closed() {
    *state() = State::default();
}
