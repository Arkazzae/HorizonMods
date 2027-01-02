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
/// From one joint of the body to the next. The first one is where the head begins.
pub const RING: f64 = 9. / 16.;
pub const BODY: f64 = RING * (RINGS + 1) as f64;
/// How high the joints are above the belly: in the middle of the plates, so that a bend opens as little as possible.
pub const MIDDLE: f64 = 5.25 / 16.;
/// How far the spine cuts its corners, and in how many steps to each side it looks at the trail for that.
const EASE: f64 = 1.;
const LOOKS: i32 = 6;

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
        square(at, back, sub(self.at(s + 0.24).at, self.at(s - 0.24).at))
    }
    /// The line that the joints are on, and the side of the back there. It goes around corners in a bow, and the back
    /// turns over as slowly.
    fn spine(&self, s: f64) -> Key {
        let (mut at, mut back, mut all) = ([0.; 3], [0.; 3], 0.);
        for n in -LOOKS..=LOOKS {
            let t = f64::from(n) / f64::from(LOOKS + 1);
            let share = 1. - t * t;
            let here = self.at(s + t * EASE);
            at = add(at, add(here.at, here.back, MIDDLE), share);
            back = add(back, here.back, share);
            all += share;
        }
        key(at.map(|v| v / all), back.map(|v| v / all))
    }
    /// The head, the rings and the tail when the head is at a place. Each hangs on the one before it like the links of a
    /// chain: wherever the trail bends, the end of one is the beginning of the next.
    pub fn chain(&self, s: f64) -> Vec<Stand> {
        let mut joint = self.spine(s);
        let mut stands = Vec::with_capacity(RINGS + 2);
        // The neck bends more than the body: the head looks almost where the trail leads.
        let ahead = self.stand(s);
        let bow = unit(sub(self.spine(s + 0.2).at, joint.at));
        let first = square(joint.at, add(unit(joint.back), ahead.back, 2.), add(bow, ahead.way, 2.));
        stands.push(Stand { at: add(joint.at, first.back, -MIDDLE), ..first });
        let mut from = s;
        for _ in 0..=RINGS {
            // The first place behind the joint that is as far from it as a ring is long.
            let (mut near, mut gap) = (from, 0.);
            let mut next = joint;
            while gap < RING {
                let far = near - STEP / 2.;
                let there = self.spine(far);
                let wide = long(sub(there.at, joint.at));
                if wide >= RING || from - far > RING * 4. {
                    let t = ((RING - gap) / (wide - gap).max(1e-6)).clamp(0., 1.);
                    near += (far - near) * t;
                    next = self.spine(near);
                    break;
                }
                (near, gap, next) = (far, wide, there);
            }
            let middle = mix(joint.at, next.at, 0.5);
            let stand = square(middle, add(joint.back, next.back, 1.), sub(joint.at, next.at));
            stands.push(Stand { at: add(middle, stand.back, -MIDDLE), ..stand });
            (from, joint) = (near, next);
        }
        stands
    }
}

/// A stand with its back as close to the given side as its way allows.
pub fn square(at: V, back: V, way: V) -> Stand {
    let way = unit(way);
    let mut flat = add(back, way, -dot(back, way));
    if long(flat) < 0.05 {
        flat = cross(way, [0.31, 0., 0.95]);
    }
    let back = unit(flat);
    Stand { at, left: cross(back, way), back, way }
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
        assert!((BODY - 11.8).abs() < 0.1);
    }

    /// The end of each part is where the next one begins, and no joint breaks, in every corner that a way can have.
    #[test]
    fn it_hangs_together_in_every_corner() {
        let wall = |y: f64| key([20., 64. + y, 0.], [-1., 0., 0.]);
        let mut trail = straight();
        trail.extend(&[key([19.6, 64.5, 0.], [-0.7, 0.7, 0.]), wall(2.), wall(4.), wall(6.), wall(8.)]);
        // Around an edge, onto what is above, and back down in the air.
        trail.extend(&[key([20.2, 72.3, 0.], [-0.7, 0.7, 0.]), key([22., 72.5, 0.], UP), key([26., 72.5, 0.], UP)]);
        trail.extend(&[key([27., 73., 1.], UP), key([26., 74., 2.], UP), key([20., 74., 2.], UP)]);
        let mut s = BODY;
        while s < trail.end() {
            let chain = trail.chain(s);
            assert_eq!(chain.len(), RINGS + 2);
            for (i, two) in chain.windows(2).enumerate() {
                let joint = |stand: Stand, by: f64| add(add(stand.at, stand.back, MIDDLE), stand.way, by);
                let hind = if i == 0 { 0. } else { -RING / 2. };
                let gap = long(sub(joint(two[0], hind), joint(two[1], RING / 2.)));
                assert!(gap < 0.03, "{s} {i}: {gap}");
                assert!(dot(two[0].way, two[1].way) > 0.2, "{s} {i}: {two:?}");
            }
            s += 0.1;
        }
    }
}
