//! The server's side of a ride: the driver's client moves itself, so the server checks that the ride could have done it.
//!
//! Nothing here counts packets per tick, because an honest connection delivers none for a while and then ten at once.
//! Speed is paid for with time that has really passed, and only a slope gives more of it than the ride's own pace.

use crate::physics::maths::{Vec3, finite};
use crate::physics::terrain::Terrain;
use crate::physics::tuning::{LEAN_GRIP, RideNumbers, feel, guard, ride_numbers};
use crate::physics::{Saddle, TICK, Vehicle};

/// Why a move was refused. Send the driver back to [`RideGuard::pos`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Implausible {
    /// Further than the ride could get in the time that passed.
    TooFast {
        claimed: f64,
        reachable: f64,
    },
    /// Higher than any jump or ramp could carry it by now.
    Flying {
        y: f64,
        highest: f64,
    },
    NotANumber,
}

/// A flight since the ground was last touched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from_y: f64,
    /// Greatest upward speed it could have started with.
    pub rise: f64,
    pub since: f64,
    pub claims: u32,
    pub slack: f64,
}

/// Kept by the server for every driver, from mounting to getting off.
#[derive(Clone, Debug, PartialEq)]
pub struct RideGuard {
    pub vehicle: Vehicle,
    pub saddle: Saddle,
    /// The same as [`crate::physics::Ride::pace`].
    pub pace: f64,
    /// The last accepted place of the driver's feet.
    pub pos: Vec3,
    /// The greatest speed the ride may have now.
    pub speed: f64,
    /// Seconds of travel not used yet.
    pub credit: f64,
    pub checked: f64,
    pub flight: Option<Flight>,
    /// Refusals that aren't forgiven yet.
    pub strikes: f64,
}

impl RideGuard {
    /// `now` is real time in seconds from any fixed moment, not game time: a slow server must not make drivers cheats.
    pub fn new(vehicle: Vehicle, saddle: Saddle, pos: Vec3, now: f64) -> Self {
        Self {
            vehicle,
            saddle,
            pace: 1.0,
            pos,
            speed: 0.0,
            credit: guard::FIRST_CREDIT,
            checked: now,
            flight: None,
            strikes: 0.0,
        }
    }

    /// Whether the ride could have come to `to`, the driver's feet, by `now`. Call it for every move the client reports.
    /// `wind` is the strength of the wind there, 0 to 1. A refused move changes nothing.
    pub fn plausible(
        &mut self,
        to: Vec3,
        now: f64,
        wind: f64,
        terrain: &impl Terrain,
    ) -> Result<(), Implausible> {
        let passed = (now - self.checked).max(0.0);
        self.checked = self.checked.max(now);
        self.credit = (self.credit + passed).min(guard::MAX_CREDIT);
        self.strikes = (self.strikes - passed / guard::FORGIVE_SECONDS).max(0.0);
        if !finite(to) {
            return Err(self.refuse(Implausible::NotANumber));
        }
        let l = ride_numbers(self.vehicle, self.saddle).at_pace(self.pace);
        let ground = |p: Vec3| terrain.height(p[0], p[2]).max(terrain.floor(p[0], p[2]));
        let landed = to[1] <= ground(to) + guard::GROUNDED;
        let was_landed = self.flight.is_none();

        let mut flight = self.flight;
        if landed {
            flight = None;
        } else {
            let f = flight.get_or_insert(Flight {
                from_y: self.pos[1],
                rise: greatest_rise(&l),
                since: now,
                claims: 0,
                // the driver of a team sits behind its middle and goes up and down as it tilts
                slack: guard::FLIGHT_SLACK
                    + if self.vehicle.team() {
                        guard::FLIGHT_SLACK_TEAM
                    } else {
                        0.0
                    },
            });
            f.claims += 1;
            let highest = highest_now(f, now, l.gravity);
            if to[1] > highest {
                return Err(self.refuse(Implausible::Flying { y: to[1], highest }));
            }
        }

        let way = (to[0] - self.pos[0]).hypot(to[2] - self.pos[2]);
        // the ride rolls down the smooth slope, not down the stairs under it
        let slope = |p: Vec3| terrain.height(p[0], p[2]);
        let drop = if landed || was_landed {
            slope(self.pos) - slope(to)
        } else {
            0.0
        };
        let [a, b] = [self.pos, to].map(|p| terrain.surface(p[0], p[2]) as usize);
        let stretch = Stretch {
            way,
            drop,
            grip: l.grip[a].max(l.grip[b]) * (1.0 + LEAN_GRIP),
            friction: l.friction[a].min(l.friction[b]),
            on_ground: landed && was_landed,
        };
        let reached = speed_after(&l, self.vehicle.alive(), self.speed, wind, &stretch);
        let reachable = self.speed.max(reached) * guard::SPEED_MARGIN + guard::SPEED_SLACK;
        // a client sends one claim per tick, so more of them than ticks means a clock that runs too fast
        let cost = (way / reachable).max(TICK * guard::CLAIM_COST);
        if cost > self.credit {
            return Err(self.refuse(Implausible::TooFast {
                claimed: way,
                reachable: reachable * self.credit,
            }));
        }
        self.credit -= cost;
        self.speed = reached;
        self.flight = flight;
        self.pos = to;
        Ok(())
    }

    /// The server itself moved the driver, for example with a teleport.
    pub fn moved_by_server(&mut self, pos: Vec3, now: f64) {
        *self = Self {
            strikes: self.strikes,
            pace: self.pace,
            ..Self::new(self.vehicle, self.saddle, pos, now)
        };
    }

    /// Refused so often that the ride should be taken away.
    pub fn should_dismount(&self) -> bool {
        self.strikes >= guard::STRIKES
    }

    fn refuse(&mut self, why: Implausible) -> Implausible {
        self.strikes += 1.0;
        // the driver starts again from the last accepted place, standing or falling from it
        self.speed = 0.0;
        if self.flight.is_some() || matches!(why, Implausible::Flying { .. }) {
            self.flight = Some(Flight {
                from_y: self.pos[1],
                rise: 0.0,
                since: self.checked,
                claims: 0,
                slack: guard::FLIGHT_SLACK_AFTER_REFUSAL,
            });
        }
        why
    }
}

/// Greatest upward speed at take-off, by a jump or off a ramp.
fn greatest_rise(l: &RideNumbers) -> f64 {
    if l.jump > 0.0 {
        l.jump + feel::JUMP_FROM_SLOPE * feel::GROUND_SPEED_MAX
    } else {
        feel::TAKEOFF_RISE_MAX
    }
}

/// The highest a flight can be by now. Time is counted both in claims, one per client tick, and by the clock.
fn highest_now(f: &Flight, now: f64, gravity: f64) -> f64 {
    let by_claims = f64::from(f.claims) * TICK;
    let by_clock = now - f.since - guard::FLIGHT_LATENESS;
    let latest = by_claims.max(by_clock);
    // the take-off happened somewhere within the tick before the first claim
    let earliest = (latest - TICK).max(0.0);
    let top = (f.rise / gravity).clamp(earliest, latest);
    f.from_y + f.slack + f.rise * top - gravity * top * top / 2.0
}

/// What the ground between two claims was like.
struct Stretch {
    way: f64,
    /// How much lower the ground is at the end.
    drop: f64,
    /// The greater grip and the smaller friction of both ends.
    grip: f64,
    friction: f64,
    /// Ground under the ride at both ends.
    on_ground: bool,
}

/// The greatest speed after a stretch, from the energy the slope can give and what friction and drag must take away.
fn speed_after(l: &RideNumbers, alive: bool, speed: f64, wind: f64, s: &Stretch) -> f64 {
    let steep = if s.way > 0.0 {
        (s.drop.abs() / s.way).min(1.0)
    } else {
        0.0
    };
    let slope_pull = l.gravity * steep / (1.0 + steep * steep);
    // twice the energy per block
    let mut gain = 2.0 * feel::WIND_AIR * wind;
    if s.drop > 0.0 {
        gain += 2.0 * slope_pull;
    }
    if s.on_ground {
        if s.drop < 0.0 {
            gain -= 2.0 * slope_pull * guard::CERTAIN;
        }
        // the best carving there is gives back speed faster than it takes, see `feel::CARVE`
        gain += feel::CARVE * feel::CARVE / 2.0 * s.grip * speed;
        gain -= 2.0 * guard::CERTAIN * (s.friction * l.gravity * 0.9 + l.drag * speed * speed);
        if alive && speed > l.pace {
            gain -= 2.0 * guard::CERTAIN * feel::OVER_PACE_BRAKE * (speed - l.pace);
        }
    }
    (speed * speed + gain * s.way).max(0.0).sqrt().max(l.pace)
}
