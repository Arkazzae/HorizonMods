//! Centipedes follow a vertical section of the cave. Each plane is the signed
//! coordinate of a solid face, in the order ground, wall, roof, wall, ground.
//! Only a new face or a turn needs to be sent to clients.
use crate::species::Kind;
use mod_api::*;

pub use crate::surface::Crawl;
use crate::surface::{DIR, MISSING, dot};
type Point = [f64; 3];
const UP: Point = [0., 1., 0.];
const SPEED: f64 = 0.135;
fn shift(a: Point, b: Point, d: f64) -> Point {
    std::array::from_fn(|i| a[i] + b[i] * d)
}
fn forward(dir: u8, side: usize) -> Point {
    let v = if side % 2 == 0 { DIR[dir as usize] } else { UP };
    if side % 4 >= 2 { v.map(|a| -a) } else { v }
}

// A partial block, a fluid or an unloaded edge is not a climbing surface.
fn solid(h: &dyn ServerHost, l: LevelRef, at: Point) -> bool {
    let p = at.map(|x| x.floor() as i32);
    if !l.is_loaded(h, p) {
        return false;
    }
    let [x, y, z] = p.map(f64::from);
    l.collision_boxes(
        h,
        [x + 0.01, y + 0.01, z + 0.01, x + 0.99, y + 0.99, z + 0.99],
    )
    .is_some_and(|v| {
        v.iter().any(|b| {
            b[0] <= x
                && b[1] <= y
                && b[2] <= z
                && b[3] >= x + 1.
                && b[4] >= y + 1.
                && b[5] >= z + 1.
        })
    })
}
fn next_plane(h: &dyn ServerHost, l: LevelRef, center: Point, axis: Point, range: i32) -> i32 {
    let start = dot(center, axis);
    for i in 1..=range {
        let d = start.floor() + f64::from(i);
        if solid(h, l, shift(center, axis, d - start + 0.5)) {
            return d as i32;
        }
    }
    MISSING
}
impl Crawl {
    pub fn start(h: &dyn ServerHost, l: LevelRef, pos: Point, yaw: f32, k: Kind) -> Option<Self> {
        let center = shift(pos, UP, k.height / 2.);
        let preferred = ((yaw / 90.).round() as i32).rem_euclid(4) as u8;
        let mut nearest = 7.;
        let mut result = None;
        for i in 0..4 {
            let dir = (preferred + i) % 4;
            let axis = DIR[dir as usize];
            let wall = next_plane(h, l, center, axis, 7);
            let d = f64::from(wall) - dot(center, axis);
            if d >= nearest || d < k.width / 2. - 0.01 {
                continue;
            }
            // A single step is not a wall.
            if !solid(h, l, shift(shift(center, axis, d + 0.5), UP, 1.)) {
                continue;
            }
            nearest = d;
            result = Some(Self {
                dir,
                side: 0,
                planes: [-pos[1].round() as i32, wall, MISSING, MISSING, MISSING],
            });
        }
        result
    }
    // Resolve the next velocity against the true hitbox. Gravity is restored
    // immediately if the supporting block is mined or the route ends.
    pub fn step(&mut self, h: &dyn ServerHost, l: LevelRef, pos: Point, k: Kind) -> Option<Point> {
        let center = shift(pos, UP, k.height / 2.);
        let mut s = self.side as usize;
        let radius = |a: usize| {
            if a % 2 == 0 {
                k.width / 2.
            } else {
                k.height / 2.
            }
        };
        let previous = forward(self.dir, s + 3);
        let gap = f64::from(self.planes[s]) - dot(center, previous);
        if (gap - radius(s + 3)).abs() > 0.14 || !solid(h, l, shift(center, previous, gap + 0.1)) {
            return None;
        }
        let mut dir = forward(self.dir, s);
        if s == 4 {
            if dot(center, dir) + f64::from(self.planes[3]) >= 4. {
                return None;
            }
        } else {
            // Look ahead far enough for the feelers to turn before the hitbox.
            if s > 0 {
                self.planes[s + 1] = next_plane(h, l, center, dir, 3);
            }
            let distance = f64::from(self.planes[s + 1]) - dot(center, dir);
            if s == 0 && distance < 3. && !solid(h, l, shift(center, dir, distance + 0.2)) {
                return None;
            }
            if distance <= radius(s) + 0.01 {
                self.side += 1;
                s += 1;
                dir = forward(self.dir, s);
                if s < 4 {
                    self.planes[s + 1] = next_plane(h, l, center, dir, 3);
                }
            }
        }
        let length = if s == 4 {
            SPEED
        } else {
            (f64::from(self.planes[s + 1]) - dot(center, dir) - radius(s)).min(SPEED)
        };
        if length < 0.0001 {
            return None;
        }
        let velocity = dir.map(|x| x * length);
        let [x, y, z] = shift(pos, velocity, 1.);
        let r = k.width / 2. - 0.002;
        let bounds = [x - r, y + 0.002, z - r, x + r, y + k.height - 0.002, z + r];
        if !l.collision_boxes(h, bounds)?.is_empty() {
            return None;
        }
        Some(velocity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROOM: Crawl = Crawl {
        dir: 0,
        side: 0,
        planes: [-104, 134, 110, -123, -104],
    };
    #[test]
    fn plates_follow_all_four_corners_without_jumps() {
        for (i, (z, y)) in [
            (133.33, 104.),
            (133.33, 109.03),
            (123.67, 109.03),
            (123.67, 104.),
        ]
        .into_iter()
        .enumerate()
        {
            let a = Crawl {
                side: i as u8,
                ..ROOM
            };
            let b = Crawl {
                side: a.side + 1,
                ..ROOM
            };
            for offset in [-2.7, -0.6, 0., 0.55] {
                let pos = [0., y, z];
                let front = a.plate(pos, offset, 0.28);
                let back = b.plate(pos, offset, 0.28);
                for axis in 0..3 {
                    assert!(
                        (front[axis] - back[axis]).abs() < 0.001,
                        "{front:?} {back:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn feet_meet_the_wall_and_ceiling_in_each_direction() {
        for dir in 0..4 {
            let at = |z: f64, y| shift([0., y, 0.], DIR[dir as usize], z);
            let wall = Crawl {
                side: 1,
                dir,
                ..ROOM
            }
            .plate(at(133.33, 106.), 0., 0.28);
            assert!((wall[0] + 0.28 - 0.67).abs() < 0.001);
            let ceiling = Crawl {
                side: 2,
                dir,
                ..ROOM
            }
            .plate(at(129., 109.03), 0., 0.28);
            assert!((ceiling[1] + 0.28 - 0.97).abs() < 0.001);
            assert!((ceiling[2] + std::f32::consts::PI).abs() < 0.001);
        }
    }
}
