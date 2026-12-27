type Point = [f64; 3];
pub(crate) const DIR: [[f64; 3]; 4] = [[0., 0., 1.], [-1., 0., 0.], [0., 0., -1.], [1., 0., 0.]];
pub(crate) const MISSING: i32 = i32::MAX;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crawl {
    pub dir: u8,
    pub side: u8,
    pub planes: [i32; 5],
}
pub(crate) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
impl Crawl {
    pub fn yaw(self) -> f32 {
        f32::from(self.dir) * 90.
    }

    // Sample one plate along the rounded corners of the route. Work in a
    // vertical plane with axes (local forward, world up). Keep world positions
    // in doubles to avoid jitter far from the origin.
    pub fn plate(self, pos: Point, offset: f64, height: f64) -> [f32; 3] {
        let here = [dot(pos, DIR[self.dir as usize]), pos[1]];
        let axis = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]];
        let project = |s: usize| {
            let a = axis[s % 4];
            here[0] * a[0] + here[1] * a[1]
        };
        let inset = 0.7;
        let radius = 0.42;
        let arc = std::f64::consts::FRAC_PI_2 * radius;
        let mut s = self.side as usize;
        let half = if s % 2 == 0 { 0.67 } else { 0.485 };
        let center = project(s) + [0., 0.485, 0., -0.485][s % 4];
        let mut along = center + offset;
        // Put both sides of a turn at the midpoint of the same arc when
        // the hitbox touches the two faces, even with a non-square hitbox.
        let ease = |d: f64| (1. - d.max(0.) / 1.35).max(0.) * (arc / 2. + half - inset);
        if s > 0 {
            along -= ease(center + f64::from(self.planes[s - 1]) - half)
        }
        if s < 4 {
            along += ease(f64::from(self.planes[s + 1]) - center - half)
        }
        // Walk backwards through any corners between the thorax and tail.
        while s > 0 {
            let start = -f64::from(self.planes[s - 1]) + inset;
            if along >= start {
                break;
            }
            let back = start - along;
            s -= 1;
            along = f64::from(self.planes[s + 1]) - inset + arc - back;
        }
        let mut normal = f64::from(self.planes[s]) - height;
        let mut angle = 0.;
        if s < 4 && self.planes[s + 1] != MISSING {
            let end = f64::from(self.planes[s + 1]) - inset;
            if along > end {
                angle = ((along - end) / radius).min(std::f64::consts::FRAC_PI_2);
                normal = f64::from(self.planes[s]) - inset + (inset - height) * angle.cos()
                    - (along - end - arc).max(0.);
                along = end + (inset - height) * angle.sin();
            }
        }
        let a = axis[s % 4];
        let b = axis[(s + 3) % 4];
        let local = |i: usize| (a[i] * along + b[i] * normal - here[i]) as f32;
        [
            local(0),
            local(1),
            -(s as f32 * std::f32::consts::FRAC_PI_2 + angle as f32),
        ]
    }
}
