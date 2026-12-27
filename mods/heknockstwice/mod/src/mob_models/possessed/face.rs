//! A single expression for the whole encounter, shared by every viewer.
use super::{Model, Pose, ease};

pub(super) fn pose(model: &Model, poses: &mut [Pose], clip: &str, t: f32, actor: u32) {
    let (Some(grin), Some(lip), Some(jaw)) =
        (model.bone("grin"), model.bone("lip"), model.bone("jaw"))
    else {
        return;
    };
    // These are independent of step time. A stride or a shadow pass must
    // never trigger a second bite or change which cheek lifts.
    let seed = actor.wrapping_mul(0x9e3779b9);
    let side = if seed & 0x10000 == 0 { 1. } else { -1. };
    let watching = matches!(clip, "post_watch" | "post_window" | "post_hang" | "stare");
    let time = if clip == "post_gate" {
        56.
    } else if watching {
        t
    } else {
        0.
    };
    let rise = |start, duration| ease((time - start) / duration);
    let (amount, width, curl, tilt, shift) = match if clip == "post_gate" {
        3
    } else {
        (u64::from(seed) * 5) >> 32
    } {
        // A tight smile that takes several seconds to register.
        0 => (rise(12., 38.), 0.56, 0.73, 0., 0.),
        // One corner hooks up, then holds there.
        1 => (rise(19., 9.), 0.70, 0.89, side * 0.19, side * 0.62),
        // A hairline cut stretches from cheek to cheek in two steps.
        2 => (
            0.45 * rise(10., 10.) + 0.55 * rise(32., 5.),
            1.01,
            0.58,
            -0.035,
            0.,
        ),
        // A deep crescent that disappears before he turns away.
        3 => (
            rise(15., 23.) * (1. - rise(66., 5.)),
            0.96,
            1.17,
            side * 0.06,
            0.,
        ),
        _ => (0., 0., 0., 0., 0.),
    };
    let ink = &mut poses[grin];
    ink.at = [shift * amount, -2.27 - 0.02 * amount, 3.50 + 0.30 * amount];
    ink.size = [0.35 + (width - 0.35) * amount, 0.075 + curl * amount, 1.];
    ink.turn = [0., 0., tilt * amount];

    // The lip extends 1.6 pixels below its pivot. The chin must meet it
    // at every aperture, including the few ticks of the grab.
    let bite = if clip == "attack" {
        ease(t / 3.) * ease((13. - t) / 7.)
    } else {
        0.
    };
    // Sink the original horizontal seam behind the cheek while closed.
    // Only the curved ink should be visible under the censor bar.
    let opening = 0.025 + 3.2 * bite;
    poses[lip].at[2] = -0.55 * (1. - bite);
    poses[lip].at[1] = -2. + 0.13 * (1. - bite);
    let closed = 1. - bite;
    poses[jaw].at[2] = -0.35 * closed;
    poses[jaw].size[1] = 1. + 0.19 * closed;
    poses[lip].size[1] = opening;
    poses[jaw].at[1] = -2. - 1.6 * opening + 0.24 * closed;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_grab_opens_the_mouth_and_it_never_loops() {
        let model = Model::find("krampus_postman").unwrap();
        let mut poses: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        let lip = model.bone("lip").unwrap();
        let jaw = model.bone("jaw").unwrap();
        for id in 0..12 {
            for clip in [
                "post_watch",
                "post_window",
                "post_hang",
                "post_roof",
                "post_wall",
                "post_glass",
                "bridge",
                "idle",
                "walk",
                "chase",
                "stare",
                "attack",
                "listen",
                "fit",
            ] {
                for tick in [0, 3, 6, 13, 22, 38, 53, 70, 95, 160, 301] {
                    pose(model, &mut poses, clip, tick as f32, id);
                    let opening = poses[lip].size[1];
                    if clip == "attack" && matches!(tick, 3 | 6) {
                        assert!(opening > 3.);
                    } else {
                        assert!(opening < 0.35, "{clip} {tick} {opening}");
                    }
                    let seam = poses[jaw].at[1] + 2. + opening * 1.6;
                    assert!((-0.001..=0.241).contains(&seam));
                    if opening < 0.35 {
                        assert!(poses[jaw].at[2] < -0.30 && seam > 0.20);
                    }
                }
            }
        }
    }

    #[test]
    fn four_distinct_smiles_and_a_blank_stare() {
        let model = Model::find("krampus_postman").unwrap();
        let mut poses: Vec<_> = (0..model.bones.len())
            .map(|i| Pose::rest(model, i))
            .collect();
        let grin = model.bone("grin").unwrap();
        let mut widths = std::collections::BTreeSet::new();
        for id in 0..16 {
            pose(model, &mut poses, "post_watch", 52., id);
            let expression = poses[grin];
            widths.insert((expression.size[0] * 100.).round() as i32);
            pose(model, &mut poses, "post_hang", 52., id);
            assert_eq!(poses[grin].turn, expression.turn);
            assert_eq!(poses[grin].size, expression.size);
        }
        assert_eq!(widths.len(), 5);
    }
}
