//! Ways over rock for somebody who walks on floors, walls and ceilings alike, and the little maths of points that goes
//! with them. A node of a way is a free block and the side on which it has something to stand on.
use crate::Pos;
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
};

pub type V = [f64; 3];
pub type Node = (Pos, u8);

/// The sides of a block. A side and the one across from it differ in the last bit.
pub const SIX: [Pos; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

pub fn add(a: V, b: V, by: f64) -> V {
    std::array::from_fn(|i| a[i] + b[i] * by)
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
    let far = long(a).max(1e-9);
    a.map(|n| n / far)
}
pub fn mix(a: V, b: V, by: f64) -> V {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * by)
}
/// How much of a gap closes in `dt` at this rate.
pub fn eased(dt: f64, rate: f64) -> f64 {
    1. - (-dt * rate).exp()
}

/// What a block is to somebody who walks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Free,
    Rock,
    /// Neither a place to be nor to stand on: a fluid, or a part of the world that isn't there.
    Shut,
}

pub fn step(at: Pos, by: Pos) -> Pos {
    std::array::from_fn(|i| at[i] + by[i])
}
pub fn up((_, side): Node) -> V {
    SIX[side as usize].map(|n| -f64::from(n))
}
/// Where it stands on the rock.
pub fn ground((at, side): Node) -> V {
    std::array::from_fn(|i| f64::from(at[i]) + 0.5 + f64::from(SIX[side as usize][i]) * 0.5)
}

pub fn fits(look: &mut impl FnMut(Pos) -> Cell, (at, side): Node) -> bool {
    look(at) == Cell::Free && look(step(at, SIX[side as usize])) == Cell::Rock && look(step(at, SIX[side as usize ^ 1])) == Cell::Free
}

/// The nodes one step away: on along the rock, up a wall, or around an edge.
fn steps(look: &mut impl FnMut(Pos) -> Cell, (at, side): Node) -> Vec<Node> {
    let under = SIX[side as usize];
    let mut next = Vec::with_capacity(4);
    for way in 0..6 {
        if way >> 1 == side >> 1 {
            continue;
        }
        let ahead = step(at, SIX[way as usize]);
        let node = if look(ahead) != Cell::Free {
            (at, way)
        } else if look(step(ahead, under)) != Cell::Free {
            (ahead, side)
        } else {
            (step(ahead, under), way ^ 1)
        };
        if fits(look, node) {
            next.push(node);
        }
    }
    next
}

/// An open end of the search, the best one first.
struct Open(f64, Node);
impl PartialEq for Open {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Open {}
impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0)
    }
}

/// The way to the node that lies closest to `goal`, after a look at no more than `most` nodes. It starts with `from`.
pub fn find(look: &mut impl FnMut(Pos) -> Cell, from: Node, goal: V, near: f64, most: usize) -> Vec<Node> {
    let gap = |node| long(sub(ground(node), goal));
    let mut came: HashMap<Node, (Option<Node>, u32)> = HashMap::from([(from, (None, 0))]);
    let mut open = BinaryHeap::from([Open(gap(from), from)]);
    let (mut best, mut seen) = (from, 0);
    while let Some(Open(_, node)) = open.pop() {
        if gap(node) < gap(best) {
            best = node;
        }
        seen += 1;
        if gap(node) <= near || seen > most {
            break;
        }
        let done = came[&node].1 + 1;
        for next in steps(look, node) {
            if came.get(&next).is_none_or(|(_, steps)| *steps > done) {
                came.insert(next, (Some(node), done));
                open.push(Open(f64::from(done) + gap(next), next));
            }
        }
    }
    let mut way = vec![best];
    while let Some((Some(node), _)) = came.get(&way[way.len() - 1]) {
        way.push(*node);
    }
    way.reverse();
    way
}

/// The place to stand closest to a point, no further away than `range` blocks along each axis.
pub fn nearest(look: &mut impl FnMut(Pos) -> Cell, to: V, range: i32) -> Option<Node> {
    let middle = to.map(|n| n.floor() as i32);
    let span = || -range..=range;
    let all = span().flat_map(|a| span().flat_map(move |b| span().map(move |c| step(middle, [a, b, c]))));
    let mut all: Vec<Node> = all.flat_map(|at| (0..6).map(move |side| (at, side))).collect();
    all.sort_by(|a, b| long(sub(ground(*a), to)).total_cmp(&long(sub(ground(*b), to))));
    all.into_iter().find(|node| fits(look, *node))
}

/// The ground and the way up at a place of a way, rounded off where it turns a corner.
pub fn trail(way: &[Node], along: f64) -> (V, V) {
    let last = way.len() - 1;
    let (mut at, mut over, mut sum) = ([0.; 3], [0.; 3], 0.);
    for k in -4..=4 {
        let k = f64::from(k);
        let v = (along + k * 0.34).clamp(0., last as f64);
        let (a, b) = (way[v as usize], way[(v as usize + 1).min(last)]);
        let w = 1. - k.abs() / 5.5;
        at = add(at, mix(ground(a), ground(b), v.fract()), w);
        over = add(over, mix(up(a), up(b), v.fract()), w);
        sum += w;
    }
    (at.map(|n| n / sum), unit(over))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A room of 12 blocks with a pillar in the middle.
    pub fn room(at: Pos) -> Cell {
        let wall = at.iter().any(|n| !(0..12).contains(n));
        let pillar = (5..7).contains(&at[0]) && (5..7).contains(&at[2]) && at[1] < 6;
        if wall || pillar { Cell::Rock } else { Cell::Free }
    }

    #[test]
    fn a_way_leads_over_walls_to_the_ceiling() {
        let way = find(&mut room, ([2, 0, 2], 3), ground(([2, 11, 2], 2)), 0.1, 4000);
        assert_eq!(way[0], ([2, 0, 2], 3));
        assert_eq!(way[way.len() - 1], ([2, 11, 2], 2));
        assert!(way.iter().any(|(_, side)| !(2..4).contains(side)), "it has to climb a wall");
        assert!(way.iter().all(|node| fits(&mut room, *node)));
        assert!((10..30).contains(&way.len()), "{}", way.len());
    }

    #[test]
    fn a_way_goes_around_edges() {
        // The top of the pillar is only reached around its edge.
        let way = find(&mut room, ([2, 0, 5], 3), ground(([5, 6, 5], 3)), 0.1, 4000);
        assert_eq!(way[way.len() - 1], ([5, 6, 5], 3));
    }

    #[test]
    fn a_goal_out_of_reach_still_gives_the_closest_place() {
        let way = find(&mut room, ([1, 0, 1], 3), [9.5, 5., 9.5], 0.5, 4000);
        assert!(long(sub(ground(way[way.len() - 1]), [9.5, 5., 9.5])) < 3.6);
        assert_eq!(nearest(&mut room, [1.5, 0.1, 1.5], 2), Some(([1, 0, 1], 3)));
        assert_eq!(nearest(&mut room, [30., 30., 30.], 2), None);
    }

    #[test]
    fn a_trail_is_smooth_around_corners() {
        let way = find(&mut room, ([2, 0, 2], 3), ground(([2, 11, 2], 2)), 0.1, 4000);
        let mut before = trail(&way, 0.);
        for i in 1..(way.len() - 1) * 10 {
            let now = trail(&way, f64::from(i as u32) / 10.);
            assert!(long(sub(now.0, before.0)) < 0.2 && dot(now.1, before.1) > 0.9);
            before = now;
        }
    }
}
