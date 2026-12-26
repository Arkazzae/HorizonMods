//! Gives the game's own sounds the walls and the echo of [`super::room`].
//!
//! The game has no echo and no walls of its own, so nothing is doubled. It asks about a sound when it starts, and
//! [`follow`] has it ask again about all that play: whoever walks out of a cave takes no echo along.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, PoisonError};

use mod_api::{ClientHost, PlaySoundEvent, SoundAttenuation, SoundEffects, SoundSource};
use voxtrail_audio::acoustics::{Heard, own_body, treat};
use voxtrail_audio::recent::Recent;

use super::{room, settings};

/// Moods of a cave or of the sea: they have their echo in the recording and come from nowhere, although the game gives
/// them a place.
const MOODS: [&str; 1] = ["minecraft:ambient."];
/// The game tells rain on a roof apart by itself and plays another, quieter sound.
const RAIN: &str = "minecraft:weather.";

/// A sound that plays, when there is more to know about it than the game tells.
struct Known {
    /// Where the game has it: at the opening it is heard through.
    shown: [f64; 3],
    /// Where it really is.
    place: [f64; 3],
    /// The effects it came with. Those of the room come on top.
    own: SoundEffects,
}

/// Half as many as the game plays at once. What still plays is asked about all the time, so only the rest is forgotten.
static KNOWN: Mutex<Recent<Known, 128>> = Mutex::new(Recent::new());

/// Every second tick, as often as the room is looked at.
pub(super) fn follow(host: &mut dyn ClientHost) {
    static TICKS: AtomicU8 = AtomicU8::new(0);
    if TICKS.fetch_add(1, Ordering::Relaxed) % 2 == 0 {
        // Setting a volume, even to what it is, makes the game ask about every sound that plays.
        let scale = host.sound_source_scale(SoundSource::Master);
        host.set_sound_source_scale(SoundSource::Master, scale);
    }
}

pub fn play(event: &mut PlaySoundEvent<'_>) {
    let Some(sound) = event.sound.as_mut() else {
        return;
    };
    let placed = !sound.relative && sound.attenuation != SoundAttenuation::None;
    let mood = MOODS.iter().any(|of| sound.identifier.starts_with(of));
    if !placed || mood || matches!(sound.source, SoundSource::Music | SoundSource::Ui) {
        return;
    }
    let (mut place, mut own) = (sound.position, sound.effects);
    if !event.starting {
        let mut all = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let known = all.get(event.instance);
        own = known.map_or(SoundEffects::NONE, |known| known.own);
        // One that moves by itself has left the opening behind.
        place = known.filter(|known| known.shown == place).map_or(place, |known| known.place);
    }
    let settings = settings::get();
    let Some(scene) = room::scene().filter(|_| settings.game_sounds) else {
        sound.effects = own;
        return;
    };

    let ear = scene.ear();
    let far = (0..3).map(|i| (place[i] - ear[i]).powi(2)).sum::<f64>().sqrt() as f32;
    let mut heard = Heard::clear(place);
    let mut source = None;
    if !own_body(ear, place) && !sound.identifier.starts_with(RAIN) {
        if settings.game_echo > 0.0 {
            source = scene.source_echo(place);
        }
        heard = scene.path(place);
        // A place can't be changed any more later on. What plays for long, like a jukebox, stays where it is: the
        // listener comes around the corner while it plays.
        if event.starting && !sound.looping && sound.source != SoundSource::Records {
            sound.position = heard.from;
        }
    }
    if event.starting && (sound.position != place || own != SoundEffects::NONE) {
        let mut all = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        all.put(event.instance, Known { shown: sound.position, place, own });
    }
    let Some(treatment) = treat(&scene.echo, source, &heard, far, room::under_water(), settings.game_echo) else {
        sound.effects = own;
        return;
    };
    let [short, middle, long] = treatment.sends;
    sound.effects = SoundEffects {
        direct: (own.direct * treatment.direct).clamp(0.0, 1.0),
        lowpass: own.lowpass.min(treatment.lowpass).clamp(20.0, 20_000.0),
        room: (own.room + short).clamp(0.0, 1.0),
        hall: (own.hall + middle).clamp(0.0, 1.0),
        cavern: (own.cavern + long).clamp(0.0, 1.0),
        reverb_lowpass: own.reverb_lowpass.min(own.lowpass).min(treatment.echo_lowpass).clamp(20.0, 20_000.0),
        ..own
    };
}
