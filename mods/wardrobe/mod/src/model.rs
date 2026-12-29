//! Skin pixels, Y up, front towards +Z. Outfit atlases are 256 pixels square.
use crate::slots::Slot;
use mod_api::*;
use std::sync::{LazyLock, OnceLock};

pub struct Garment {
    pub id: &'static str,
    pub slot: Slot,
    /// An outfit refers to the original models, including all their poses and animations.
    pub layers: &'static [&'static str],
    parts: Vec<Piece>,
}

impl Garment {
    pub fn layer(&self, slot: Slot) -> Option<&'static str> {
        if self.layers.is_empty() {
            return (self.slot == slot).then_some(self.id);
        }
        self.layers
            .iter()
            .copied()
            .find(|id| find(id).is_some_and(|g| g.slot == slot))
    }
}

struct Cuboid([f32; 3], [f32; 3], f32, [[u16; 4]; 5]);

enum Sway {
    Still,
    Pom,
    Tip,
    Bell,
    Scarf,
    Ear,
    /// A bubble that climbs through a tank and starts again at its foot.
    Rise,
    /// Never keeps still, even while the player does.
    Feeler,
}

struct Piece {
    bone: HumanoidPart,
    parent: Option<usize>,
    pivot: [f32; 3],
    rest: [f32; 3],
    sway: Sway,
    blink: u8,
    /// Never darker than at this light level.
    glow: u8,
    boxes: &'static [Cuboid],
    models: [OnceLock<ModelPart>; 4],
}

include!("patterns.rs");

pub fn find(id: &str) -> Option<&'static Garment> {
    GARMENTS
        .binary_search_by(|g| g.id.cmp(id))
        .ok()
        .map(|index| &GARMENTS[index])
}

pub fn all() -> &'static [Garment] {
    &GARMENTS
}

pub fn number(id: &str) -> Option<u8> {
    u8::try_from(GARMENTS.binary_search_by(|g| g.id.cmp(id)).ok()? + 1).ok()
}

pub fn by_number(index: u8) -> Option<&'static Garment> {
    GARMENTS.get(usize::from(index.checked_sub(1)?))
}

const X: [f32; 3] = [1., 0., 0.];
const Y: [f32; 3] = [0., 1., 0.];
const Z: [f32; 3] = [0., 0., 1.];

pub fn pose(draw: &mut dyn BlockEntityDrawContext, p: PartPose) {
    draw.translate([p.x / 16., p.y / 16., p.z / 16.]);
    draw.rotate_about(Z, p.z_rot.to_degrees(), [0.; 3]);
    draw.rotate_about(Y, p.y_rot.to_degrees(), [0.; 3]);
    draw.rotate_about(X, p.x_rot.to_degrees() + 180., [0.; 3]);
}

fn joint(bone: HumanoidPart) -> [f32; 3] {
    match bone {
        HumanoidPart::LeftArm => [5., 22., 0.],
        HumanoidPart::RightArm => [-5., 22., 0.],
        HumanoidPart::LeftLeg => [2., 12., 0.],
        HumanoidPart::RightLeg => [-2., 12., 0.],
        _ => [0., 24., 0.],
    }
}

/// How far a bubble has climbed, in skin pixels. Its pivot is where it starts.
fn rise([x, y, _]: [f32; 3], time: f32) -> f32 {
    const SURFACE: f32 = 19.4;
    let way = SURFACE - y;
    (time * (0.07 + 0.01 * x.abs()) + 0.15 * x * way).rem_euclid(way)
}

/// Two slow waves that seldom meet, so no two feelers move alike.
fn twitch([x, y, z]: [f32; 3], time: f32) -> [f32; 2] {
    let own = x * 0.9 + y * 0.35 + z * 0.2;
    [
        4. * (time * 0.11 + own).sin() + 2.5 * (time * 0.29 + own * 2.).sin(),
        5. * (time * 0.083 + own * 1.7).sin(),
    ]
}

fn delta(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

impl Piece {
    // Walking drives the hanging ends, while the parent bone follows vanilla.
    fn apply(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        parts: &[Piece],
        stride: f32,
        time: f32,
    ) {
        let from = if let Some(index) = self.parent {
            parts[index].apply(draw, parts, stride, time);
            parts[index].pivot
        } else {
            joint(self.bone)
        };
        draw.translate(delta(self.pivot, from).map(|v| v / 16.));
        let [pitch, roll] = match self.sway {
            Sway::Still => [0., 0.],
            Sway::Pom => [3., 6.],
            Sway::Tip => [6., 5.],
            Sway::Bell => [12., 12.],
            Sway::Scarf => [9., 3.],
            Sway::Ear => [3., 5.],
            Sway::Rise => [0., 0.],
            Sway::Feeler => [5., 4.],
        };
        let [mut x, y, mut z] = self.rest;
        match self.sway {
            Sway::Rise => draw.translate([0., rise(self.pivot, time) / 16., 0.]),
            Sway::Feeler => {
                let [nod, tilt] = twitch(self.pivot, time);
                x += nod;
                z += tilt;
            }
            _ => {}
        }
        draw.rotate_about(Z, z + stride * roll, [0.; 3]);
        draw.rotate_about(Y, y, [0.; 3]);
        draw.rotate_about(
            X,
            x + if matches!(self.sway, Sway::Scarf) {
                -stride.abs()
            } else {
                stride
            } * pitch,
            [0.; 3],
        );
    }

    fn bake(&self, slot: Slot, armor: bool, extra: bool) -> ModelPart {
        let mut polygons = Vec::with_capacity(self.boxes.len() * 6);
        for &Cuboid(mut lo, mut hi, grow, windows) in self.boxes {
            // The trouser hem sits above the cuff. Boots expand around vanilla
            // boots independently of the layer worn over the leggings.
            if slot == Slot::Pants && extra && lo[1] == 3. {
                let trim = hi[1] - lo[1];
                lo[1] = if armor { 5.7 } else { 3.85 };
                if hi[1] != 12. {
                    hi[1] = lo[1] + trim * 0.78;
                }
            }
            for (p, g) in [(&mut lo, -grow), (&mut hi, grow)] {
                let base = *p;
                for v in p.iter_mut() {
                    *v += g;
                }
                let sign = if self.bone == HumanoidPart::LeftLeg {
                    1.
                } else {
                    -1.
                };
                if slot == Slot::Boots {
                    let e = if armor { 1.12 } else { 0.33 };
                    let x = base[0] * sign;
                    if x == 0. {
                        p[0] -= e * sign;
                    } else if x >= 4. {
                        p[0] += if armor { 1.4 * sign } else { e * sign };
                    }
                    p[2] += (base[2] / 2.).clamp(-1., 1.) * e;
                    p[1] = g + if armor {
                        base[1] * 1.79 - 1.08
                    } else {
                        base[1] * 1.04 - 0.29
                    };
                } else if slot == Slot::Pants && armor {
                    if base[0].abs() >= 3.9 {
                        p[0] += sign * 0.38;
                    }
                    p[2] += (base[2] / 2.).clamp(-1., 1.) * 0.38;
                    if base[0].abs() < 0.01 {
                        p[0] -= sign * 0.26;
                    }
                }
                *p = delta(*p, self.pivot);
            }
            // Texture windows are front, back, side, top and bottom, in pixels.
            for (axis, u, v, plus, tex, flip) in [
                (2, 0, 1, true, 0, false),
                (2, 0, 1, false, 1, true),
                (0, 2, 1, true, 2, true),
                (0, 2, 1, false, 2, false),
                (1, 0, 2, true, 3, false),
                (1, 0, 2, false, 4, false),
            ] {
                let [x, y, w, h] = windows[tex];
                let mut normal = [0.; 3];
                normal[axis] = if plus { 1. } else { -1. };
                let mut corners = [(false, false), (true, false), (true, true), (false, true)];
                if plus != (axis == 2) {
                    corners.reverse()
                }
                let uv = |o: u16, d: u16, end: bool| {
                    (f32::from(o) + if end { f32::from(d) - 0.02 } else { 0.02 }) / 256.
                };
                let vertices = corners.map(|(right, high)| {
                    let mut at = lo;
                    if plus {
                        at[axis] = hi[axis]
                    }
                    if right {
                        at[u] = hi[u]
                    }
                    if high {
                        at[v] = hi[v]
                    }
                    let flip_y = axis != 1 || !plus;
                    ModelVertex::new(at, uv(x, w, right ^ flip), uv(y, h, high ^ flip_y))
                });
                polygons.push(ModelPolygon::new(vertices, normal));
            }
        }
        ModelPart::new(polygons, vec![], PartPose::ZERO)
    }
}

#[derive(Default, Copy, Clone)]
pub struct Fit {
    pub helmet: bool,
    pub chest: bool,
    pub legs: bool,
    pub feet: bool,
    pub sweater: bool,
    pub boots: bool,
    pub slim: bool,
    pub rod: bool,
}

impl Garment {
    pub fn draw(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        bone: HumanoidPart,
        fit: Fit,
        stride: f32,
        time: f32,
    ) {
        if self.parts.iter().all(|p| p.bone != bone) {
            return;
        }
        let armor = match self.slot {
            Slot::Hat => fit.helmet,
            Slot::Boots => fit.feet || fit.legs,
            Slot::Pants => fit.legs || fit.feet,
            _ => fit.chest,
        };
        let over_boots = self.slot == Slot::Pants && (fit.boots || fit.feet);
        draw.push();
        if !matches!(self.slot, Slot::Pants | Slot::Boots) {
            let arm = matches!(bone, HumanoidPart::LeftArm | HumanoidPart::RightArm);
            let space = if armor && arm {
                0.8
            } else if armor {
                0.52
            } else if !fit.sweater && self.slot == Slot::Ornament {
                -0.4
            } else if !fit.sweater && self.slot == Slot::Scarf {
                -0.2
            } else {
                0.
            };
            let dir = if bone == HumanoidPart::LeftArm {
                1.
            } else {
                -1.
            };
            let (mut center, size) = if arm {
                ([dir, -4., 0.], [4., 12., 4.])
            } else if bone == HumanoidPart::Head {
                ([0., 4., 0.], [8.; 3])
            } else {
                ([0., -6., 0.], [8., 12., 4.])
            };
            let mut scale = size.map(|v| (v + 1.2 + 2. * space) / (v + 1.2));
            let original = center;
            if arm && fit.slim && !armor {
                center[0] -= dir * 0.5;
                scale[0] *= 4.2 / 5.2;
            }
            if self.slot == Slot::Hat
                && matches!(
                    self.id,
                    "wardrobe:ranger_hat"
                        | "wardrobe:miner_hat"
                        | "wardrobe:gardener_hat"
                        | "wardrobe:captain_hat"
                        | "wardrobe:mechanic_hat"
                        | "wardrobe:mage_hat"
                )
            {
                center[1] += 0.68;
            }
            draw.translate(center.map(|v| v / 16.));
            draw.scale(scale);
            draw.translate(original.map(|v| -v / 16.));
        }
        let variant = usize::from(armor) + 2 * usize::from(over_boots);
        let atlas = match self.id.trim_start_matches("wardrobe:").split('_').next() {
            Some("fisher") => "wardrobe:entity/fisher",
            Some("forager") => "wardrobe:entity/forager",
            Some("sloth") => "wardrobe:entity/sloth",
            Some("exterminator") => "wardrobe:entity/exterminator",
            Some("larva") => "wardrobe:entity/larva",
            _ => "wardrobe:entity/cloth",
        };
        let place = draw.light();
        for p in self.parts.iter().filter(|p| p.bone == bone) {
            // The dangling float leaves the belt while the player holds a rod.
            if fit.rod && self.id == "wardrobe:fisher_ornament" && matches!(p.sway, Sway::Bell) {
                continue;
            }
            let model = p.models[variant].get_or_init(|| p.bake(self.slot, armor, over_boots));
            draw.push();
            p.apply(draw, &self.parts, stride, time);
            let lit = p.blink != 0 && ((time / 10.) as i64 + i64::from(p.blink)) % 2 == 0;
            if lit {
                draw.unlit(true)
            }
            let tint = if p.blink != 0 && !lit {
                0x887d85
            } else {
                0xffffff
            };
            draw.set_light(place & 0xff | (place >> 8).max(u32::from(p.glow) * 16) << 8);
            draw.model_part(model, atlas, tint);
            draw.set_light(place);
            if lit {
                draw.unlit(false)
            }
            draw.pop();
        }
        draw.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_survives_style_sync() {
        assert!(by_number(0).is_none());
        assert!(find("minecraft:diamond_boots").is_none());
        assert!(find("trailbound:rescue_backpack").is_none());
        for g in GARMENTS.iter() {
            assert_eq!(by_number(number(g.id).unwrap()).unwrap().id, g.id);
        }
    }

    #[test]
    fn atlas_and_outward_normals_survive_all_fits() {
        for g in GARMENTS.iter() {
            for p in &g.parts {
                for (armor, boots) in [(false, false), (true, false), (false, true), (true, true)] {
                    for f in p.bake(g.slot, armor, boots).polygons {
                        assert!(
                            f.vertices
                                .iter()
                                .all(|v| (0.0..=1.).contains(&v.u) && (0.0..=1.).contains(&v.v))
                        );
                        let [a, b, c, _] = f.vertices.map(|v| v.pos);
                        let [x, y, z] = delta(b, a);
                        let [i, j, k] = delta(c, a);
                        let [u, v, w] = f.normal;
                        assert!(
                            u * (y * k - z * j) + v * (z * i - x * k) + w * (x * j - y * i) > 0.,
                            "{} {:?}",
                            g.id,
                            f
                        );
                    }
                }
            }
        }
    }
}
