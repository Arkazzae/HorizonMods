//! Ore falls in two stages. A heavy piece comes loose from an exposed
//! face, then fractures into smaller pieces on the first downward impact.
use super::*;
use physics::Chip;

const LIMIT: usize = 64;
const BOULDERS: usize = 16;
const SPLIT_SPEED: f64 = 1.0;
struct Rock {
    display: Display,
    state: BlockState,
    body: Chip,
    phase: Phase,
}

enum Phase {
    Falling,
    Landed(f64),
    Fragment,
}

#[derive(Default)]
pub(crate) struct Rubble {
    rocks: Vec<Rock>,
    // Throttle groups of impacts in the same part of a vein.
    last_thud: Option<(DVec3, i64)>,
}

fn exposed_face(towards_eye: DVec3, mut open: impl FnMut(DVec3) -> bool) -> Option<DVec3> {
    let mut faces = [
        DVec3::X,
        DVec3::NEG_X,
        DVec3::Y,
        DVec3::NEG_Y,
        DVec3::Z,
        DVec3::NEG_Z,
    ];
    faces.sort_by(|a, b| b.dot(towards_eye).total_cmp(&a.dot(towards_eye)));
    faces.into_iter().find(|&n| open(n))
}

// A block-local seed keeps the visuals independent of vanilla loot rolls.
fn random(at: DVec3, time: i64) -> impl FnMut() -> f64 {
    let [x, y, z] = at.floor().as_i64vec3().to_array();
    let mut rng = LegacyRandom::new((x * 734287) ^ (z * 9127) ^ (y * 431) ^ time);
    move || f64::from(rng.next_float())
}

fn dislodge(at: DVec3, face: DVec3, mut roll: impl FnMut() -> f64) -> Chip {
    let diameter = 0.53 + 0.18 * roll();
    let size = DVec3::new(1., 0.73 + roll() * 0.25, 0.82 + roll() * 0.16) * diameter;
    // A block pulled out of the floor needs enough lift to clear the rim.
    let speed = if face.y > 0. {
        6.4
    } else {
        2.7 + 1.65 * roll()
    };
    let lateral = DVec3::new(roll() - 0.5, 0., roll() - 0.5).reject_from_normalized(face) * 3.6;
    let spin = DVec3::new(roll() - 0.5, roll() - 0.5, roll() - 0.5) * 8.;
    Chip {
        at: at + face * 0.34,
        rotation: DQuat::IDENTITY,
        velocity: face * speed + lateral + DVec3::Y * (0.45 + roll() * 0.95),
        spin,
        size,
        life: 48,
    }
}

fn shatter(parent: &Chip, impact: f64, mut roll: impl FnMut() -> f64) -> [Chip; 3] {
    let phase = std::f64::consts::TAU * roll();
    let strength = impact.clamp(3., 10.) * 0.32;
    std::array::from_fn(|i| {
        let angle = phase + i as f64 * std::f64::consts::TAU / 3. + roll() * 0.4;
        let outward = DVec3::new(angle.cos(), 0., angle.sin());
        let size = parent.size * (0.54 - (i as f64) * 0.10);
        Chip {
            at: parent.at + outward * 0.075,
            rotation: parent.rotation,
            velocity: parent.velocity.with_y(0.) * 0.44
                + outward * (1.1 + strength * roll())
                + DVec3::Y * (0.75 + strength * 0.55 * roll()),
            spin: outward.cross(DVec3::Y) * (5. + roll() * 9.),
            size,
            life: 19 + (roll() * 8.) as u8,
        }
    })
}

impl Rubble {
    fn spawn(&mut self, h: &mut dyn ServerHost, state: BlockState, body: Chip, phase: Phase) {
        if self.rocks.len() < LIMIT
            && let Some(display) = Display::spawn(h, state, body.at, body.size, 0.)
        {
            self.rocks.push(Rock {
                display,
                state,
                body,
                phase,
            });
        }
    }

    pub fn release(&mut self, h: &mut dyn ServerHost, cut: &Cut, state: BlockState, pos: Pos) {
        if self.rocks.len() >= LIMIT
            || self
                .rocks
                .iter()
                .filter(|r| !matches!(r.phase, Phase::Fragment))
                .count()
                >= BOULDERS
        {
            return;
        }
        let at = center(pos);
        let level = cut.level;
        let face = exposed_face(cut.eye - at, |n| {
            let neighbor = (at + n).floor().as_ivec3().to_array();
            level
                .block_state(h, neighbor)
                .is_some_and(|s| h.block_states().is_air(s) == Some(true))
        });
        // Diagonally connected ore can be completely encased in rock.
        let Some(face) = face else { return };
        let time = level.game_time(h).unwrap_or_default();
        if pos == cut.origin {
            level.play_sound(
                h,
                "minecraft:block.deepslate.break",
                at.into(),
                SoundSource::Blocks,
                1.,
                0.62,
            );
        }
        self.spawn(
            h,
            state,
            dislodge(at, face, random(at, time)),
            Phase::Falling,
        );
    }

    fn strike(
        &mut self,
        h: &mut dyn ServerHost,
        level: LevelRef,
        state: BlockState,
        at: DVec3,
        time: i64,
    ) {
        dust(h, level, state, at, 9);
        if self
            .last_thud
            .is_some_and(|(p, t)| time - t < 2 && at.distance_squared(p) < 36.)
        {
            return;
        }
        self.last_thud = Some((at, time));
        level.play_sound(
            h,
            "minecraft:block.deepslate.fall",
            at.into(),
            SoundSource::Blocks,
            1.2,
            0.58,
        );
        level.play_sound(
            h,
            "minecraft:block.tuff.break",
            at.into(),
            SoundSource::Blocks,
            0.78,
            0.87,
        );
    }

    pub fn tick(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        if self.rocks.is_empty() {
            return;
        }
        let mut terrain = Terrain::default();
        let mut impacts = Vec::new();
        self.rocks.retain_mut(|rock| {
            let body = &mut rock.body;
            if let Phase::Landed(speed) = rock.phase {
                impacts.push((
                    rock.state,
                    shatter(body, speed, random(body.at, i64::from(body.life))),
                    body.at,
                ));
                rock.display.remove(h);
                return false;
            }
            let speed = body.step(|at, shape| terrain.hits(h, level, at, shape));
            if matches!(rock.phase, Phase::Falling) && speed > SPLIT_SPEED {
                // Give clients one tick to reach the floor before replacing
                // the interpolating boulder with fragments at the contact.
                rock.phase = Phase::Landed(speed);
            }
            if body.life > 0 {
                let size = body.size * (f64::from(body.life) / 5.).min(1.);
                // During the fade the lower edge should stay on the ground.
                let at = body.at - DVec3::Y * (body.size.x - size.x) * 0.5;
                if rock.display.pose(h, at, None) && rock.display.model(h, body.rotation, size, -1)
                {
                    return true;
                }
            }
            rock.display.remove(h);
            false
        });
        // New fragments begin their flight next tick, never on the contact tick.
        for (state, pieces, at) in impacts {
            let time = level.game_time(h).unwrap_or_default();
            self.strike(h, level, state, at, time);
            for piece in pieces {
                self.spawn(h, state, piece, Phase::Fragment);
            }
        }
    }

    pub fn clear(&mut self, h: &mut dyn ServerHost) {
        for rock in self.rocks.drain(..) {
            rock.display.remove(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_a_real_open_face_even_for_a_diagonal_chain() {
        let eye = DVec3::new(-1., 0.5, 4.);
        assert_eq!(exposed_face(eye, |_| true), Some(DVec3::Z));
        assert_eq!(exposed_face(eye, |n| n.z == 0.), Some(DVec3::NEG_X));
        assert!(exposed_face(eye, |_| false).is_none());
    }

    #[test]
    fn wall_chunk_drops_then_splits_and_scatters_on_the_floor() {
        let at = DVec3::new(0.5, 2.5, 0.5);
        let mut body = dislodge(at, DVec3::Z, random(at, 95));
        let mut speed = 0.;
        let radius = body.size.max_element() * 0.5;
        while body.life > 0 && speed < SPLIT_SPEED {
            speed = body.step(|p, _| p.y < radius);
        }
        assert!(speed > 8. && body.life > 30 && body.at.z > 1.5);
        let pieces = shatter(&body, speed, random(body.at, 72));
        for (i, mut part) in pieces.into_iter().enumerate() {
            assert!(part.size.x < radius * 1.2);
            let floor = part.size.max_element() * 0.5;
            for _ in 0..7 {
                part.step(|p, _| p.y < floor);
                assert!(part.at.y >= floor);
            }
            assert!(
                part.at.distance(body.at) > 0.13,
                "fragment {i} stayed still"
            );
        }
    }
}
