use crate::{Gun, Rope, Stage};
pub mod grapple {
    pub const HOOK_SPEED: f64 = 56.0;
    /// The hook flies in a shallow arc.
    pub const HOOK_GRAVITY: f64 = 6.0;
    pub const RETURN_SPEED: f64 = 64.0;
    /// The game's own gravity, 0.08 blocks per tick squared, so letting go feels natural.
    pub const GRAVITY: f64 = 32.0;
    pub const AIR: f64 = 0.1;
    pub const PAY_OUT: f64 = 7.0;
    /// The winch needs a moment to get going, in seconds.
    pub const WINCH_LAG: f64 = 0.16;
    pub const SHORTEST: f64 = 1.2;
    /// Swinging the legs.
    pub const PUMP: f64 = 7.0;
    pub const MAX_SPEED: f64 = 32.0;
    pub const HOP: f64 = 6.5;
    /// From here a jump goes over the edge the hook sits on: this far above it and this fast inwards.
    pub const CLIMB_FROM: f64 = 3.2;
    pub const CLIMB_OVER: f64 = 0.7;
    pub const CLIMB_IN: f64 = 4.5;
    pub const CLIMB_MOST: f64 = 17.0;
    /// Walls give back this much of the speed into them, from this speed on.
    pub const BOUNCE: f64 = 0.35;
    pub const BOUNCE_FROM: f64 = 4.0;
    /// The rope is held this high above the feet.
    pub const HAND: f64 = 1.3;
    /// Speed of a hooked body for every block the rope is stretched, 1/s.
    pub const TUG: f64 = 6.0;
    pub const SUBSTEPS: u32 = 8;
}

/// What a rope is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RopeKind {
    /// Longest rope.
    pub reach: f64,
    /// Speed of the winch.
    pub reel: f64,
    /// How fast it springs back, radians a second. A player at rest stretches it by gravity over its square.
    pub stiff: f64,
    /// How soon the bouncing dies down: 1 is at once.
    pub calm: f64,
    /// It never stretches more than this.
    pub give: f64,
}

pub const fn rope_kind(rope: Rope) -> &'static RopeKind {
    match rope {
        Rope::Vine => &RopeKind {
            reach: 24.0,
            reel: 10.0,
            stiff: 13.0,
            calm: 0.28,
            give: 1.6,
        },
        Rope::Chain => &RopeKind {
            reach: 40.0,
            reel: 13.0,
            stiff: 34.0,
            calm: 0.5,
            give: 0.2,
        },
    }
}

pub const fn rope_reach(rope: Rope) -> f64 {
    rope_kind(rope).reach
}

/// The rope as it is drawn. Only looks.
pub mod line {
    /// Distance between two joints, and the most joints a rope has.
    pub const LINK: f64 = 0.45;
    pub const MOST: usize = 96;
    pub const WEIGHT: f64 = 24.0;
    /// Speed a joint keeps in each step.
    pub const AIR: f64 = 0.965;
    pub const STEPS: u32 = 2;
    pub const ROUNDS: u32 = 10;
    /// Rope with this much to spare hangs freely.
    pub const SLACK: f64 = 0.05;
    /// How hard a tight rope pulls its joints into line.
    pub const STIFF: f64 = 0.22;
    pub const RUB: f64 = 0.5;
}

pub mod glider {
    /// How much speed a dive gives. Lower than the game's gravity: a wing carries.
    pub const GRAVITY: f64 = 16.0;
    pub const DRAG: f64 = 0.02;
    /// Looking straight ahead still means going a little down.
    pub const TRIM: f64 = 0.1256;
    pub const MAX_CLIMB: f64 = 0.44;
    pub const MAX_DIVE: f64 = 0.87;
    pub const PITCH_RESPONSE: f64 = 4.0;
    pub const SINK: f64 = 1.2;
    pub const STALL_SPEED: f64 = 6.0;
    pub const STALL_SINK: f64 = 9.0;
    /// Radians a second at an easy speed. Faster flight turns wider.
    pub const TURN: f64 = 1.5;
    pub const TURN_SPEED: f64 = 10.0;
    /// Pulling the wing up to slow down before landing.
    pub const FLARE_DRAG: f64 = 0.06;
    /// Rising air can't carry faster than this.
    pub const MAX_UPDRAFT: f64 = 10.0;
    pub const OPEN_ROOM: f64 = 2.0;
    pub const FIRST_SPEED: f64 = 7.0;
    /// Touching down faster than this hurts.
    pub const SOFT_SINK: f64 = 6.0;
    pub const BUMP_SPEED: f64 = 8.0;
}

/// How often the clients speak, in ticks. The engine takes one message a tick from each player and lets the rest wait.
pub mod pace {
    /// Between two messages while something moves.
    pub const MOVING: u32 = 2;
    /// While it goes on without a change.
    pub const STILL: u32 = 5;
    /// Without a word for this long, it is over.
    pub const LOST: u32 = 14;
}
/// How a gun is loaded: the stages in order and their ticks.
pub const fn stages(gun: Gun) -> &'static [(Stage, u32)] {
    match gun {
        Gun::Musket => &[
            (Stage::Powder, 11),
            (Stage::Ball, 8),
            (Stage::Ram, 15),
            (Stage::Cock, 6),
        ],
        Gun::SnowLauncher => &[(Stage::Pump, 10)],
    }
}

pub struct Handling {
    pub jump: f32,
}
pub const fn handling(gun: Gun) -> Handling {
    Handling {
        jump: if matches!(gun, Gun::Musket) { 1.0 } else { 0.5 },
    }
}
