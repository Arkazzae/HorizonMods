//! Positions in blocks, angular speed in radians per second, 20 ticks per second.
use super::*;
use glam::{DMat3, DQuat};

const DT: f64 = 0.05;
const GRAVITY: f64 = 26.0;

#[derive(Clone, Copy)]
struct Bounds {
    center: DVec3,
    half: DVec3,
}

// The trunk rotates in one vertical plane. The world axes and the rotated
// axes therefore include all separating axes (the third axis is shared).
pub(super) struct Shape {
    axes: DMat3,
    half: DVec3,
    extent: DVec3,
}

impl Shape {
    pub fn new(rotation: DQuat, radius: f64) -> Self {
        let axes = DMat3::from_quat(rotation);
        let half = DVec3::splat(radius);
        Self {
            axes,
            half,
            extent: axes.abs() * half,
        }
    }

    fn overlaps(&self, at: DVec3, obstacle: Bounds) -> bool {
        let d = obstacle.center - at;
        d.abs().cmplt(self.extent + obstacle.half).all()
            && (self.axes.transpose() * d)
                .abs()
                .cmplt(self.half + self.axes.transpose().abs() * obstacle.half)
                .all()
    }
}

// Only accepted substeps can hit a body. The tree may cross a small mob
// entirely between ticks, or stop against a wall before reaching one.
#[derive(Default)]
pub(super) struct Sweep {
    slices: Vec<(Shape, Vec<Strike>)>,
}

#[derive(Clone, Copy)]
pub(super) struct Strike {
    pub at: DVec3,
    pub speed: f64,
}

impl Sweep {
    pub fn sample(
        &mut self,
        pivot: DVec3,
        rotation: DQuat,
        omega: DVec3,
        arms: impl Iterator<Item = DVec3>,
        mut blocked: impl FnMut(DVec3, &Shape) -> bool,
    ) -> Option<DVec3> {
        let shape = Shape::new(rotation, 0.499);
        let mut falling = Vec::new();
        for arm in arms {
            let offset = rotation * arm;
            let at = pivot + offset;
            if blocked(at, &shape) {
                return Some(at);
            }
            // The component of the log's velocity pressing towards the ground.
            let speed = -omega.cross(offset).y;
            if speed >= 2. {
                falling.push(Strike { at, speed });
            }
        }
        if !falling.is_empty() {
            self.slices.push((shape, falling));
        }
        None
    }

    // One entity query per moving tree, independent of substep and log counts.
    pub fn bounds(&self) -> Option<[[f64; 3]; 2]> {
        let mut min = DVec3::INFINITY;
        let mut max = DVec3::NEG_INFINITY;
        for (shape, logs) in &self.slices {
            for log in logs {
                min = min.min(log.at - shape.extent);
                max = max.max(log.at + shape.extent);
            }
        }
        (!self.slices.is_empty()).then_some([min.into(), max.into()])
    }

    pub fn strike(&self, [lo, hi]: [[f64; 3]; 2]) -> Option<Strike> {
        let (lo, hi) = (DVec3::from(lo), DVec3::from(hi));
        let target = Bounds {
            center: (hi + lo) * 0.5,
            half: (hi - lo) * 0.5,
        };
        self.slices
            .iter()
            .flat_map(|(shape, logs)| {
                logs.iter()
                    .filter(move |log| shape.overlaps(log.at, target))
            })
            .max_by(|a, b| a.speed.total_cmp(&b.speed))
            .copied()
    }
}

// Reuse the sampled terrain across substeps, never across ticks. An unloaded
// block stops a body without requesting a chunk ticket.
#[derive(Default)]
pub(super) struct Terrain {
    blocks: HashMap<Pos, Vec<Bounds>>,
    through_canopy: bool,
}

impl Terrain {
    pub fn for_timber() -> Self {
        Self {
            through_canopy: true,
            ..Self::default()
        }
    }

    pub fn hits(&mut self, h: &dyn Host, level: LevelRef, at: DVec3, shape: &Shape) -> bool {
        let lo = (at - shape.extent).floor().as_ivec3();
        let hi = (at + shape.extent).floor().as_ivec3();
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    let pos = [x, y, z];
                    let boxes = self.blocks.entry(pos).or_insert_with(|| {
                        let Some(state) = level.block_state(h, pos) else {
                            return vec![Bounds {
                                center: center(pos),
                                half: DVec3::splat(0.5),
                            }];
                        };
                        let meta = h.block_states();
                        // A neighbouring canopy can brush past the trunk. Keep
                        // solid collisions for its logs and player-placed hedges.
                        if meta.is_air(state) == Some(true)
                            || self.through_canopy
                                && meta
                                    .name(state.block())
                                    .is_ok_and(|s| s.ends_with("_leaves"))
                                && state.property(&meta, "persistent") == Ok(Some("false"))
                        {
                            return vec![];
                        }
                        level
                            .block_shape(h, state, pos, BlockShapeKind::Collision)
                            .unwrap_or_default()
                            .into_iter()
                            .map(|[a, b, c, x, y, z]| {
                                let min = DVec3::new(a, b, c);
                                let max = DVec3::new(x, y, z);
                                Bounds {
                                    center: DVec3::from_array(pos.map(f64::from))
                                        + (min + max) * 0.5,
                                    half: (max - min) * 0.5,
                                }
                            })
                            .collect()
                    });
                    if boxes.iter().any(|&b| shape.overlaps(at, b)) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub(super) struct Timber {
    pub pivot: DVec3,
    axis: DVec3,
    arm: DVec3,
    inertia: f64,
    radius: f64,
    angle: f64,
    speed: f64,
    impacts: u8,
    rest: u8,
    age: u8,
}

impl Timber {
    pub fn new(origin: Pos, eye: DVec3, logs: &[Pos]) -> Self {
        let away = center(origin) - eye;
        let forward = if away.x.abs() > away.z.abs() {
            DVec3::X * away.x.signum()
        } else {
            DVec3::Z * away.z.signum()
        };
        let axis = DVec3::Y.cross(forward);
        // The hinge rests on the stump, at the leading edge of the cut.
        let mut pivot = center(origin).with_y(f64::from(origin[1]));
        let reach = logs
            .iter()
            .filter(|p| p[1] == origin[1])
            .map(|&p| (center(p) - pivot).dot(forward) + 0.5)
            .fold(0., f64::max);
        pivot += forward * reach;
        let mut arm = DVec3::ZERO;
        let mut inertia = 0.;
        let mut radius: f64 = 0.;
        for &p in logs {
            let r = (center(p) - pivot).reject_from_normalized(axis);
            arm += r;
            // Parallel axis theorem for unit mass cubes.
            inertia += r.length_squared() + 1. / 6.;
            radius = radius.max(r.length() + 1.);
        }
        arm /= logs.len() as f64;
        inertia /= logs.len() as f64;
        // The cutting impulse lifts the centre of mass over the hinge.
        let rise = if arm.dot(forward) < 0. {
            arm.length() - arm.y
        } else {
            0.
        };
        let speed = (2. * GRAVITY * rise / inertia + 1.6 / radius).sqrt();
        Self {
            pivot,
            axis,
            arm,
            inertia,
            radius,
            angle: 0.,
            speed,
            impacts: 0,
            rest: 0,
            age: 0,
        }
    }

    pub fn rotation(&self) -> DQuat {
        DQuat::from_axis_angle(self.axis, self.angle)
    }

    // Display entities apply negative yaw about Y before pitch about X.
    // Aim their X axis along the hinge, then undo that yaw on the model.
    pub fn display_angles(&self) -> [f32; 2] {
        let yaw = self.axis.z.atan2(self.axis.x);
        [yaw.to_degrees() as f32, self.angle.to_degrees() as f32]
    }

    pub fn settled_ticks(&self) -> u8 {
        self.rest
    }

    pub fn done(&self) -> bool {
        self.rest >= 10 || self.age >= 90
    }

    pub fn step(
        &mut self,
        mut contact: impl FnMut(DQuat, DVec3) -> Option<DVec3>,
    ) -> Option<DVec3> {
        self.age += 1;
        if self.rest > 0 {
            self.rest += 1;
            return None;
        }
        // Subdivide by the outermost branch's travel, even on a giant tree.
        let steps = ((self.speed.abs() * DT * self.radius / 0.12).ceil() as usize).max(2);
        let dt = DT / steps as f64;
        for _ in 0..steps {
            let r = self.rotation() * self.arm;
            self.speed += r.cross(-DVec3::Y * GRAVITY).dot(self.axis) / self.inertia * dt;
            let previous = self.angle;
            self.angle = (self.angle + self.speed * dt).max(0.);
            // Over a drop the hinge can swing down to vertical. Do not let it
            // wrap around the stump and rise on the other side of the ledge.
            if self.angle >= std::f64::consts::PI {
                self.angle = std::f64::consts::PI;
                self.rest = 1;
                return None;
            }
            let hit = contact(self.rotation(), self.axis * self.speed);
            if hit.is_some() {
                self.angle = previous;
                self.impacts += 1;
                if self.impacts >= 2 || self.angle < 0.12 {
                    self.rest = 1;
                } else {
                    self.speed *= -0.13;
                }
                return hit;
            }
        }
        None
    }
}

pub(super) struct Chip {
    pub at: DVec3,
    pub rotation: DQuat,
    pub size: DVec3,
    pub velocity: DVec3,
    pub spin: DVec3,
    pub life: u8,
}

impl Chip {
    /// Return the downward speed at first contact with a floor this tick.
    /// A glancing hit on a wall or a ceiling must not shatter a falling rock.
    pub fn step(&mut self, mut blocked: impl FnMut(DVec3, &Shape) -> bool) -> f64 {
        self.life = self.life.saturating_sub(1);
        let mut impact = 0.0_f64;
        let shape = Shape::new(DQuat::IDENTITY, self.size.max_element() * 0.5);
        let steps = (self.velocity.length() * DT / 0.06).ceil().max(2.) as usize;
        let dt = DT / steps as f64;
        for _ in 0..steps {
            self.velocity.y -= GRAVITY * dt;
            for axis in [0, 2, 1] {
                let mut next = self.at;
                next[axis] += self.velocity[axis] * dt;
                if !blocked(next, &shape) {
                    self.at = next;
                    continue;
                }
                if axis == 1 && self.velocity.y < 0. {
                    impact = impact.max(-self.velocity.y);
                    self.velocity *= 0.74;
                    self.spin *= 0.65;
                }
                self.velocity[axis] *= -0.38;
                if axis == 1 && self.velocity.length() < 0.45 {
                    self.life = self.life.min(10);
                    self.velocity = DVec3::ZERO;
                    self.spin = DVec3::ZERO;
                    return impact;
                }
            }
        }
        self.rotation = (DQuat::from_scaled_axis(self.spin * DT) * self.rotation).normalize();
        impact
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_descending_wood_hits_and_the_faster_log_wins() {
        let target = [[3., 0., 0.1], [5., 1.8, 0.9]];
        let mut sweep = Sweep::default();
        let arms = [DVec3::new(3.5, 1., 0.5), DVec3::new(4.5, 1., 0.5)];
        for speed in [3., 0., -0.1] {
            sweep.sample(
                DVec3::ZERO,
                DQuat::IDENTITY,
                DVec3::Z * speed,
                arms.into_iter(),
                |_, _| false,
            );
            assert!(sweep.bounds().is_none());
            assert!(sweep.strike(target).is_none());
        }
        sweep.sample(
            DVec3::ZERO,
            DQuat::IDENTITY,
            DVec3::NEG_Z * 3.,
            arms.into_iter(),
            |_, _| false,
        );
        assert_eq!(sweep.strike(target).unwrap().speed, 13.5);
        assert!(sweep.strike([[3., 0., 1.01], [5., 1.8, 1.6]]).is_none());
    }

    #[test]
    fn blocked_pose_cannot_crush_even_if_another_log_was_checked_first() {
        let mut sweep = Sweep::default();
        let arms = [DVec3::new(3.5, 1., 0.5), DVec3::new(4.5, 1., 0.5)];
        let contact = sweep.sample(
            DVec3::ZERO,
            DQuat::IDENTITY,
            DVec3::NEG_Z * 3.,
            arms.into_iter(),
            |at, _| at.x > 4.,
        );
        assert_eq!(contact, Some(arms[1]));
        assert!(sweep.bounds().is_none());
    }

    #[test]
    fn a_fast_tip_sweeps_a_small_target_between_ticks_in_all_directions() {
        let logs: Vec<_> = (0..24).map(|y| [0, y, 0]).collect();
        for forward in [DVec3::X, DVec3::NEG_X, DVec3::Z, DVec3::NEG_Z] {
            let mut body = Timber::new(logs[0], center(logs[0]) - forward * 2., &logs);
            let pivot = body.pivot;
            let tip = center(logs[23]) - pivot;
            body.angle = std::f64::consts::FRAC_PI_2 - 0.05;
            body.speed = 2.;
            let middle =
                pivot + DQuat::from_axis_angle(body.axis, std::f64::consts::FRAC_PI_2) * tip;
            let target = [(middle - 0.1).into(), (middle + 0.1).into()];
            let mut sweep = Sweep::default();
            assert!((pivot + body.rotation() * tip).y > middle.y + 1.);
            body.step(|r, omega| sweep.sample(pivot, r, omega, [tip].into_iter(), |_, _| false));
            assert!((pivot + body.rotation() * tip).y < middle.y - 1.);
            assert!(sweep.strike(target).is_some());
        }
    }

    #[test]
    fn corner_of_a_tilted_log_clears_a_slab_outside_its_rotated_face() {
        let log = Shape::new(DQuat::from_rotation_z(std::f64::consts::FRAC_PI_4), 0.5);
        let slab = Bounds {
            center: DVec3::new(1.1, 0.85, 0.),
            half: DVec3::new(0.5, 0.25, 0.5),
        };
        assert!(!log.overlaps(DVec3::ZERO, slab));
        assert!(log.overlaps(DVec3::new(0.3, 0.3, 0.), slab));
    }

    #[test]
    fn log_hinge_accelerates_rebounds_and_settles_against_live_terrain() {
        let logs: Vec<_> = (0..8).map(|y| [0, y, 0]).collect();
        for wall in [false, true] {
            let mut body = Timber::new(logs[0], DVec3::new(-3., 2., 0.), &logs);
            let pivot = body.pivot;
            let floor = Bounds {
                center: DVec3::new(0., -0.5, 0.),
                half: DVec3::new(20., 0.5, 20.),
            };
            let obstacle = Bounds {
                center: DVec3::new(4.5, 4., 0.),
                half: DVec3::new(0.5, 4., 2.),
            };
            let initial = body.speed;
            let mut peak = initial;
            while !body.done() {
                body.step(|r, _| {
                    let shape = Shape::new(r, 0.499);
                    logs.iter()
                        .map(|&p| pivot + r * (center(p) - pivot))
                        .find(|&at| {
                            shape.overlaps(at, floor) || wall && shape.overlaps(at, obstacle)
                        })
                });
                peak = peak.max(body.speed);
            }
            assert!(peak > initial);
            assert_eq!(body.impacts, 2);
            assert!(body.age < 90);
            assert!(if wall {
                body.angle > 0.3 && body.angle < 0.5
            } else {
                (body.angle - std::f64::consts::FRAC_PI_2).abs() < 0.03
            });
        }
    }

    #[test]
    fn elevated_cut_swings_clear_of_the_stump_and_reaches_the_ground() {
        let logs: Vec<_> = (2..8).map(|y| [0, y, 0]).collect();
        let mut body = Timber::new(logs[0], DVec3::new(-3., 2., 0.), &logs);
        let pivot = body.pivot;
        assert_eq!(pivot, DVec3::new(1., 2., 0.5));
        let stump = Bounds {
            center: DVec3::new(0.5, 1., 0.5),
            half: DVec3::new(0.5, 1., 0.5),
        };
        let ground = Bounds {
            center: DVec3::new(0., -0.5, 0.),
            half: DVec3::new(20., 0.5, 20.),
        };
        while !body.done() {
            body.step(|rot, _| {
                let shape = Shape::new(rot, 0.499);
                logs.iter()
                    .map(|&p| pivot + rot * (center(p) - pivot))
                    .find(|&at| {
                        assert!(!shape.overlaps(at, stump));
                        shape.overlaps(at, ground)
                    })
            });
        }
        assert!(body.angle > std::f64::consts::FRAC_PI_2);
        assert_eq!(body.impacts, 2);
    }

    #[test]
    fn a_tree_over_a_ledge_does_not_spin_around_the_stump() {
        let logs: Vec<_> = (0..5).map(|y| [0, y, 0]).collect();
        let mut body = Timber::new(logs[0], DVec3::new(-3., 1., 0.), &logs);
        while !body.done() {
            body.step(|_, _| None);
        }
        assert_eq!(body.angle, std::f64::consts::PI);
        assert!(body.age < 90);
    }

    #[test]
    fn side_and_ceiling_contacts_do_not_trigger_floor_breakup() {
        let mut chip = Chip {
            at: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
            size: DVec3::splat(0.5),
            velocity: DVec3::new(4., 6., 0.),
            spin: DVec3::ZERO,
            life: 32,
        };
        assert_eq!(chip.step(|p, _| p.x > 0.04 || p.y > 0.06), 0.);
        assert!(chip.velocity.x < 0. && chip.velocity.y < 0.);
        let mut impact = 0.;
        while chip.life > 0 && impact == 0. {
            impact = chip.step(|p, _| p.y < -1.);
        }
        assert!(impact > 5.);
    }

    #[test]
    fn debris_spins_bounces_and_loses_energy() {
        let mut chip = Chip {
            at: DVec3::Y,
            rotation: DQuat::IDENTITY,
            size: DVec3::splat(0.2),
            velocity: DVec3::new(0., -3., 0.),
            spin: DVec3::X * 3.,
            life: 22,
        };
        let mut bounced = false;
        while chip.life > 0 {
            chip.step(|p, _| p.y < 0.1);
            assert!(chip.at.y >= 0.1);
            if chip.velocity.y > 0. {
                bounced = true;
                assert!(chip.velocity.y < 3.);
            }
        }
        assert!(bounced);
        assert!(chip.spin.length() < 3.);
        assert_ne!(chip.rotation, DQuat::IDENTITY);
    }
}
