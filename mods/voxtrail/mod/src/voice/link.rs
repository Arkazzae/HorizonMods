//! The client's end of the line: UDP to the server, or through the game's connection when UDP doesn't get through.
//!
//! Until the server has answered over UDP, and whenever it stops, frames go through the game's connection, so there is a
//! voice from the first moment. [`run`] is the only thread here: it says hello and receives. Frames go out on the thread
//! of whoever calls [`speak`].

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::Thread;
use std::time::{Duration, Instant};

use crate::MOD_ID;
use mod_api::{
    ClientHost, HandlerThread, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, ToClient, ToServer,
};
use voxtrail_audio::line::{Act, Line, places};
use voxtrail_audio::packet::{
    Effort, Facing, Header, Heard, Hello, Kind, LONGEST, Spoken, Waiting, Way, Window, unpack,
};
use voxtrail_audio::state::Condition;
use voxtrail_audio::tuning::{OPUS_LONGEST, UDP_AGAIN};

use super::crypt::Key;
use super::{server, settings, speaker};

/// One frame on its way out.
pub struct Outgoing {
    pub effort: Effort,
    pub last: bool,
    pub opus: Vec<u8>,
}

/// One frame that came in.
#[derive(Clone)]
pub struct Incoming {
    pub speaker: u32,
    pub seq: u16,
    pub last: bool,
    pub way: Way,
    pub condition: Condition,
    pub reach: f32,
    pub at: [f32; 3],
    pub facing: Facing,
    pub opus: Vec<u8>,
}

impl From<&Heard<'_>> for Incoming {
    fn from(heard: &Heard) -> Self {
        Self {
            speaker: heard.speaker,
            seq: heard.seq,
            last: heard.last,
            way: heard.way,
            condition: heard.condition,
            reach: f32::from(heard.reach),
            at: heard.at,
            facing: heard.facing,
            opus: heard.opus.to_vec(),
        }
    }
}

/// Whose number a [`Incoming::speaker`] is. The server tells it through the game's connection.
#[derive(Clone, Debug, PartialEq)]
pub struct Who {
    pub player: u128,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// No voice server here.
    #[default]
    Off,
    /// Looks whether UDP gets through. Voices already go through the game's connection.
    Connecting,
    Udp,
    /// Through the game's connection.
    Tunnel,
}

/// What a client tells the server through the game's connection.
#[derive(PayloadCodec)]
pub enum FromClient {
    /// Wants to take part; the server answers with a [`Welcome`].
    Enter,
    Leave,
    /// Bodies of [`Spoken`], packed, by a client without UDP. None at all when it has just lost it.
    Frames {
        session: i32,
        /// Packets the client had sent over UDP in this session by then.
        sent: i64,
        bodies: Vec<u8>,
    },
}

/// What the server tells a client through the game's connection.
#[derive(PayloadCodec)]
pub enum FromServer {
    Welcome(Welcome),
    /// All the others with voice chat.
    Everybody(Vec<Someone>),
    /// Bodies of [`Heard`], packed.
    Frames(Vec<u8>),
}

#[derive(PayloadCodec)]
pub struct Welcome {
    pub session: i32,
    pub to_server: Vec<u8>,
    pub to_client: Vec<u8>,
    /// 0 when the server has no UDP.
    pub port: u16,
    /// Empty: where the player found the game.
    pub host: String,
}

#[derive(PayloadCodec)]
pub struct Someone {
    pub number: i32,
    pub player: Vec<u8>,
    pub name: String,
}

static TO_SERVER: OnceLock<ToServer<FromClient>> = OnceLock::new();
static TO_CLIENT: OnceLock<ToClient<FromServer>> = OnceLock::new();
static STATE: Mutex<State> = Mutex::new(State::new());
/// The number of the next frame. Goes on when a new session begins in the middle of an utterance.
static SEQ: AtomicU16 = AtomicU16::new(0);

struct State {
    told: bool,
    /// The address the player joined with; `None` for a world of their own.
    joined: Option<String>,
    session: Option<Arc<Session>>,
    everybody: Vec<(u32, Who)>,
}

impl State {
    const fn new() -> Self {
        Self { told: false, joined: None, session: None, everybody: Vec::new() }
    }
}

struct Session {
    number: u32,
    to_server: Key,
    to_client: Key,
    sent: AtomicU64,
    out: Mutex<Out>,
    looking: AtomicBool,
    /// A voice has gone out or come in since the thread looked the last time.
    busy: AtomicBool,
    over: AtomicBool,
    thread: OnceLock<Thread>,
}

/// The way out. Under one lock, so that nothing waits for the game's connection once UDP is open.
#[derive(Default)]
struct Out {
    /// Where UDP gets through.
    udp: Option<(Arc<UdpSocket>, SocketAddr)>,
    /// Frames for the next tick on the game's connection, while there is no UDP.
    waiting: Waiting,
    /// The server still has to hear that UDP doesn't get through any more.
    fell_back: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Session {
    fn is_over(&self) -> bool {
        self.over.load(Ordering::Relaxed)
    }

    /// Its thread ends by itself, within a quarter of a second.
    fn end(&self) {
        self.over.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.get() {
            thread.unpark();
        }
    }

    fn send(&self, socket: &UdpSocket, to: SocketAddr, kind: Kind, write: impl FnOnce(&mut Vec<u8>)) {
        let counter = self.sent.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(packet) = self.to_server.seal(Header { kind, session: self.number, counter }, write) {
            let _ = socket.send_to(&packet, to);
        }
    }

    /// Says what the answer to a hello says.
    fn receive(&self, packet: &mut [u8], window: &mut Window) -> Option<Hello> {
        let header = Header::read(packet)?;
        if header.session != self.number || !window.is_new(header.counter) {
            return None;
        }
        let body = self.to_client.open(header, packet)?;
        window.note(header.counter);
        match header.kind {
            Kind::Hello => Hello::read(body),
            Kind::Heard => {
                self.busy.store(true, Ordering::Relaxed);
                hear(body);
                None
            }
            Kind::Spoken => None,
        }
    }
}

fn hear(body: &[u8]) {
    let Some(heard) = Heard::read(body) else { return };
    speaker::heard(Incoming::from(&heard));
}

pub fn who(number: u32) -> Option<Who> {
    lock(&STATE).everybody.iter().find(|(n, _)| *n == number).map(|(_, who)| who.clone())
}

/// Everybody with voice chat on this server but the player themselves.
pub fn everybody() -> Vec<(u32, Who)> {
    lock(&STATE).everybody.clone()
}

pub fn has_peers() -> bool {
    !lock(&STATE).everybody.is_empty()
}

pub fn status() -> Status {
    let state = lock(&STATE);
    match &state.session {
        Some(session) if lock(&session.out).udp.is_some() => Status::Udp,
        Some(session) if session.looking.load(Ordering::Relaxed) => Status::Connecting,
        Some(_) => Status::Tunnel,
        None if state.told => Status::Connecting,
        None => Status::Off,
    }
}

/// Sends a frame. From any thread, never waits; thrown away while there is no connection. While the player tests how they
/// sound, the others get nothing but the end of what was said before.
pub fn speak(frame: Outgoing) {
    let Some(session) = lock(&STATE).session.clone() else { return };
    let testing = speaker::testing().is_some();
    if frame.opus.len() > OPUS_LONGEST || testing && !frame.last {
        return;
    }
    let opus: &[u8] = if testing { &[] } else { &frame.opus[..] };
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let spoken = Spoken { seq, effort: frame.effort, last: frame.last, opus };
    let mut out = lock(&session.out);
    if let Some((socket, to)) = out.udp.clone() {
        drop(out);
        session.busy.store(true, Ordering::Relaxed);
        return session.send(&socket, to, Kind::Spoken, |out| spoken.write(out));
    }
    let mut body = Vec::with_capacity(128);
    spoken.write(&mut body);
    out.waiting.push(0, body, frame.last);
}

/// Looks for a way over UDP as long as the session lasts.
fn run(session: &Session, places: &[(String, u16)]) {
    let _ = session.thread.set(std::thread::current());
    let mut window = Window::default();
    while !session.is_over() {
        let found =
            |(host, port): &(String, u16)| (host.as_str(), *port).to_socket_addrs().into_iter().flatten().take(4);
        for to in places.iter().flat_map(found) {
            talk(session, to, &mut window);
            let mut out = lock(&session.out);
            out.fell_back |= out.udp.take().is_some();
        }
        session.looking.store(false, Ordering::Relaxed);
        let again = Instant::now() + Duration::from_secs_f64(UDP_AGAIN);
        while !session.is_over() && Instant::now() < again {
            std::thread::park_timeout(again - Instant::now());
        }
    }
}

/// Talks to one address until it stops answering or the session is over.
fn talk(session: &Session, to: SocketAddr, window: &mut Window) {
    let any: IpAddr = if to.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let Ok(socket) = UdpSocket::bind((any, 0)).map(Arc::new) else { return };
    let _ = socket.set_write_timeout(Some(Duration::from_millis(5)));
    let start = Instant::now();
    let now = || start.elapsed().as_secs_f64();
    let mut line = Line::new(now());
    let mut hello = Hello { proof: 0 };
    let mut bytes = [0; LONGEST + 1];
    while !session.is_over() {
        if session.busy.swap(false, Ordering::Relaxed) {
            line.busy();
        }
        match line.step(now()) {
            Some(Act::Hello) => session.send(&socket, to, Kind::Hello, |out| hello.write(out)),
            Some(Act::GiveUp) => return,
            None => {}
        }
        if socket.set_read_timeout(Some(Duration::from_secs_f64(line.wait(now()).clamp(0.005, 0.25)))).is_err() {
            return;
        }
        match socket.recv_from(&mut bytes) {
            Ok((len, _)) if len <= LONGEST => {
                let Some(answer) = session.receive(&mut bytes[..len], window) else { continue };
                // From here on nothing leaves through the game: it would count as later than the hello below.
                let mut out = lock(&session.out);
                // At once when it is news: the server waits for it, at first and after a router has moved us.
                if std::mem::replace(&mut hello, answer) != answer {
                    session.send(&socket, to, Kind::Hello, |out| answer.write(out));
                }
                if line.answered(now()) {
                    out.udp = Some((socket.clone(), to));
                    out.fell_back = false;
                    for body in out.waiting.take() {
                        session.send(&socket, to, Kind::Spoken, |out| out.extend_from_slice(&body));
                    }
                }
            }
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            // Windows reports here that nobody listens at the other end.
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// A message through the game's connection, on its network thread.
fn receive(message: FromServer) {
    match message {
        FromServer::Welcome(welcome) => start(&welcome),
        FromServer::Everybody(all) => {
            let named = all.into_iter().filter_map(|one| {
                let player = u128::from_le_bytes(one.player.try_into().ok()?);
                Some((one.number as u32, Who { player, name: one.name }))
            });
            let mut state = lock(&STATE);
            if state.told {
                state.everybody = named.collect();
            }
        }
        FromServer::Frames(packed) => unpack(&packed).for_each(hear),
    }
}

fn start(welcome: &Welcome) {
    let (Ok(to_server), Ok(to_client)) = (welcome.to_server[..].try_into(), welcome.to_client[..].try_into()) else {
        return;
    };
    let mut state = lock(&STATE);
    if !state.told {
        return;
    }
    let places = places(state.joined.as_deref(), &welcome.host, welcome.port);
    let session = Arc::new(Session {
        number: welcome.session as u32,
        to_server: Key::new(to_server),
        to_client: Key::new(to_client),
        sent: AtomicU64::new(0),
        out: Mutex::default(),
        looking: AtomicBool::new(!places.is_empty()),
        busy: AtomicBool::new(false),
        over: AtomicBool::new(false),
        thread: OnceLock::new(),
    });
    if !places.is_empty() {
        let own = session.clone();
        let thread = std::thread::Builder::new().name("voice link".into());
        if thread.spawn(move || run(&own, &places)).is_err() {
            session.looking.store(false, Ordering::Relaxed);
        }
    }
    if let Some(before) = state.session.replace(session) {
        before.end();
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar("1").executes_on(HandlerThread::Network);
    let to_server =
        view.play_to_server_typed::<FromClient>(PayloadId(format!("{MOD_ID}:voice_to_server")), |message, context| {
            if let Ok(player) = context.player() {
                server::receive(player.uuid(), message);
            }
            Ok(())
        });
    let to_client =
        view.play_to_client_typed::<FromServer>(PayloadId(format!("{MOD_ID}:voice_to_client")), |message, _| {
            receive(message);
            Ok(())
        });
    let _ = TO_SERVER.set(to_server);
    let _ = TO_CLIENT.set(to_client);
}

/// For the server's end. False when it didn't go out: the engine throws messages away while too much of the world still
/// waits for the player, which happens to a slow computer after joining and after a death.
pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: &FromServer) -> bool {
    TO_CLIENT.get().is_some_and(|way| way.send(host, player, message).is_ok())
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(game) = host.client_session().client_server() else { return closed() };
    let Some(way) = TO_SERVER.get() else { return };
    let settings = settings::get();
    let wish = settings.on;
    let (told, session) = {
        let mut state = lock(&STATE);
        state.joined = game.address;
        (state.told, state.session.clone())
    };
    if wish != told {
        let message = if wish {
            FromClient::Enter
        } else {
            closed();
            FromClient::Leave
        };
        // Set first: the answer may be here before `send` is back.
        lock(&STATE).told = wish;
        if way.send(host, &message).is_err() {
            lock(&STATE).told = told;
        }
        return;
    }
    let Some(session) = session else { return };
    let mut out = lock(&session.out);
    let fell_back = std::mem::take(&mut out.fell_back);
    if out.udp.is_some() || !fell_back && out.waiting.is_empty() {
        return;
    }
    let sent = session.sent.load(Ordering::Relaxed) as i64;
    let message = FromClient::Frames { session: session.number as i32, sent, bodies: out.waiting.pack() };
    drop(out);
    // Every tick is not too often: it is handled on the network thread, and the player's other messages have turns of
    // their own.
    let _ = way.send(host, &message);
}

pub fn closed() {
    let before = std::mem::replace(&mut *lock(&STATE), State::new());
    if let Some(session) = before.session {
        session.end();
    }
}
