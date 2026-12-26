//! Microphones by name on Linux: the nodes of the PipeWire sound server.
//!
//! cpal knows only "the default one" there and the bare sound cards, which would shut out every other program.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use alsa::pcm::{Access, Format, HwParams, PCM};
use alsa::{Direction, ValueOr};
use voxtrail_audio::RATE;

use super::capture::{PATIENCE, Trouble};

/// Samples per delivery, 10 ms, and in the whole buffer.
const PERIOD: usize = RATE as usize / 100;
const BUFFER: usize = PERIOD * 8;

const EPERM: i32 = 1;
const ENOENT: i32 = 2;
const EACCES: i32 = 13;
const EBUSY: i32 = 16;
const ENODEV: i32 = 19;
const EPIPE: i32 = 32;
/// No sound server runs.
const ECONNREFUSED: i32 = 111;
const EHOSTDOWN: i32 = 112;

pub struct Source {
    /// What people call it.
    pub name: String,
    pub node: String,
}

/// All microphones the sound server knows. Asks a small program of PipeWire, opens nothing; empty without PipeWire.
pub fn list() -> Vec<Source> {
    sources(&ask().unwrap_or_default())
}

fn ask() -> Option<String> {
    let mut child = Command::new("pw-cli")
        .args(["ls", "Node"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut pipe = child.stdout.take()?;
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = pipe.read_to_string(&mut text);
        let _ = tell.send(text);
    });
    let text = told.recv_timeout(Duration::from_secs(1)).ok();
    let _ = child.kill();
    let _ = child.wait();
    text
}

/// Reads `key = "value"` lines; a line with `id` begins the next node.
fn sources(text: &str) -> Vec<Source> {
    let mut found = Vec::new();
    for node in text.split("\tid ").skip(1) {
        let value = |key: &str| {
            node.lines().find_map(|line| {
                let (its, value) = line.trim().split_once(" = ")?;
                let value = value.strip_prefix('"')?.strip_suffix('"')?;
                (its == key).then(|| value.to_owned())
            })
        };
        if value("media.class").is_some_and(|class| class.starts_with("Audio/Source"))
            && let Some(id) = value("node.name")
        {
            let name = value("node.description").or_else(|| value("node.nick")).unwrap_or_else(|| id.clone());
            found.push(Source { name, node: id });
        }
    }
    found
}

pub struct Node {
    pub rate: u32,
    pcm: PCM,
    block: Vec<f32>,
}

impl Node {
    /// `None` is the default microphone. cpal could open that one too, but gives it up whenever the machine is too busy
    /// to fetch the sound in time.
    pub fn open(node: Option<&str>) -> Result<Self, Trouble> {
        let name = match node {
            None => "default".to_owned(),
            Some(node) if node.contains(['"', '\\', '\'']) || node.contains(char::is_control) => {
                return Err(Trouble::Failed);
            }
            Some(node) => format!("pipewire:NODE=\"{node}\""),
        };
        let pcm = PCM::new(&name, Direction::Capture, true)?;
        let rate = {
            let wish = HwParams::any(&pcm)?;
            wish.set_access(Access::RWInterleaved)?;
            wish.set_format(Format::float())?;
            wish.set_channels(1)?;
            wish.set_rate(RATE, ValueOr::Nearest)?;
            wish.set_period_size_near(PERIOD as _, ValueOr::Nearest)?;
            wish.set_buffer_size_near(BUFFER as _)?;
            pcm.hw_params(&wish)?;
            wish.get_rate()?
        };
        pcm.start()?;
        Ok(Self { rate, pcm, block: vec![0.0; BUFFER] })
    }

    pub fn read(&mut self, out: &mut Vec<f32>) -> Result<(), Trouble> {
        let read = |block: &mut [f32]| -> alsa::Result<usize> {
            if !self.pcm.wait(Some(PATIENCE.as_millis() as u32))? {
                return Ok(0);
            }
            let ready = (self.pcm.avail()?.max(0) as usize).min(block.len());
            if ready == 0 { Ok(0) } else { self.pcm.io_f32()?.readi(&mut block[..ready]) }
        };
        match read(&mut self.block) {
            Ok(samples) => out.extend_from_slice(&self.block[..samples]),
            // We were too late and lost a piece.
            Err(error) if error.errno() == EPIPE => {
                self.pcm.prepare()?;
                self.pcm.start()?;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }
}

impl From<alsa::Error> for Trouble {
    fn from(error: alsa::Error) -> Self {
        match error.errno() {
            ENOENT | ECONNREFUSED | EHOSTDOWN => Self::Missing,
            ENODEV => Self::Gone,
            EBUSY => Self::Busy,
            EACCES | EPERM => Self::Denied,
            _ => Self::Failed,
        }
    }
}
