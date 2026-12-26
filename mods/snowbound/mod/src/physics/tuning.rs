//! Every number of this module that decides how a ride feels. Units are blocks, seconds and radians.

use crate::physics::{Saddle, Surface, Vehicle};

/// Steps of the ride physics in one game tick.
pub const RIDE_SUBSTEPS: u32 = 5;

/// How one vehicle rides. Arrays go by [`crate::physics::Surface`]: packed snow, ice, powder, bare
/// ground, water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideNumbers {
    pub gravity: f64,
    pub friction: [f64; 5],
    /// How fast a sideways slide dies out: low on ice, so the ride drifts.
    pub grip: [f64; 5],
    /// Air resistance, times speed squared.
    pub drag: f64,
    pub turn: f64,
    pub motor: f64,
    /// Speed it reaches by itself on the flat.
    pub pace: f64,
    pub brake: f64,
    /// Take-off speed, zero when it can't jump.
    pub jump: f64,
    pub radius: f64,
}

impl RideNumbers {
    /// A faster animal reaches a higher speed of its own and pulls harder.
    pub fn at_pace(self, pace: f64) -> Self {
        Self {
            pace: self.pace * pace,
            motor: self.motor * pace,
            ..self
        }
    }

    /// What it reaches by itself on this ground. Feet push a sled through powder as well as anywhere.
    pub fn pace_on(&self, surface: Surface, alive: bool) -> f64 {
        match surface {
            Surface::Powder if alive => self.pace * feel::POWDER_PACE,
            Surface::Water => self.pace * water::PACE,
            Surface::Bare if self.friction[Surface::Bare as usize] > feel::SCRAPES => {
                self.pace * feel::BARE_PACE
            }
            _ => self.pace,
        }
    }
}

/// On bare ground the runners scrape and hooves run as on packed snow.
pub const fn ride_numbers(vehicle: Vehicle, saddle: Saddle) -> RideNumbers {
    match vehicle {
        Vehicle::Sled => RideNumbers {
            gravity: 20.0,
            friction: [0.03, 0.006, 0.15, 0.5, 0.05],
            grip: [4.6, 0.75, 7.0, 9.0, 3.0],
            drag: 0.0108,
            turn: 2.0,
            motor: 5.0,
            pace: 4.5,
            brake: 9.0,
            jump: 0.0,
            radius: 0.75,
        },
        Vehicle::Reindeer => {
            let trapper = RideNumbers {
                gravity: 22.0,
                friction: [0.1, 0.04, 0.16, 0.1, 0.05],
                grip: [10.0, 2.4, 10.0, 10.0, 5.0],
                drag: 0.008,
                turn: 3.0,
                motor: 13.0,
                pace: 11.0,
                brake: 16.0,
                jump: 9.0,
                radius: 0.7,
            };
            match saddle {
                Saddle::Bareback => RideNumbers {
                    turn: 2.2,
                    ..trapper
                },
                Saddle::Pack => RideNumbers {
                    pace: 9.0,
                    motor: 10.0,
                    jump: 7.4,
                    ..trapper
                },
                Saddle::Trapper | Saddle::Festive | Saddle::Night | Saddle::Bone => trapper,
            }
        }
        Vehicle::DogSled => RideNumbers {
            gravity: 20.0,
            friction: [0.05, 0.015, 0.09, 0.4, 0.05],
            grip: [5.5, 1.2, 6.0, 8.0, 3.0],
            drag: 0.006,
            turn: 1.5,
            motor: 9.0,
            pace: 14.0,
            brake: 11.0,
            jump: 0.0,
            radius: 1.0,
        },
        // A reindeer pulls more slowly than dogs but grips ice better.
        Vehicle::ReindeerSleigh => RideNumbers {
            gravity: 20.0,
            friction: [0.05, 0.02, 0.11, 0.4, 0.05],
            grip: [5.5, 2.0, 6.5, 8.0, 3.0],
            drag: 0.007,
            turn: 1.6,
            motor: 8.0,
            pace: 10.0,
            brake: 11.0,
            jump: 0.0,
            radius: 1.0,
        },
    }
}

/// How the ride answers, the same for all.
pub mod feel {
    /// The slope is measured this far to each side.
    pub const SLOPE_REACH: f64 = 0.55;
    /// How fast the steering follows the keys.
    pub const STEER_RESPONSE: f64 = 7.0;
    /// Full turning needs this much speed.
    pub const TURN_FULL_SPEED: f64 = 3.0;
    /// An animal steers itself to where its rider looks: how hard it turns for each radian it is off, and how soon.
    pub const AIM_STEER: f64 = 1.7;
    pub const AIM_RESPONSE: f64 = 20.0;
    /// How far aside from there left and right send it, while it also goes ahead and alone.
    pub const AIM_ASIDE_RUNNING: f64 = 0.7;
    pub const AIM_ASIDE: f64 = 1.45;
    /// Turning in place: a reindeer always can, a sled is shuffled round with the feet, a team turns only when it pulls.
    pub const TURN_AT_REST_SLED: f64 = 0.3;
    pub const TURN_AT_REST_REINDEER: f64 = 0.35;
    pub const TURN_AT_REST_TEAM: f64 = 0.16;
    /// Turning gets heavier with speed.
    pub const TURN_SPEED_LOSS: f64 = 0.035;
    pub const TURN_IN_AIR: f64 = 0.35;
    /// How much of the pull sideways down a slope an animal lets through.
    pub const SIDE_PULL_ALIVE: f64 = 0.25;
    /// Part of a stopped slide that comes back as speed: the edge of the runner carves.
    pub const CARVE: f64 = 0.3;
    /// An animal's pace in powder.
    pub const POWDER_PACE: f64 = 0.72;
    /// Runners that rub harder than this on bare ground scrape along it at this part of their pace: a village path is
    /// slow, but nobody has to get off and carry the sled.
    pub const SCRAPES: f64 = 0.3;
    pub const BARE_PACE: f64 = 0.4;
    /// Whoever pushes or pulls lifts the runners a little: friction takes at most this part of their strength.
    pub const PUSHED_FRICTION: f64 = 0.6;
    /// Animals start briskly: extra pull below this speed.
    pub const START_SPEED: f64 = 1.6;
    pub const START_PULL: f64 = 11.0;
    /// Extra pull backwards, up to this speed.
    pub const REVERSE_PACE: f64 = 2.2;
    pub const REVERSE_PULL: f64 = 0.5;
    pub const BRAKE_ON_ICE: f64 = 0.35;
    /// An animal nobody urges on slows down by itself, and holds its ground on a slope below this speed.
    pub const IDLE_BRAKE: f64 = 3.0;
    pub const IDLE_HOLD_SPEED: f64 = 2.0;
    /// How fast an animal slows down when the slope pushes it above its pace.
    pub const OVER_PACE_BRAKE: f64 = 2.6;
    /// A sled that stands stays where it is on slopes up to these, by surface. Below this speed it stands.
    pub const STICKS_BELOW: f64 = 0.35;
    pub const STICKS_ON: [f64; 5] = [0.1, 0.02, 0.25, 0.7, 1.0];
    /// What slows down a sled that lost its driver.
    pub const LOOSE_BRAKE: f64 = 1.6;
    pub const WIND_GROUND: f64 = 2.2;
    pub const WIND_AIR: f64 = 3.4;
    /// Below this speed the wind doesn't move a standing ride.
    pub const WIND_MIN_SPEED: f64 = 1.0;
    /// A bounce off a tree: 1 stops dead, 2 gives all the speed back.
    pub const BOUNCE: f64 = 1.15;
    /// Slower knocks than this aren't worth a sound.
    pub const BUMP_SPEED: f64 = 2.0;
    /// Landings up to this speed cost nothing, harder ones a part of the speed for each block a second above it.
    pub const SOFT_LANDING: f64 = 7.0;
    pub const LANDING_LOSS: f64 = 0.04;
    pub const LANDING_LOSS_MAX: f64 = 0.5;
    /// How far the ground must drop away for the ride to take off.
    pub const TAKEOFF_GAP_SLED: f64 = 0.05;
    pub const TAKEOFF_GAP_ALIVE: f64 = 0.32;
    pub const TAKEOFF_SPEED: f64 = 3.0;
    /// Rising ground gives a jump this part of its speed.
    pub const JUMP_FROM_SLOPE: f64 = 0.4;
    pub const GROUND_SPEED_MAX: f64 = 14.0;
    pub const TAKEOFF_RISE_MIN: f64 = -6.0;
    pub const TAKEOFF_RISE_MAX: f64 = 9.0;
    pub const GROUND_SPEED_RESPONSE: f64 = 18.0;
}

/// A reindeer's jump is gathered as the game's horse does it: ten ticks to the full, and held longer it slackens.
pub mod jump {
    const FULL_AFTER: u32 = 10;

    /// The bar, 0 to 1, after so many ticks.
    pub fn gathered(ticks: u32) -> f64 {
        if ticks < FULL_AFTER {
            f64::from(ticks) * 0.1
        } else {
            0.8 + 0.2 / f64::from(ticks - FULL_AFTER + 1)
        }
    }

    /// The part of the greatest take-off speed that a bar gives.
    pub fn power(gathered: f64) -> f64 {
        if gathered >= 0.9 {
            1.0
        } else {
            0.4 + 0.4 * gathered / 0.9
        }
    }
}

/// Wood floats and animals swim, both slowly and up to the seat, so whoever rides across gets wet.
pub mod water {
    /// How deep the runners and hooves hang below the surface.
    pub const DRAFT: f64 = 0.45;
    /// Times speed squared: a sled that shoots out onto a lake stops within a few blocks.
    pub const DRAG: f64 = 0.35;
    /// The part of its own pace that is left.
    pub const PACE: f64 = 0.3;
}

/// Passenger lean and cargo affect steering and traction.
pub const LEAN_TURN: f64 = 0.25;
pub const LEAN_GRIP: f64 = 0.35;
pub const CARGO_MOTOR: f64 = 0.85;
pub const CARGO_BRAKE: f64 = 0.8;
pub const CARGO_TURN: f64 = 0.9;

/// What flies from under a ride and how it sounds.
pub mod fx {
    /// Speed at which a ride throws its usual amount of snow and hums at its loudest.
    pub const FLAT_OUT: f64 = 13.0;
    /// Speed in a full turn at which the outer runner throws a fan of snow.
    pub const SPRAY_AT: f64 = 9.0;
    /// Feet push a sled up to this speed, a step for so many blocks.
    pub const PUSHED_UP_TO: f64 = 5.0;
    pub const PUSH_STRIDE: f64 = 1.3;
    /// From this speed on an animal gallops.
    pub const GALLOP_FROM: f64 = 5.5;
    pub const GALLOP_STRIDE: f64 = 1.9;
    pub const WALK_STRIDE: f64 = 0.75;
    /// Slower landings make no sound.
    pub const LANDING_HEARD: f64 = 3.0;
    /// A turn this sharp scrapes over the snow, once in so many seconds: 1 is a full turn at `SPRAY_AT`.
    pub const SKID_AT: f64 = 1.1;
    pub const SKID_EVERY: f64 = 3.0;
    /// A sled that loses this much speed at once spills over.
    pub const TUMBLE_AT: f64 = 9.0;
    /// The leap of a reindeer is heard with its landing, so many seconds later.
    pub const LEAP: f64 = 1.0;
    /// The wind in the driver's ears starts here and is at its loudest so much later.
    pub const WIND_FROM: f64 = 8.0;
    pub const WIND_OVER: f64 = 16.0;
    pub const BELLS_FULL: f64 = 7.0;
}

/// Tracks in the snow.
pub mod tracks {
    /// The oldest marks make room for new ones.
    pub const MOST: usize = 1400;
    /// How long one lasts.
    pub const SECONDS: f64 = 150.0;
    pub const SECONDS_IN_STORM: f64 = 25.0;
    /// Marks compared with the ground in a tick.
    pub const CHECKED: usize = 24;
    /// Half the width of a groove, on trodden snow and in powder.
    pub const HALF: f64 = 0.045;
    pub const DEEP_HALF: f64 = 0.085;
    /// How dark they are, 1 for a full shadow.
    pub const DARK: f64 = 0.26;
    pub const DEEP_DARK: f64 = 0.36;
    pub const PRINT_DARK: f64 = 0.3;
    /// Shorter ways wait for more, longer ones are teleports.
    pub const SHORTEST: f64 = 0.12;
    pub const LONGEST: f64 = 4.0;
    pub const HOOF_STRIDE: f64 = 0.8;
    pub const PAW_STRIDE: f64 = 0.45;
    /// Over the snow, so that the two don't flicker.
    pub const ABOVE: f64 = 0.012;
    /// How far they are drawn, and over how many blocks they fade out there.
    pub const SIGHT: f64 = 56.0;
    pub const SIGHT_FADE: f64 = 16.0;
}

/// What the driver sees move. The game's own options for distortion and for the field of view scale it.
pub mod view {
    /// How fast the drawn height follows the feet and how fast it learns their speed, on the ground and in the air.
    pub const FOLLOW: (f64, f64) = (0.45, 0.13);
    pub const FOLLOW_AIR: (f64, f64) = (0.85, 0.6);
    /// How far it may be from them.
    pub const BELOW: f64 = 0.15;
    pub const ABOVE: f64 = 0.5;
    /// A greater change in one tick is a teleport.
    pub const JUMP_CUT: f64 = 4.0;
    /// Degrees of leaning into a full turn, and the speed for it.
    pub const LEAN: f64 = 2.6;
    pub const LEAN_FULL_AT: f64 = 12.0;
    pub const WIDER: f64 = 0.12;
    pub const WIDER_FROM: f64 = 5.0;
    pub const WIDER_OVER: f64 = 15.0;
    pub const EASE: f64 = 0.18;
    /// Nodding: from this landing speed on, degrees a tick for each block a second.
    pub const NOD_FROM: f64 = 4.0;
    pub const NOD_LANDING: f64 = 0.16;
    pub const NOD_BUMP: f64 = 0.12;
    pub const NOD_SPRING: f64 = 0.2;
    pub const NOD_DAMPING: f64 = 0.45;
    pub const NOD_MOST: f64 = 3.5;
}

/// Steering when a team follows the whistle.
pub mod home {
    /// How far ahead on the trail the team looks.
    pub const LOOK_AHEAD: f64 = 11.0;
    pub const ARRIVED: f64 = 5.0;
    pub const ARRIVED_AT_CLIFF: f64 = 12.0;
    /// The speed a team arrives with, and how much faster it may be for every block that is left.
    pub const ARRIVE_SPEED: f64 = 2.5;
    pub const ARRIVE_EASE: f64 = 0.7;
    /// Before a sharper turn than this, in radians, the team slows down to this pace.
    pub const SHARP: f64 = 0.9;
    pub const TURN_SPEED: f64 = 2.0;
    /// So many blocks ahead the team sees that the ground ends. It needs over seven to stop from its full pace.
    pub const LOOK_DOWN: u32 = 9;
    pub const STEER: f64 = 2.4;
    /// Trees up to this far ahead are passed by the side, with this much room.
    pub const AVOID_REACH: f64 = 7.0;
    pub const AVOID_ROOM: f64 = 1.7;
    pub const AVOID_STEER: f64 = 1.6;
    pub const AVOID_URGENCY: f64 = 1.3;
    /// Stuck this long, the team backs off for a while.
    pub const STUCK_SPEED: f64 = 0.5;
    pub const STUCK_SECONDS: f64 = 0.9;
    pub const BACK_OFF_SECONDS: f64 = 1.1;
}

/// Riding on real blocks (docs/HORIZON.md, section 4). Technical, not a matter of taste.
pub mod blocks {
    /// The highest step up from one column to the next that is still a slope. Higher ones are walls.
    pub const STEP_UP: f64 = 1.1;
    /// A drop between neighbouring columns that smoothing still rounds off. Below a deeper one there is a fall. On a
    /// steep hill of whole blocks neighbours differ by two.
    pub const LEDGE: f64 = 2.1;
    /// Free room the riders need above the step.
    pub const HEADROOM: f64 = 1.0;
    /// How deep a hole is looked into.
    pub const DROP: i32 = 48;
    /// How high a wall is measured, so that a jump can clear a low one.
    pub const WALL_TOP: i32 = 6;
    /// Columns within this distance are averaged into one smooth slope.
    pub const SMOOTHING: f64 = 2.5;
    /// A trunk of one block, as the prototype's trees.
    pub const WALL_RADIUS: f64 = 0.55;
    /// Half the width of a player.
    pub const BODY: f64 = 0.3;
    /// How far above the blocks a smooth slope may hold the driver.
    pub const HOVER: f64 = 0.4;
    /// Distances the terrain must cover around the ride, usually and when the team steers itself.
    pub const REACH: i32 = 5;
    pub const REACH_HOMEWARD: i32 = 10;
    /// Further away than this from the ride, the body was teleported, not stopped by a block.
    pub const TELEPORTED: f64 = 4.0;
}

/// The server's check of a driver's moves. Technical.
pub mod guard {
    /// Claimed speed may exceed the reachable one by this part and this much.
    pub const SPEED_MARGIN: f64 = 1.08;
    pub const SPEED_SLACK: f64 = 0.4;
    /// Losses are counted only in this part, because two claims don't show everything between them.
    pub const CERTAIN: f64 = 0.9;
    /// Time an honest client may have saved up after a break in the connection.
    pub const MAX_CREDIT: f64 = 2.0;
    pub const FIRST_CREDIT: f64 = 0.5;
    /// The part of a tick every claim costs at least. The rest is for clocks that don't run quite the same.
    pub const CLAIM_COST: f64 = 0.95;
    /// Above the ground by more than this counts as flying.
    pub const GROUNDED: f64 = super::blocks::HOVER + 0.05;
    /// Room above the highest possible flight. On a steep hill of whole blocks the next column may be two blocks higher.
    pub const FLIGHT_SLACK: f64 = 1.3;
    /// More of it for a team: its driver sits behind the middle and was seen to rise by 2.6 in one tick.
    pub const FLIGHT_SLACK_TEAM: f64 = 0.9;
    /// After a refusal there is less of it, or refusals would add up to a hover.
    pub const FLIGHT_SLACK_AFTER_REFUSAL: f64 = 0.15;
    /// How late a claim may come while in the air.
    pub const FLIGHT_LATENESS: f64 = 2.0;
    /// This many refusals take the ride away. One is forgiven every so many seconds.
    pub const STRIKES: f64 = 10.0;
    pub const FORGIVE_SECONDS: f64 = 3.0;
}

/// How often the clients speak, in ticks. The engine takes one message a tick from each player and lets the rest wait.
pub mod pace {
    /// Between two messages while something moves.
    pub const MOVING: u32 = 2;
}
