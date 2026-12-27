//! Client-side flight trades height for speed. Pulling up spends that speed.

use crate::TICK;
use crate::maths::{Vec3, finite, settle, wrap};
use crate::tuning::glider::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GliderInput {
    /// Where the player looks: heading and pitch in radians, down is positive.
    pub look: [f64; 2],
    /// Pulls the wing up to slow down.
    pub flare: bool,
    /// Speed of rising air, blocks per second: geysers, warm shafts.
    pub updraft: f64,
    /// The wind's own speed towards +X and +Z, blocks per second.
    pub wind: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GliderEvent {
    /// Both feet on the ground. `sink` is the speed downwards; not `soft` means it hurts.
    Landed { sink: f64, soft: bool },
    /// Flew into something.
    Bumped { speed: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Glider {
    /// Speed through the air.
    pub speed: f64,
    pub heading: f64,
    /// Down is positive.
    pub pitch: f64,
    /// Leaning into the turn, from -1 (right) to 1 (left), for the model and the camera.
    pub bank: f64,
    /// Blocks per second, with wind and updraft.
    pub vel: Vec3,
}

impl Glider {
    /// Opens in the air. `vel` is the player's speed in blocks per second, `room` the free height under the feet.
    /// `None` when there is too little room.
    pub fn open(vel: Vec3, look_heading: f64, room: f64, in_water: bool) -> Option<Self> {
        if in_water || room < OPEN_ROOM || !finite(vel) || !look_heading.is_finite() {
            return None;
        }
        let ahead = vel[0] * look_heading.sin() + vel[2] * look_heading.cos();
        // a long fall gives a fast start, but only a part of it
        let speed = (ahead.max(0.0).hypot(vel[1].min(0.0) * 0.5)).clamp(FIRST_SPEED, 20.0);
        Some(Self {
            speed,
            heading: wrap(look_heading),
            pitch: TRIM,
            bank: 0.0,
            vel,
        })
    }

    /// One game tick: how far to move the player instead of the game's own falling. Then call [`Self::settle`].
    pub fn step(&mut self, input: &GliderInput) -> Vec3 {
        if finite([input.look[0], input.look[1], 0.0]) {
            let turn = wrap(input.look[0] - self.heading);
            let most = TURN * (TURN_SPEED / self.speed.max(TURN_SPEED)) * TICK;
            let turned = turn.clamp(-most, most);
            self.heading = wrap(self.heading + turned);
            self.bank += (turned / most - self.bank) * settle(TICK, 0.25);
            let pitch = (input.look[1] + TRIM).clamp(-MAX_CLIMB, MAX_DIVE);
            self.pitch += (pitch - self.pitch) * settle(TICK, 1.0 / PITCH_RESPONSE);
        }
        let drag = DRAG + if input.flare { FLARE_DRAG } else { 0.0 };
        // the speed before and after, averaged, so that a tick gives exactly as much height as it takes speed
        let before = self.speed;
        self.speed =
            (before + (GRAVITY * self.pitch.sin() - drag * before * before) * TICK).max(0.0);
        let speed = (before + self.speed) / 2.0;

        let stall = (1.0 - speed / STALL_SPEED).max(0.0);
        let sink = SINK + STALL_SINK * stall * stall;
        let forward = speed * self.pitch.cos();
        self.vel = [
            forward * self.heading.sin() + input.wind[0],
            -speed * self.pitch.sin() - sink + input.updraft.clamp(0.0, MAX_UPDRAFT),
            forward * self.heading.cos() + input.wind[1],
        ];
        if !finite(self.vel) {
            self.vel = [0.0, -SINK, 0.0];
        }
        self.vel.map(|v| v * TICK)
    }

    /// Takes what the game allowed of the last step. After [`GliderEvent::Landed`] the glider folds.
    pub fn settle(&mut self, wanted: Vec3, moved: Vec3, on_ground: bool) -> Option<GliderEvent> {
        if on_ground {
            let sink = (-self.vel[1]).max(0.0);
            return Some(GliderEvent::Landed {
                sink,
                soft: sink <= SOFT_SINK,
            });
        }
        let lost = [wanted[0] - moved[0], wanted[2] - moved[2]];
        if lost[0].hypot(lost[1]) < 1e-3 {
            return None;
        }
        // only the speed along the wall is left
        let into = lost[0].hypot(lost[1]) / TICK;
        self.speed = (self.speed * self.speed - into * into).max(0.0).sqrt();
        (into > BUMP_SPEED).then_some(GliderEvent::Bumped { speed: into })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly(glider: &mut Glider, input: &GliderInput, seconds: f64) -> Vec3 {
        let mut way = [0.0; 3];
        for _ in 0..(seconds / TICK).round() as u32 {
            let step = glider.step(input);
            way = [way[0] + step[0], way[1] + step[1], way[2] + step[2]];
        }
        way
    }

    fn open() -> Glider {
        Glider::open([0.0, -4.0, 5.0], 0.0, 50.0, false).unwrap()
    }

    #[test]
    fn looking_ahead_glides_far_and_calmly() {
        let mut glider = open();
        fly(&mut glider, &GliderInput::default(), 10.0);
        let way = fly(&mut glider, &GliderInput::default(), 20.0);
        let ratio = way[2] / -way[1];
        assert!(
            (3.0..6.0).contains(&ratio),
            "glides {ratio} blocks for one down"
        );
        assert!((8.0..12.0).contains(&glider.speed), "{}", glider.speed);
    }

    #[test]
    fn height_never_comes_for_free() {
        let mut phase = 0.0_f64;
        for _ in 0..50 {
            let mut glider = open();
            let mut energy = glider.speed * glider.speed / 2.0;
            let mut look = [0.0, 0.0];
            for tick in 0..600 {
                if tick % 20 == 0 {
                    phase += 1.731;
                    look = [3. * phase.sin(), 1.5 * phase.cos()];
                }
                let step = glider.step(&GliderInput {
                    look,
                    ..GliderInput::default()
                });
                let change = GRAVITY * step[1] + glider.speed * glider.speed / 2.0 - energy;
                energy = glider.speed * glider.speed / 2.0;
                assert!(
                    change < 0.0,
                    "gained {change} at speed {} pitch {}",
                    glider.speed,
                    glider.pitch
                );
            }
        }
    }

    #[test]
    fn a_dive_gives_speed_and_a_climb_ends_in_a_stall() {
        let mut glider = open();
        fly(
            &mut glider,
            &GliderInput {
                look: [0.0, 1.2],
                ..GliderInput::default()
            },
            6.0,
        );
        assert!((20.0..27.0).contains(&glider.speed), "{}", glider.speed);
        let up = GliderInput {
            look: [0.0, -1.0],
            ..GliderInput::default()
        };
        let (mut y, mut highest) = (0.0, 0.0_f64);
        for _ in 0..110 {
            y += glider.step(&up)[1];
            highest = highest.max(y);
        }
        // the dive took over 60 blocks, less than a tenth of them comes back
        assert!((3.0..12.0).contains(&highest), "{highest}");
        assert!(
            glider.speed < STALL_SPEED && glider.vel[1] < -4.0,
            "{glider:?}"
        );
    }

    #[test]
    fn rising_air_lifts_and_a_flare_slows_down() {
        let mut glider = open();
        fly(&mut glider, &GliderInput::default(), 5.0);
        assert!(
            fly(
                &mut glider,
                &GliderInput {
                    updraft: 6.0,
                    ..GliderInput::default()
                },
                3.0
            )[1] > 5.0
        );
        let before = glider.speed;
        fly(
            &mut glider,
            &GliderInput {
                flare: true,
                ..GliderInput::default()
            },
            1.5,
        );
        assert!(glider.speed < before * 0.7);
    }

    #[test]
    fn it_turns_where_the_player_looks_the_short_way() {
        let mut glider = open();
        glider.heading = 3.0;
        let look = GliderInput {
            look: [-3.0, 0.0],
            ..GliderInput::default()
        };
        fly(&mut glider, &look, 0.1);
        assert!(glider.bank > 0.0);
        fly(&mut glider, &look, 1.0);
        assert!(wrap(glider.heading + 3.0).abs() < 1e-6);
    }

    #[test]
    fn it_opens_only_in_the_air_and_lands() {
        assert_eq!(Glider::open([0.0; 3], 0.0, 1.0, false), None);
        assert_eq!(Glider::open([0.0; 3], 0.0, 9.0, true), None);
        let mut glider = open();
        fly(&mut glider, &GliderInput::default(), 5.0);
        let way = glider.step(&GliderInput::default());
        assert!(matches!(
            glider.settle(way, way, true),
            Some(GliderEvent::Landed { soft: true, .. })
        ));
        fly(
            &mut glider,
            &GliderInput {
                look: [0.0, 1.2],
                ..GliderInput::default()
            },
            5.0,
        );
        assert!(matches!(
            glider.settle(way, way, true),
            Some(GliderEvent::Landed { soft: false, .. })
        ));
        let mut glider = open();
        fly(&mut glider, &GliderInput::default(), 10.0);
        let way = glider.step(&GliderInput::default());
        assert_eq!(glider.settle(way, way, false), None);
        assert!(matches!(
            glider.settle(way, [0.0, way[1], 0.0], false),
            Some(GliderEvent::Bumped { .. })
        ));
        assert!(glider.speed < 2.0, "{}", glider.speed);
    }
}
