//! A short length of hanging lights. Same Verlet integration and coupled link
//! constraints as the winter world's hook-to-hook ropes, in local coordinates.
pub type Point = [f32; 3];
pub const STEP: f32 = 1. / 120.;
pub const LINKS: usize = 4;

pub struct Rope {
    pub at: Vec<Point>,
    was: Vec<Point>,
    ease: Vec<f32>,
    link: f32,
}

fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn long(a: Point) -> f32 {
    dot(a, a).sqrt()
}

impl Rope {
    pub fn width(&self) -> usize {
        (self.at.len() - 1) / LINKS
    }

    pub fn new(width: usize) -> Self {
        Self::between(width, [width as f32, 0., 0.])
    }

    pub fn between(width: usize, end: Point) -> Self {
        let mut rope = Self::guide(width, end);
        for _ in 0..180 {
            rope.step();
        }
        rope
    }
    pub fn guide(width: usize, end: Point) -> Self {
        let n = width * LINKS;
        let distance = long(end);
        let length = distance * 1.036;
        let sag = (0.375 * distance * (length - distance)).sqrt();
        let at: Vec<_> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                [end[0] * t, end[1] * t - sag * 4. * t * (1. - t), end[2] * t]
            })
            .collect();
        let mut ease = vec![1.; n + 1];
        ease[0] = 0.;
        ease[n] = 0.;
        Self {
            was: at.clone(),
            at,
            ease,
            link: length / n as f32,
        }
    }

    pub fn jostle(&mut self, block: usize) {
        let middle = block * LINKS + LINKS / 2;
        let [x, _, z] = *self.at.last().unwrap();
        let length = x.hypot(z).max(0.01);
        for i in middle - 1..=middle + 1 {
            self.was[i][0] = self.at[i][0] + STEP * 1.7 * z / length;
            self.was[i][2] = self.at[i][2] - STEP * 1.7 * x / length;
            self.was[i][1] = self.at[i][1] - STEP * 0.9;
        }
    }

    pub fn step(&mut self) {
        for i in 1..self.at.len() - 1 {
            let now = self.at[i];
            for (k, v) in now.iter().enumerate() {
                self.at[i][k] += (v - self.was[i][k]) * 0.977;
            }
            self.at[i][1] -= 8. * STEP * STEP;
            self.was[i] = now;
        }
        for _ in 0..3 {
            self.pull();
        }
    }

    /// Gives every link its length back, all of them at once: the pulls in the links are the solution of a system where
    /// each one only knows its two neighbours. Going link by link instead, a long rope would stretch like rubber.
    fn pull(&mut self) {
        let n = self.at.len() - 1;
        let mut way = Vec::with_capacity(n);
        let mut off = Vec::with_capacity(n);
        for pair in self.at.windows(2) {
            let d = sub(pair[1], pair[0]);
            let l = long(d).max(1e-6);
            way.push(d.map(|v| v / l));
            off.push(l - self.link);
        }
        let (mut next, mut pull) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let (a, b) = (self.ease[i], self.ease[i + 1]);
            let before = if i > 0 {
                -a * dot(way[i - 1], way[i])
            } else {
                0.0
            };
            let after = if i + 1 < n {
                -b * dot(way[i], way[i + 1])
            } else {
                0.0
            };
            let (was_next, was_pull) = if i > 0 {
                (next[i - 1], pull[i - 1])
            } else {
                (0.0, 0.0)
            };
            let whole = a + b + 0.004 - before * was_next;
            next[i] = after / whole;
            pull[i] = (off[i] - before * was_pull) / whole;
        }
        for i in (0..n.saturating_sub(1)).rev() {
            pull[i] -= next[i] * pull[i + 1];
        }
        for (i, way) in way.iter().enumerate() {
            for (k, along) in way.iter().enumerate() {
                self.at[i][k] += self.ease[i] * pull[i] * along;
                self.at[i + 1][k] -= self.ease[i + 1] * pull[i] * along;
            }
        }
    }
}

#[test]
fn span_hangs_and_responds_without_moving_the_hooks() {
    for width in 1..=8 {
        let mut rope = Rope::new(width);
        let mid = width * LINKS / 2;
        assert!(rope.at[mid][1] < -0.08 * width as f32);
        rope.jostle(width / 2);
        for _ in 0..12 {
            rope.step();
        }
        assert!(rope.at[width / 2 * LINKS + 2][2] > 0.02);
        for _ in 0..480 {
            rope.step();
        }
        assert!(rope.at.iter().all(|p| p[2].abs() < 0.005));
        assert_eq!(rope.at[0], [0.; 3]);
        assert_eq!(rope.at[mid * 2], [width as f32, 0., 0.]);
        for pair in rope.at.windows(2) {
            assert!((long(sub(pair[1], pair[0])) - rope.link).abs() < 0.001);
        }
    }
}

#[test]
fn angled_and_vertical_strands_keep_both_supports_pinned() {
    for end in [
        [0., 1., 0.],
        [0., -7., 0.],
        [3., -4., 5.],
        [-8., 3., -12.],
        [0., 0., 16.],
        [crate::interactive::MAX_SPAN, 0., 0.],
    ] {
        let width = long(end).round() as usize;
        let mut rope = Rope::between(width, end);
        let middle = width * LINKS / 2;
        if end[0] != 0. || end[2] != 0. {
            assert!(rope.at[middle][1] < end[1] * 0.5);
        }
        rope.jostle(width / 2);
        for _ in 0..240 {
            rope.step();
        }
        assert_eq!(rope.at[0], [0.; 3]);
        assert_eq!(rope.at[width * LINKS], end);
        assert!(rope.at.iter().flatten().all(|v| v.is_finite()));
    }
}
