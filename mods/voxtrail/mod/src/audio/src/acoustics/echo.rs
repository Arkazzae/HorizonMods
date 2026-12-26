//! How long the place around the ear rings, and how strongly.

use super::Material;
use super::grid::{Grid, SIZE, Walk};
use crate::tuning::{BOUNCES, BUSES, EARLY, EARLY_HALF, GLITTER, LONGEST_ECHO, RAYS, RETURNS, SOURCE_RAYS, WETTEST};

/// The echo of a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Echo {
    /// Seconds until it has died away (by 60 dB), tamed for the game.
    pub seconds: f32,
    /// How much of a sound goes into it, 0 to `tuning::WETTEST`.
    pub wet: f32,
    /// The highest notes it carries, in hertz.
    pub bright: f32,
    /// 0 to 1: how much of what lies around is soft: snow, wool, leaves.
    pub hush: f32,
    /// Reflected energy at the first wall, weighted by its distance.
    pub early: f32,
}

/// Where a ray ends.
enum End {
    Wall {
        t: f32,
        material: Material,
        axis: usize,
    },
    /// Out under the sky, it never comes back.
    Sky,
    /// Where nothing is known any more.
    Lost {
        t: f32,
    },
}

/// Sends rays from the ear. `None` as long as nothing around it is known.
pub fn echo(grid: &Grid, ear: [f64; 3]) -> Option<Echo> {
    probe(grid, ear, RAYS)
}

/// A source such as a jukebox can be inside a solid block. Listen just outside its nearest open face.
pub fn source_echo(grid: &Grid, from: [f64; 3]) -> Option<Echo> {
    let block = from.map(|x| x.floor() as i32);
    let material = grid.at(block);
    if material == Material::Unknown {
        return None;
    }
    if material.lets_through(false) || material == Material::Water {
        return probe(grid, from, SOURCE_RAYS);
    }
    let mut closest = None;
    let mut distance = f64::INFINITY;
    for axis in [1, 0, 2] {
        for step in [1, -1] {
            let mut next = block;
            next[axis] += step;
            if grid.at(next).lets_through(false) {
                let mut spot = from;
                spot[axis] = f64::from(next[axis]) + 0.5;
                let away = (spot[axis] - from[axis]).abs();
                if away < distance {
                    closest = Some(spot);
                    distance = away;
                }
            }
        }
    }
    probe(grid, closest?, SOURCE_RAYS)
}

fn probe(grid: &Grid, ear: [f64; 3], rays: usize) -> Option<Echo> {
    let low = grid.origin();
    let ear: [f32; 3] = std::array::from_fn(|i| (ear[i] - f64::from(low[i])) as f32);
    if !(0..3).all(|i| (0.0..SIZE[i] as f32).contains(&ear[i])) {
        return None;
    }
    let wet = grid.at(std::array::from_fn(|i| low[i] + ear[i].floor() as i32)) == Material::Water;
    let open = Material::ALL.map(|material| material.is_open(wet));

    let (mut length, mut hits, mut absorbed, mut escaped, mut bright) = (0.0, 0.0, 0.0, 0.0, 0.0);
    // Of all bounces that could be followed: how much of the sound was still there.
    let (mut back, mut followed) = (0.0, 0.0);
    let (mut soft, mut first, mut early) = (0.0, 0.0, 0.0);
    for ray in 0..rays {
        // Evenly spread over the ball: a golden spiral.
        let y = 1.0 - 2.0 * (ray as f32 + 0.5) / rays as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), ray as f32 * 2.399_963);
        let (mut at, mut way) = (ear, [r * a.cos(), y, r * a.sin()]);
        let mut left = 1.0;
        for bounce in 0..BOUNCES {
            match cast(grid, &open, &mut at, &mut way) {
                End::Wall { t, material, axis } => {
                    // From below, the surface of the water throws back half of a sound.
                    let from_below = wet && material.lets_through(false);
                    let surface = if from_below { Material::Cover } else { material }.surface();
                    way[axis] = -way[axis];
                    left *= 1.0 - surface.absorb;
                    (length, hits, absorbed) = (length + t, hits + 1.0, absorbed + surface.absorb);
                    bright += surface.bright.ln();
                    (back, followed) = (back + left, followed + 1.0);
                    if bounce == 0 {
                        first += 1.0;
                        early += left / (1.0 + t / EARLY_HALF);
                        soft += f32::from(matches!(
                            material,
                            Material::Snow | Material::Cloth | Material::Leaves | Material::Cover
                        ));
                    }
                }
                End::Sky => {
                    escaped += 1.0;
                    followed += (BOUNCES - bounce) as f32;
                    break;
                }
                // Its length still says something about the size of the place.
                End::Lost { t } => {
                    length += t;
                    break;
                }
            }
        }
    }
    if hits == 0.0 {
        return (escaped > 0.0).then(|| Echo { bright: 20_000.0, ..Echo::default() });
    }
    // Eyring: the mean free path and the mean absorption give the time in which a sound falls by 60 dB.
    let absorption: f32 = ((absorbed + escaped) / (hits + escaped)).clamp(0.01, 0.99);
    let seconds = 13.8 * (length / hits) / (343.0 * -(1.0 - absorption).ln());
    let comes_back = ((back / followed - RETURNS[0]) / (RETURNS[1] - RETURNS[0])).clamp(0.0, 1.0);
    Some(Echo {
        seconds: tame(seconds),
        wet: WETTEST * comes_back,
        bright: (bright / hits).exp(),
        hush: soft / f32::max(first, 1.0),
        early: early / rays as f32,
    })
}

/// The real eleven seconds of a cave would turn talking into mush.
pub(super) fn tame(seconds: f32) -> f32 {
    LONGEST_ECHO * (1.0 - (-seconds / LONGEST_ECHO).exp())
}

impl Echo {
    /// On the way to another echo, so many seconds later: `slow` is when two thirds of it are done. Going through a door
    /// it grows or dies away, it doesn't jump.
    #[must_use]
    pub fn towards(self, to: Self, seconds: f32, slow: f32) -> Self {
        let share = 1.0 - (-seconds / slow).exp();
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            seconds: mix(self.seconds, to.seconds),
            wet: mix(self.wet, to.wet),
            bright: mix(self.bright, to.bright),
            hush: mix(self.hush, to.hush),
            early: mix(self.early, to.early),
        }
    }

    /// How it is mixed from the three reverbs of the game, like [`buses`]. Those lose their high notes the faster the
    /// longer they ring, so ice, glass and metal get their glitter from the middle one.
    pub fn mix(&self) -> [f32; 3] {
        let [short, middle, long] = buses(self.seconds);
        let glitter = GLITTER * ((self.bright - 7000.0) / 6000.0).clamp(0.0, 1.0);
        // Horizon's shortest bus begins at 17 ms. Its first returns reinforce nearby hard walls.
        [short.hypot(EARLY * self.early), middle + glitter * long, long]
    }
}

/// How an echo of so many seconds is made of three that ring for `tuning::BUSES`: what goes into each. Together they
/// are as loud as one, only the echo of a tiny room is softer.
pub fn buses(seconds: f32) -> [f32; 3] {
    let [short, middle, long] = BUSES;
    let mix = |from: f32, to: f32| ((seconds / from).ln() / (to / from).ln()).min(1.0) * std::f32::consts::FRAC_PI_2;
    if seconds <= short {
        [(seconds / short).max(0.0), 0.0, 0.0]
    } else if seconds <= middle {
        let x = mix(short, middle);
        [x.cos(), x.sin(), 0.0]
    } else {
        let x = mix(middle, long);
        [0.0, x.cos(), x.sin()]
    }
}

/// Moves `at` to the end of the ray, just in front of the wall.
fn cast(grid: &Grid, open: &[bool; Material::COUNT], at: &mut [f32; 3], way: &mut [f32; 3]) -> End {
    let mut walk = Walk::new(*at, *way);
    let mut covered = false;
    loop {
        let material = walk.advance().map(|index| grid.cell(index));
        let t = walk.t;
        match material {
            Some(material) if open[material as usize] => covered = material == Material::Cover,
            None | Some(Material::Unknown) => {
                let low = grid.origin();
                let sky = grid.under_sky(std::array::from_fn(|i| low[i] + walk.at()[i]));
                return if sky { End::Sky } else { End::Lost { t } };
            }
            Some(material) => {
                let axis = walk.axis;
                for i in 0..3 {
                    at[i] += way[i] * t;
                }
                let (cell, step) = (walk.at()[axis], walk.step()[axis]);
                at[axis] = if step > 0 { cell as f32 - 0.001 } else { cell as f32 + 1.001 };
                return End::Wall { t, material: if covered { Material::Cover } else { material }, axis };
            }
        }
    }
}
