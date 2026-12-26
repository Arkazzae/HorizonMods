//! What a ride needs to know about the ground. The game's blocks come in through [`crate::physics::Patch`].

use crate::physics::tuning::{feel, home};

/// What the runners and hooves touch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Surface {
    /// Trodden snow: trails, snow blocks, thin layers of snow on the ground.
    #[default]
    Packed,
    Ice,
    /// Deep loose snow off the trails.
    Powder,
    /// Anything without snow: stone, earth, planks.
    Bare,
    /// A ride floats in it, see [`crate::physics::tuning::water`].
    Water,
}

/// Something that stands on the ground and stops a ride: a trunk, a lantern, a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    /// Y of its top. Whoever flies higher passes over it.
    pub top: f64,
}

pub trait Terrain {
    /// Y of the ground, smooth enough to ride on.
    fn height(&self, x: f64, z: f64) -> f64;

    fn surface(&self, x: f64, z: f64) -> Surface;

    /// How much the ground rises per block towards +X and +Z.
    fn slope(&self, x: f64, z: f64) -> [f64; 2] {
        let e = feel::SLOPE_REACH;
        [
            (self.height(x + e, z) - self.height(x - e, z)) / (2.0 * e),
            (self.height(x, z + e) - self.height(x, z - e)) / (2.0 * e),
        ]
    }

    /// Y on which a player standing here really rests. Differs from `height` when the ground is made of blocks.
    fn floor(&self, x: f64, z: f64) -> f64 {
        self.height(x, z)
    }

    /// Calls `visit` for every obstacle that may lie within `reach`, always in the same order.
    fn obstacles(&self, _x: f64, _z: f64, _reach: f64, _visit: &mut dyn FnMut(Obstacle)) {}

    /// Where riding ends: least X, least Z, greatest X, greatest Z.
    fn bounds(&self) -> [f64; 4] {
        let edge = 29_999_982.0;
        [-edge, -edge, edge, edge]
    }
}

/// Where the team should run next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waypoint {
    pub x: f64,
    pub z: f64,
    /// This is home, not a point on the way.
    pub last: bool,
}

/// The way home for a team with loose reins.
pub trait Route {
    fn next(&self, x: f64, z: f64) -> Waypoint;
}

/// A way home along a line of points, with home at the end. One point is enough: then the team runs straight.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail {
    points: Vec<[f64; 2]>,
}

impl Trail {
    /// `None` without any points.
    pub fn new(points: Vec<[f64; 2]>) -> Option<Self> {
        (!points.is_empty()).then_some(Self { points })
    }

    pub fn home(&self) -> [f64; 2] {
        self.points[self.points.len() - 1]
    }
}

impl Route for Trail {
    fn next(&self, x: f64, z: f64) -> Waypoint {
        // the closest place on the line; of equally close ones the one nearer home
        let (mut best, mut leg, mut along) = (f64::INFINITY, 0, 0.0);
        for (i, pair) in self.points.windows(2).enumerate() {
            let ([ax, az], [bx, bz]) = (pair[0], pair[1]);
            let (dx, dz) = (bx - ax, bz - az);
            let square = dx * dx + dz * dz;
            let k = if square > 0.0 {
                (((x - ax) * dx + (z - az) * dz) / square).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let away = (ax + dx * k - x).hypot(az + dz * k - z);
            if away <= best {
                (best, leg, along) = (away, i, k * square.sqrt());
            }
        }
        let mut left = along + home::LOOK_AHEAD;
        for pair in self.points[leg..].windows(2) {
            let ([ax, az], [bx, bz]) = (pair[0], pair[1]);
            let long = (bx - ax).hypot(bz - az);
            if left < long {
                return Waypoint {
                    x: ax + (bx - ax) * left / long,
                    z: az + (bz - az) * left / long,
                    last: false,
                };
            }
            left -= long;
        }
        let [x, z] = self.home();
        Waypoint { x, z, last: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trail_leads_forward_from_anywhere() {
        let trail = Trail::new(vec![[0.0, 0.0], [0.0, 40.0], [30.0, 40.0]]).unwrap();
        assert_eq!(
            trail.next(3.0, 10.0),
            Waypoint {
                x: 0.0,
                z: 21.0,
                last: false
            }
        );
        assert_eq!(
            trail.next(-5.0, 35.0),
            Waypoint {
                x: 6.0,
                z: 40.0,
                last: false
            }
        );
        assert_eq!(
            trail.next(28.0, 41.0),
            Waypoint {
                x: 30.0,
                z: 40.0,
                last: true
            }
        );
        assert_eq!(
            trail.next(500.0, 500.0),
            Waypoint {
                x: 30.0,
                z: 40.0,
                last: true
            }
        );
    }

    #[test]
    fn a_single_point_is_home() {
        let trail = Trail::new(vec![[7.0, 8.0]]).unwrap();
        assert_eq!(
            trail.next(0.0, 0.0),
            Waypoint {
                x: 7.0,
                z: 8.0,
                last: true
            }
        );
        assert_eq!(Trail::new(Vec::new()), None);
    }
}
