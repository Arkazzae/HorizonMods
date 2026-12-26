//! The way to the voice server: addresses, the port, and when the client gives up on UDP.

use std::net::IpAddr;
use toml_edit::{DocumentMut, Item, Value};

use crate::tuning::{
    HELLO_AGAIN, HELLO_AGAIN_TRIES, HELLO_EVERY, HELLO_TRIES, KEEP_ALIVE, KEEP_ALIVE_TALKING, RANGE, UDP_QUIET,
};

/// What the client's end has to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Say hello and wait for the answer.
    Hello,
    /// Nobody answers here.
    GiveUp,
}

/// One address the client tries, from the first hello until nobody answers any more. Times are in seconds on the
/// caller's clock.
///
/// Only the answer to a hello says that the line lives. A voice that comes in shows no more than that the way from the
/// server works: when only the other way is dead, the player would go on hearing everybody and never learn that nobody
/// hears them. A bad line must not look like a dead one either, so an open line gets many tries, close together.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// Hellos since the last answer.
    unanswered: u32,
    /// When the last answer came.
    answered: f64,
    next: f64,
    open: bool,
}

impl Line {
    pub const fn new(now: f64) -> Self {
        Self { unanswered: 0, answered: now, next: now, open: false }
    }

    /// The server has answered here.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Seconds until [`Line::step`] has something to do.
    pub fn wait(&self, now: f64) -> f64 {
        (self.next - now).max(0.0)
    }

    pub fn step(&mut self, now: f64) -> Option<Act> {
        if now < self.next {
            return None;
        }
        let (every, tries) = if self.open { (HELLO_AGAIN, HELLO_AGAIN_TRIES) } else { (HELLO_EVERY, HELLO_TRIES) };
        if self.unanswered >= tries {
            return Some(Act::GiveUp);
        }
        self.unanswered += 1;
        self.next = now + every;
        Some(Act::Hello)
    }

    /// A voice is on the line: its death should be noticed soon.
    pub fn busy(&mut self) {
        if self.open && self.unanswered == 0 {
            self.next = self.next.min(self.answered + KEEP_ALIVE_TALKING);
        }
    }

    /// The server answered a hello. True when this has opened the line: the server should hear at once that it works
    /// both ways.
    pub fn answered(&mut self, now: f64) -> bool {
        self.unanswered = 0;
        self.answered = now;
        self.next = now + KEEP_ALIVE;
        !std::mem::replace(&mut self.open, true)
    }
}

/// The server's end of a line. Voices go to `to` over UDP once the client has shown that it works both ways, and
/// through the game's connection when the client talks that way. What comes over the two of them may arrive in any
/// order, so the client's count of its UDP packets says what was first.
#[derive(Clone, Debug)]
pub struct Reply<T> {
    to: Option<T>,
    /// The counter of the packet that has shown it last.
    shown: u64,
    /// When the client was heard there.
    heard: f64,
    /// Packets the client had sent over UDP when it last talked through the game's connection.
    left: u64,
}

impl<T> Reply<T> {
    pub const fn new() -> Self {
        Self { to: None, shown: 0, heard: 0.0, left: 0 }
    }

    /// Where to over UDP; `None` for the game's connection.
    pub fn to(&self) -> Option<&T> {
        self.to.as_ref()
    }

    /// The client's packet with this counter has shown that UDP works both ways.
    pub fn shown(&mut self, to: T, counter: u64, now: f64) {
        // One that was long on its way: the client has given this line up since.
        if counter > self.left {
            (self.to, self.shown, self.heard) = (Some(to), counter, now);
        }
    }

    /// The client's voice came over UDP.
    pub fn heard(&mut self, now: f64) {
        self.heard = now;
    }

    /// Something came through the game's connection, sent after `sent` packets over UDP: the client wants to be
    /// answered that way. Unless it was still on its way when the line opened: then it says nothing about the line.
    pub fn through_the_game(&mut self, sent: u64) {
        self.left = sent;
        if self.shown <= sent {
            self.to = None;
        }
    }

    /// Stops sending over UDP to whoever hasn't been heard there for long.
    pub fn step(&mut self, now: f64) {
        if now - self.heard > UDP_QUIET {
            self.to = None;
        }
    }
}

/// Splits `host`, `host:port`, `1.2.3.4:port`, `[::1]:port` or `::1`. `None` for what isn't an address, like the words
/// the game shows in place of an invite.
pub fn address(text: &str) -> Option<(&str, Option<u16>)> {
    let text = text.trim();
    let (host, port) = if let Some(rest) = text.strip_prefix('[') {
        let (host, rest) = rest.split_once(']')?;
        (host, if rest.is_empty() { None } else { Some(rest.strip_prefix(':')?) })
    } else if text.matches(':').count() == 1 {
        let (host, port) = text.split_once(':')?;
        (host, Some(port))
    } else {
        (text, None)
    };
    let known = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '%');
    if host.is_empty() || !host.chars().all(known) {
        return None;
    }
    let port = match port {
        Some(port) => Some(port.parse().ok().filter(|p| *p != 0)?),
        None => None,
    };
    Some((host, port))
}

/// Where the client looks for the voice server, in this order: the address that whoever runs it has set, and the one the
/// player joined with. In a world of one's own (`None`) it is this very computer. Port 0: there is no UDP.
pub fn places(joined: Option<&str>, host: &str, port: u16) -> Vec<(String, u16)> {
    if port == 0 {
        return Vec::new();
    }
    let Some(joined) = joined else { return vec![("127.0.0.1".to_owned(), port)] };
    let own = address(host).map(|(host, own)| (host.to_owned(), own.unwrap_or(port)));
    let typed = address(joined).map(|(host, _)| (host.to_owned(), port)).filter(|typed| own.as_ref() != Some(typed));
    own.into_iter().chain(typed).collect()
}

/// The value of `key` in a file of `key = value` lines, as in `server.properties`. Quotes around it don't count.
pub fn value<'a>(file: &'a str, key: &str) -> Option<&'a str> {
    file.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name.trim() == key).then(|| value.trim().trim_matches('"'))
    })
}

/// What whoever runs the server sets for voice chat.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// `None`: the number of the game's own port.
    pub port: Option<u16>,
    /// Where the players find the voice, when it isn't where they found the game. May end with a port of its own.
    pub host: Option<String>,
    /// What the reach of every voice is multiplied by.
    pub range: f32,
    /// The only address of this computer to listen on; `None`: all of them. The game's own setting, not in our file.
    pub only: Option<IpAddr>,
}

impl Default for Place {
    fn default() -> Self {
        Self { port: None, host: None, range: 1.0, only: None }
    }
}

impl Place {
    const RANGE: &str = "voice_range";

    pub fn read(file: &str) -> Option<Self> {
        let doc = file.parse::<DocumentMut>().ok()?;
        let range = doc
            .get(Self::RANGE)
            .and_then(|item| item.as_float().or_else(|| item.as_integer().map(|n| n as f64)).filter(|n| n.is_finite()));
        Some(Self {
            range: range.map_or(1.0, |v| (v as f32).clamp(RANGE[0], RANGE[1])),
            port: doc
                .get("voice_port")
                .and_then(Item::as_integer)
                .and_then(|p| u16::try_from(p).ok())
                .filter(|p| *p != 0),
            host: doc.get("voice_host").and_then(Item::as_str).filter(|v| address(v).is_some()).map(str::to_owned),
            only: None,
        })
    }

    /// Keep comments and extensions, and leave unreadable files alone.
    pub fn with_range(file: &str, range: f32) -> Option<String> {
        let mut doc = file.parse::<DocumentMut>().ok()?;
        let mut new = Value::from(range.to_string().parse::<f64>().ok()?);
        if let Some(old) = doc.get(Self::RANGE) {
            let old = old.as_value()?;
            if !old.is_float() && !old.is_integer() {
                return None;
            }
            *new.decor_mut() = old.decor().clone();
        }
        doc[Self::RANGE] = Item::Value(new);
        Some(doc.to_string())
    }
}

/// Which port the voice server opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    /// Nobody else can join, so only this computer reaches it.
    Alone,
    /// This one and no other: the routers are set up for it.
    Fixed(u16),
    /// The game doesn't tell its own port, but the players typed one. Any other will do when it's taken.
    Typed {
        port: u16,
        /// By somebody from another computer, so it isn't just the near end of a tunnel.
        outside: bool,
    },
}

impl Port {
    /// The port for these guests, each with the port they typed and whether they come from another computer. Once
    /// somebody from outside has typed one, it stays.
    #[must_use]
    pub fn for_guests(self, mut guests: impl Iterator<Item = (u16, bool)>) -> Self {
        let kept = matches!(self, Self::Typed { .. }).then_some(self);
        if let Some(Self::Typed { outside: true, .. }) = kept {
            return self;
        }
        let first = guests.next();
        let from_outside = first.into_iter().chain(guests).find(|(_, outside)| *outside);
        let typed = |(port, outside)| Self::Typed { port, outside };
        from_outside.map(typed).or(kept).or(first.map(typed)).unwrap_or(Self::Alone)
    }
}

/// The port of a dedicated server, by how it was started and by its `server.properties`.
pub fn game_port(arguments: impl Iterator<Item = String>, properties: &str) -> u16 {
    let mut arguments = arguments.skip_while(|a| a != "--port");
    let started = arguments.nth(1).and_then(|p| p.parse().ok());
    started.or_else(|| value(properties, "server-port")?.parse().ok()).filter(|p| *p != 0).unwrap_or(25_565)
}

/// The one address that a dedicated server listens on, by its `server.properties`. A server that is kept on this computer
/// or in a private network has its voice chat there too.
pub fn game_address(properties: &str) -> Option<IpAddr> {
    // The file has a backslash before every colon.
    value(properties, "server-ip")?.replace('\\', "").parse().ok()
}

#[cfg(test)]
mod tests {
    use crate::rng::Rng;

    use super::*;

    /// Runs a line until it gives up or `seconds` have passed; `answers` says which hellos the server hears.
    fn run(seconds: f64, answers: impl Fn(f64) -> bool) -> (Vec<f64>, Option<f64>) {
        let (mut line, mut hellos, mut now) = (Line::new(0.0), Vec::new(), 0.0);
        while now < seconds {
            match line.step(now) {
                Some(Act::GiveUp) => return (hellos, Some(now)),
                Some(Act::Hello) => {
                    hellos.push(now);
                    if answers(now) {
                        line.answered(now + 0.05);
                    }
                }
                None => {}
            }
            now += line.wait(now).max(0.01);
        }
        (hellos, None)
    }

    #[test]
    fn a_line_that_dies_in_a_word_is_noticed_soon() {
        // The voices of the others may well go on: `busy` is not an answer.
        for (talking, soonest, latest) in [(true, 1.5, 2.2), (false, 5.5, 6.7)] {
            let (mut line, mut now) = (Line::new(0.0), 0.0);
            let died = 7.0;
            let gave_up = loop {
                if talking {
                    line.busy();
                }
                match line.step(now) {
                    Some(Act::GiveUp) => break now - died,
                    Some(Act::Hello) if now < died => {
                        line.answered(now);
                    }
                    _ => {}
                }
                now += 0.02;
            };
            assert!((soonest..latest).contains(&gave_up) || !talking && gave_up < latest, "{talking}: {gave_up}");
        }
    }

    /// How often a line is given up in `hours` of talking when this share of the packets is lost each way.
    fn given_up(hours: f64, lost: f32, rng: &mut Rng) -> u32 {
        let (mut line, mut now, mut times) = (Line::new(0.0), 0.0, 0);
        line.answered(0.0);
        while now < hours * 3600.0 {
            line.busy();
            match line.step(now) {
                Some(Act::GiveUp) => {
                    times += 1;
                    line = Line::new(now);
                    line.answered(now);
                }
                Some(Act::Hello) if rng.unit() >= lost && rng.unit() >= lost => {
                    line.answered(now);
                }
                _ => {}
            }
            now += 0.02;
        }
        times
    }

    #[test]
    fn a_line_that_loses_packets_is_kept() {
        let mut rng = Rng::new(7);
        assert_eq!(given_up(3.0, 0.05, &mut rng), 0);
        assert_eq!(given_up(3.0, 0.1, &mut rng), 0);
        assert!(given_up(3.0, 0.2, &mut rng) < 15, "one in five lost each way: hardly to be understood any more");
        assert!(given_up(0.1, 1.0, &mut rng) > 100);
    }

    #[test]
    fn the_server_answers_the_way_the_client_talks() {
        let mut reply = Reply::new();
        reply.through_the_game(0);
        assert_eq!(reply.to(), None);
        // Hello 1 asks, hello 2 has the proof. What the client had sent through the game before comes in only now.
        reply.shown("there", 2, 10.0);
        reply.through_the_game(0);
        reply.through_the_game(1);
        assert_eq!(reply.to(), Some(&"there"), "leftovers don't shut a line that has opened since");
        // It has talked over UDP and found the line dead.
        reply.through_the_game(60);
        assert_eq!(reply.to(), None);
        reply.shown("there", 59, 12.0);
        assert_eq!(reply.to(), None, "a late hello doesn't open it again");
        reply.shown("elsewhere", 63, 42.0);
        assert_eq!(reply.to(), Some(&"elsewhere"));
    }

    #[test]
    fn the_server_stops_sending_where_nobody_is_heard() {
        let mut reply = Reply::new();
        reply.shown("there", 2, 10.0);
        reply.heard(15.0);
        reply.step(15.0 + UDP_QUIET);
        assert!(reply.to().is_some());
        reply.step(15.1 + UDP_QUIET);
        assert!(reply.to().is_none());
    }

    #[test]
    fn the_voice_is_looked_for_where_it_was_set_and_where_the_game_is() {
        let at = |host: &str, port| (host.to_owned(), port);
        assert_eq!(places(Some("play.example.org:25599"), "", 24454), [at("play.example.org", 24454)]);
        assert_eq!(places(Some("192.168.0.7"), "1.2.3.4:900", 24454), [at("1.2.3.4", 900), at("192.168.0.7", 24454)]);
        assert_eq!(places(Some("1.2.3.4:25565"), "1.2.3.4", 24454), [at("1.2.3.4", 24454)]);
        assert_eq!(places(None, "1.2.3.4", 24454), [at("127.0.0.1", 24454)], "a world of one's own");
        assert_eq!(places(Some("Friend's world"), "", 24454), []);
        assert_eq!(places(Some("Friend's world"), "1.2.3.4", 24454), [at("1.2.3.4", 24454)]);
        assert_eq!(places(Some("play.example.org"), "1.2.3.4", 0), [], "no UDP there");
    }

    #[test]
    fn a_silent_address_is_given_up_after_a_second_and_a_half() {
        let (hellos, end) = run(60.0, |_| false);
        assert_eq!(hellos.len(), 3);
        assert!((1.4..1.7).contains(&end.unwrap()), "{end:?}");
    }

    #[test]
    fn an_open_line_is_kept_open() {
        let (hellos, end) = run(61.0, |_| true);
        assert_eq!(end, None);
        assert!((12..15).contains(&hellos.len()), "{}", hellos.len());
    }

    #[test]
    fn one_lost_hello_is_no_reason_to_give_up() {
        let (_, end) = run(600.0, |now| (now * 2.0) as u32 % 3 != 0);
        assert_eq!(end, None);
    }

    #[test]
    fn a_line_that_goes_quiet_is_given_up_soon() {
        let (_, end) = run(60.0, |now| now < 20.0);
        assert!((21.0..27.0).contains(&end.unwrap()), "{end:?}");
    }

    #[test]
    fn only_the_first_answer_opens_the_line() {
        let mut line = Line::new(0.0);
        assert!(!line.is_open());
        assert!(line.answered(0.1) && line.is_open());
        assert!(!line.answered(5.0));
    }

    #[test]
    fn addresses_come_in_many_forms() {
        assert_eq!(address("play.example.com"), Some(("play.example.com", None)));
        assert_eq!(address("play.example.com:25570"), Some(("play.example.com", Some(25_570))));
        assert_eq!(address(" 192.168.1.4:25565 "), Some(("192.168.1.4", Some(25_565))));
        assert_eq!(address("[2001:db8::7]:25565"), Some(("2001:db8::7", Some(25_565))));
        assert_eq!(address("[::1]"), Some(("::1", None)));
        assert_eq!(address("fe80::1%eth0"), Some(("fe80::1%eth0", None)));
        for no in ["Friend's world", "", ":25565", "[::1", "host:99999", "host:0", "host:", "[::1]25565", "a b:1"] {
            assert_eq!(address(no), None, "{no}");
        }
    }

    #[test]
    fn the_file_of_the_server_may_say_anything() {
        let file = "# voice\nvoice_port = 24454\nvoice_host = \"voice.example.com:7000\" # public\nvoice_range = 1.5\n";
        let place = Place { port: Some(24_454), host: Some("voice.example.com:7000".into()), range: 1.5, only: None };
        assert_eq!(Place::read(file), Some(place));
        assert_eq!(
            ["99", "0", "NaN", "far"].map(|v| Place::read(&format!("voice_range={v}")).unwrap_or_default().range),
            [2.0, 0.5, 1.0, 1.0]
        );
        for nothing in ["", "voice_port = 0\nvoice_host = \"\"", "voice_port=-3\nvoice_host=a b", "voice_port", "=\n="]
        {
            assert_eq!(Place::read(nothing).unwrap_or_default(), Place::default(), "{nothing}");
        }
    }

    #[test]
    fn one_value_changes_and_the_rest_of_the_file_stays() {
        let old = "# mine\nvoice_port = 24454 # firewall\nvoice_range=1 # blocks\n\n[other]\nvoice_range = 2";
        let new = Place::with_range(old, 1.25).unwrap();
        assert_eq!(new, old.replace("range=1", "range=1.25") + "\n");
        let place = Place::read(&new).unwrap();
        assert_eq!(place.range, 1.25);
        assert_eq!(place.port, Some(24454));
        for file in ["", "voice_port = 0\n", "[other]\nvoice_range = 2"] {
            let new = Place::with_range(file, 0.5).unwrap();
            assert_eq!(Place::read(&new).unwrap().range, 0.5);
        }
    }

    #[test]
    fn changing_range_does_not_replace_a_broken_server_config() {
        for file in ["voice_range = 1\nvoice_range = 2", "voice_port =", "voice_range = 'near'", "[voice_range]"] {
            assert!(Place::with_range(file, 1.5).is_none());
        }
    }

    #[test]
    fn the_port_a_guest_from_outside_typed_is_kept() {
        let tunnel = Port::Typed { port: 40_123, outside: false };
        let real = Port::Typed { port: 25_565, outside: true };
        let ask = |now: Port, guests: &[(u16, bool)]| now.for_guests(guests.iter().copied());
        assert_eq!(ask(Port::Alone, &[]), Port::Alone);
        assert_eq!(ask(Port::Alone, &[(40_123, false)]), tunnel);
        assert_eq!(ask(Port::Alone, &[(40_123, false), (25_565, true)]), real);
        assert_eq!(ask(tunnel, &[]), tunnel);
        assert_eq!(ask(tunnel, &[(40_999, false)]), tunnel);
        assert_eq!(ask(tunnel, &[(40_999, false), (25_565, true)]), real);
        assert_eq!(ask(real, &[(25_566, true)]), real);
    }

    #[test]
    fn the_port_of_the_game_is_found() {
        let started = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>().into_iter();
        let file = "motd=A server\nserver-port=25570\nquery.port=1";
        assert_eq!(game_port(started("engine --dedicated --port 26000"), file), 26_000);
        assert_eq!(game_port(started("engine --dedicated"), file), 25_570);
        assert_eq!(game_port(started("engine --port"), "server-port=what"), 25_565);
    }

    #[test]
    fn listens_where_the_game_does() {
        assert_eq!(game_address("server-ip=127.0.0.1\nserver-port=25570"), Some([127, 0, 0, 1].into()));
        assert_eq!(game_address("server-ip=\\:\\:1"), Some([0, 0, 0, 0, 0, 0, 0, 1].into()));
        assert_eq!(game_address("server-ip="), None);
        assert_eq!(game_address("server-ip=example.com"), None);
        assert_eq!(game_address("server-port=25570"), None);
    }
}
