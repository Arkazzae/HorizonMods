use super::{SMOKE, consume, dust, view};
use mod_api::*;
use std::sync::atomic::{AtomicI32, Ordering};

pub(super) const LIGHT: i64 = 6;
pub(super) const BURN: i64 = 3 * 60 * 20;
pub(super) const FADE: i64 = 120;
static SERIAL: AtomicI32 = AtomicI32::new(1);

pub(super) struct Flare {
    id: i32,
    held: Option<(PlayerRef, Hand, ItemKey)>,
    body: Body,
    landed: bool,
    expires: Option<i64>,
}
#[derive(Default)]
struct Body {
    at: [f64; 3],
    velocity: [f64; 3],
}
impl Body {
    fn launch(eye: [f64; 3], view: [f64; 3]) -> Self {
        let mut velocity = view.map(|v| v * 0.82);
        velocity[1] += 0.25;
        Self { at: eye, velocity }
    }
    // Sweep the full step, including steps faster than one block per tick in
    // a deep ravine. Only an upward-facing surface stops the fall.
    fn step(&mut self, clip: impl FnOnce([f64; 3], [f64; 3]) -> Option<ClipHit>) -> Option<bool> {
        let to = std::array::from_fn(|i| self.at[i] + self.velocity[i]);
        let hit = clip(self.at, to)?;
        if hit.miss {
            self.at = to;
            self.velocity = self.velocity.map(|v| v * 0.99);
            self.velocity[1] -= 0.06;
            return Some(false);
        }
        if hit.inside || hit.world_border {
            return None;
        }
        self.at = hit.location;
        self.velocity = [0., -0.06, 0.];
        match hit.face {
            BlockFace::Up => {
                self.at[1] += 0.006;
                return Some(true);
            }
            BlockFace::Down => self.at[1] -= 0.1,
            BlockFace::West => self.at[0] -= 0.1,
            BlockFace::East => self.at[0] += 0.1,
            BlockFace::North => self.at[2] -= 0.1,
            BlockFace::South => self.at[2] += 0.1,
            _ => return None,
        }
        Some(false)
    }
}

impl Flare {
    pub(super) fn new(player: PlayerRef, hand: Hand, item: ItemKey) -> Self {
        Self {
            id: SERIAL.fetch_add(1, Ordering::Relaxed),
            held: Some((player, hand, item)),
            body: Body::default(),
            landed: false,
            expires: None,
        }
    }
    pub(super) fn lighting(&self, player: PlayerRef) -> bool {
        self.held.is_some_and(|(p, _, _)| p == player)
    }
    pub(super) fn tick(
        &mut self,
        h: &mut dyn ServerHost,
        level: LevelRef,
        hue: usize,
        age: i64,
    ) -> bool {
        if let Some((p, hand, item)) = self.held {
            let e = p.entity();
            let living = LivingRef::new(e);
            let (Some(eye), Some(look), Some(stack)) = (
                e.eye_position(h),
                e.view_vector(h),
                living.hand_item(h, hand),
            ) else {
                return false;
            };
            if p.level(h) != Some(level)
                || e.is_alive(h) != Some(true)
                || p.is_spectator(h) != Some(false)
                || stack.item() != item
            {
                return false;
            }
            if age < LIGHT {
                if age % 2 == 0 {
                    let mut spark = std::array::from_fn(|i| eye[i] + look[i] * 0.65);
                    spark[1] -= 0.25;
                    dust(h, level, hue, spark, [0.04; 3], 0.65, 2);
                }
                return true;
            }
            if !consume(h, p, hand, stack) {
                return false;
            }
            living.swing(h, hand, true);
            self.held = None;
            self.body = Body::launch(eye, look);
        }
        let mut left = self.expires.map_or(BURN, |end| end - age);
        if left <= 0 || age > BURN + 400 {
            return false;
        }
        let was_grounded = self.landed;
        if !self.landed || age % 10 == 0 {
            let Some(landed) = self
                .body
                .step(|from, to| level.clip(h, from, to, ClipBlock::Collider, ClipFluid::None))
            else {
                return false;
            };
            self.landed = landed;
            if landed && !was_grounded {
                left = *self.expires.get_or_insert(age + BURN) - age;
                level.play_sound(
                    h,
                    "minecraft:block.fire.extinguish",
                    self.body.at,
                    SoundSource::Blocks,
                    0.45,
                    1.5,
                );
            }
        }
        if !self.landed
            && level
                .height(h)
                .is_some_and(|(min, _)| self.body.at[1] < f64::from(min))
        {
            return false;
        }
        if !self.landed || !was_grounded || left % 20 == 0 {
            view::sync(h, level, self.id, hue, self.body.at, self.landed, left);
        }
        if !self.landed {
            dust(h, level, hue, self.body.at, [0.035; 3], 1.1, 3);
            return true;
        }

        let [x, y, z] = self.body.at;
        let wick = [x, y + 0.58, z];
        let fade = (left as f32 / FADE as f32).min(1.);
        if left % 4 == 0 {
            dust(
                h,
                level,
                hue,
                wick,
                [0.06, 0.13, 0.06],
                0.5 + fade,
                (5. * fade).ceil() as i32,
            );
        }
        if left % 8 == 0
            && let Some(key) = SMOKE.get()
        {
            level.send_particles_forced(
                h,
                &ParticleOptions::simple(*key),
                None,
                [x, y + 0.82, z],
                [0.07, 0.18, 0.07],
                0.035,
                (3. * fade).ceil() as i32,
            );
        }
        if left % 32 == 0 && was_grounded {
            level.play_sound(
                h,
                "minecraft:block.fire.extinguish",
                wick,
                SoundSource::Blocks,
                0.13 * fade,
                1.8,
            );
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn trace(from: [f64; 3], to: [f64; 3], y: f64, wall: Option<f64>) -> Option<ClipHit> {
        let mut hit = ClipHit {
            miss: true,
            block: [0; 3],
            face: BlockFace::Up,
            location: to,
            inside: false,
            world_border: false,
        };
        if let Some(x) = wall
            && from[0] < x
            && to[0] >= x
        {
            hit.miss = false;
            hit.location[0] = x;
            hit.face = BlockFace::West;
        } else if from[1] > y && to[1] <= y {
            hit.miss = false;
            hit.location[1] = y;
        }
        Some(hit)
    }
    #[test]
    fn arc_falls_to_a_real_surface_even_below_a_deep_drop() {
        for floor in [64., -40.] {
            let mut body = Body::launch([0., 65.62, 0.], [1., 0., 0.]);
            let mut highest = body.at[1];
            let landing = (0..100).find(|_| {
                let landed = body.step(|a, b| trace(a, b, floor, None)).unwrap();
                highest = highest.max(body.at[1]);
                landed
            });
            assert!(landing.is_some());
            assert!(highest > 66.);
            assert!(body.at[0] > 8.);
            assert!((body.at[1] - floor - 0.006).abs() < 0.0001);
        }
    }
    #[test]
    fn wall_hit_drops_to_floor_and_removed_floor_resumes_fall() {
        let mut body = Body::launch([0., 65.62, 0.], [1., 0., 0.]);
        let landed = (0..100).any(|_| body.step(|a, b| trace(a, b, 64., Some(3.))).unwrap());
        assert!(landed);
        assert!(body.at[0] < 3. && body.at[0] > 2.8);
        assert!(body.step(|a, b| trace(a, b, 64., None)).unwrap());
        assert!(!body.step(|a, b| trace(a, b, 32., None)).unwrap());
        assert!(body.at[1] < 64.);
        assert!(body.step(|_, _| None).is_none());
    }
}
