//! The way of the head, which the rings follow. The server lays it and the client draws the body along it, so both read it
//! from here. Lengths are blocks. Nothing here knows about the game.
pub type V = [f64; 3];

pub fn add(a: V, b: V, t: f64) -> V {
    [0, 1, 2].map(|i| a[i] + b[i] * t)
}
pub fn sub(a: V, b: V) -> V {
    add(a, b, -1.)
}
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn long(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V) -> V {
    let l = long(a).max(1e-9);
    a.map(|v| v / l)
}
pub fn mix(a: V, b: V, t: f64) -> V {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A place that the belly touches, and the side that the back is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub at: V,
    pub back: V,
}
pub fn key(at: V, back: V) -> Key {
    Key { at, back }
}

/// How far the points of a trail are apart.
pub const STEP: f64 = 0.25;
pub const RINGS: usize = 20;
/// How far behind the neck the first ring is, and one ring behind the other.
pub const NECK: f64 = 5. / 16.;
pub const RING: f64 = 9. / 16.;
pub const BODY: f64 = NECK + RING * (RINGS + 1) as f64;

/// Points at equal distances. Their numbers stay the same when the first ones are forgotten.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trail {
    first: i64,
    points: Vec<Key>,
}

/// One ring on the trail: where it is, and the sides of its body.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub at: V,
    pub left: V,
    pub back: V,
    pub way: V,
}

impl Trail {
    pub fn new(keys: &[Key]) -> Self {
        let mut trail = Self::default();
        trail.extend(keys);
        trail
    }
    pub fn from_points(first: i64, points: Vec<Key>) -> Self {
        Self { first, points }
    }
    pub fn first(&self) -> i64 {
        self.first
    }
    pub fn points(&self) -> &[Key] {
        &self.points
    }
    pub fn start(&self) -> f64 {
        self.first as f64 * STEP
    }
    pub fn end(&self) -> f64 {
        (self.first + self.points.len() as i64 - 1).max(self.first) as f64 * STEP
    }

    /// Goes on through more places in one smooth line. What is laid already stays as it is.
    pub fn extend(&mut self, keys: &[Key]) {
        let (Some(first), Some(last)) = (keys.first(), keys.last()) else { return };
        let mut all = match self.points.len() {
            0 => vec![*first],
            n => vec![self.points[n.saturating_sub(3)], self.points[n - 1]],
        };
        all.extend(keys);
        all.push(*last);
        let mut fine = Vec::new();
        for w in all.windows(4) {
            for k in 0..12 {
                let t = f64::from(k) / 12.;
                let at = [0, 1, 2].map(|i| {
                    let [a, b, c, d] = [0, 1, 2, 3].map(|n: usize| w[n].at[i]);
                    0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t)
                });
                fine.push(key(at, mix(w[1].back, w[2].back, smooth(t))));
            }
        }
        fine.push(*last);
        if self.points.is_empty() {
            self.points.push(fine[0]);
        }
        let mut from = self.points[self.points.len() - 1].at;
        let mut left = STEP;
        for next in fine {
            let mut gap = long(sub(next.at, from));
            while gap >= left {
                from = add(from, unit(sub(next.at, from)), left);
                self.points.push(key(from, next.back));
                gap = long(sub(next.at, from));
                left = STEP;
            }
            left -= gap;
            from = next.at;
        }
    }
    /// Forgets everything after a place, so that the head can go on from there.
    pub fn cut(&mut self, s: f64) {
        let kept = ((s / STEP).ceil() as i64 - self.first + 1).max(2) as usize;
        self.points.truncate(kept);
    }
    /// Forgets what the tail has left behind.
    pub fn forget(&mut self, s: f64) {
        let gone = (((s / STEP).floor() as i64 - self.first).max(0) as usize).min(self.points.len().saturating_sub(2));
        self.points.drain(..gone);
        self.first += gone as i64;
    }
    /// Goes straight on past both ends.
    pub fn at(&self, s: f64) -> Key {
        match self.points.len() {
            0 => return key([0.; 3], [0., 1., 0.]),
            1 => return self.points[0],
            _ => {}
        }
        let f = s / STEP - self.first as f64;
        let i = (f.floor().max(0.) as usize).min(self.points.len() - 2);
        let t = f - i as f64;
        let [a, b] = [self.points[i], self.points[i + 1]];
        key(mix(a.at, b.at, t), mix(a.back, b.back, t.clamp(0., 1.)))
    }
    pub fn stand(&self, s: f64) -> Stand {
        let Key { at, back } = self.at(s);
        let way = unit(sub(self.at(s + 0.24).at, self.at(s - 0.24).at));
        let mut flat = add(back, way, -dot(back, way));
        if long(flat) < 0.05 {
            flat = cross(way, [0.31, 0., 0.95]);
        }
        let back = unit(flat);
        Stand { at, left: cross(back, way), back, way }
    }
    /// Where the rings are when the head is at a place, the tail last.
    pub fn rings(s: f64) -> impl Iterator<Item = f64> {
        (0..=RINGS).map(move |i| s - NECK - RING * i as f64 - if i == RINGS { 0.06 } else { 0. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: V = [0., 1., 0.];
    fn straight() -> Trail {
        Trail::new(&(0..20).map(|x| key([f64::from(x), 64., 0.], UP)).collect::<Vec<_>>())
    }

    #[test]
    fn points_are_evenly_apart() {
        let mut trail = straight();
        assert!((trail.end() - 19.).abs() < STEP);
        trail.extend(&[key([20., 64., 1.], UP), key([20., 66., 2.], [-1., 0., 0.])]);
        for two in trail.points.windows(2) {
            let gap = long(sub(two[1].at, two[0].at));
            assert!((gap - STEP).abs() < 0.03, "{gap}");
        }
    }

    #[test]
    fn what_is_laid_stays_when_the_ends_change() {
        let mut trail = straight();
        let before = trail.at(9.3);
        trail.cut(15.);
        trail.extend(&[key([16., 64., 3.], UP)]);
        trail.forget(6.);
        assert_eq!(trail.at(9.3), before);
        assert!((trail.start() - 6.).abs() < 1e-9 && trail.end() > 17.);
        // The tail may hang over the start of the trail.
        assert!((trail.at(5.).at[0] - 5.).abs() < 0.01);
    }

    #[test]
    fn a_ring_stands_square_on_its_way() {
        let mut trail = straight();
        trail.extend(&[key([20., 65., 0.], [-0.7, 0.7, 0.]), key([20., 68., 0.], [-1., 0., 0.])]);
        let mut s = 0.;
        while s < trail.end() {
            let Stand { left, back, way, .. } = trail.stand(s);
            for (a, b) in [(left, back), (back, way), (way, left)] {
                assert!(dot(a, b).abs() < 1e-6, "{s}");
            }
            assert!([left, back, way].iter().all(|v| (long(*v) - 1.).abs() < 1e-6));
            s += 0.1;
        }
        assert!((BODY - 12.1).abs() < 0.1);
    }
}
