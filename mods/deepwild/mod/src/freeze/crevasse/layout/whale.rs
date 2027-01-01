//! The whales of a crevasse: old bones in the lake, or a whole one that froze in the lake or in a wall.
use super::*;
use crate::freeze::crevasse::plan::{PANE, PERCH, Whale};

/// Lamps in the ice around a whole whale: along it, and across the lake or up the wall.
const AROUND: [&[[i32; 2]]; 2] = [
    &[[-9, 4], [-8, 4], [-8, 5], [-3, -4], [-2, -4], [-2, -5], [4, 4], [5, 4], [1, 5]],
    &[
        [-10, 3], [-10, 4], [-9, 4], [8, 3], [9, 3], [9, 2], [-6, -4], [-5, -4], [3, -4], [4, -4], [4, -5], [1, 4], [2, 4],
    ],
];

impl Ravine {
    pub(super) fn whale(&mut self) {
        let Some(Whale { x, whole }) = self.plan.whale else { return };
        let Some(bed) = whole else { return self.bones(x) };
        let heart = match bed {
            Bed::Lake => self.breach(x),
            Bed::Wall => self.pane(x),
        };
        for (off, high) in bed.body() {
            let at = step(heart, *off);
            self.taken.insert(at);
            if *high > 0 {
                self.put(at, Hide(*high));
            }
        }
        self.set(heart, Tile::Whale(bed));
    }

    /// Ice that broke around a whale and froze again.
    fn breach(&mut self, x0: i32) -> At {
        let z0 = self.plan.mid(f64::from(x0), f64::from(LAKE)) as i32;
        for (a, b) in (-12..=11).flat_map(|a| (-6..=6).map(move |b| (a, b))) {
            let [x, z] = [x0 + a, z0 + b];
            if self.get([x, LAKE, z]) != Sheet {
                continue;
            }
            let [fa, fb] = [a, b].map(f64::from);
            // How far this place is from the side of the whale.
            let out = (fa * 0.3).hypot(fb - fa * 0.14) - 2.3;
            let n = self.luck.noise([f64::from(x) / 2.2, 1., f64::from(z) / 2.2], 21);
            // Nothing grows in front of it.
            if out < 3.5 {
                self.taken.extend((1..5).map(|up| [x, LAKE + up, z]));
            }
            let ice = |old: bool| Ice(if old { Old } else { Young });
            if out < 2.3 && n > 0.36 {
                self.set([x, LAKE, z], ice(n > 0.6));
            }
            // More of it is heaped up behind the head.
            let (near, least) = if a > -2 { (-0.5, 0.4) } else { (0., 0.6) };
            if out > near && out < 1.6 && n > least {
                self.put([x, LAKE + 1, z], ice(n > 0.66));
            }
            if a > -1 && out > -0.3 && out < 0.9 && n > 0.56 {
                self.put([x, LAKE + 2, z], Ice(Young));
            }
        }
        for [a, b] in AROUND[0] {
            let at = [x0 + a, LAKE, z0 + b];
            if matches!(self.get(at), Sheet | Ice(_)) {
                self.set(at, Lamp);
            }
        }
        [x0, LAKE + 1, z0]
    }

    /// Clear old ice in front of the wall opposite the shelf. It holds one side of a whale.
    fn pane(&mut self, x0: i32) -> At {
        let y0 = LAKE + PERCH;
        let wall = |x: i32| self.plan.mid(f64::from(x), f64::from(y0)) + self.half(f64::from(x), f64::from(y0));
        let z0 = ((x0 - 11..=x0 + 11).map(wall).sum::<f64>() / 23. - 2.5) as i32;
        let luck = self.luck;
        for (x, y) in (x0 - PANE + 2..=x0 + PANE).flat_map(|x| (LAKE + 1..y0 + 7).map(move |y| (x, y))) {
            let [fx, fy, fz] = [x, y, z0].map(f64::from);
            let edge = (f64::from(x - x0 - 1).abs() / 14.).max(f64::from((y - y0).max(0)) / 6.5);
            let rough = (luck.noise([fx / 3., fy / 3., 0.], 23) - 0.5) * if edge > 0.6 { 3. } else { 1.1 };
            // Near its edge it turns into the wall, and at its foot into the shore.
            let foot = f64::from((y0 - 3 - y).max(0)) * (0.35 + luck.noise([fx / 3., 0., 0.], 25));
            let front = fz + 0.2 + (edge - 0.72).max(0.) * 14. + rough - foot;
            for z in z0 - 16..SIZE[2] {
                let at = [x, y, z];
                let deep = f64::from(z);
                if deep < front {
                    if deep > front - 3. && self.get(at).rock() && edge < 0.8 && z < z0 {
                        self.set(at, Air);
                    }
                    if edge < 0.8 && deep > front - 3. {
                        self.taken.insert(at);
                    }
                } else if self.get(at) == Air || self.get(at).rock() && z < z0 + 4 {
                    let n = luck.noise([fx / 4., fy / 3., deep / 4.], 24);
                    self.set(at, Ice(if n <= 0.55 && y < y0 - 1 { Old } else { Young }));
                }
            }
        }
        for [a, b] in AROUND[1] {
            let shown = (z0 - 8..SIZE[2]).map(|z| [x0 + a, y0 + b, z]).find(|at| self.get(*at).solid());
            if let Some(at) = shown {
                self.set(at, Lamp);
            }
        }
        [x0, y0, z0]
    }

    /// An old one, twice as big as any today. The ice hides all but its back, so somebody can walk between the ribs.
    fn bones(&mut self, middle: i32) {
        let luck = self.luck;
        let z0 = round(self.plan.mid(f64::from(middle), f64::from(LAKE)));
        let mut put = |x: i32, y: i32, z: i32, tile: Tile| {
            let at = [middle + x, LAKE + y, z0 + z];
            if matches!(self.get(at), Air | Sheet | Water) {
                self.set(at, tile);
            }
        };
        // The spine is highest over the chest and sinks towards the tail.
        let spine = |x: i32| match x {
            ..=9 => round(5.2 - (f64::from(x) / 9.).powi(2) * 2.),
            _ => (3 - (x - 9) / 3).max(1),
        };
        for x in -10..18 {
            put(x, spine(x), 0, Bone(Axis::X));
        }
        for x in (-8_i32..=8).step_by(2) {
            let wide = if x.abs() > 6 { 3 } else { 4 };
            for side in [-1, 1] {
                // Of some ribs only a stump is left.
                let broken = luck.at(x, 41, side) < 0.2;
                let top = if broken { 2 } else { spine(x) };
                for k in 1..if broken { 1 } else { wide } {
                    put(x, top, side * k, Bone(Axis::Z));
                }
                for y in -1..top {
                    put(x, y, side * wide, Bone(Axis::Y));
                }
            }
        }
        // The long skull lies on the ice. Its lower jaw is frozen in.
        for x in -21..-10 {
            let wide = ((x + 22) / 3).min(2);
            for z in -wide..=wide {
                put(x, 1, z, Bone(Axis::X));
                if x > -15 {
                    put(x, 2, z, Bone(Axis::X));
                }
                if x > -13 && z.abs() < 2 {
                    put(x, 3, z, Bone(Axis::X));
                }
            }
            for side in [-1, 1] {
                put(x + 2, 0, side * (wide + 1), Bone(Axis::X));
            }
        }
        for (k, side) in (1..4).flat_map(|k| [(k, -1), (k, 1)]) {
            put(17 + k / 2, 1, side * k, Bone(Axis::Z));
        }
        // Crystals have grown in the ice between the bones.
        for [x, z] in [[-5, 1], [-4, 1], [-4, 2], [1, -1], [1, 0], [2, 0], [6, 2], [-16, -3], [-17, -3], [13, 1]] {
            put(x, 0, z, Lamp);
        }
    }
}
