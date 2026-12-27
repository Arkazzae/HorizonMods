//! Eight articulated limbs, in rig pixels. Contacts move in two alternating
//! groups. The upper joints solve against the ankle after the back rises.
use super::{
    BRACE_TICKS, LIFT_TICKS, LOWER_TICKS, Look, Model, ModelPart, ModelPolygon, PartPose, Pose,
    Quad, polygon,
};
use mcc_models::{Joint, eye_line, relative_turn};
type V = [f32; 3];
const CYCLE: f32 = 1.58;

fn add(a: V, b: V) -> V {
    [0, 1, 2].map(|i| a[i] + b[i])
}
fn sub(a: V, b: V) -> V {
    [0, 1, 2].map(|i| a[i] - b[i])
}
fn scale(a: V, k: f32) -> V {
    a.map(|x| x * k)
}
fn len([x, y, z]: V) -> f32 {
    x.hypot(y).hypot(z)
}
fn unit(a: V) -> V {
    scale(a, 1. / len(a).max(0.0001))
}
fn mix(a: V, b: V, t: f32) -> V {
    add(a, scale(sub(b, a), t))
}
fn cross([a, b, c]: V, [x, y, z]: V) -> V {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Taper the chitin into a blade. Keep the four faces flat and pixel textured
// with the same keratin and leather as the horns and hood.
struct Shell<'a> {
    faces: Vec<ModelPolygon>,
    model: &'a Model,
}
impl Shell<'_> {
    fn segment(&mut self, a: V, b: V, r: f32, s: f32, tile: u16) {
        let d = sub(b, a);
        if len(d) < 0.02 || r < 0.003 {
            return;
        }
        let u = unit(cross(
            d,
            if d[0].hypot(d[2]) < 0.03 {
                [1., 0., 0.]
            } else {
                [0., 1., 0.]
            },
        ));
        let v = unit(cross(d, u));
        let ring = |p: V, w: f32| {
            [[1., 1.], [-1., 1.], [-1., -1.], [1., -1.]]
                .map(|[x, y]| add(p, add(scale(u, w * x), scale(v, w * y))))
        };
        let low = ring(a, r);
        let high = ring(b, s);
        let pixels = [[0., 0.], [8., 0.], [8., 16.], [0., 16.]];
        let uv = Model::on_atlas(tile, self.model.atlas, pixels);
        let mut face = |corners| {
            self.faces.push(polygon(
                &Quad {
                    bone: 0,
                    cube: 0,
                    paint: 0,
                    corners,
                    pixels,
                },
                uv,
            ))
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            face([low[i], low[j], high[j], high[i]]);
        }
        face([low[3], low[2], low[1], low[0]]);
        face(high);
    }
    fn leg(&mut self, [base, knee, ankle, tip]: [V; 4], g: f32) {
        let thigh = mix(base, knee, 0.42);
        self.segment(base, thigh, 2.4 * g, 1.9 * g, 8);
        self.segment(thigh, knee, 1.93 * g, 1.35 * g, 5);
        self.segment(
            mix(base, knee, 0.89),
            mix(base, knee, 1.065),
            1.85 * g,
            1.5 * g,
            3,
        );
        // A short backwards barb breaks up the silhouette.
        let spur = mix(base, knee, 1.065);
        self.segment(
            spur,
            add(spur, [2.8 * g * tip[0].signum(), 4.9 * g, -2.5 * g]),
            1.25 * g,
            0.07 * g,
            5,
        );
        self.segment(knee, ankle, 1.82 * g, 0.98 * g, 5);
        self.segment(
            mix(knee, ankle, 0.92),
            mix(knee, ankle, 1.05),
            1.34 * g,
            1.25 * g,
            3,
        );
        let hook = add(mix(ankle, tip, 0.71), [tip[0].signum() * 1.45 * g, 0., 0.]);
        self.segment(ankle, hook, 1.18 * g, 0.67 * g, 5);
        self.segment(hook, tip, 0.74 * g, 0.07 * g, 1);
    }
}

fn foot(distance: f32, alternate: bool) -> (f32, f32) {
    let t = (distance / CYCLE + if alternate { 0.5 } else { 0. }).rem_euclid(1.);
    let span = CYCLE * 16. * 0.61;
    if t < 0.61 {
        (span * 0.5 - t * CYCLE * 16., 0.)
    } else {
        let u = (t - 0.61) / 0.39;
        (span * (ease(u) - 0.5), 6.8 * (4. * u * (1. - u)).powi(2))
    }
}

fn joints(base: V, s: f32, i: usize, distance: f32, growth: f32, weight: f32) -> [V; 4] {
    let (x, z) = [(23., 32.), (40., 11.), (43., -14.), (28., -37.)][i];
    let (stride, lift) = foot(distance, (s > 0.) == (i % 2 == 0));
    let end = [s * x, 0.06 + weight * lift, z + stride];
    let ankle = add(end, [s * 5., 25., -z * 0.09]);
    let line = sub(ankle, base);
    let r = len(line);
    let axis = unit(line);
    let up = unit(cross(axis, cross([0., 1., 0.], axis)));
    let a = [37., 35., 35., 31.][i];
    let b = [39., 43., 40., 37.][i];
    let along = (r * r + a * a - b * b) / (2. * r);
    let high = (a * a - along * along).max(0.).sqrt();
    let knee = add(add(base, scale(axis, along)), scale(up, high));
    // First a folded hook pushes up through the back. The lower segments
    // swing out from under it and reach the floor before it can bear weight.
    let fan = ease(growth / 0.75);
    let hinge = ease((growth - 0.21) / 0.79);
    let k = mix(base, knee, fan);
    let tucked = add(base, [s * 7. * fan, 4. * fan, -6. * fan]);
    let h = mix(tucked, ankle, hinge);
    let toe = mix(
        add(k, [0., -4. * fan, 0.]),
        end,
        ease((growth - 0.32) / 0.68),
    );
    [base, k, h, toe]
}
fn timing(clip: &str, t: f32, braced: bool) -> Option<(f32, f32)> {
    let tick = match clip {
        "sack_lift" => t,
        "sack_lower" => (1. - t / LOWER_TICKS as f32) * LIFT_TICKS as f32,
        // The leg span stays fixed while the spine drops to player height.
        "sack_brace" => return Some((24., 1. - ease(t / BRACE_TICKS as f32))),
        "sack_tuck" => return Some((24. * (1. - t / BRACE_TICKS as f32), 0.)),
        "fit" if braced => return (t < 16.).then_some((24. * (1. - t / 16.), 0.)),
        _ if braced => return Some((24., 0.)),
        _ => return None,
    };
    Some((tick, ease((tick - 24.) / (LIFT_TICKS as f32 - 24.))))
}

pub(super) fn build(
    model: &Model,
    p: &mut [Pose],
    look: &Look,
    t: f32,
    distance: f32,
) -> Option<ModelPart> {
    let (tick, w) = timing(&look.clip, t, look.braced)?;
    let bone = |name| model.bone(name).unwrap();
    let root = bone("body");
    let chest = bone("torso");
    let phase = distance * std::f32::consts::TAU / CYCLE;
    let sway = phase.sin();
    p[root].at[1] += w * (23. + 0.95 * sway * sway);
    p[root].at[0] *= 1. - w;
    p[chest].turn[0] += 0.18 * w;
    let neck = bone("head");
    let stare = relative_turn(&[p[chest].turn], [0.53, 0., -0.16]);
    p[neck].turn = mix(p[neck].turn, stare, w);
    let joints_of_back = [root, chest].map(|i| Joint {
        at: p[i].at,
        turn: p[i].turn,
        size: 1.,
    });
    let mut shell = Shell {
        model,
        faces: Vec::with_capacity(384),
    };
    for (s, leg, arm) in [
        (
            1.,
            ["thigh_left", "shin_left", "foot_left"],
            ["arm_left", "forearm_left"],
        ),
        (
            -1.,
            ["thigh_right", "shin_right", "foot_right"],
            ["arm_right", "forearm_right"],
        ),
    ] {
        // The small hooves go limp and trail behind the load.
        for (name, turn) in leg.into_iter().chain(arm).zip([
            [0.09 + s * 0.1 * sway, 0., s * 0.11],
            [0.36, 0., 0.],
            [0.29, 0., s * 0.05],
            [-0.29 + s * 0.12 * sway, 0., s * 0.23],
            [-0.24, 0., -s * 0.1],
        ]) {
            let id = bone(name);
            p[id].turn = mix(p[id].turn, turn, w);
        }
        for i in 0..4 {
            let g = ((tick - i as f32 * 2. - if s > 0. { 0. } else { 1. }) / 15.).clamp(0., 1.);
            if g < 0.015 {
                continue;
            }
            let offset = [s * 5., 13. - i as f32 * 2.7, -3.5 - i as f32 * 1.45];
            let base = eye_line(&joints_of_back, offset.map(f64::from))
                .0
                .map(|x| x as f32);
            shell.leg(joints(base, s, i, distance, g, w), ease(g / 0.6));
        }
    }
    Some(ModelPart::new(shell.faces, Vec::new(), PartPose::ZERO))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deployed_legs_survive_the_grab_and_swallow() {
        let model = Model::find("krampus_sack").unwrap();
        let mut p: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        for clip in ["walk", "sack_reach", "sack_miss", "attack"] {
            let look = Look {
                clip: clip.into(),
                braced: true,
                ..Look::default()
            };
            let synced = Look::decode(&look.encode());
            for age in 0..=24 {
                let mesh = build(model, &mut p, &synced, age as f32, 1.3).unwrap();
                // Each unbanded leg has eight closed sections of six faces.
                assert_eq!(mesh.polygons.len(), 8 * 8 * 6);
            }
            assert_eq!(timing(clip, 0., false), None);
        }
        assert_eq!(timing("fit", 0., true), Some((24., 0.)));
        assert_eq!(timing("fit", 16., true), None);
    }

    #[test]
    fn contacts_stay_fixed_between_steps() {
        for side in [true, false] {
            for n in 0..400 {
                let d = n as f32 * 0.01;
                let (a, h) = foot(d, side);
                let (b, j) = foot(d + 0.01, side);
                if h == 0. && j == 0. {
                    assert!((b - a + 0.16).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn feet_arrive_before_the_lift_and_lower_before_folding() {
        assert_eq!(timing("sack_lift", 23., false).unwrap().1, 0.);
        assert_eq!(timing("sack_lift", 44., false).unwrap().1, 1.);
        assert_eq!(timing("sack_lower", 0., false).unwrap().1, 1.);
        assert_eq!(timing("sack_lower", 10., false).unwrap().1, 0.);
        for n in 0..200 {
            let d = n as f32 * 0.01;
            let mut planted = 0;
            for side in [-1., 1.] {
                for i in 0..4 {
                    let [base, knee, ankle, tip] =
                        joints([5. * side, 51., -6.], side, i, d, 1., 1.);
                    assert!(knee[1] > base[1] && ankle[1] > tip[1]);
                    if tip[1] < 0.061 {
                        planted += 1;
                    }
                }
            }
            assert!(planted >= 4);
        }
    }
}
