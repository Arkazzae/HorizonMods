//! A single display per hunt. Navigation still follows the ground between
//! the legs. Lower the mouth before allowing a bite.
use super::{Point, mind::Mind, walk::Walk};
use crate::mob_models;
use mod_api::{EntityRef, LevelRef, ServerHost};

#[derive(Default)]
pub(super) enum Stance {
    #[default]
    Ground,
    Steps(i64),
    Spread(i64),
    Braced(i64),
    Lower {
        until: i64,
    },
    Spent,
}

#[derive(Debug, PartialEq)]
enum Motion {
    Normal,
    Unfold,
    Plant,
    Hold,
    Stride,
    Brace,
    Tuck,
    Fold,
}

fn room(host: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> bool {
    l.has_collisions(
        host,
        [x - 2.65, y + 1.01, z - 2.65, x + 2.65, y + 5.25, z + 2.65],
    ) == Some(false)
        && [-2., 2.].into_iter().all(|dx| {
            [-1.8, 1.8].into_iter().all(|dz| {
                l.has_collisions(
                    host,
                    [
                        x + dx - 0.18,
                        y - 0.58,
                        z + dz - 0.18,
                        x + dx + 0.18,
                        y + 0.02,
                        z + dz + 0.18,
                    ],
                ) == Some(true)
            })
        })
}

impl Stance {
    fn motion(&mut self, now: i64, chasing: bool, d: f64, clear: impl Fn() -> bool) -> Motion {
        use Motion::*;
        match *self {
            Self::Ground if chasing => {
                *self = Self::Steps(now);
                Normal
            }
            Self::Steps(start)
                if chasing
                    && now - start >= 16
                    && d > 3.7
                    && (now - start - 16) % 8 == 0
                    && clear() =>
            {
                *self = Self::Spread(now);
                Unfold
            }
            Self::Spread(start) => {
                let t = now - start;
                if t == 22 {
                    return Plant;
                }
                if t < mob_models::LIFT_TICKS {
                    return Hold;
                }
                if chasing && d < 2.8 {
                    *self = Self::Braced(now);
                    Brace
                } else if !chasing || t > 180 || (t % 4 == 0 && !clear()) {
                    *self = Self::Lower {
                        until: now + mob_models::LOWER_TICKS,
                    };
                    Fold
                } else {
                    Stride
                }
            }
            Self::Braced(start) if now - start < mob_models::BRACE_TICKS => Hold,
            Self::Braced(_) if !chasing || d > 3.7 => {
                *self = Self::Lower {
                    until: now + mob_models::BRACE_TICKS,
                };
                Tuck
            }
            Self::Lower { until } if now < until => Hold,
            Self::Lower { .. } => {
                *self = Self::Spent;
                Normal
            }
            _ => Normal,
        }
    }

    pub fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        e: EntityRef,
        l: LevelRef,
        now: i64,
        at: Point,
        mind: &mut Mind,
        walk: &mut Walk,
        visible: bool,
    ) -> bool {
        let chasing = visible && mind.phase == super::Phase::Chase;
        let motion = self.motion(now, chasing, super::distance(at, mind.last), || {
            room(host, l, at)
        });
        use Motion::*;
        match motion {
            Normal => return false,
            Stride => {
                if let Self::Spread(start) = *self {
                    let step = now - start - mob_models::LIFT_TICKS;
                    let vel = e.velocity(host).unwrap_or_default();
                    if step % 14 == 0 && vel[0].hypot(vel[2]) > 0.01 {
                        e.play_sound(
                            host,
                            "minecraft:block.pointed_dripstone.step",
                            0.9,
                            if step % 28 == 0 { 0.64 } else { 0.8 },
                        );
                    }
                }
                walk.step(host, e, mind, at, mind.last, now);
            }
            Hold => {}
            Unfold | Plant | Brace | Tuck | Fold => {
                walk.pause(host, e, at);
                let (clip, sound, pitch) = match motion {
                    Unfold => ("sack_lift", "minecraft:block.mangrove_roots.break", 0.58),
                    Brace => ("sack_brace", "minecraft:block.deepslate.hit", 0.53),
                    Tuck => ("sack_tuck", "minecraft:block.sculk.break", 0.63),
                    Fold => ("sack_lower", "minecraft:block.sculk.break", 0.63),
                    _ => ("", "minecraft:block.deepslate.hit", 0.56),
                };
                if !clip.is_empty() {
                    let _ = mob_models::play(host, e, clip);
                }
                e.play_sound(host, sound, 1.2, pitch);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_lift_per_hunt_with_time_to_plant_and_land() {
        use Motion::*;
        let mut s = Stance::Ground;
        for i in 0..24 {
            assert_eq!(s.motion(i, true, 6., || false), Normal);
        }
        assert_eq!(s.motion(24, true, 5., || true), Unfold);
        assert_eq!(s.motion(46, true, 5., || true), Plant);
        assert_eq!(s.motion(47, true, 5., || true), Hold);
        assert_eq!(s.motion(68, true, 4., || true), Stride);
        assert_eq!(s.motion(69, true, 2., || true), Brace);
        assert_eq!(s.motion(70, true, 2., || true), Hold);
        assert_eq!(s.motion(89, true, 2., || true), Normal);
        assert!(matches!(s, Stance::Braced(_)));
        assert_eq!(s.motion(90, true, 5., || true), Tuck);
        assert_eq!(s.motion(91, true, 5., || true), Hold);
        for i in 100..300 {
            assert_eq!(s.motion(i, true, 8., || true), Normal);
        }
    }
}
