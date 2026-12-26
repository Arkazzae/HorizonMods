use crate::acoustics::{Material, Surface};
use crate::state::{Condition, Tone};

// ---- Reach ----

/// Blocks at which a voice fades out.
pub const WHISPER_REACH: f32 = 8.0;
pub const TALK_REACH: f32 = 40.0;
pub const SHOUT_REACH: f32 = 72.0;
/// What a host may multiply these by.
pub const RANGE: [f32; 2] = [0.5, 2.0];
/// This much louder than one's own usual voice is a shout, in decibels.
pub const SHOUT_OVER_DB: f32 = 9.0;
pub const TONES: &[(Condition, Tone)] = &[
    (Condition::UNDER_WATER, Tone { gain: 0.6, lowpass: 450.0, bubbles: 0.8, room: 0.3, ..Tone::PLAIN }),
    (Condition::RADIO, Tone { lowpass: 3200.0, highpass: 380.0, radio: 0.7, room: 0.0, ..Tone::PLAIN }),
];

// ---- Screen ----

/// How much of the way to a new level the icon goes in a tick, up and down.
pub const LEVEL_RISE: f32 = 0.6;
pub const LEVEL_FALL: f32 = 0.18;
/// Ticks somebody stays on the list after their last sound.
pub const LINGER_TICKS: u32 = 10;
/// Ticks without a connection before the icon says so by itself.
pub const OFFLINE_TICKS: u32 = 80;
/// Ticks for which the icon says by itself that the microphone doesn't work.
pub const TROUBLE_TICKS: u32 = 200;
/// Ticks after the last change until the settings are written down.
pub const SAVE_TICKS: u32 = 10;

// ---- The line between client and server. Times in seconds ----

/// Between two hellos at an address that never answered, and how many it gets.
pub const HELLO_EVERY: f64 = 0.5;
pub const HELLO_TRIES: u32 = 3;
/// The same for a line that was open. With one packet in ten lost each way, it is given up once in days of talking.
pub const HELLO_AGAIN: f64 = 0.2;
pub const HELLO_AGAIN_TRIES: u32 = 8;
/// An open line says hello this often, so that no router closes it, and this often while a voice is on it: a line that
/// has died in the middle of a word is noticed after about two seconds.
pub const KEEP_ALIVE: f64 = 5.0;
pub const KEEP_ALIVE_TALKING: f64 = 0.5;
/// How long the client uses the game's connection before it tries UDP again.
pub const UDP_AGAIN: f64 = 30.0;
/// The server stops sending over UDP to whoever hasn't been heard there for so long.
pub const UDP_QUIET: f64 = 12.0;
/// The longest frame of sound in bytes; 32 kb/s makes about 80.
pub const OPUS_LONGEST: usize = 500;
/// Packets the server takes from one player: a voice is 50 a second, and a hitch lets many go at once.
pub const FRAMES_PER_SECOND: f32 = 60.0;
pub const FRAMES_AT_ONCE: f32 = 50.0;
/// Above that, only the ends of utterances still pass, and no more than these.
pub const ENDS_AT_ONCE: f32 = 10.0;
/// Frames of one speaker that wait for the next tick on the game's connection, half a second; older ones are dropped.
pub const TUNNEL_WAITS: usize = 25;

// ---- Speaker: from a packet to the ear, sections 3 and 6 ----

/// Milliseconds a frame waits for the late ones: at least, at most, and on top of the usual lateness.
pub const WAIT_SHORTEST: f64 = 40.0;
pub const WAIT_LONGEST: f64 = 240.0;
pub const WAIT_SPARE: f64 = 20.0;
/// A voice this many milliseconds behind catches up by leaving out single periods of its sound, one in so many blocks of
/// 10 ms. A leap is this many milliseconds, a period of a voice between 80 and 400 Hz.
pub const LEAP_FROM: f64 = 25.0;
pub const LEAP_EVERY: u32 = 5;
pub const LEAP: [f32; 2] = [2.5, 12.5];
/// How alike the sound before and after a leap has to be, 0 to 1.
pub const LEAP_ALIKE: f32 = 0.6;

/// A voice is as loud as it gets within this share of its reach (talking: 3 blocks), and then gets quieter as the
/// distance to this power.
pub const NEAR_SHARE: f32 = 0.075;
pub const THINNER: f32 = 0.7;
/// Blocks after which the air has swallowed half of the band.
pub const AIR_HALF: f32 = 22.0;
/// The echo of a room gets quieter more slowly than the voice itself: its loudness to this power.
pub const ROOM_CARRIES: f32 = 0.55;
/// Of a voice whose mouth points straight away from the listener: how loud it still is, and its highest notes in hertz.
/// Between these blocks that begins to count: nobody close by is hard to understand.
pub const BACK_GAIN: f32 = 0.5;
pub const BACK_HZ: f32 = 3500.0;
pub const BACK_FROM: [f32; 2] = [1.5, 4.0];
/// A speaker in another room than the listener is heard with the echo of both, each with this share of its loudness.
pub const OTHER_ROOM: f32 = 0.45;
/// How alike two rooms are, 0 to 1, that are surely two and that are surely one.
pub const ONE_ROOM: [f32; 2] = [0.3, 0.8];
/// Speakers whose room is known at once.
pub const ROOMS: usize = 8;

/// Seconds an echo may last; high notes die in this share of the time.
pub const ECHO_SHORTEST: f32 = 0.1;
pub const ECHO_LONGEST: f32 = 4.0;
pub const ECHO_TREBLE: f32 = 0.45;
/// That share is meant between walls that are as bright as stone. It goes with the brightness to this power, within these
/// limits: ice rings, wool does not.
pub const TREBLE_POWER: f32 = 0.7;
pub const TREBLE: [f32; 2] = [0.2, 0.85];
/// Loudness of the echo next to the voice where a room puts everything into it.
pub const ECHO_LEVEL: f32 = 0.9;

/// Decibels that the ear takes from the high notes of what comes from behind, and the corner in hertz.
pub const BEHIND_DB: f32 = -6.0;
pub const BEHIND_HZ: f32 = 3000.0;
/// What the ear does to a sound from above and from below: a little more around the first tone, a little less around the
/// second, in hertz and decibels.
pub const ABOVE: [f32; 2] = [8000.0, 5.0];
pub const BELOW: [f32; 2] = [6000.0, -9.0];
/// Decibels of all high notes that the shoulders take from what comes from below, with the corner of `BEHIND_HZ`.
pub const BELOW_DB: f32 = -2.5;

/// How the listener hears everybody with their own head under water.
pub const UNDER_WATER_HZ: f32 = 600.0;
pub const UNDER_WATER_GAIN: f32 = 0.8;

/// All voices together never get louder than this share of what the sound card can do.
pub const LOUDEST: f32 = 0.9;

/// The mouth is so many blocks below the eyes.
pub const CHIN: f64 = 0.15;

/// Where the microphone test puts one's own voice: so many blocks ahead and so many milliseconds later, to be heard
/// apart from what one says.
pub const TEST_AHEAD: f64 = 3.0;
pub const TEST_LATER: u32 = 300;
/// Its rooms: seconds of echo and how much goes into it.
pub const HUT: (f32, f32) = (0.8, 0.35);
pub const CAVE: (f32, f32) = (2.6, 0.6);
pub const CATHEDRAL: (f32, f32) = (4.0, 0.85);

// ---- Acoustics ----

/// What a sound meets in one block of each [`Material`], in the order of the enum.
pub const SURFACES: [Surface; Material::COUNT] = [
    // absorb: what one bounce swallows; loss: decibels and dull: octaves of high notes that one block of it takes
    // away; bright: the highest note, in hertz, that its echo still carries.
    Surface { absorb: 0.0, loss: 0.0, dull: 0.0, bright: 20_000.0 }, // Air
    Surface { absorb: 0.45, loss: 0.0, dull: 0.0, bright: 2500.0 },  // Cover
    Surface { absorb: 0.6, loss: 0.5, dull: 0.14, bright: 2500.0 },  // Leaves
    Surface { absorb: 0.05, loss: 0.3, dull: 0.07, bright: 6000.0 }, // Water
    Surface { absorb: 0.12, loss: 10.0, dull: 3.4, bright: 4500.0 }, // Thin
    Surface { absorb: 0.04, loss: 18.0, dull: 5.2, bright: 5500.0 }, // Stone
    Surface { absorb: 0.12, loss: 12.0, dull: 4.0, bright: 4500.0 }, // Wood
    Surface { absorb: 0.03, loss: 15.0, dull: 3.6, bright: 10_000.0 }, // Metal
    Surface { absorb: 0.03, loss: 8.0, dull: 2.6, bright: 13_000.0 }, // Ice
    Surface { absorb: 0.05, loss: 7.0, dull: 2.2, bright: 11_000.0 }, // Glass
    Surface { absorb: 0.25, loss: 12.0, dull: 4.0, bright: 3000.0 }, // Earth
    Surface { absorb: 0.55, loss: 6.0, dull: 3.4, bright: 2000.0 },  // Snow
    Surface { absorb: 0.75, loss: 10.0, dull: 3.8, bright: 1800.0 }, // Cloth
    Surface { absorb: 0.0, loss: 0.0, dull: 0.0, bright: 20_000.0 }, // Unknown
];
/// Rays from the ear and how often each bounces.
pub const RAYS: usize = 64;
pub const BOUNCES: usize = 6;
/// An echo in the game never lasts longer than this, in seconds: `LONGEST * (1 - e^(-t / LONGEST))`.
pub const LONGEST_ECHO: f32 = 4.0;
/// Share of the sound that comes back from the walls: below the first there is no echo at all, from the second on it
/// is as strong as it gets.
pub const RETURNS: [f32; 2] = [0.07, 0.8];
/// The strongest echo, as a share of the sound that goes into it.
pub const WETTEST: f32 = 0.8;
/// Seconds for which the three reverbs ring that every echo is mixed from: those built into the game.
pub const BUSES: [f32; 3] = [0.6, 1.8, 4.0];
/// What an echo between ice, glass or metal gets of the middle one on top, as a share of the long one.
pub const GLITTER: f32 = 0.9;
/// The reverbs of the game are quiet: this much more than usual goes into them.
pub const GAME_ECHO: f32 = 1.75;
/// A sound starts on the game thread. Use a smaller sphere of rays there than on the listener thread.
pub const SOURCE_RAYS: usize = 12;
/// Beyond this distance the source and listener contribute equally to game reverb.
pub const SOURCE_AT: f32 = 6.0;
/// Strength of the first reflections on the shortest bus. Half as strong this many blocks from a wall.
pub const EARLY: f32 = 0.8;
pub const EARLY_HALF: f32 = 3.0;
/// Seconds in which the echo follows two thirds of a change around the listener.
pub const ROOM_FOLLOWS: f32 = 0.35;
/// However thick the walls, no more than this is taken away, in decibels and in octaves.
pub const MOST_LOSS: f32 = 30.0;
pub const MOST_DULL: f32 = 6.0;
/// What the surface of water takes away from a sound that crosses it.
pub const WATERLINE: [f32; 2] = [10.0, 3.6];
/// What a quarter turn on the way around a corner takes away.
pub const CORNER: [f32; 2] = [3.5, 1.1];
/// The farthest way through the air that is looked for, in blocks.
pub const LONGEST_WAY: f32 = 48.0;
/// Over the last so many blocks before that, a sound from around the corner fades out.
pub const WAY_FADES: f32 = 8.0;
/// Blocks above the ear and the ground up to which ways are looked for: the empty sky is most of the copy.
pub const OVER_THE_GROUND: i32 = 5;
/// So near to something high they may go up to its top, and so far beyond: over a cliff or a wall, from below too.
pub const OVER_THE_EDGE: [i32; 2] = [2, 1];
/// A way through a closed door is taken when every other one is longer by more blocks than this.
pub const DOOR_DETOUR: f32 = 8.0;
/// Of what a corner takes away from a sound, so much is missing in the echo too.
pub const CORNER_ECHO: f32 = 0.35;
/// Seconds in which the walls between follow two thirds of a change, for a voice nearer and farther away than the blocks
/// below. Around the farther one the copy of the blocks ends, and walls come into it from one moment to the next.
pub const WALLS_FOLLOW: [f32; 2] = [0.06, 0.8];
pub const WALLS_FOLLOW_AT: [f32; 2] = [16.0, 28.0];
/// Octaves that soft surroundings (snow, wool, leaves) take away from a sound `HUSH_AT` blocks off.
pub const HUSH: f32 = 1.2;
pub const HUSH_AT: f32 = 32.0;
/// Of a sound right at the ear this share of the usual echo is heard, all of it from `FULL_ECHO_AT` blocks on.
pub const NEAR_ECHO: f32 = 0.88;
pub const FULL_ECHO_AT: f32 = 16.0;
/// Nearer than this nothing is between a sound and the ear.
pub const BODY_NEAR: f32 = 1.0;
/// The listener's own body around their eyes, in blocks: to each side, down and up. No wall is between it and the ear.
pub const BODY: [f64; 3] = [0.7, 2.0, 0.3];
/// The air alone is worth an effect on a sound of the game when it leaves less than this, in hertz: the plain way has the
/// 3D sound for headphones.
pub const AIR_WORTH: f32 = 11_000.0;

// ---- Microphone: sections 3 and 5. The table of the detector comes from Stellarr. Its frames last 10 ms ----

/// When a voice opens the microphone by itself.
pub struct Vad {
    /// Decibels above the noise of the room that start and that keep a voice, at sensitivity 0 and 100.
    pub on_db: [f32; 2],
    pub off_db: [f32; 2],
    /// Nothing below this is speech, at sensitivity 0 and 100.
    pub least_db: [f32; 2],
    /// Frames of silence before the voice counts as over, at sensitivity 0 and 100.
    pub hangover: [f32; 2],
    /// Pitch a sound needs to open the microphone, 0 to 1.
    pub voicing_on: f32,
    /// From this sensitivity on, 0 to 1, the pitch matters less and less: a whisper has none.
    pub whispers_from: f32,
    /// Loud frames in a row that start a voice.
    pub attack: u32,
    /// A vowel counts for this many frames.
    pub voiced_hold: u32,
    /// Frames without a vowel after which a loud sound isn't speech any more.
    pub unvoiced_most: u32,
    /// A jump this big and this sharp (peak above mean, decibels) is a click, which blocks the opening for some frames.
    pub click_rise_db: f32,
    pub click_crest_db: f32,
    pub click_block: u32,
    /// Quiet frames after which a click closes the microphone instead of using up the hangover.
    pub click_quiet: u32,
    /// Share of the way to a new noise level per frame: down, up, up while somebody speaks, up for a steady hum.
    pub noise_down: f32,
    pub noise_up: f32,
    pub noise_up_speaking: f32,
    pub noise_up_hum: f32,
    /// A hum changes by less than this for this many frames.
    pub hum_db: f32,
    pub hum_after: u32,
    /// Frames for learning the room before judging it.
    pub warmup: u32,
    pub noise_warmup: f32,
    pub noise_start_db: f32,
    pub noise_db: [f32; 2],
    /// Below this there is no signal at all, which teaches nothing.
    pub nothing_db: f32,
    /// Loudness at 0 and at 1 of the meter, and how fast it rises and falls.
    pub meter_db: [f32; 2],
    pub meter_rise: f32,
    pub meter_fall: f32,
}

pub const VAD: Vad = Vad {
    on_db: [14.0, 3.0],
    off_db: [11.0, 1.5],
    least_db: [-45.0, -68.0],
    hangover: [25.0, 45.0],
    voicing_on: 0.6,
    whispers_from: 0.7,
    attack: 3,
    voiced_hold: 8,
    unvoiced_most: 60,
    click_rise_db: 9.0,
    click_crest_db: 10.5,
    click_block: 5,
    click_quiet: 8,
    noise_down: 0.35,
    noise_up: 0.025,
    noise_up_speaking: 0.000_08,
    noise_up_hum: 0.08,
    hum_db: 0.55,
    hum_after: 90,
    warmup: 12,
    noise_warmup: 0.45,
    noise_start_db: -70.0,
    noise_db: [-90.0, -20.0],
    nothing_db: -96.0,
    meter_db: [-60.0, -12.0],
    meter_rise: 0.6,
    meter_fall: 0.15,
};

/// How the gate moves, in milliseconds: time constants.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    pub attack_ms: f32,
    pub release_ms: f32,
}

pub const GATE_BY_VOICE: Timing = Timing { attack_ms: 6.0, release_ms: 90.0 };
pub const GATE_BY_KEY: Timing = Timing { attack_ms: 3.0, release_ms: 25.0 };
/// The detector is sure of a word only at its first vowel. So a voice that opens the microphone also sends what was heard
/// right before, at most this many frames of 20 ms: back to where it rose this many decibels above the room, across gaps
/// of so many frames (the lips are closed before a "p"), and one frame more.
pub const REACH_BACK: usize = 10;
pub const REACH_ABOVE_DB: f32 = 3.0;
pub const REACH_ACROSS: usize = 3;
/// The microphone stays open this many frames of 20 ms after the key: fingers are faster than words.
pub const KEY_TAIL: u32 = 4;
/// Gain below which nobody hears the end of a fading voice.
pub const GATE_OVER: f32 = 0.03;
/// Noise suppression leaves this much of the sound as it was: a room that falls quite silent between two words sounds more
/// broken than a faint hiss.
pub const CLEANER_LEAVES: f32 = 0.06;
/// But a voice so many decibels above the noise of the room begins to pass it by, and at the second number all of it does:
/// it takes screams and laughter for noise.
pub const CLEANER_SURE_DB: [f32; 2] = [16.0, 26.0];
/// So many parts of 10 ms after a vowel everything still belongs to it.
pub const CLEANER_VOWEL: u32 = 5;
/// So many parts after a vowel it may be the breath in a laugh, if it lasts longer than a knock: than the second number.
pub const CLEANER_BREATH: u32 = 40;
pub const CLEANER_KNOCK: u32 = 3;
/// What is left of that share after each part, once the voice is over.
pub const CLEANER_LETS_GO: f32 = 0.8;

/// Makes all microphones equally loud.
pub struct Level {
    /// Loudness that vowels are brought to.
    pub target_db: f32,
    pub boost_db: f32,
    pub cut_db: f32,
    /// How much of a new vowel frame goes into the known loudness.
    pub follow: f32,
    /// Decibels per second.
    pub rise_db: f32,
    pub fall_db: f32,
    /// No sample gets louder than this.
    pub ceiling: f32,
    /// Vowel frames before the first change.
    pub voiced_first: u32,
}

pub const LEVEL: Level = Level {
    target_db: -20.0,
    boost_db: 18.0,
    cut_db: 6.0,
    follow: 0.05,
    rise_db: 6.0,
    fall_db: 40.0,
    ceiling: 0.95,
    voiced_first: 10,
};

/// When a voice is a shout: louder than usual by [`SHOUT_OVER_DB`]. Counted in vowel frames of 10 ms.
pub struct Shout {
    /// Vowel frames before the usual voice is known at all, and how many of them it remembers.
    pub known_after: u32,
    pub memory: u32,
    /// How much of a new vowel frame goes into the loudness right now.
    pub follow: f32,
    /// Loud vowel frames that start a shout, and frames it goes on after the last loud one.
    pub start: u32,
    pub hold: u32,
    /// A shout goes on down to this much below the loudness that started it.
    pub slack_db: f32,
    /// A shout teaches the usual voice this much less: whoever turned the microphone up must stop shouting some day.
    pub lesson: f32,
    /// This loud is a shout for everybody, unless their usual voice is within `least_db` of it: a microphone that is
    /// turned up too far has no room left above the usual voice.
    pub surely_db: f32,
    pub least_db: f32,
}

pub const SHOUT: Shout = Shout {
    known_after: 100,
    memory: 1500,
    follow: 0.15,
    start: 5,
    hold: 60,
    slack_db: 3.0,
    lesson: 0.25,
    surely_db: -7.0,
    least_db: 5.0,
};

/// Bits per second of a voice on the line, and the share of lost packets in percent that the codec prepares for.
pub const BITRATE: i32 = 32_000;
pub const EXPECTED_LOSS: i32 = 10;
