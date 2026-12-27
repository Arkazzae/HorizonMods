//! Optional He Knocks Twice integration. Read the local player's cue.
//! No microphone access or additional voice traffic, even on a remote server.
use super::{keys, link, settings, speaker};
use mod_api::*;
use std::sync::Mutex;
use std::time::Instant;
use voxtrail_audio::{
    Frame,
    mimic::{PLAY_RATE, Phrase},
};

static ECHO: AttachmentType<Compound> = AttachmentType {
    namespace: "heknockstwice",
    name: "echo_v1",
    default: Compound::new,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |v| Ok(v.clone()),
        decode: |v| Ok(v.clone()),
    }),
};

// None also disables writes from the microphone thread.
static RECENT: Mutex<Option<Phrase>> = Mutex::new(None);
static PLAYER: Mutex<Option<Playback>> = Mutex::new(None);

struct Playback {
    start: i64,
    sound: Option<AudioStreamRef>,
    pcm: Vec<i16>,
    sent: usize,
}

pub fn hear(frame: &Frame) {
    if let Ok(mut slot) = RECENT.try_lock()
        && let Some(v) = slot.as_mut()
    {
        v.hear(Instant::now(), frame);
    }
}

fn stop() {
    let old = PLAYER.lock().unwrap().take();
    if let Some(stream) = old.and_then(|v| v.sound) {
        stream.stop();
    }
}

pub fn clear() {
    *RECENT.lock().unwrap() = None;
    stop();
}

fn allowed_level(id: &str, who: u128) -> bool {
    id == "minecraft:overworld"
        || id
            .strip_prefix("heknockstwice:solitude/")
            .is_some_and(|key| {
                key.len() == 32
                    && key.bytes().all(|c| c.is_ascii_hexdigit())
                    && u128::from_str_radix(key, 16) == Ok(who)
            })
}

fn listener(host: &dyn ClientHost) -> Option<(PlayerRef, i64)> {
    if host.setting_bool("postman_echo") != Some(true)
        || !host.is_loaded("heknockstwice")
        || !settings::get().on
        || keys::muted()
        || keys::deafened()
        || speaker::testing().is_some()
        || !link::has_peers()
        || link::status() == link::Status::Off
    {
        return None;
    }
    let p = host.local_player()?;
    let level = host.client_session().client_level()?;
    if !allowed_level(&level.dimension().id(host)?, p.uuid())
        || p.entity().is_alive(host) != Some(true)
        || p.is_spectator(host) != Some(false)
    {
        return None;
    }
    Some((p, level.game_time(host)?))
}

fn cue(host: &mut dyn ClientHost, p: PlayerRef, now: i64) -> Option<(i64, [f64; 3])> {
    let data = ECHO.get_existing(host, Holder::Player(p.uuid())).ok()??;
    let read = |key: &str| match data.get(&key.into()) {
        Some(Tag::Long(v)) => Some(*v),
        _ => None,
    };
    let start = read("start")?;
    let age = now.checked_sub(start)?;
    if !(10..68).contains(&age) {
        return None;
    }
    let position = [read("x")?, read("y")?, read("z")?].map(|n| f64::from_bits(n as u64));
    let eye = p.entity().eye_position(host)?;
    let delta = position
        .iter()
        .zip(eye)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>();
    (delta <= 22. * 22.).then_some((start, position))
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some((p, now)) = listener(host) else {
        return clear();
    };
    let instant = Instant::now();
    RECENT
        .lock()
        .unwrap()
        .get_or_insert_default()
        .expire(instant);
    let Some((start, position)) = cue(host, p, now) else {
        return stop();
    };
    let mut active = PLAYER.lock().unwrap().take();
    if active.as_ref().is_some_and(|v| v.start != start) {
        if let Some(s) = active.take().and_then(|v| v.sound) {
            s.stop();
        }
    }
    if active.is_none() {
        if now - start > 20 {
            return;
        }
        let phrase = RECENT
            .lock()
            .unwrap()
            .replace(Phrase::default())
            .unwrap_or_default();
        let pcm = phrase.render(instant);
        let spec = StreamSpec::new(PLAY_RATE, 1, SoundSource::Voice)
            .with_placement(StreamPlacement::At {
                position,
                range: 24.,
            })
            .with_prebuffer_ms(30)
            .with_volume(settings::get().volume.clamp(0., 2.) * 0.65);
        let sound = if pcm.is_empty() {
            None
        } else {
            host.open_audio_stream(&spec).ok()
        };
        active = Some(Playback {
            start,
            sound,
            pcm,
            sent: 0,
        });
    }
    if let Some(play) = active.as_mut()
        && let Some(stream) = &play.sound
    {
        let buffered = stream.buffered_ms();
        if play.sent < play.pcm.len() && buffered < 140 {
            let end = (play.sent + PLAY_RATE as usize / 8).min(play.pcm.len());
            play.sent += stream.push(&play.pcm[play.sent..end]) as usize;
        } else if play.sent == play.pcm.len() && buffered == 0 {
            stream.stop();
            play.sound = None;
            play.pcm.clear();
        }
    }
    *PLAYER.lock().unwrap() = active;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voice_stays_with_its_owner() {
        assert!(allowed_level("minecraft:overworld", 42));
        let id = "heknockstwice:solitude/0000000000000000000000000000002a";
        assert!(allowed_level(id, 42));
        assert!(!allowed_level(id, 43));
        assert!(!allowed_level("heknockstwice:solitude/2a", 42));
        assert!(!allowed_level("heknockstwice:krampus_realm", 42));
    }
}
