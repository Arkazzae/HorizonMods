//! A microphone of any kind as a line of mono samples.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, BuildStreamError, DefaultStreamConfigError, FromSample, SampleFormat, SizedSample, StreamError,
    SupportedStreamConfig,
};
use voxtrail_audio::RATE;

#[cfg(target_os = "linux")]
use super::nodes;

/// Why a microphone gives no sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Missing,
    Gone,
    Busy,
    Denied,
    Failed,
}

/// Longest wait for new samples: how soon the owner notices that they should stop.
pub const PATIENCE: Duration = Duration::from_millis(50);
/// Samples kept for an owner who is late: half a second.
const MOST_WAITING: usize = 96_000;
/// A Mac that doesn't let the game listen gives it nothing but zeros, for this long. No real microphone is that quiet.
const ONLY_ZEROS: Duration = Duration::from_secs(4);

/// Which microphone is meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What the system calls it; `None` is the default one, which then follows the system by itself.
    id: Option<String>,
    /// The wished one isn't there, this is the default instead.
    pub instead: bool,
}

pub struct Microphone {
    pub rate: u32,
    line: Line,
    /// When it was opened, until it gives something else than zeros.
    zeros_since: Option<Instant>,
}

enum Line {
    Stream {
        ear: Arc<Ear>,
        _stream: cpal::Stream,
    },
    #[cfg(target_os = "linux")]
    Node(nodes::Node),
}

/// Where the thread of the sound system leaves the samples.
#[derive(Default)]
struct Ear {
    heard: Mutex<Heard>,
    news: Condvar,
}

#[derive(Default)]
struct Heard {
    samples: Vec<f32>,
    broken: Option<Trouble>,
}

impl Ear {
    fn lock(&self) -> MutexGuard<'_, Heard> {
        self.heard.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take_in<T: Copy>(&self, sound: &[T], channels: usize)
    where
        f32: FromSample<T>,
    {
        let mut heard = self.lock();
        if heard.samples.len() < MOST_WAITING {
            // A microphone sits in the first two channels; the others of a big sound card would only make it quieter.
            let used = channels.clamp(1, 2);
            heard.samples.extend(sound.chunks_exact(channels.max(1)).map(|all| {
                all[..used].iter().map(|sample| <f32 as FromSample<T>>::from_sample_(*sample)).sum::<f32>()
                    / used as f32
            }));
        }
        drop(heard);
        self.news.notify_one();
    }

    fn broke(&self, trouble: Trouble) {
        self.lock().broken = Some(trouble);
        self.news.notify_one();
        // cpal calls again and again until the stream is closed. A Mac calls once, and the stream may only be closed
        // when this call is over: see `read`.
        if cfg!(not(target_os = "macos")) {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// Which microphone the wish means right now.
pub fn choose(wish: Option<&str>) -> Choice {
    let found = wish.and_then(find);
    Choice { instead: wish.is_some() && found.is_none(), id: found.or_else(default_id) }
}

#[cfg(target_os = "linux")]
fn find(name: &str) -> Option<String> {
    nodes::list().into_iter().find(|source| source.name == name).map(|source| source.node)
}

/// The sound server moves us to a new default microphone by itself.
#[cfg(target_os = "linux")]
fn default_id() -> Option<String> {
    None
}

/// The names of all microphones. Never cpal's list on Linux: that one opens every sound card there is.
#[cfg(target_os = "linux")]
pub fn names() -> Vec<String> {
    let mut names: Vec<_> = nodes::list().into_iter().map(|source| source.name).collect();
    names.dedup();
    names
}

#[cfg(not(target_os = "linux"))]
fn find(name: &str) -> Option<String> {
    device(name).map(|_| name.to_owned())
}

#[cfg(not(target_os = "linux"))]
fn default_id() -> Option<String> {
    cpal::default_host().default_input_device()?.name().ok()
}

#[cfg(not(target_os = "linux"))]
pub fn names() -> Vec<String> {
    let mut names: Vec<String> = cpal::default_host()
        .input_devices()
        .map(|devices| devices.filter_map(|device| device.name().ok()).collect())
        .unwrap_or_default();
    names.dedup();
    names
}

#[cfg(not(target_os = "linux"))]
fn device(name: &str) -> Option<cpal::Device> {
    let mut devices = cpal::default_host().devices().ok()?;
    devices.find(|device| device.name().is_ok_and(|its| its == name) && device.supports_input())
}

impl Microphone {
    /// Opens it; from now on it records.
    pub fn open(choice: &Choice) -> Result<Self, Trouble> {
        #[cfg(target_os = "linux")]
        let trouble = match nodes::Node::open(choice.id.as_deref()) {
            Ok(node) => return Ok(Self::new(node.rate, Line::Node(node))),
            // A default one of an odd kind: perhaps cpal can talk to it.
            Err(Trouble::Failed) if choice.id.is_none() => Trouble::Failed,
            Err(trouble) => return Err(trouble),
        };
        #[cfg(target_os = "linux")]
        let device = cpal::default_host().default_input_device();
        #[cfg(not(target_os = "linux"))]
        let (device, trouble) = (choice.id.as_deref().and_then(device), Trouble::Missing);
        Self::stream(&device.ok_or(trouble)?)
    }

    fn new(rate: u32, line: Line) -> Self {
        Self { rate, line, zeros_since: Some(Instant::now()) }
    }

    fn stream(device: &cpal::Device) -> Result<Self, Trouble> {
        let usual = device.default_input_config()?;
        // ALSA prefers 44.1 kHz although it can do ours.
        if usual.sample_rate().0 != RATE
            && let Ok(mut others) = device.supported_input_configs()
            && let Some(ours) = others.find_map(|other| {
                (other.channels() == usual.channels() && other.sample_format() == usual.sample_format())
                    .then(|| other.try_with_sample_rate(cpal::SampleRate(RATE)))
                    .flatten()
            })
            // Some only say that they can: a Mac refuses a rate from the middle of a range.
            && let Ok(microphone) = Self::with(device, &ours)
        {
            return Ok(microphone);
        }
        Self::with(device, &usual)
    }

    fn with(device: &cpal::Device, config: &SupportedStreamConfig) -> Result<Self, Trouble> {
        let listen = match config.sample_format() {
            SampleFormat::I8 => listen::<i8>,
            SampleFormat::I16 => listen::<i16>,
            SampleFormat::I32 => listen::<i32>,
            SampleFormat::U8 => listen::<u8>,
            SampleFormat::U16 => listen::<u16>,
            SampleFormat::F32 => listen::<f32>,
            SampleFormat::F64 => listen::<f64>,
            _ => return Err(Trouble::Failed),
        };
        let ear = Arc::<Ear>::default();
        let rate = config.sample_rate().0;
        let mut config = config.config();
        // Left alone, ALSA delivers every 25 ms. On a Mac this is the size of a delivery, elsewhere of all four in the
        // buffer.
        config.buffer_size = BufferSize::Fixed(rate / if cfg!(target_os = "macos") { 100 } else { 25 });
        let stream = listen(device, &config, &ear).or_else(|_| {
            config.buffer_size = BufferSize::Default;
            listen(device, &config, &ear)
        })?;
        stream.play().map_err(|_| Trouble::Failed)?;
        Ok(Self::new(rate, Line::Stream { ear, _stream: stream }))
    }

    /// The system lets us open it but not hear anything. Only a Mac does that.
    pub fn is_denied(&self) -> bool {
        cfg!(target_os = "macos") && self.zeros_since.is_some_and(|since| since.elapsed() > ONLY_ZEROS)
    }

    /// Appends what was recorded since the last time. Waits for it, but not longer than [`PATIENCE`].
    pub fn read(&mut self, out: &mut Vec<f32>) -> Result<(), Trouble> {
        match &mut self.line {
            Line::Stream { ear, .. } => {
                let quiet = |heard: &mut Heard| heard.samples.is_empty() && heard.broken.is_none();
                let waited = ear.news.wait_timeout_while(ear.lock(), PATIENCE, quiet);
                let mut heard = waited.unwrap_or_else(PoisonError::into_inner).0;
                if heard.samples.iter().any(|sample| *sample != 0.0) {
                    self.zeros_since = None;
                }
                out.append(&mut heard.samples);
                let broken = heard.broken;
                drop(heard);
                if cfg!(target_os = "macos") && broken.is_some() {
                    // The caller closes the stream now, and that must not happen while cpal's callback still holds it.
                    std::thread::sleep(PATIENCE);
                }
                broken.map_or(Ok(()), Err)
            }
            #[cfg(target_os = "linux")]
            Line::Node(node) => node.read(out),
        }
    }
}

fn listen<T: SizedSample>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    ear: &Arc<Ear>,
) -> Result<cpal::Stream, BuildStreamError>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let (hears, breaks) = (ear.clone(), ear.clone());
    device.build_input_stream(
        config,
        move |sound: &[T], _: &_| hears.take_in(sound, channels),
        move |error| breaks.broke(error.into()),
        None,
    )
}

/// What the system says in words, with the numbers Windows puts behind them in every language.
fn reason(words: &str) -> Trouble {
    let says = |parts: &[&str]| parts.iter().any(|part| words.contains(part));
    if says(&["0x80070005", "denied"]) {
        Trouble::Denied
    } else if says(&["0x8889000A", "busy"]) {
        Trouble::Busy
    } else if says(&["0x88890004"]) {
        Trouble::Gone
    } else if says(&["No such file"]) {
        Trouble::Missing
    } else {
        Trouble::Failed
    }
}

impl From<DefaultStreamConfigError> for Trouble {
    fn from(error: DefaultStreamConfigError) -> Self {
        match error {
            DefaultStreamConfigError::DeviceNotAvailable => Self::Missing,
            DefaultStreamConfigError::StreamTypeNotSupported => Self::Failed,
            DefaultStreamConfigError::BackendSpecific { err } => reason(&err.description),
        }
    }
}

impl From<BuildStreamError> for Trouble {
    fn from(error: BuildStreamError) -> Self {
        match error {
            BuildStreamError::DeviceNotAvailable => Self::Gone,
            BuildStreamError::BackendSpecific { err } => reason(&err.description),
            _ => Self::Failed,
        }
    }
}

impl From<StreamError> for Trouble {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::DeviceNotAvailable => Self::Gone,
            StreamError::BackendSpecific { .. } => Self::Failed,
        }
    }
}
