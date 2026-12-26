//! What a ride kicks up, and how it sounds. Every client works this out for every ride it sees, once a tick, from
//! what the driver's client tells of it. The glue turns it into the game's particles and sounds.

use std::f64::consts::TAU;

use crate::rng::Rng;

use crate::physics::maths::Vec3;
use crate::physics::tuning::fx::{self as n, FLAT_OUT};
use crate::physics::{Surface, Vehicle};

/// A ride as it is seen in one tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub craft: Vehicle,
    /// Sleigh bells on the harness.
    pub bells: bool,
    /// Under the runners or the hooves.
    pub surface: Surface,
    /// The ground under the driver, and which way the ride is turned.
    pub at: Vec3,
    pub heading: f64,
    /// Along the heading, negative when it backs up.
    pub speed: f64,
    pub steer: f64,
    pub airborne: bool,
    pub brake: f64,
    /// Somebody pushes or the animals pull.
    pub pulls: bool,
    /// Speed into the ground if it landed in this tick, and what a knock against something took. Zero otherwise.
    pub landed: f64,
    pub bumped: f64,
    pub jumped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Crumbs of the block under the ride.
    Chip,
    /// A cloud of fine snow.
    Cloud,
    Flake,
    /// Lumps that fall apart, as from a snowball.
    Lump,
    Splash,
    /// Breath in the cold.
    Breath,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub kind: Kind,
    pub at: Vec3,
    /// Blocks a tick, as the game's particles have it.
    pub vel: Vec3,
}

/// Sounds that go on as long as there is a reason for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hum {
    Runners,
    Brake,
    Wind,
    Paws,
    Gallop,
    Bells,
}

impl Hum {
    pub const ALL: [Self; 6] = [
        Self::Runners,
        Self::Brake,
        Self::Wind,
        Self::Paws,
        Self::Gallop,
        Self::Bells,
    ];

    /// The sound event on this ground.
    pub const fn event(self, ground: Surface) -> &'static str {
        match self {
            Self::Runners => match ground {
                Surface::Powder => "snowbound:ride.runners_powder",
                Surface::Ice => "snowbound:ride.runners_ice",
                Surface::Packed | Surface::Bare | Surface::Water => "snowbound:ride.runners",
            },
            Self::Brake => "snowbound:ride.brake",
            Self::Wind => "snowbound:ride.wind",
            Self::Paws => "snowbound:ride.team",
            Self::Gallop => "snowbound:ride.gallop",
            Self::Bells => "snowbound:ride.bells",
        }
    }

    /// Only the driver hears the wind of the ride.
    pub const fn own(self) -> bool {
        matches!(self, Self::Wind)
    }
}

/// How loud a hum is now, 0 for silent, and how high.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub volume: f64,
    pub pitch: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub event: &'static str,
    pub volume: f64,
    pub pitch: f64,
}

/// One tick of a ride for the eyes and ears.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub puffs: Vec<Puff>,
    pub cues: Vec<Cue>,
    /// By [`Hum::ALL`].
    pub hums: [Level; Hum::ALL.len()],
}

/// Kept for every ride in sight.
#[derive(Clone, Debug)]
pub struct Fx {
    rng: Rng,
    /// Blocks run since the last step, and seconds to the next breath, voice and stroke in water.
    stride: f64,
    breath: f64,
    voice: f64,
    stroke: f64,
    /// Seconds since the last skid and since the last leap.
    skid: f64,
    leap: f64,
    pulled: bool,
    wet: bool,
}

/// Runners from the middle line, and the ends of a sled, in blocks: from tools/mobs, the model of the sled.
pub const RUNNER: f64 = 5.8 / 16.0;
const BOW: f64 = 0.95;
const STERN: f64 = -0.85;

/// Snouts of the animals from the driver's seat: left, up, front.
fn snouts(craft: Vehicle) -> &'static [Vec3] {
    match craft {
        Vehicle::Reindeer => &[[0.0, 1.45, 1.35]],
        Vehicle::ReindeerSleigh => &[[0.0, 1.45, 4.6]],
        Vehicle::DogSled => &[
            [0.44, 0.75, 3.35],
            [-0.44, 0.75, 3.35],
            [0.44, 0.75, 4.9],
            [-0.44, 0.75, 4.9],
        ],
        _ => &[],
    }
}

/// What a foot or a runner sounds like there.
fn step_event(surface: Surface) -> &'static str {
    match surface {
        Surface::Packed => "minecraft:block.snow.step",
        Surface::Powder => "minecraft:block.powder_snow.step",
        Surface::Ice => "minecraft:block.glass.step",
        Surface::Bare => "minecraft:block.gravel.step",
        Surface::Water => "minecraft:entity.generic.swim",
    }
}

impl Fx {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            stride: 0.0,
            breath: 0.6,
            voice: 2.0,
            stroke: 0.0,
            skid: n::SKID_EVERY,
            leap: n::LEAP,
            pulled: false,
            wet: false,
        }
    }

    fn spread(&mut self, by: f64) -> f64 {
        f64::from(self.rng.range(-1.0, 1.0)) * by
    }

    /// So many on average: 2.3 is two, and now and then three.
    fn count(&mut self, mean: f64) -> u32 {
        mean.max(0.0).floor() as u32 + u32::from(self.rng.chance(mean.max(0.0).fract() as f32))
    }

    /// The next tick of a ride.
    pub fn step(&mut self, look: &Look) -> Scene {
        let mut scene = Scene::default();
        let vehicle = look.craft;
        if !vehicle.astride() {
            self.runners(look, &mut scene);
        }
        if vehicle.alive() {
            self.animals(vehicle, look, &mut scene);
        } else {
            self.push(look, &mut scene);
        }
        self.skid += 1.0 / 20.0;
        self.leap += 1.0 / 20.0;
        self.knocks(look, &mut scene);
        self.water(look, &mut scene);
        self.wind(look, &mut scene);
        if look.bells {
            let swing = (look.speed.abs() / n::BELLS_FULL).min(1.0);
            scene.hums[Hum::Bells as usize] = Level {
                volume: swing,
                pitch: 0.92 + 0.16 * swing,
            };
        }
        self.pulled = look.pulls;
        scene
    }

    /// Snow from under a sled: more of it the faster it goes, and thrown aside in a turn.
    fn runners(&mut self, look: &Look, scene: &mut Scene) {
        let v = look.speed.abs();
        if look.airborne || v < 0.4 || look.surface == Surface::Water {
            return;
        }
        let fast = (v / FLAT_OUT).min(1.6);
        let turn = (look.steer.abs() * v / n::SPRAY_AT).min(1.4);
        let [chips, flakes, clouds, thrown] = match look.surface {
            Surface::Packed => [0.7, 0.8, 0.25, 1.6],
            Surface::Powder => [0.3, 2.6, 1.1, 2.6],
            Surface::Ice => [0.05, 0.35, 0.0, 0.6],
            Surface::Bare | Surface::Water => [1.0, 0.0, 0.0, 0.5],
        };
        let back = if look.speed < 0.0 { BOW } else { STERN };
        for (kind, many) in [
            (Kind::Chip, chips),
            (Kind::Flake, flakes),
            (Kind::Cloud, clouds),
        ] {
            for _ in 0..self.count(many * fast) {
                let side = RUNNER * if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let at = [side + self.spread(0.08), 0.06, back + self.spread(0.25)];
                let vel = [
                    side * 0.12 + self.spread(0.03),
                    0.04 + 0.05 * fast,
                    0.02 * v / 8.0,
                ];
                scene.puffs.push(look.puff(kind, at, vel));
            }
        }
        // in a turn the outer runner digs in and throws snow outwards
        let out = -look.steer.signum();
        for i in 0..self.count(thrown * turn) {
            let kind = match look.surface {
                Surface::Bare => Kind::Chip,
                _ if i % 3 == 2 => Kind::Cloud,
                _ if i % 3 == 1 && look.surface != Surface::Ice => Kind::Chip,
                _ => Kind::Flake,
            };
            let at = [out * (RUNNER + 0.1), 0.08, self.spread(0.8)];
            let vel = [out * (0.12 + 0.1 * turn), 0.1 + 0.08 * turn, 0.03 * v / 8.0];
            scene.puffs.push(look.puff(kind, at, vel));
        }
        if turn > n::SKID_AT && look.surface != Surface::Bare && self.skid >= n::SKID_EVERY {
            self.skid = 0.0;
            let pitch = 0.95 + self.spread(0.07);
            scene.cues.push(Cue {
                event: "snowbound:ride.skid",
                volume: 0.6,
                pitch,
            });
        }
        // heels in the snow, on both sides in front
        let braking = look.brake * (v / 5.0).min(1.2);
        for i in 0..self.count(
            braking
                * if look.surface == Surface::Powder {
                    5.0
                } else {
                    3.2
                },
        ) {
            let kind = match look.surface {
                Surface::Bare => Kind::Chip,
                Surface::Ice => [Kind::Flake, Kind::Chip][i as usize % 2],
                _ => [Kind::Cloud, Kind::Chip, Kind::Flake][i as usize % 3],
            };
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = [side * 0.5, 0.08, 0.55 + self.spread(0.15)];
            let vel = [
                side * (0.05 + 0.05 * braking),
                0.1 + 0.05 * braking,
                0.1 * braking,
            ];
            scene.puffs.push(look.puff(kind, at, vel));
        }
        let loud = (v / FLAT_OUT).min(1.0).powf(0.8);
        let (volume, pitch) = match look.surface {
            Surface::Packed => (0.75, 0.85),
            Surface::Powder => (0.7, 0.85),
            Surface::Ice => (0.6, 0.85),
            Surface::Bare | Surface::Water => (0.9, 0.55),
        };
        scene.hums[Hum::Runners as usize] = Level {
            volume: volume * loud,
            pitch: pitch + 0.35 * (v / 25.0).min(1.0) + 0.05 * look.steer.abs(),
        };
        scene.hums[Hum::Brake as usize] = Level {
            volume: (0.8 * braking).min(0.9),
            pitch: 0.9 + 0.01 * v,
        };
    }

    /// Whoever pushes a sled runs behind it, as long as it isn't faster than they are.
    fn push(&mut self, look: &Look, scene: &mut Scene) {
        let v = look.speed.abs();
        if !look.pulls || look.airborne || v > n::PUSHED_UP_TO || look.surface == Surface::Water {
            self.stride = 0.0;
            return;
        }
        self.stride += v.max(1.0) / 20.0;
        if self.stride >= n::PUSH_STRIDE {
            self.stride = 0.0;
            let pitch = 0.9 + self.spread(0.1);
            let (event, volume) = match look.surface {
                Surface::Packed | Surface::Powder => ("snowbound:ride.push", 0.5),
                other => (step_event(other), 0.35),
            };
            scene.cues.push(Cue {
                event,
                volume,
                pitch,
            });
            for _ in 0..3 {
                let at = [self.spread(0.3), 0.06, STERN + self.spread(0.2)];
                scene
                    .puffs
                    .push(look.puff(Kind::Chip, at, [0.0, 0.08, -0.08]));
            }
        }
    }

    /// Hooves, paws, breath and voices.
    fn animals(&mut self, vehicle: Vehicle, look: &Look, scene: &mut Scene) {
        let v = look.speed.abs();
        let dogs = vehicle == Vehicle::DogSled;
        let runs = if look.airborne || look.surface == Surface::Water {
            0.0
        } else {
            v
        };
        let ahead = snouts(look.craft).first().map_or(0.0, |s| s[2] - 1.3);
        if runs > 0.4 {
            self.stride += runs / 20.0;
            // a walking animal sets its feet down one by one, a running one flies between two beats
            let gallops = runs > n::GALLOP_FROM;
            let stride = if gallops {
                n::GALLOP_STRIDE
            } else {
                n::WALK_STRIDE
            };
            if self.stride >= stride {
                self.stride %= stride;
                if !gallops && !dogs {
                    let pitch = 0.95 + self.spread(0.08);
                    scene.cues.push(Cue {
                        event: "snowbound:ride.hoof",
                        volume: 0.45,
                        pitch,
                    });
                }
                let kicked = if gallops { 4.0 } else { 1.0 }
                    * if look.surface == Surface::Powder {
                        2.0
                    } else {
                        1.0
                    };
                for i in 0..self.count(kicked) {
                    let snowy = matches!(look.surface, Surface::Packed | Surface::Powder);
                    let kind = if snowy {
                        [Kind::Chip, Kind::Flake, Kind::Cloud][i as usize % 3]
                    } else {
                        Kind::Chip
                    };
                    let at = [self.spread(0.4), 0.08, ahead + self.spread(0.6)];
                    let vel = [self.spread(0.05), 0.1 + 0.01 * runs, -0.012 * runs];
                    scene.puffs.push(look.puff(kind, at, vel));
                }
            }
            let share = ((runs - n::GALLOP_FROM + 1.5) / 3.0).clamp(0.0, 1.0);
            let pace = (runs / FLAT_OUT).min(1.4);
            let hum = if dogs { Hum::Paws } else { Hum::Gallop };
            let volume = if dogs { 0.3 + 0.5 * pace } else { 0.75 * share };
            scene.hums[hum as usize] = Level {
                volume,
                pitch: 0.75 + 0.3 * pace,
            };
        }
        self.breath -= 1.0 / 20.0;
        if self.breath <= 0.0 {
            // out of breath after a run
            let every = if v > n::GALLOP_FROM { 0.7 } else { 2.4 };
            self.breath = every * (1.0 + self.spread(0.25));
            for &snout in snouts(look.craft) {
                let puffs = if self.rng.chance(0.7) { 2 } else { 1 };
                for _ in 0..puffs {
                    let at = [snout[0] + self.spread(0.05), snout[1], snout[2]];
                    let forward = 0.03 + v / 20.0 * 0.9;
                    scene
                        .puffs
                        .push(look.puff(Kind::Breath, at, [0.0, 0.005, forward]));
                }
            }
        }
        self.voice -= 1.0 / 20.0;
        let sets_off = look.pulls && !self.pulled && v < 1.0;
        if dogs && sets_off && self.voice < 6.0 {
            self.voice = 0.0;
        }
        if self.voice <= 0.0 {
            let (event, volume, every) = match vehicle {
                // held back, they can't wait
                Vehicle::DogSled if v < 1.0 && !look.pulls => ("snowbound:ride.eager", 0.6, 20.0),
                Vehicle::DogSled => ("snowbound:ride.bark", 0.8, if v > 1.0 { 9.0 } else { 16.0 }),
                _ => ("snowbound:ride.snort", 0.5, 14.0),
            };
            self.voice = every * (1.0 + self.spread(0.5));
            scene.cues.push(Cue {
                event,
                volume,
                pitch: 1.0 + self.spread(0.1),
            });
        }
    }

    /// Landings, bumps and jumps.
    fn knocks(&mut self, look: &Look, scene: &mut Scene) {
        let snowy = matches!(look.surface, Surface::Packed | Surface::Powder);
        let deer = matches!(look.craft, Vehicle::Reindeer | Vehicle::ReindeerSleigh);
        if look.landed > n::LANDING_HEARD && look.surface != Surface::Water {
            let hard = ((look.landed - n::LANDING_HEARD) / 14.0).min(1.0);
            let deep = if look.surface == Surface::Powder {
                1.5
            } else {
                1.0
            };
            for i in 0..self.count((5.0 + 22.0 * hard) * deep) {
                let around = f64::from(self.rng.unit()) * TAU;
                let (left, front) = (around.sin(), around.cos());
                let kind = match i % 4 {
                    _ if !snowy => Kind::Chip,
                    0 => Kind::Lump,
                    1 => Kind::Chip,
                    2 => Kind::Flake,
                    _ => Kind::Cloud,
                };
                let push = 0.08 + 0.14 * hard;
                let at = [left * 0.6, 0.1, front * 0.9];
                scene.puffs.push(look.puff(
                    kind,
                    at,
                    [left * push, 0.08 + 0.12 * hard, front * push],
                ));
            }
            let event = match look.craft {
                Vehicle::Reindeer => "minecraft:entity.horse.land",
                _ => "snowbound:ride.land",
            };
            if !(deer && self.leap < n::LEAP) {
                scene.cues.push(Cue {
                    event,
                    volume: 0.35 + 0.65 * hard,
                    pitch: 1.05 - 0.2 * hard,
                });
            }
        }
        if look.bumped > 0.0 {
            let hard = (look.bumped / 12.0).min(1.0);
            for i in 0..self.count(3.0 + 9.0 * hard) {
                let kind = if snowy && i % 2 == 0 {
                    Kind::Cloud
                } else {
                    Kind::Chip
                };
                let at = [self.spread(0.5), 0.3 + self.spread(0.2), BOW];
                scene.puffs.push(look.puff(
                    kind,
                    at,
                    [self.spread(0.1), 0.08, -0.05 - 0.05 * hard],
                ));
            }
            let sled = !look.craft.alive();
            let spills = sled && look.bumped >= n::TUMBLE_AT;
            let event = if spills {
                "snowbound:ride.tumble"
            } else {
                "minecraft:block.wood.fall"
            };
            scene.cues.push(Cue {
                event,
                volume: 0.4 + 0.6 * hard,
                pitch: 0.95 - 0.25 * hard,
            });
        }
        if look.jumped {
            let event = if deer {
                "snowbound:ride.leap"
            } else {
                "minecraft:entity.horse.jump"
            };
            let volume = if deer { 0.6 } else { 0.4 };
            scene.cues.push(Cue {
                event,
                volume,
                pitch: 1.0 + self.spread(0.1),
            });
            self.leap = 0.0;
            for _ in 0..5 {
                let at = [self.spread(0.4), 0.08, self.spread(0.7)];
                scene
                    .puffs
                    .push(look.puff(Kind::Chip, at, [self.spread(0.1), 0.1, -0.1]));
            }
        }
    }

    fn water(&mut self, look: &Look, scene: &mut Scene) {
        let wet = look.surface == Surface::Water && !look.airborne;
        let v = look.speed.abs();
        if wet && !self.wet {
            let hard = ((v + look.landed) / 14.0).clamp(0.15, 1.0);
            for _ in 0..self.count(30.0 * hard) {
                let at = [self.spread(0.7), 0.5, self.spread(1.0)];
                scene.puffs.push(look.puff(
                    Kind::Splash,
                    at,
                    [self.spread(0.2), 0.0, self.spread(0.2)],
                ));
            }
            scene.cues.push(Cue {
                event: "minecraft:entity.player.splash",
                volume: 0.8 * hard,
                pitch: 1.0,
            });
        }
        if wet && v > 0.3 {
            for _ in 0..self.count(v * 0.8) {
                let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                let at = [side * 0.5, 0.48, self.spread(0.8)];
                scene
                    .puffs
                    .push(look.puff(Kind::Splash, at, [side * 0.08, 0.0, 0.0]));
            }
            self.stroke += v / 20.0;
            if self.stroke > 1.8 {
                self.stroke = 0.0;
                let pitch = 0.9 + self.spread(0.15);
                scene.cues.push(Cue {
                    event: step_event(Surface::Water),
                    volume: 0.3,
                    pitch,
                });
            }
        }
        self.wet = wet;
    }

    fn wind(&mut self, look: &Look, scene: &mut Scene) {
        let from = if look.airborne {
            n::WIND_FROM - 3.0
        } else {
            n::WIND_FROM
        };
        let k = ((look.speed.abs() - from) / n::WIND_OVER).clamp(0.0, 1.0);
        scene.hums[Hum::Wind as usize] = Level {
            volume: 0.55 * k,
            pitch: 0.8 + 0.4 * k,
        };
    }
}

impl Look {
    /// A place given as left, up and front of the ride's turn into the world.
    pub fn place(&self, [left, up, front]: Vec3) -> Vec3 {
        let [x, y, z] = self.turn([left, up, front]);
        [self.at[0] + x, self.at[1] + y, self.at[2] + z]
    }

    fn turn(&self, [left, up, front]: Vec3) -> Vec3 {
        let (sin, cos) = self.heading.sin_cos();
        [front * sin + left * cos, up, front * cos - left * sin]
    }

    fn puff(&self, kind: Kind, at: Vec3, vel: Vec3) -> Puff {
        Puff {
            kind,
            at: self.place(at),
            vel: self.turn(vel),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(craft: Vehicle) -> Look {
        Look {
            craft,
            bells: false,
            surface: Surface::Packed,
            at: [10.0, 64.0, 10.0],
            heading: 0.0,
            speed: 0.0,
            steer: 0.0,
            airborne: false,
            brake: 0.0,
            pulls: false,
            landed: 0.0,
            bumped: 0.0,
            jumped: false,
        }
    }

    fn sled() -> Look {
        look(Vehicle::Sled)
    }

    /// Two seconds of the same: puffs a tick, and the last scene.
    fn seen(look: &Look) -> (f64, Scene) {
        let mut fx = Fx::new(5);
        let scenes: Vec<Scene> = (0..40).map(|_| fx.step(look)).collect();
        (
            scenes.iter().map(|s| s.puffs.len()).sum::<usize>() as f64 / 40.0,
            scenes[39].clone(),
        )
    }

    #[test]
    fn a_standing_sled_is_silent() {
        let (puffs, scene) = seen(&sled());
        assert_eq!(puffs, 0.0);
        assert!(scene.hums.iter().all(|h| h.volume == 0.0) && scene.cues.is_empty());
    }

    #[test]
    fn faster_deeper_and_sharper_throw_more_snow() {
        let at = |speed, surface, steer| {
            seen(&Look {
                speed,
                surface,
                steer,
                ..sled()
            })
            .0
        };
        let slow = at(4.0, Surface::Packed, 0.0);
        let fast = at(14.0, Surface::Packed, 0.0);
        assert!(slow > 0.2 && slow < fast);
        assert!(at(14.0, Surface::Powder, 0.0) > fast * 1.5);
        assert!(at(14.0, Surface::Packed, 1.0) > fast * 1.5);
        assert!(at(14.0, Surface::Ice, 0.0) < fast * 0.5);
        // four rides in one place still leave the game's particles room
        for vehicle in Vehicle::ALL {
            let all = Look {
                speed: 25.0,
                steer: 1.0,
                brake: 1.0,
                surface: Surface::Powder,
                ..look(vehicle)
            };
            assert!(seen(&all).0 < 25.0, "{vehicle:?}: {} a tick", seen(&all).0);
        }
    }

    #[test]
    fn snow_flies_out_of_the_turn_and_away_from_the_driver() {
        // turning left: the snow goes right, which is -X when facing +Z
        let mut fx = Fx::new(9);
        let turn = Look {
            speed: 12.0,
            steer: 1.0,
            ..sled()
        };
        let thrown: f64 = (0..60)
            .flat_map(|_| fx.step(&turn).puffs)
            .map(|p| p.vel[0])
            .sum();
        assert!(thrown < -1.0, "{thrown}");
        let puffs: Vec<Puff> = (0..60).flat_map(|_| fx.step(&turn).puffs).collect();
        assert!(
            puffs
                .iter()
                .all(|p| (p.at[1] - 64.0).abs() < 0.6 && (p.at[0] - 10.0).abs() < 1.2)
        );
    }

    #[test]
    fn in_the_air_only_the_wind_is_heard() {
        let (puffs, scene) = seen(&Look {
            speed: 16.0,
            airborne: true,
            ..sled()
        });
        assert_eq!(puffs, 0.0);
        let heard: Vec<Hum> = Hum::ALL
            .into_iter()
            .filter(|h| scene.hums[*h as usize].volume > 0.0)
            .collect();
        assert_eq!(heard, [Hum::Wind]);
    }

    #[test]
    fn a_hard_landing_is_louder_than_a_soft_one_and_a_bump_is_heard() {
        let cue = |landed, bumped| {
            Fx::new(3).step(&Look {
                landed,
                bumped,
                ..sled()
            })
        };
        assert!(cue(1.0, 0.0).cues.is_empty(), "a step down is no landing");
        let (soft, hard) = (cue(5.0, 0.0), cue(16.0, 0.0));
        assert!(soft.cues[0].volume < hard.cues[0].volume && soft.puffs.len() < hard.puffs.len());
        assert_eq!(cue(0.0, 6.0).cues.len(), 1);
    }

    #[test]
    fn animals_breathe_step_and_speak() {
        let mut fx = Fx::new(1);
        let deer = look(Vehicle::Reindeer);
        let scenes: Vec<Scene> = (0..1200).map(|_| fx.step(&deer)).collect();
        let breaths = scenes
            .iter()
            .flat_map(|s| &s.puffs)
            .filter(|p| p.kind == Kind::Breath)
            .count();
        assert!((20..80).contains(&breaths), "{breaths} in a minute");
        assert!((2..10).contains(&scenes.iter().map(|s| s.cues.len()).sum::<usize>()));

        let walks = (0..100)
            .map(|_| {
                fx.step(&Look {
                    speed: 3.0,
                    pulls: true,
                    ..deer
                })
            })
            .collect::<Vec<_>>();
        assert!(
            walks
                .iter()
                .flat_map(|s| &s.cues)
                .filter(|c| c.event.ends_with("hoof"))
                .count()
                > 10
        );
        let gallop = fx.step(&Look {
            speed: 11.0,
            pulls: true,
            ..deer
        });
        assert!(gallop.hums[Hum::Gallop as usize].volume > 0.6);

        // dogs bark when they set off
        let team = look(Vehicle::DogSled);
        let mut fx = Fx::new(2);
        fx.step(&team);
        let first = fx.step(&Look {
            pulls: true,
            ..team
        });
        assert!(first.cues.iter().any(|c| c.event.ends_with("bark")));
        let again = fx.step(&Look {
            pulls: true,
            ..team
        });
        assert!(again.cues.is_empty(), "once");
    }

    #[test]
    fn a_reindeer_lands_out_of_its_leap_only_once() {
        let deer = look(Vehicle::Reindeer);
        let mut fx = Fx::new(3);
        let leaps = |scene: &Scene| {
            scene
                .cues
                .iter()
                .filter(|c| c.event.ends_with("leap"))
                .count()
        };
        let lands = |scene: &Scene| {
            scene
                .cues
                .iter()
                .filter(|c| c.event.ends_with("land"))
                .count()
        };
        assert_eq!(
            leaps(&fx.step(&Look {
                jumped: true,
                ..deer
            })),
            1
        );
        assert_eq!(
            lands(&fx.step(&Look {
                landed: 6.0,
                ..deer
            })),
            0,
            "the leap has its landing"
        );
        assert_eq!((0..40).map(|_| lands(&fx.step(&deer))).sum::<usize>(), 0);
        assert_eq!(
            lands(&fx.step(&Look {
                landed: 6.0,
                ..deer
            })),
            1
        );
    }

    #[test]
    fn a_sled_skids_now_and_then_and_spills_over_in_a_crash() {
        let heard = |look: &Look, end: &str| {
            let mut fx = Fx::new(6);
            (0..200)
                .flat_map(|_| fx.step(look).cues)
                .filter(|c| c.event.ends_with(end))
                .count()
        };
        let sharp = heard(
            &Look {
                speed: 12.0,
                steer: 1.0,
                ..sled()
            },
            "skid",
        );
        assert!((3..=4).contains(&sharp), "{sharp} in ten seconds");
        assert_eq!(
            heard(
                &Look {
                    speed: 12.0,
                    steer: 0.4,
                    ..sled()
                },
                "skid"
            ),
            0
        );
        assert_eq!(
            heard(
                &Look {
                    bumped: 5.0,
                    ..sled()
                },
                "tumble"
            ),
            0
        );
        assert!(
            heard(
                &Look {
                    bumped: 12.0,
                    ..sled()
                },
                "tumble"
            ) > 0
        );
    }

    #[test]
    fn water_splashes_once_on_the_way_in() {
        let mut fx = Fx::new(4);
        fx.step(&Look {
            speed: 8.0,
            ..sled()
        });
        let swim = Look {
            speed: 6.0,
            surface: Surface::Water,
            ..sled()
        };
        assert!(
            fx.step(&swim)
                .cues
                .iter()
                .any(|c| c.event.ends_with("splash"))
        );
        assert!(
            fx.step(&swim)
                .cues
                .iter()
                .all(|c| !c.event.ends_with("splash"))
        );
        assert_eq!(fx.step(&swim).hums[Hum::Runners as usize].volume, 0.0);
    }

    #[test]
    fn hums_stand_in_their_own_places() {
        for (i, hum) in Hum::ALL.into_iter().enumerate() {
            assert_eq!(hum as usize, i);
        }
    }
}
