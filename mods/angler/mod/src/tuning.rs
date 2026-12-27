use crate::fight::{Beat, Phase, Script, Span};
/* ---------- The fight ---------- */

/// Fight steps per second. Fixed, so that the server can repeat the client's fight exactly.
pub const STEPS_PER_SECOND: u32 = 60;
pub const STEPS_PER_TICK: u32 = STEPS_PER_SECOND / 20;

/// Distance goes from 1 (no line left on the spool) to 0 (out of the water).
pub const START_DISTANCE: f64 = 0.92;
pub const LANDED_DISTANCE: f64 = 0.02;
pub const START_TENSION: f64 = 0.34;
/// Distance per second when reeling in an idle fish, when letting go, and by how much a pulling fish runs.
pub const REEL_SPEED: f64 = 0.31;
pub const DRIFT_SPEED: f64 = 0.03;
pub const RUN_SPEED: f64 = 0.075;
/// How fast tension rises and falls towards its target.
pub const TIGHTEN_RATE: f64 = 3.7;
pub const LOOSEN_RATE: f64 = 4.4;

/// Tension bands (the lights on the frame): blue below the first, green to the second, yellow to the third, then red.
pub const GREEN_FROM: f64 = 0.18;
pub const YELLOW_FROM: f64 = 0.74;
pub const RED_FROM: f64 = 0.88;
/// Below this the hook starts slipping out. It is lower than the edge of blue: blue is a warning.
pub const SLIP_BELOW: f64 = 0.07;
/// Seconds that the line lasts in the red, and that the hook holds when slack.
pub const SNAP_SECONDS: f64 = 0.55;
pub const SLIP_SECONDS: f64 = 1.0;
/// How fast the line and the hook recover, per second.
pub const FRAY_HEAL: f64 = 0.24;
pub const SLIP_HEAL: f64 = 1.6;
/// Above this tension the line frays faster.
pub const OVERLOAD: (f64, f64) = (1.1, 1.5);
/// After this many seconds a fish loses this share of its strength per second, down to the floor.
pub const TIRES_AFTER: f64 = 7.0;
pub const TIRES_BY: f64 = 0.035;
pub const TIRED_FLOOR: f64 = 0.62;
/// A fight that is still going after this long is lost. No real one gets here.
pub const FIGHT_LIMIT_SECONDS: u32 = 90;

/// Size classes: the largest size in centimetres, strength and reeling pace.
pub const fn size_class(class: SizeClass) -> (f64, f64, f64) {
    match class {
        SizeClass::Small => (32.0, 0.8, 1.05),
        SizeClass::Medium => (62.0, 0.95, 1.0),
        SizeClass::Large => (95.0, 1.0, 0.88),
        SizeClass::Huge => (f64::INFINITY, 1.06, 0.8),
    }
}

/// How the styles fight. `warning` is the moment when the shadow shows what comes next.
pub const fn script(style: Style) -> &'static Script {
    use Span::{Between, Exactly};
    const fn beat(phase: Phase, pull: f64, seconds: Span) -> Beat {
        Beat {
            phase,
            pull,
            seconds,
        }
    }
    const JERKY: Script = Script {
        pace: 1.42,
        beats: &[
            beat(Phase::Rest, 0.2, Between(0.8, 1.35)),
            beat(Phase::Warning, 0.26, Exactly(0.26)),
            beat(Phase::Jerk, 1.6, Between(0.24, 0.32)),
            beat(Phase::Gap, 0.5, Exactly(0.14)),
        ],
        // two to four jerks in a row
        series: Some((2, 2, 3)),
        repeats_from: 0,
    };
    const DIVING: Script = Script {
        pace: 1.12,
        beats: &[
            beat(Phase::Rest, 0.24, Between(1.5, 2.2)),
            beat(Phase::Warning, 0.4, Exactly(0.5)),
            beat(Phase::Dive, 1.12, Between(1.2, 1.8)),
        ],
        series: None,
        repeats_from: 0,
    };
    const SHAMMING: Script = Script {
        pace: 0.68,
        beats: &[
            beat(Phase::Swim, 0.5, Between(0.8, 1.3)),
            beat(Phase::Sham, 0.02, Between(1.1, 2.2)),
            beat(Phase::Warning, 0.1, Exactly(0.32)),
            beat(Phase::BreakAway, 1.5, Between(0.5, 0.72)),
        ],
        series: None,
        repeats_from: 0,
    };
    const DEAD_WEIGHT: Script = Script {
        pace: 0.95,
        beats: &[
            beat(Phase::Drag, 0.4, Between(1.3, 2.1)),
            beat(Phase::Warning, 0.5, Exactly(0.35)),
            beat(Phase::Snag, 1.0, Between(0.5, 0.8)),
        ],
        series: None,
        repeats_from: 0,
    };
    const CONTRARY: Script = Script {
        pace: 1.0,
        beats: &[beat(Phase::Contrary, 0.6, Exactly(1.0))],
        series: None,
        repeats_from: 0,
    };
    const GIANT: Script = Script {
        pace: 1.0,
        beats: &[
            beat(Phase::Hush, 0.16, Exactly(HUSH_SECONDS)),
            beat(Phase::Giant, 0.5, Exactly(1.0)),
        ],
        series: None,
        repeats_from: 1,
    };
    match style {
        Style::Jerky => &JERKY,
        Style::Diving => &DIVING,
        Style::Shamming => &SHAMMING,
        Style::DeadWeight => &DEAD_WEIGHT,
        Style::Contrary => &CONTRARY,
        Style::Giant => &GIANT,
    }
}

/// Whoever holds the other rod pulls towards this when you pull and when you don't, with this delay in seconds.
pub const CONTRARY_PULL: (f64, f64) = (1.35, 0.1);
pub const CONTRARY_DELAY: (f64, f64) = (1.5, 0.5);

/// The giant: silence first, then a pull that grows every second. After five seconds the tension grows as well,
/// and after ten it is over no matter what.
pub const HUSH_SECONDS: f64 = 1.7;
pub const GIANT_GROWTH: f64 = 0.2;
pub const GIANT_TIGHTENS: (f64, f64) = (5.0, 0.18);
pub const GIANT_SECONDS: f64 = 10.0;

/* ---------- The fight over the network ---------- */

/// The client sends its reel this often, in fight steps. At most 64, the size of one chunk.
pub const CHUNK_STEPS: u32 = 6;
/// How far ahead of the server's clock the client's fight may be. More would mean a sped-up fight.
pub const LEAD_TICKS: u32 = 20;
/// Steps that wait for the clock to catch up. The rest of a longer burst is dropped.
pub const PENDING_STEPS: usize = 10 * STEPS_PER_SECOND as usize;
/// With no reel from the client for this long the line goes slack for good and the fish is gone.
pub const SILENCE_TICKS: u32 = 8 * 20;

/* ---------- The rod ---------- */

/// Per level: the line lasts longer in the red, the hook slips slower, the reel is faster.
pub const LINE_BONUS: f64 = 0.22;
pub const HOOK_BONUS: f64 = 0.22;
pub const REEL_BONUS: f64 = 0.08;
use crate::fish::{SizeClass, Style};
