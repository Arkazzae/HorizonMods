//! The terrain holds the sockets. Only the two joints and eye of each feeler move.
//! The replicated hidden bit drives both clients without ticking idle blocks on the server.
use super::grown::{FEELERS, IN};
use crate::Pos;
use mod_api::*;
use std::{collections::BTreeMap, sync::Mutex};

include!("feeler_roots.rs");

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type("brood_feelers").blocks(&[FEELERS]).build();
    r.block_entity_part(&kind, Feelers).expect("brood feeler renderer");
}

pub fn saved() -> Compound {
    Compound::from([("id".into(), Tag::String(FEELERS.into()))])
}

const DUCK: f32 = 5.;
const RISE: f32 = 20.;

#[derive(Clone, Copy)]
struct Motion {
    last: f64,
    extension: f32,
}
impl Motion {
    fn sample(&mut self, now: f64, hidden: bool) -> f32 {
        let dt = (now - self.last) as f32;
        self.last = now;
        // A newly visible patch starts in the state already known to the client.
        if !(0. ..=RISE).contains(&dt) {
            self.extension = if hidden { 0. } else { 1. };
        } else {
            let velocity = if hidden { -1. / DUCK } else { 1. / RISE };
            self.extension = (self.extension + velocity * dt).clamp(0., 1.);
        }
        let t = self.extension;
        t * t * (3. - 2. * t)
    }
}

#[derive(Default)]
struct Visible {
    swept: f64,
    plants: BTreeMap<(&'static str, Pos), Motion>,
}
static VISIBLE: Mutex<Visible> = Mutex::new(Visible { swept: 0., plants: BTreeMap::new() });

impl Visible {
    fn sample(&mut self, dimension: &'static str, pos: Pos, now: f64, hidden: bool) -> f32 {
        if now < self.swept || now - self.swept > 40. {
            self.plants.retain(|_, m| (0. ..=40.).contains(&(now - m.last)));
            self.swept = now;
        }
        self.plants.entry((dimension, pos)).or_insert(Motion { last: now, extension: if hidden { 0. } else { 1. } }).sample(now, hidden)
    }
}

pub fn reset() {
    *VISIBLE.lock().unwrap() = Visible::default();
}

// In degrees, relative to the joint before this one. Curl the tip first as the stem contracts.
fn angles([x, y, z]: Pos, i: usize, lean: f32, now: f64, out: f32) -> [f32; 2] {
    let seed = (x as u32).wrapping_mul(0x9e37_79b9)
        ^ (z as u32).wrapping_mul(0x85eb_ca6b)
        ^ (y as u32).wrapping_mul(0xc2b2_ae35)
        ^ (i as u32).wrapping_mul(0x27d4_eb2d);
    let wave = now * (0.08 + f64::from(seed & 255) * 0.00025) + f64::from(seed >> 16);
    let sway = wave.sin() as f32;
    let twitch = (wave * 2.7).sin() as f32;
    let curl = 4. * out * (1. - out);
    [out * (lean + 2. * sway) + 10. * curl, out * (1.4 * lean + 7. * sway + 2. * twitch) + 48. * curl]
}

struct Feelers;
#[mod_api::horizon_part]
impl BlockPart for Feelers {}
#[mod_api::horizon_part]
impl BlockEntityPart for Feelers {
    fn block_entity_submit(&self, h: &dyn ClientHost, e: &mut BlockEntitySubmitEvent<'_>) {
        let draw = &mut *e.draw;
        let now = draw.game_time() as f64 + f64::from(draw.partial());
        let hidden = h.block_state_id(IN) == Some(e.state);
        let dimension = h.dimension();
        let out = VISIBLE.lock().unwrap().sample(dimension, e.pos, now, hidden);
        let face = |uv| Some(CubeFace::new("deepwild:block/feelers").with_uv(uv));
        let light = draw.light();
        for (i, &[x, z, yaw, half, lean]) in ROOTS.iter().enumerate() {
            let [base, tip] = angles(e.pos, i, lean, now, out);
            let length = half * out;
            draw.push();
            draw.translate([x / 16., 1. / 16., z / 16.]);
            draw.rotate_about([0., 1., 0.], yaw, [0.; 3]);
            for (bend, width, end) in [(base, 0.6, 12.), (tip, 0.5, 12. - half)] {
                draw.rotate_about([1., 0., 0.], bend, [0.; 3]);
                if length > 0.1 {
                    let side = face([0., end - half, 2., end]);
                    draw.cube([-width, -0.3, -width], [width, length, width], [None, None, side, side, side, side], 0xffffff);
                }
                draw.translate([0., length / 16., 0.]);
            }
            let r = 0.8 + 0.3 * out;
            let side = face([2., 0., 5., 3.]);
            let eye = face([5., 0., 8., 3.]);
            draw.set_light(light.max(4 * 16 << 8 | (light & 255)));
            draw.cube([-r, 0., -r], [r, 0.9 + 1.3 * out, r], [side, eye, side, side, side, side], 0xffffff);
            draw.set_light(light);
            draw.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_retraction_and_slow_recovery_can_reverse_without_a_jump() {
        let mut visible = Visible::default();
        let mut draw = |t, hide| visible.sample("overworld", [1, 2, 3], t, hide);
        assert_eq!(draw(0., false), 1.);
        assert!((draw(2.5, true) - 0.5).abs() < 0.001);
        assert_eq!(draw(5., true), 0.);
        assert_eq!(draw(50., false), 1.); // after a long time out of sight
        assert_eq!(draw(55., true), 0.);
        let halfway = draw(65., false);
        assert!((halfway - 0.5).abs() < 0.001);
        assert_eq!(draw(65., true), halfway);
        assert_eq!(draw(68., true), 0.);
        assert_eq!(draw(88., false), 1.);
    }

    #[test]
    fn rooted_stalks_twitch_independently_and_fold_into_their_own_socket() {
        let bends = |x, i, t, out| angles([x, -23, 9], i, ROOTS[i][4], t, out);
        let a = bends(1, 0, 123., 1.);
        assert_ne!(a, bends(1, 1, 123., 1.));
        assert_ne!(a, bends(2, 0, 123., 1.));
        assert_ne!(a, bends(1, 0, 124., 1.));
        for i in 0..ROOTS.len() {
            assert_eq!(bends(-1, i, 123., 0.), [0.; 2]);
            assert!(bends(-1, i, 123., 0.5)[1] > bends(-1, i, 123., 1.)[1]);
        }
    }
}
