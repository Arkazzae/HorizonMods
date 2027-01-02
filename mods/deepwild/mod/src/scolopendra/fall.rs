//! How a dead one falls: it lets go of the rock from the head to the tail and comes down like a chain, over ledges and
//! onto its back. Nothing here knows about the game.
use super::trail::{MIDDLE, RING, Stand, V, add, long, mix, square, sub, unit};

/// Ticks for which it still holds on, and how much later each ring lets go than the one before it.
const HOLDS: f64 = 7.;
const LATER: f64 = 0.5;
/// Steps in a tick, and blocks that something falls faster in each.
const STEPS: i32 = 4;
const PULL: f64 = 22. / (20. * STEPS as f64 * 20. * STEPS as f64);
/// How far the joints stay from rock.
const THICK: f64 = 0.24;
/// The length of the head, and how close the ends of two rings come when they bend.
const HEAD: f64 = 9. / 16.;
const BENDS: f64 = RING * 1.5;

pub struct Fall {
    /// The brow, the neck and every joint behind it, now and a step ago.
    at: Vec<V>,
    last: Vec<V>,
    /// Where they were a tick ago, and when the last tick was.
    before: Vec<V>,
    ticked: f64,
    since: f64,
    /// The side that each part has its back on.
    backs: Vec<V>,
}

impl Fall {
    pub fn new(stands: &[Stand], now: f64) -> Self {
        let middle = |stand: &Stand| add(stand.at, stand.back, MIDDLE);
        let head = stands[0];
        let mut at = vec![add(middle(&head), head.way, HEAD), middle(&head)];
        at.extend(stands[1..].iter().map(|stand| add(middle(stand), stand.way, -RING / 2.)));
        Self { last: at.clone(), before: at.clone(), at, ticked: now, since: now, backs: stands.iter().map(|stand| stand.back).collect() }
    }

    /// One tick. `solid` says whether a place is in rock.
    pub fn tick(&mut self, now: f64, mut solid: impl FnMut(V) -> bool) {
        if now <= self.ticked {
            return;
        }
        self.ticked = now;
        self.before.clone_from(&self.at);
        let holds = |i: usize| now - self.since < HOLDS + LATER * i as f64;
        for _ in 0..STEPS {
            let old = self.at.clone();
            let mut want = old.clone();
            for i in (0..want.len()).filter(|i| !holds(*i)) {
                let speed = sub(old[i], self.last[i]).map(|v| v * 0.985);
                want[i] = add(add(old[i], speed, 1.), [0., -PULL, 0.], 1.);
            }
            for _ in 0..8 {
                for far in [1, 2] {
                    for i in 0..want.len() - far {
                        let (a, b) = (want[i], want[i + far]);
                        let gap = long(sub(b, a));
                        let length = if far == 2 { BENDS } else if i == 0 { HEAD } else { RING };
                        if far == 2 && gap >= length {
                            continue;
                        }
                        let (loose_a, loose_b) = (f64::from(!holds(i)), f64::from(!holds(i + far)));
                        let share = (gap - length) / (loose_a + loose_b).max(1.);
                        let way = unit(sub(b, a));
                        want[i] = add(a, way, share * loose_a);
                        want[i + far] = add(b, way, -share * loose_b);
                    }
                }
            }
            for i in 0..want.len() {
                let mut at = old[i];
                // Whatever is in the rock already may come out of it.
                let stuck = solid(at);
                for axis in [1, 0, 2] {
                    let mut to = at;
                    to[axis] = want[i][axis];
                    let mut edge = to;
                    edge[axis] += THICK * (to[axis] - at[axis]).signum();
                    if stuck || to[axis] == at[axis] || !solid(edge) {
                        at = to;
                    } else if axis == 1 {
                        // It drags over the ground.
                        for side in [0, 2] {
                            want[i][side] = old[i][side] + (want[i][side] - old[i][side]) * 0.6;
                        }
                    }
                }
                (self.last[i], self.at[i]) = (old[i], at);
            }
        }
        // It rolls over onto its back.
        for (i, back) in self.backs.iter_mut().enumerate() {
            let roll = if holds(i + 1) { 0. } else { 0.12 };
            *back = square([0.; 3], add(*back, [0., -1., 0.], roll), sub(self.at[i], self.at[i + 1])).back;
        }
    }

    /// The head, the rings and the tail at a time.
    pub fn stands(&self, now: f64) -> Vec<Stand> {
        let t = (now - self.ticked).clamp(0., 1.);
        let at: Vec<V> = self.before.iter().zip(&self.at).map(|(a, b)| mix(*a, *b, t)).collect();
        let parts = self.backs.iter().enumerate().map(|(i, back)| {
            let middle = if i == 0 { at[1] } else { mix(at[i], at[i + 1], 0.5) };
            let stand = square(middle, *back, sub(at[i], at[i + 1]));
            Stand { at: add(middle, stand.back, -MIDDLE), ..stand }
        });
        parts.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::trail::{RINGS, Trail, dot, key};
    use super::*;

    /// Under a roof at 10, with half of it hanging down, over a floor at 0 with a ledge of 3 blocks.
    fn falls(ticks: i32) -> Fall {
        let under = [0., -1., 0.];
        let mut keys: Vec<_> = (0..12).map(|x| key([f64::from(x), 10., 0.5], under)).collect();
        keys.extend([key([11.9, 9.3, 0.5], [-0.8, -0.6, 0.]), key([12., 8., 0.5], [-1., 0., 0.]), key([12., 5., 0.5], [-1., 0., 0.])]);
        let trail = Trail::new(&keys);
        let mut fall = Fall::new(&trail.chain(trail.end()), 0.);
        for tick in 1..=ticks {
            fall.tick(f64::from(tick), |[x, y, _]| y < 0. || y > 10. || (x < 8. && y < 3.));
        }
        fall
    }

    #[test]
    fn it_holds_on_for_a_moment() {
        let (before, after) = (falls(0), falls(5));
        assert!(before.at.iter().zip(&after.at).all(|(a, b)| long(sub(*a, *b)) < 0.02));
    }

    #[test]
    fn it_lies_on_the_ground_in_one_piece() {
        for ticks in [10, 16, 24, 40, 70] {
            let fall = falls(ticks);
            assert_eq!(fall.stands(f64::from(ticks)).len(), RINGS + 2);
            for two in fall.at[1..].windows(2) {
                let gap = long(sub(two[0], two[1]));
                assert!((gap - RING).abs() < 0.12, "{ticks}: {gap}");
            }
        }
        let fall = falls(70);
        for (i, at) in fall.at.iter().enumerate() {
            let ground = if at[0] < 8. { 3. } else { 0. };
            assert!(at[1] > ground - 0.01 && at[1] < 3.9, "{i}: {at:?}");
            assert!(long(sub(*at, fall.before[i])) < 0.05, "{i} still moves");
        }
        let down = fall.stands(70.).iter().filter(|stand| dot(stand.back, [0., -1., 0.]) > 0.6).count();
        assert!(down > RINGS * 2 / 3, "{down}");
    }
}
