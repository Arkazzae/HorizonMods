//! Unsaved block displays show the original block states. They cannot place
//! a block or drop another item, even if a chunk unloads mid-flight.
use super::*;
use glam::DQuat;
use physics::{Shape, Sweep, Terrain, Timber};
mod rubble;
use std::collections::HashSet;
use std::sync::OnceLock;

static DUST: OnceLock<ParticleKey> = OnceLock::new();

pub(super) fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:block"));
}

fn dust(h: &mut dyn ServerHost, level: LevelRef, state: BlockState, at: DVec3, count: i32) {
    if let Some(&key) = DUST.get() {
        level.send_particles(
            h,
            &ParticleOptions::simple(key),
            Some(state),
            at.into(),
            [0.19, 0.07, 0.19],
            0.055,
            count,
        );
    }
}

const MAX_TREE_BLOCKS: usize = 512;

struct Display {
    handle: DisplayRef,
}

fn transform(rotation: DQuat, size: DVec3) -> Transformation {
    // Block displays rotate around their lower corner, not their centre.
    Transformation {
        translation: (rotation * (size * -0.5)).as_vec3().to_array(),
        left_rotation: rotation.as_quat().to_array(),
        scale: size.as_vec3().to_array(),
        ..Transformation::IDENTITY
    }
}

impl Display {
    fn spawn(
        h: &mut dyn ServerHost,
        state: BlockState,
        anchor: DVec3,
        size: DVec3,
        yaw: f32,
    ) -> Option<Self> {
        let dim = h.dimension().to_owned();
        let id = h.summon(
            &dim,
            "minecraft:block_display",
            anchor.to_array(),
            Compound::new(),
        )?;
        let e = h.entity(id)?;
        if e.set_saved(h, false)
            && let Some(handle) = h.display(e)
            && handle.set_block_state(h, state)
            && (yaw == 0. || e.set_rotation(h, yaw, 0.))
            && handle.set_transformation(h, transform(local_rotation([yaw, 0.]), size))
            && handle.set_teleport_duration(h, 1)
            && handle.set_interpolation_duration(h, 2)
        {
            return Some(Self { handle });
        }
        e.discard(h);
        None
    }

    // The client interpolates entity position and angles between ticks. A
    // transformation restarted every tick instead starts at the last frame
    // drawn, which repeats frames whenever the render and tick clocks align.
    fn pose(&self, h: &mut dyn ServerHost, at: DVec3, angles: Option<[f32; 2]>) -> bool {
        self.handle.entity().teleport_to(h, at.into(), angles)
    }

    fn model(&self, h: &mut dyn ServerHost, rotation: DQuat, size: DVec3, delay: i32) -> bool {
        self.handle.set_transformation(h, transform(rotation, size))
            && self.handle.set_start_interpolation(h, delay)
    }

    fn remove(&self, h: &mut dyn ServerHost) {
        self.handle.entity().discard(h);
    }
}

fn local_rotation([yaw, pitch]: [f32; 2]) -> DQuat {
    // Entity pitch stops at 90 degrees. Over a ledge the block model
    // carries just the part of the swing beyond horizontal.
    DQuat::from_rotation_x(f64::from((pitch - 90.).max(0.)).to_radians())
        * DQuat::from_rotation_y(f64::from(yaw).to_radians())
}

struct Piece {
    display: Display,
    arm: DVec3,
    delay: i32,
    state: BlockState,
    leaf: bool,
}

struct Tree {
    body: Timber,
    parts: Vec<Piece>,
    cutter: u128,
    struck: HashSet<EntityRef>,
}

impl Tree {
    fn crush(&mut self, h: &mut dyn ServerHost, level: LevelRef, sweep: Sweep) {
        let Some([min, max]) = sweep.bounds() else {
            return;
        };
        let Some(log) = self.parts.iter().find(|p| !p.leaf) else {
            return;
        };
        let cutter = h
            .player(self.cutter)
            .filter(|p| p.entity().level(h) == Some(level));
        for entity in level.entities_in(h, min, max).unwrap_or_default() {
            if self.struck.contains(&entity) {
                continue;
            }
            let Some(living) = h.living(entity) else {
                continue;
            };
            let player = living.player(h);
            if let Some(p) = player {
                if !matches!(
                    p.game_mode(h),
                    Some(GameMode::Survival | GameMode::Adventure)
                ) || (p.uuid() != self.cutter
                    && cutter.and_then(|by| by.can_harm(h, p)) != Some(true))
                    || server_activity::fallen(h, p.uuid())
                {
                    continue;
                }
            } else if h.mob(entity).is_none() {
                continue;
            }
            if entity.is_alive(h) != Some(true) {
                continue;
            }
            let Some(hit) = entity.bounding_box(h).and_then(|b| sweep.strike(b)) else {
                continue;
            };
            // A whole tree gets one attempt per target, even on a rejected
            // hit. Rebounds and overlapping branches cannot bypass immunity.
            self.struck.insert(entity);
            let by = cutter.map(|p| p.entity()).filter(|&e| e != entity);
            let damage = (hit.speed as f32 * 0.75).clamp(2., 14.);
            if entity.hurt(h, "minecraft:falling_block", damage, None, by) != Some(true) {
                continue;
            }
            dust(h, level, log.state, hit.at, 10);
            level.play_sound(
                h,
                "minecraft:block.wood.hit",
                hit.at.into(),
                SoundSource::Blocks,
                1.3,
                0.5,
            );
            if entity.is_alive(h) != Some(true) {
                continue;
            }
            // Press the target down without teleporting it through the floor.
            // The game expires the pin even if the tree or the cutter unloads.
            let velocity = [0., -(hit.speed / 20.).min(0.7), 0.];
            if let Some(p) = player {
                p.set_velocity(h, velocity);
            } else {
                entity.set_velocity(h, velocity);
            }
            if let Some(key) = h.effect_key("minecraft:slowness") {
                living.add_effect(h, &ActiveEffect::new(key, 14, 6, false, false, true));
            }
        }
    }

    fn tick(&mut self, h: &mut dyn ServerHost, level: LevelRef, terrain: &mut Terrain) -> bool {
        let pivot = self.body.pivot;
        let previous = self.body.display_angles();
        let mut sweep = Sweep::default();
        let hit = self.body.step(|rot, omega| {
            let arms = self.parts.iter().rev().filter(|p| !p.leaf).map(|p| p.arm);
            sweep.sample(pivot, rot, omega, arms, |at, shape| {
                terrain.hits(h, level, at, shape)
            })
        });
        self.crush(h, level, sweep);
        if let Some(at) = hit {
            if let Some(log) = self.parts.iter().find(|p| !p.leaf) {
                dust(h, level, log.state, at, 14);
            }
            level.play_sound(
                h,
                "minecraft:block.wood.break",
                at.into(),
                SoundSource::Blocks,
                1.4,
                0.56,
            );
            level.play_sound(
                h,
                "minecraft:block.rooted_dirt.break",
                at.into(),
                SoundSource::Blocks,
                1.,
                0.66,
            );
        }
        let rot = self.body.rotation();
        let angles = self.body.display_angles();
        let pose = [angles[0], angles[1].min(90.)];
        let local = local_rotation(angles);
        let over_edge = angles[1].max(90.) != previous[1].max(90.);
        let leaves = Shape::new(rot, 0.42);
        let mut bursts = 0;
        let rest = self.body.settled_ticks();
        self.parts.retain(|part| {
            let at = pivot + rot * part.arm;
            // The softer crown sheds leaves on contact instead of supporting
            // the weight of the trunk or breaking the blocks under it.
            let shed = part.leaf && terrain.hits(h, level, at, &leaves);
            // Once at rest, shed the crown in small groups before the logs.
            let dissolve = i32::from(rest) - part.delay;
            if (shed || dissolve == 1) && bursts < 3 {
                dust(h, level, part.state, at, 6);
                if shed && bursts == 0 {
                    level.play_sound(
                        h,
                        "minecraft:block.grass.break",
                        at.into(),
                        SoundSource::Blocks,
                        0.65,
                        0.84,
                    );
                }
                bursts += 1;
            }
            if self.body.done()
                || shed
                || dissolve >= 3
                || (rest <= 1 && !part.display.pose(h, at, Some(pose)))
                || (over_edge && !part.display.model(h, local, DVec3::ONE, -1))
                || (dissolve == 1 && !part.display.model(h, local, DVec3::splat(0.01), 0))
            {
                part.display.remove(h);
                return false;
            }
            true
        });
        !self.parts.is_empty()
    }
}

#[derive(Default)]
pub(super) struct Effects {
    trees: Vec<Tree>,
    pub rubble: rubble::Rubble,
    cracks: HashMap<Pos, Crack>,
    next_id: u16,
}

struct Crack {
    id: i32,
    stage: i32,
    visible: bool,
}

impl Effects {
    // Negative ids keep the wave separate from the player's own mining
    // animation. Two players reaching the same block share one overlay.
    pub fn crack(&mut self, h: &mut dyn ServerHost, level: LevelRef, pos: Pos, stage: i32) {
        let c = self.cracks.entry(pos).or_insert_with(|| {
            self.next_id = self.next_id.wrapping_add(1);
            Crack {
                id: -0x4841_0000 - i32::from(self.next_id),
                stage: -1,
                visible: false,
            }
        });
        if stage > c.stage && level.set_break_progress(h, c.id, pos, stage) {
            c.stage = stage;
        }
        c.visible = true;
    }

    // Only keep overlays a running wave renewed this tick. This also handles
    // tool swaps, cancelled breaks, disconnects and revoked permissions.
    pub fn finish_cracks(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        self.cracks.retain(|&pos, c| {
            if std::mem::take(&mut c.visible) {
                return true;
            }
            level.set_break_progress(h, c.id, pos, -1);
            false
        });
    }

    pub fn fall(
        &mut self,
        h: &mut dyn ServerHost,
        cutter: u128,
        cut: &Cut,
        blocks: &[(Pos, BlockState)],
        wood_count: usize,
    ) {
        let used: usize = self.trees.iter().map(|tree| tree.parts.len()).sum();
        let room = MAX_TREE_BLOCKS.saturating_sub(used);
        if room < wood_count {
            return;
        }
        let logs: Vec<_> = blocks[..wood_count].iter().map(|&(pos, _)| pos).collect();
        let body = Timber::new(cut.origin, cut.eye, &logs);
        let mut parts = Vec::new();
        let yaw = body.display_angles()[0];
        // Spread a limited number of leaf displays over the whole crown,
        // including the outermost layer, even when several trees fall together.
        let foliage = &blocks[wood_count..];
        let count = foliage.len().min(room - wood_count);
        let sample = (0..count).map(|i| &foliage[((i + 1) * foliage.len() / count) - 1]);
        for (i, &(pos, state)) in blocks[..wood_count].iter().chain(sample).enumerate() {
            if let Some(display) = Display::spawn(h, state, center(pos), DVec3::ONE, yaw) {
                let [x, y, z] = pos;
                let leaf = i >= wood_count;
                let delay = if leaf {
                    (x ^ y ^ z).rem_euclid(5)
                } else {
                    5 + y.rem_euclid(3)
                };
                parts.push(Piece {
                    display,
                    arm: center(pos) - body.pivot,
                    delay,
                    state,
                    leaf,
                });
            }
        }
        cut.level.play_sound(
            h,
            "minecraft:block.wood.break",
            body.pivot.into(),
            SoundSource::Blocks,
            1.,
            0.68,
        );
        self.trees.push(Tree {
            body,
            parts,
            cutter,
            struck: HashSet::new(),
        });
    }

    pub fn tick(&mut self, h: &mut dyn ServerHost, level: LevelRef) {
        let mut terrain = Terrain::for_timber();
        self.trees
            .retain_mut(|tree| tree.tick(h, level, &mut terrain));
        self.rubble.tick(h, level);
    }

    pub fn clear(&mut self, h: &mut dyn ServerHost) {
        for tree in self.trees.drain(..) {
            for part in tree.parts {
                part.display.remove(h);
            }
        }
        self.rubble.clear(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_pose_matches_the_hinge_in_every_direction_even_over_a_cliff() {
        let logs: Vec<_> = (0..8).map(|y| [0, y, 0]).collect();
        for side in [DVec3::X, DVec3::NEG_X, DVec3::Z, DVec3::NEG_Z] {
            let eye = center(logs[0]) + side * 3.;
            let mut body = Timber::new(logs[0], eye, &logs);
            while !body.done() {
                let [yaw, pitch] = body.display_angles();
                let entity = DQuat::from_rotation_y(-f64::from(yaw).to_radians())
                    * DQuat::from_rotation_x(f64::from(pitch.min(90.)).to_radians());
                let combined = entity * local_rotation([yaw, pitch]);
                assert!(combined.dot(body.rotation()).abs() > 1. - 1e-10);
                body.step(|_, _| None);
            }
        }
    }

    #[test]
    fn small_spinning_displays_stay_centered_on_their_trajectory() {
        let rot = DQuat::from_rotation_x(1.3);
        let size = DVec3::new(0.1, 0.2, 0.15);
        let t = transform(rot, size);
        let actual = DVec3::from_array(t.translation.map(f64::from)) + rot * (size * 0.5);
        assert!(actual.length() < 1e-6);
    }
}
