//! Finds ways over the ground, the walls and the roof, and around the edges of beams. A place to stand on is a free cell
//! and the side of it that is solid. Nothing here knows about the game.
use super::trail::{Key, V, add, dot, key, long, mix, unit};
use crate::Pos;
use std::collections::{HashMap, HashSet, VecDeque};

/// The directions in which a back can point.
pub const SIX: [Pos; 6] = [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
pub const DOWN: u8 = 1;

/// A free cell, and the direction away from the rock that it stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seat {
    pub cell: Pos,
    pub back: u8,
}

pub fn step(a: Pos, b: Pos, n: i32) -> Pos {
    [0, 1, 2].map(|i| a[i] + b[i] * n)
}
fn float(a: Pos) -> V {
    a.map(f64::from)
}

impl Seat {
    pub fn normal(self) -> V {
        float(SIX[usize::from(self.back)])
    }
    /// The middle of the face that it stands on.
    pub fn at(self) -> V {
        add(float(self.cell).map(|v| v + 0.5), self.normal(), -0.5)
    }
    /// The seat under a place on a trail.
    pub fn under(Key { at, back }: Key) -> Self {
        let side = |n: &usize| dot(back, float(SIX[*n]));
        let best = (0..6).max_by(|a, b| side(a).total_cmp(&side(b))).unwrap_or(0);
        Self { cell: add(at, float(SIX[best]), 0.3).map(|v| v.floor() as i32), back: best as u8 }
    }
    /// Itself, and the seats around it on the same plane if `wide`.
    pub fn beside(self, wide: bool) -> impl Iterator<Item = Self> {
        let more = (0..6).filter(move |way| wide && way / 2 != self.back / 2);
        std::iter::once(self).chain(more.map(move |way| Self { cell: step(self.cell, SIX[usize::from(way)], 1), ..self }))
    }
    fn rock(self) -> Pos {
        step(self.cell, SIX[usize::from(self.back)], -1)
    }
}

/// What the cells of the world are, each asked for once.
pub struct Rock<F> {
    ask: F,
    known: HashMap<Pos, Cell>,
    /// Where its own body lies. It doesn't walk over itself.
    pub taken: HashSet<Seat>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Free,
    Solid,
    /// It neither walks here nor on this: water, lava, half blocks and what isn't loaded.
    Shut,
}

impl<F: FnMut(Pos) -> Cell> Rock<F> {
    pub fn new(ask: F) -> Self {
        Self { ask, known: HashMap::new(), taken: HashSet::new() }
    }
    pub fn cell(&mut self, pos: Pos) -> Cell {
        let Self { ask, known, .. } = self;
        *known.entry(pos).or_insert_with(|| ask(pos))
    }
    fn free(&mut self, pos: Pos) -> bool {
        self.cell(pos) == Cell::Free
    }
    pub fn holds(&mut self, seat: Seat) -> bool {
        self.free(seat.cell) && self.cell(seat.rock()) == Cell::Solid
    }
    /// Where one can go from a seat: on, up a wall, or around an edge.
    fn next(&mut self, seat: Seat) -> Vec<Seat> {
        let mut all = Vec::with_capacity(4);
        for way in (0..6).filter(|way| way / 2 != seat.back / 2) {
            let d = SIX[usize::from(way)];
            let ahead = step(seat.cell, d, 1);
            let next = match self.cell(ahead) {
                Cell::Shut => continue,
                Cell::Solid => Seat { cell: seat.cell, back: way ^ 1 },
                Cell::Free => {
                    let on = Seat { cell: ahead, back: seat.back };
                    match self.cell(on.rock()) {
                        Cell::Solid => on,
                        Cell::Free => Seat { cell: on.rock(), back: way },
                        Cell::Shut => continue,
                    }
                }
            };
            if !self.taken.contains(&next) {
                all.push(next);
            }
        }
        all
    }
    /// The seat closest to a place, and rather one where the back stays on its side.
    pub fn nearest(&mut self, at: V, back: V, far: i32) -> Option<Seat> {
        let middle = at.map(|v| v.floor() as i32);
        let wide = far * 2 + 1;
        let mut best: Option<(f64, Seat)> = None;
        for n in 0..wide * wide * wide {
            let cell = step(middle, [n % wide - far, n / wide % wide - far, n / wide / wide - far], 1);
            for side in 0..6 {
                let seat = Seat { cell, back: side };
                let d = long(add(seat.at(), at, -1.)) + (1. - dot(seat.normal(), back)) * 0.5;
                if best.is_none_or(|b| d < b.0) && self.holds(seat) {
                    best = Some((d, seat));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Whether nothing solid is between two places.
    pub fn clear(&mut self, a: V, b: V) -> bool {
        let gap = long(add(b, a, -1.));
        let steps = (gap / 0.2).ceil().max(1.) as i32;
        (0..=steps).all(|i| self.cell(mix(a, b, f64::from(i) / f64::from(steps)).map(|v| v.floor() as i32)) != Cell::Solid)
    }
    /// Goes outwards from a seat and returns the way to the seat with the best score. `score` gets each seat and how many
    /// steps away it is, and answers nothing for a seat that won't do.
    pub fn way(&mut self, from: Seat, most: usize, mut score: impl FnMut(&mut Self, Seat, usize) -> Option<f64>) -> Option<Vec<Seat>> {
        let mut seen = HashMap::from([(from, (from, 0))]);
        let mut queue = VecDeque::from([from]);
        let mut best: Option<(f64, Seat)> = None;
        while let Some(seat) = queue.pop_front() {
            let steps = seen[&seat].1;
            if let Some(v) = score(self, seat, steps)
                && best.is_none_or(|b| v > b.0)
            {
                best = Some((v, seat));
            }
            if seen.len() >= most {
                continue;
            }
            for next in self.next(seat) {
                seen.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    (seat, steps + 1)
                });
            }
        }
        let mut way = vec![best?.1];
        while way[way.len() - 1] != from {
            way.push(seen[&way[way.len() - 1]].0);
        }
        way.reverse();
        Some(way)
    }
}

/// A line along seats. Steps on one plane become a straight line, and it keeps off the edges that it goes around.
pub fn line(way: &[Seat]) -> Vec<Key> {
    let level = |a: Seat, b: Seat| {
        let axis = usize::from([1, 0, 2][usize::from(a.back / 2)] as u8);
        a.back == b.back && a.cell[axis] == b.cell[axis]
    };
    let mut keys = Vec::new();
    for (i, seat) in way.iter().enumerate() {
        // The mean of its neighbours on the same plane, as many on each side.
        let even = |n: usize| i >= n && i + n < way.len() && (1..=n).all(|k| level(way[i - k], *seat) && level(way[i + k], *seat));
        let n = [3, 2, 1].into_iter().find(|n| even(*n)).unwrap_or(0);
        let mut at = [0.; 3];
        for other in &way[i - n..=i + n] {
            at = add(at, other.at(), 1. / (2 * n + 1) as f64);
        }
        keys.push(key(at, seat.normal()));
        if let Some(next) = way.get(i + 1)
            && next.back != seat.back
        {
            let back = unit(add(seat.normal(), next.normal(), 1.));
            // Around an edge the cell changes, and in a corner it stays.
            let edge = next.cell != seat.cell;
            let corner = if edge {
                add(seat.at(), next.normal(), 0.5)
            } else {
                add(add(float(seat.cell).map(|v| v + 0.5), seat.normal(), -0.5), next.normal(), -0.5)
            };
            keys.push(key(add(corner, back, if edge { 0.3 } else { 0.7 }), back));
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A room of 20 by 10 by 20 blocks with a beam across it.
    fn room() -> Rock<impl FnMut(Pos) -> Cell> {
        Rock::new(|[x, y, z]| {
            let inside = (0..20).contains(&x) && (0..10).contains(&y) && (0..20).contains(&z);
            let beam = (4..6).contains(&y) && (9..12).contains(&z);
            if inside && !beam { Cell::Free } else { Cell::Solid }
        })
    }

    #[test]
    fn it_walks_up_the_wall_to_the_roof() {
        let mut rock = room();
        let from = Seat { cell: [5, 0, 5], back: 0 };
        let way = rock.way(from, 5000, |_, seat, steps| (seat == Seat { cell: [5, 9, 5], back: DOWN }).then(|| -(steps as f64))).unwrap();
        assert!(way.len() > 15 && way.len() < 30, "{}", way.len());
        assert!(way.iter().all(|seat| rock.holds(*seat)));
    }

    #[test]
    fn it_goes_all_around_a_beam() {
        let mut rock = room();
        let top = Seat { cell: [8, 6, 10], back: 0 };
        let below = Seat { cell: [8, 3, 10], back: DOWN };
        let way = rock.way(top, 5000, |_, seat, _| (seat == below).then_some(1.)).unwrap();
        assert_eq!(way.len(), 6);
        // The line never goes through the beam.
        let keys = line(&way);
        let trail = super::super::trail::Trail::new(&keys);
        let mut s = 0.;
        while s < trail.end() {
            let [x, y, z] = trail.at(s).at;
            assert!(!(4.1..5.9).contains(&y) || !(9.1..11.9).contains(&z), "{x} {y} {z}");
            s += 0.1;
        }
    }

    #[test]
    fn it_turns_around_beside_itself() {
        let mut rock = room();
        let seat = |x, z| Seat { cell: [x, 9, z], back: DOWN };
        rock.taken = (1..10).map(|x| Seat::under(key(seat(x, 5).at(), [0., -1., 0.]))).collect();
        assert!(rock.taken.contains(&seat(4, 5)));
        let way = rock.way(seat(10, 5), 5000, |_, to, steps| (to == seat(3, 6)).then_some(-(steps as f64))).unwrap();
        assert!(way.iter().all(|seat| !rock.taken.contains(seat)), "{way:?}");
    }

    #[test]
    fn steps_become_a_straight_line() {
        let way: Vec<Seat> = (0..20).map(|i| Seat { cell: [(i + 1) / 2, 0, i / 2], back: 0 }).collect();
        let keys = line(&way);
        for two in keys[4..16].windows(2) {
            let d = unit(add(two[1].at, two[0].at, -1.));
            assert!((d[0] - d[2]).abs() < 0.35, "{d:?}");
        }
    }

    #[test]
    fn the_nearest_seat_keeps_the_side_of_the_back() {
        let down = [0., -1., 0.];
        assert_eq!(room().nearest([5.5, 9.4, 5.5], down, 2), Some(Seat { cell: [5, 9, 5], back: DOWN }));
        assert_eq!(room().nearest([0.4, 9.6, 5.5], [1., 0., 0.], 2), Some(Seat { cell: [0, 9, 5], back: 2 }));
        assert_eq!(room().nearest([5.5, 20., 5.5], down, 2), None);
    }

    #[test]
    fn a_beam_hides_what_is_above_it() {
        assert!(!room().clear([5.5, 2., 10.5], [5.5, 8., 10.5]));
        assert!(room().clear([5.5, 2., 5.5], [8.5, 8., 7.5]));
    }
}
