//! Sled and mount physics.
//!
//! A sled is steered like the game's boat, with the keys, and the view turns with it. An animal somebody sits on is
//! steered like the game's horse: it runs where its rider looks and jumps when a held jump is let go.
//!
//! The driver's client runs [`Ride::step`] every tick, moves the player with [`Ride::body_over`] and then
//! [`Ride::body_down`], and tells the ride with [`Ride::settle`] where the player ended up. The server runs the same
//! code only for a team without a driver.

use crate::physics::TICK;
use crate::physics::maths::{Vec3, add, sub, wrap};
use crate::physics::terrain::{Obstacle, Route, Surface, Terrain};
use crate::physics::tuning::{
    CARGO_BRAKE, CARGO_MOTOR, CARGO_TURN, LEAN_GRIP, LEAN_TURN, RIDE_SUBSTEPS, RideNumbers, blocks,
    feel, home, jump, ride_numbers, water,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vehicle {
    /// Two people and a slope.
    Sled,
    Reindeer,
    /// Four huskies in front of a sled.
    DogSled,
    /// A reindeer in front of a sled.
    ReindeerSleigh,
}

impl Vehicle {
    pub const ALL: [Self; 4] = [
        Self::Sled,
        Self::Reindeer,
        Self::DogSled,
        Self::ReindeerSleigh,
    ];

    /// An animal does the work, so it runs on the flat and uphill, and stops by itself.
    pub const fn alive(self) -> bool {
        !matches!(self, Self::Sled)
    }

    /// Its rider sits on its back: it goes where they look, and it can jump.
    pub const fn astride(self) -> bool {
        matches!(self, Self::Reindeer)
    }

    /// Animals in front of a sled.
    pub const fn team(self) -> bool {
        matches!(self, Self::DogSled | Self::ReindeerSleigh)
    }

    /// Where someone sits, from the middle of the ride: right of it, up, in front.
    pub const fn seat(self, seat: Seat) -> Vec3 {
        let back = match self {
            Self::Sled => 0.0,
            Self::Reindeer => return [0.0, 1.25, 0.0],
            Self::DogSled => -34.0 / 16.0,
            Self::ReindeerSleigh => -30.0 / 16.0,
        };
        match seat {
            Seat::Driver => [0.0, 9.0 / 16.0, back],
            Seat::Passenger => [0.0, 9.0 / 16.0, back - 12.4 / 16.0],
        }
    }

    /// Whether this fits on: a sled takes a passenger or presents, a dog sled both, a reindeer neither.
    pub const fn carries(self, load: Load) -> bool {
        match self {
            Self::Sled | Self::ReindeerSleigh => !(load.passenger && load.cargo),
            Self::Reindeer => !load.passenger && !load.cargo,
            Self::DogSled => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seat {
    Driver,
    Passenger,
}

/// What rides behind the driver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    pub passenger: bool,
    pub cargo: bool,
}

/// Reindeer equipment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Saddle {
    Bareback,
    #[default]
    Trapper,
    Festive,
    Pack,
    Night,
    Bone,
}

impl Saddle {
    pub const ALL: [Self; 6] = [
        Self::Bareback,
        Self::Trapper,
        Self::Festive,
        Self::Pack,
        Self::Night,
        Self::Bone,
    ];
}

/// The keys as they are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    /// Space: a reindeer gathers itself for a jump, everything else brakes.
    pub action: bool,
}

/// What moves a ride in one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RideInput {
    /// 1 drives or pushes, -1 backs up.
    pub throttle: f64,
    /// 1 is full left, -1 full right.
    pub steer: f64,
    /// Where an animal should run, as a heading. It steers itself there and `steer` is ignored.
    pub aim: Option<f64>,
    pub brake: bool,
    /// Jump is held. The animal leaps when it is let go, the higher the longer it was held.
    pub jump: bool,
    /// The passenger's own lean, 1 left, -1 right. Ignored without a passenger.
    pub lean: f64,
    /// Wind towards +X and +Z. Its length is its strength, from 0 to 1 in a blizzard.
    pub wind: [f64; 2],
}

impl RideInput {
    /// Turns keys into input. `look` is the heading the driver looks along: a mount runs there, and left and right turn
    /// it aside from there. Back brakes first and only then reverses.
    pub fn from_keys(keys: Keys, look: f64, ride: &Ride) -> Self {
        let astride = ride.vehicle.astride();
        let side = f64::from(i8::from(keys.left) - i8::from(keys.right));
        let mut input = Self {
            throttle: if keys.forward { 1.0 } else { 0.0 },
            brake: keys.action && !astride,
            jump: keys.action && astride,
            ..Self::default()
        };
        if !astride {
            input.steer = side;
        } else if keys.forward || keys.back || side != 0.0 {
            let aside = match () {
                () if keys.back => 0.0,
                () if keys.forward => feel::AIM_ASIDE_RUNNING * side,
                () => feel::AIM_ASIDE * side,
            };
            input.aim = Some(look + aside);
            if side != 0.0 && !keys.back {
                input.throttle = 1.0;
            }
        }
        if keys.back {
            let speed = ride.forward_speed();
            if speed > 0.6 {
                input.brake = true;
                input.throttle = 0.0;
            } else {
                // the pull fades out at a walking pace
                input.throttle = -(feel::REVERSE_PACE + speed).clamp(0.0, 1.0);
            }
        }
        input
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RideEvent {
    Jumped,
    /// The ground fell away from under the ride.
    TookOff,
    /// `impact` is the speed into the ground.
    Landed {
        airtime: f64,
        impact: f64,
    },
    /// Something stood in the way. `speed` is how much of the speed it took.
    Bumped {
        speed: f64,
    },
    /// The driver took the reins back.
    ReinsTaken,
    /// The team brought the sled home by itself.
    CameHome,
}

/// How the model is posed. Everything runs smoothly, so it can be drawn as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Degrees: nose down, and leaning to the right.
    pub pitch: f64,
    pub roll: f64,
    /// From -1 (right) to 1 (left).
    pub steer: f64,
    /// 0 on the ground, 1 in the air.
    pub air: f64,
    pub brake: f64,
}

/// The team's head on the way home.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HomePilot {
    stuck: f64,
    back_off: f64,
    side: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ride {
    pub vehicle: Vehicle,
    pub saddle: Saddle,
    /// How fast these animals are for their kind, from their genes: 1 is the usual one.
    pub pace: f64,
    pub load: Load,
    /// The middle of the ride on the ground. Riders sit at [`Self::seat`].
    pub pos: Vec3,
    /// On the ground the vertical part only follows the slope.
    pub vel: Vec3,
    pub heading: f64,
    pub airborne: bool,
    pub airtime: f64,
    /// It landed in this tick: the driver's feet go all the way down, so that the game counts the fall.
    pub landed: bool,
    /// Nobody holds it: a sled that lost its driver at speed slides on by itself, only not as far.
    pub loose: bool,
    /// Ticks for which the jump has been held.
    pub gathering: u32,
    /// Loose reins: the team goes home by itself.
    pub homeward: bool,
    pub pose: Pose,
    pub pilot: HomePilot,
}

/// Degrees.
const SEAT_TILT: f64 = 30.0;

/// The input of one step, after the pilot had its say.
#[derive(Clone, Copy, Default)]
struct Drive {
    throttle: f64,
    steer: f64,
    aim: Option<f64>,
    brake: bool,
    /// Take-off speed of a jump that starts now.
    leap: f64,
}

impl Ride {
    pub fn new(vehicle: Vehicle, saddle: Saddle, pos: Vec3, heading: f64) -> Self {
        Self {
            vehicle,
            saddle,
            pace: 1.0,
            load: Load::default(),
            pos,
            vel: [0.0; 3],
            heading,
            airborne: false,
            airtime: 0.0,
            landed: false,
            loose: false,
            gathering: 0,
            homeward: false,
            pose: Pose::default(),
            pilot: HomePilot::default(),
        }
    }

    /// Someone gets on: the ride stands on the ground under `pos`.
    pub fn mount(
        vehicle: Vehicle,
        saddle: Saddle,
        pos: Vec3,
        heading: f64,
        terrain: &impl Terrain,
    ) -> Self {
        Self::new(
            vehicle,
            saddle,
            [pos[0], terrain.height(pos[0], pos[2]), pos[2]],
            heading,
        )
    }

    pub fn numbers(&self) -> RideNumbers {
        ride_numbers(self.vehicle, self.saddle).at_pace(self.pace)
    }

    pub fn speed(&self) -> f64 {
        self.vel[0].hypot(self.vel[2])
    }

    /// Speed along the heading, negative when backing up.
    pub fn forward_speed(&self) -> f64 {
        self.vel[0] * self.heading.sin() + self.vel[2] * self.heading.cos()
    }

    /// How far around the ride the terrain must be known, for [`crate::physics::Patch::read`].
    pub fn reach(&self) -> i32 {
        if self.homeward {
            blocks::REACH_HOMEWARD
        } else {
            blocks::REACH
        }
    }

    /// Where a seat is in the world, tilted with the ride.
    pub fn seat(&self, seat: Seat) -> Vec3 {
        seat_at(self.vehicle, seat, self.pos, self.heading, self.pose.pitch)
    }

    /// Loosens the reins. Only a team knows the way home.
    pub fn release_reins(&mut self) -> bool {
        self.homeward = self.vehicle.team();
        self.homeward
    }

    /// How far the jump is gathered, 0 to 1, as the game's jump bar shows it.
    pub fn gathered(&self) -> f64 {
        jump::gathered(self.gathering)
    }

    /// One game tick. `home` is only needed when the reins are loose; without it the team just stops.
    pub fn step(
        &mut self,
        input: &RideInput,
        terrain: &impl Terrain,
        home: Option<&dyn Route>,
    ) -> Vec<RideEvent> {
        let mut events = Vec::new();
        self.landed = false;
        if self.homeward && (input.throttle != 0.0 || input.steer != 0.0 || input.brake) {
            self.homeward = false;
            events.push(RideEvent::ReinsTaken);
        }
        let mut leap = 0.0;
        if input.jump {
            self.gathering += 1;
        } else if self.gathering > 0 {
            if !self.airborne {
                leap = self.numbers().jump * jump::power(self.gathered());
            }
            self.gathering = 0;
        }
        for _ in 0..RIDE_SUBSTEPS {
            self.substep(
                TICK / f64::from(RIDE_SUBSTEPS),
                input,
                leap,
                terrain,
                home,
                &mut events,
            );
            leap = 0.0;
        }
        events
    }

    fn substep(
        &mut self,
        dt: f64,
        input: &RideInput,
        leap: f64,
        terrain: &impl Terrain,
        home: Option<&dyn Route>,
        events: &mut Vec<RideEvent>,
    ) {
        let mut l = self.numbers();
        let alive = self.vehicle.alive();
        let mut drive = Drive {
            throttle: input.throttle,
            steer: input.steer,
            aim: input.aim,
            brake: input.brake,
            leap,
        };
        if self.homeward {
            drive = self.drive_home(dt, terrain, home, events);
        }
        let mut response = feel::STEER_RESPONSE;
        if let Some(aim) = drive.aim {
            // backing up, the hind legs lead
            let backwards = if self.forward_speed() < -0.5 {
                -1.0
            } else {
                1.0
            };
            drive.steer = (wrap(aim - self.heading) * feel::AIM_STEER * backwards).clamp(-1.0, 1.0);
            response = feel::AIM_RESPONSE;
        }

        self.pose.steer += (drive.steer - self.pose.steer) * (dt * response).min(1.0);
        if self.load.cargo {
            l.motor *= CARGO_MOTOR;
            l.brake *= CARGO_BRAKE;
            l.turn *= CARGO_TURN;
        }
        if self.load.passenger {
            // with the turn it helps, against it it gets in the way
            let help = input.lean.clamp(-1.0, 1.0) * self.pose.steer;
            l.turn *= 1.0 + LEAN_TURN * help;
            l.grip = l.grip.map(|g| g * (1.0 + LEAN_GRIP * help));
        }

        let [x, z] = [self.pos[0], self.pos[2]];
        let [gx, gz] = terrain.slope(x, z);
        let surface = terrain.surface(x, z);
        let v = self.speed();
        let f = [self.heading.sin(), self.heading.cos()];
        let s = [f[1], -f[0]];
        let mut vf = self.vel[0] * f[0] + self.vel[2] * f[1];
        let mut vs = self.vel[0] * s[0] + self.vel[2] * s[1];

        let at_rest = match self.vehicle {
            Vehicle::Reindeer => feel::TURN_AT_REST_REINDEER,
            Vehicle::Sled => feel::TURN_AT_REST_SLED,
            _ if drive.throttle != 0.0 => feel::TURN_AT_REST_TEAM,
            _ => 0.0,
        };
        self.heading +=
            self.pose.steer * l.turn * dt * (vf.abs() / feel::TURN_FULL_SPEED + at_rest).min(1.0)
                / (1.0 + v * feel::TURN_SPEED_LOSS)
                * if self.airborne {
                    feel::TURN_IN_AIR
                } else {
                    1.0
                }
                * if vf < -0.5 { -1.0 } else { 1.0 };

        if !self.airborne {
            let n = 1.0 + gx * gx + gz * gz;
            let steep = gx.hypot(gz);
            // an animal nobody urges on holds its ground, and a sled at rest needs a push or a real slope
            let holds = if alive {
                drive.throttle == 0.0 && v < feel::IDLE_HOLD_SPEED
            } else {
                v < feel::STICKS_BELOW
                    && steep < feel::STICKS_ON[surface as usize]
                    && drive.throttle == 0.0
            };
            if !holds {
                vf += -l.gravity * (gx * f[0] + gz * f[1]) / n * dt;
                vs += -l.gravity * (gx * s[0] + gz * s[1]) / n
                    * dt
                    * if alive { feel::SIDE_PULL_ALIVE } else { 1.0 };
            }
            // the edge of the runner turns a slide into a carve: part of the sideways speed comes back forwards
            let slide = vs;
            vs *= (-l.grip[surface as usize] * dt).exp();
            if !drive.brake {
                vf += if vf < 0.0 { -1.0 } else { 1.0 } * (slide - vs).abs() * feel::CARVE;
            }
            let pace = l.pace_on(surface, alive);
            if drive.throttle > 0.0 && vf < pace {
                vf += l.motor * drive.throttle * dt;
            }
            if alive && drive.throttle > 0.0 && vf < feel::START_SPEED {
                vf += feel::START_PULL * dt;
            }
            if drive.throttle < 0.0 && vf > -feel::REVERSE_PACE {
                vf += l.motor * (drive.throttle - feel::REVERSE_PULL) * dt;
            }
            let mut rub = l.friction[surface as usize] * l.gravity / n.sqrt();
            if drive.throttle > 0.0 && vf < pace || drive.throttle < 0.0 {
                rub = rub.min(l.motor * feel::PUSHED_FRICTION);
            }
            let mut slowing = rub + l.drag * v * v;
            if surface == Surface::Water {
                slowing += water::DRAG * v * v;
                vs *= (-water::DRAG * v * dt).exp();
            }
            if drive.brake {
                slowing += l.brake
                    * if surface == Surface::Ice {
                        feel::BRAKE_ON_ICE
                    } else {
                        1.0
                    };
            }
            if alive && drive.throttle == 0.0 {
                slowing += feel::IDLE_BRAKE;
            }
            if self.loose {
                slowing += feel::LOOSE_BRAKE;
            }
            vf = if vf.abs() <= slowing * dt {
                0.0
            } else {
                vf - vf.signum() * slowing * dt
            };
            if alive && vf > pace {
                vf -= (vf - pace) * feel::OVER_PACE_BRAKE * dt;
            }
        }

        // on the ground the speed turns with the ride, in the air it doesn't
        let f2 = [self.heading.sin(), self.heading.cos()];
        let s2 = [f2[1], -f2[0]];
        let (along, across) = if self.airborne { (f, s) } else { (f2, s2) };
        self.vel[0] = vf * along[0] + vs * across[0];
        self.vel[2] = vf * along[1] + vs * across[1];
        if self.airborne || self.speed() > feel::WIND_MIN_SPEED {
            let push = if self.airborne {
                feel::WIND_AIR
            } else {
                feel::WIND_GROUND
            } * dt;
            self.vel[0] += input.wind[0] * push;
            self.vel[2] += input.wind[1] * push;
        }
        let [x0, z0, x1, z1] = terrain.bounds();
        self.pos[0] = (self.pos[0] + self.vel[0] * dt).clamp(x0, x1);
        self.pos[2] = (self.pos[2] + self.vel[2] * dt).clamp(z0, z1);
        terrain.obstacles(self.pos[0], self.pos[2], 2.5, &mut |o| {
            self.bump(o, l.radius, events)
        });

        let ground = terrain.height(self.pos[0], self.pos[2]);
        if self.airborne {
            self.vel[1] -= l.gravity * dt;
            self.pos[1] += self.vel[1] * dt;
            self.airtime += dt;
            if self.pos[1] <= ground {
                self.land(ground, [gx, gz], events);
            }
        } else {
            self.follow_ground(ground, dt, &l, drive.leap, v, surface, events);
        }
        self.update_pose(dt, &drive, [gx, gz], [f2, s2]);
    }

    #[allow(clippy::too_many_arguments)]
    fn follow_ground(
        &mut self,
        ground: f64,
        dt: f64,
        l: &RideNumbers,
        leap: f64,
        speed: f64,
        surface: Surface,
        events: &mut Vec<RideEvent>,
    ) {
        let rise =
            ((ground - self.pos[1]) / dt).clamp(-feel::GROUND_SPEED_MAX, feel::GROUND_SPEED_MAX);
        let falling = self.pos[1] + self.vel[1] * dt - l.gravity * dt * dt;
        let gap = if self.vehicle.alive() {
            feel::TAKEOFF_GAP_ALIVE
        } else {
            feel::TAKEOFF_GAP_SLED
        };
        if leap > 0.0 && surface != Surface::Water {
            self.vel[1] = leap + rise.max(0.0) * feel::JUMP_FROM_SLOPE;
            self.pos[1] += self.vel[1] * dt;
            events.push(RideEvent::Jumped);
        } else if ground < falling - gap
            && (speed > feel::TAKEOFF_SPEED || ground < self.pos[1] - blocks::STEP_UP)
        {
            // over a cliff even a crawling ride falls
            self.vel[1] = self.vel[1].clamp(feel::TAKEOFF_RISE_MIN, feel::TAKEOFF_RISE_MAX);
            self.pos[1] = falling;
            events.push(RideEvent::TookOff);
        } else {
            self.vel[1] += (rise - self.vel[1]) * (dt * feel::GROUND_SPEED_RESPONSE).min(1.0);
            self.pos[1] = ground;
            return;
        }
        self.airborne = true;
        self.airtime = 0.0;
    }

    fn land(&mut self, ground: f64, slope: [f64; 2], events: &mut Vec<RideEvent>) {
        let along_slope = self.vel[0] * slope[0] + self.vel[2] * slope[1];
        let impact = along_slope - self.vel[1];
        self.pos[1] = ground;
        self.vel[1] = along_slope;
        self.airborne = false;
        self.landed = true;
        // the snow swallows a part of the speed when a ride comes down hard; the fall itself is the game's to judge
        let kept = 1.0
            - ((impact - feel::SOFT_LANDING) * feel::LANDING_LOSS)
                .clamp(0.0, feel::LANDING_LOSS_MAX);
        self.vel[0] *= kept;
        self.vel[2] *= kept;
        events.push(RideEvent::Landed {
            airtime: self.airtime,
            impact,
        });
    }

    fn bump(&mut self, o: Obstacle, radius: f64, events: &mut Vec<RideEvent>) {
        let (dx, dz) = (self.pos[0] - o.x, self.pos[2] - o.z);
        let d = match dx.hypot(dz) {
            0.0 => 0.01,
            d => d,
        };
        let room = o.radius + radius;
        if d >= room || self.pos[1] >= o.top {
            return;
        }
        self.pos[0] = o.x + dx / d * room;
        self.pos[2] = o.z + dz / d * room;
        self.bounce([dx / d, dz / d], events);
    }

    /// Takes away the speed into a wall with the given normal. What goes along the wall stays, as for a boat.
    fn bounce(&mut self, normal: [f64; 2], events: &mut Vec<RideEvent>) {
        let into = self.vel[0] * normal[0] + self.vel[2] * normal[1];
        if into < 0.0 {
            self.vel[0] -= into * feel::BOUNCE * normal[0];
            self.vel[2] -= into * feel::BOUNCE * normal[1];
            if into < -feel::BUMP_SPEED {
                events.push(RideEvent::Bumped { speed: -into });
            }
        }
    }

    fn update_pose(&mut self, dt: f64, drive: &Drive, slope: [f64; 2], [f, s]: [[f64; 2]; 2]) {
        let braking = if drive.brake { 1.0 } else { 0.0 };
        let flying = if self.airborne && self.airtime > 0.06 {
            1.0
        } else {
            0.0
        };
        let p = &mut self.pose;
        p.air += (flying - p.air) * (dt * 12.0).min(1.0);
        p.brake += (braking - p.brake) * (dt * 9.0).min(1.0);
        let (pitch, roll, response) = if self.airborne {
            ((-self.vel[1] * 1.6).clamp(-22.0, 22.0), 0.0, 4.0)
        } else {
            let tilt = |d: [f64; 2]| (slope[0] * d[0] + slope[1] * d[1]).atan().to_degrees();
            (-tilt(f), tilt(s).clamp(-20.0, 20.0), 14.0)
        };
        p.pitch += (pitch - p.pitch) * (dt * response).min(1.0);
        p.roll += (roll - p.roll) * (dt * response).min(1.0);
    }

    /// The team steers itself: along the route, round the trees, and back a little when it gets stuck.
    fn drive_home(
        &mut self,
        dt: f64,
        terrain: &impl Terrain,
        route: Option<&dyn Route>,
        events: &mut Vec<RideEvent>,
    ) -> Drive {
        let stop = Drive {
            brake: true,
            ..Drive::default()
        };
        let Some(route) = route else { return stop };
        let [x, z] = [self.pos[0], self.pos[2]];
        let next = route.next(x, z);
        let away = (next.x - x).hypot(next.z - z);
        let turn = wrap((next.x - x).atan2(next.z - z) - self.heading);
        let f = [self.heading.sin(), self.heading.cos()];
        let mut dodge = 0.0;
        terrain.obstacles(x, z, home::AVOID_REACH + 3.0, &mut |o| {
            let (dx, dz) = (o.x - x, o.z - z);
            let ahead = dx * f[0] + dz * f[1];
            let aside = dx * f[1] - dz * f[0];
            if ahead > 0.0 && ahead < home::AVOID_REACH && aside.abs() < o.radius + home::AVOID_ROOM
            {
                let away = if aside > 0.0 { -1.0 } else { 1.0 };
                dodge += away * (home::AVOID_URGENCY - ahead / home::AVOID_REACH);
            }
        });
        let ahead = |d: f64| terrain.height(x + f[0] * d, z + f[1] * d);
        let cliff = (0..home::LOOK_DOWN)
            .map(f64::from)
            .any(|d| ahead(d) - ahead(d + 1.0) > blocks::LEDGE);
        // whoever calls from the edge of a cliff has to go the last blocks themselves
        if next.last
            && away
                < if cliff {
                    home::ARRIVED_AT_CLIFF
                } else {
                    home::ARRIVED
                }
        {
            self.homeward = false;
            events.push(RideEvent::CameHome);
            return stop;
        }
        let speed = self.forward_speed();
        if cliff && speed > 0.5 {
            return stop;
        }
        let pilot = &mut self.pilot;
        if cliff && pilot.back_off <= 0.0 {
            pilot.stuck = home::STUCK_SECONDS;
        }
        pilot.stuck = if self.vel[0].hypot(self.vel[2]) < home::STUCK_SPEED {
            pilot.stuck + dt
        } else {
            0.0
        };
        if pilot.stuck > home::STUCK_SECONDS {
            pilot.back_off = home::BACK_OFF_SECONDS;
            pilot.stuck = 0.0;
            pilot.side = if pilot.side == -1.0 { 1.0 } else { -1.0 };
        }
        if pilot.back_off > 0.0 {
            pilot.back_off -= dt;
            return Drive {
                throttle: -1.0,
                steer: pilot.side,
                ..Drive::default()
            };
        }
        // it comes to whoever called, not past them, and turns round on the spot instead of in a wide arc
        let arriving = home::ARRIVE_SPEED + (away - home::ARRIVED) * home::ARRIVE_EASE;
        let turning = if turn.abs() > home::SHARP {
            home::TURN_SPEED
        } else {
            f64::INFINITY
        };
        let hurry = speed
            < if next.last {
                arriving.min(turning)
            } else {
                turning
            };
        Drive {
            throttle: if hurry { 1.0 } else { 0.0 },
            brake: !hurry,
            steer: (turn * home::STEER + dodge * home::AVOID_STEER).clamp(-1.0, 1.0),
            ..Drive::default()
        }
    }

    /// The first of two moves that take the driver's body from `body` to the driver's seat: up and across. The game
    /// resolves the vertical part of a move before the rest, so going down waits for [`Ride::body_down`].
    pub fn body_over(&self, body: Vec3, terrain: &impl Terrain) -> Vec3 {
        let target = self.body_target(terrain);
        let way = sub(target, body);
        // over the highest step on the way, and the game goes along the longer axis first
        let corner = if way[0].abs() >= way[2].abs() {
            [target[0], body[2]]
        } else {
            [body[0], target[2]]
        };
        let mut top = body[1].max(target[1]);
        let mut from = [body[0], body[2]];
        for to in [corner, [target[0], target[2]]] {
            let leg = [to[0] - from[0], to[1] - from[1]];
            let parts = (leg[0].hypot(leg[1]) / blocks::BODY).ceil().max(1.0);
            for i in 0..=parts as u32 {
                let k = f64::from(i) / parts;
                let floor = terrain.floor(from[0] + leg[0] * k, from[1] + leg[1] * k);
                if floor <= top + blocks::STEP_UP {
                    top = top.max(floor);
                }
            }
            from = to;
        }
        [way[0], top - body[1], way[2]]
    }

    /// The second move, from where the game really let the first one end. A trunk may have held the driver back above
    /// lower ground than the seat's.
    pub fn body_down(&self, body: Vec3, terrain: &impl Terrain) -> Vec3 {
        [
            0.0,
            self.body_height(body[0], body[2], terrain) - body[1],
            0.0,
        ]
    }

    /// Where the driver's feet belong now.
    pub fn body_target(&self, terrain: &impl Terrain) -> Vec3 {
        let seat = self.seat(Seat::Driver);
        [
            seat[0],
            self.body_height(seat[0], seat[2], terrain),
            seat[2],
        ]
    }

    /// Height of the driver's feet at x and z: never below the blocks, and close above them until the ride takes off.
    fn body_height(&self, x: f64, z: f64, terrain: &impl Terrain) -> f64 {
        let feet = self.seat(Seat::Driver)[1] - self.vehicle.seat(Seat::Driver)[1];
        let floor = terrain.floor(x, z);
        let hover = match () {
            () if self.airborne => f64::INFINITY,
            () if self.landed => 0.0,
            () => blocks::HOVER,
        };
        feet.clamp(floor, floor + hover)
    }

    /// Something else took the driver along, a teleport or the floor of a lift: the ride stands where they are now.
    pub fn moved_to(&mut self, body: Vec3) {
        let mut seat = self.seat(Seat::Driver);
        seat[1] -= self.vehicle.seat(Seat::Driver)[1];
        self.pos = add(self.pos, sub(body, seat));
        self.vel = [0.0; 3];
        self.airborne = false;
        self.gathering = 0;
    }

    /// Tells the ride where the game really put the driver. A block in the way stops the ride too.
    pub fn settle(&mut self, body: Vec3) -> Option<RideEvent> {
        let mut seat = self.seat(Seat::Driver);
        seat[1] -= self.vehicle.seat(Seat::Driver)[1];
        let off = sub(body, seat);
        let away = off[0].hypot(off[2]);
        if away > blocks::TELEPORTED || off[1].abs() > blocks::TELEPORTED {
            self.moved_to(body);
            return None;
        }
        if away < 0.02 {
            return None;
        }
        self.pos[0] += off[0];
        self.pos[2] += off[2];
        let mut events = Vec::new();
        self.bounce([off[0] / away, off[2] / away], &mut events);
        events.pop()
    }
}

/// The place of a seat on a ride at `pos`, for the server and other players' clients. Pitch in degrees, nose down.
pub fn seat_at(vehicle: Vehicle, seat: Seat, pos: Vec3, heading: f64, pitch: f64) -> Vec3 {
    let [right, up, front] = vehicle.seat(seat);
    let (sin, cos) = heading.sin_cos();
    // left is +X when facing +Z, so right is the other way
    // a team bends in the middle, so on a sharp edge the sled doesn't swing up with it
    let down = pitch.clamp(-SEAT_TILT, SEAT_TILT).to_radians().sin() * front;
    add(
        pos,
        [
            front * sin - right * cos,
            up - down,
            front * cos + right * sin,
        ],
    )
}
