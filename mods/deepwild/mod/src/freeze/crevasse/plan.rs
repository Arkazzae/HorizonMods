//! What is different from one crevasse to the next: how it bends, where its bridges, grottoes and tunnels are.
//! Nothing here knows about the game.
use super::{
    bed::Bed,
    layout::{LAKE, MIDDLE, SIZE},
};
use crate::{
    crystal::room::{At, mix, smooth},
    place::Dice,
};

/// A wave of the middle line: its size, how fast it turns and where it starts.
type Wave = [f64; 3];

pub struct Bridge {
    pub x: i32,
    /// The height of its two ends.
    pub y: i32,
    pub wide: i32,
}
/// A rounded hole in a wall. Everything up to `at[1]` stays ground.
#[derive(Clone, Copy)]
pub struct Grotto {
    pub at: [f64; 3],
    pub size: [f64; 3],
}
/// Ice that ran down a wall and froze. `way` leads from the wall into the crevasse.
pub struct Fall {
    pub at: [i32; 2],
    pub way: [i32; 2],
    pub wide: i32,
    pub peak: i32,
}
/// A whale that the glacier took with it. Mostly only its bones are left.
#[derive(Clone, Copy)]
pub struct Whale {
    /// The middle of it.
    pub x: i32,
    pub whole: Option<Bed>,
}
/// How high a whale in a wall lies above the lake, and how far the clear ice around it reaches along the wall.
pub const PERCH: i32 = 7;
pub const PANE: i32 = 15;

pub struct Plan {
    /// The crevasse is open from here to there.
    pub ends: [f64; 2],
    bends: [Wave; 2],
    /// How far the middle moves aside with each block up.
    pub lean: f64,
    wide: f64,
    tall: f64,
    /// The shelf starts this high and reaches the lake after so many blocks.
    pub level: i32,
    pub descent: f64,
    pub bridges: Vec<Bridge>,
    pub grottoes: Vec<Grotto>,
    pub fall: Option<Fall>,
    pub whale: Option<Whale>,
    /// The ground along each tunnel, from the crevasse outwards.
    pub tunnels: [Vec<[f64; 3]>; 2],
}

impl Plan {
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(seed);
        let long = f64::from(dice.roll(80, 102));
        let middle = f64::from(MIDDLE[0]);
        let mut range = |low: f64, high: f64| mix(low, high, dice.unit());
        let bends = [
            [range(3.2, 5.8), range(0.05, 0.08), range(0., 6.3)],
            [range(0.8, 1.8), range(0.17, 0.25), range(0., 6.3)],
        ];
        let mut plan = Self {
            ends: [middle - long / 2., middle + long / 2.],
            bends,
            lean: range(-0.16, 0.16),
            wide: range(8.6, 10.6),
            tall: range(36., 45.),
            level: range(24., 30.) as i32,
            descent: long * range(0.5, 0.66),
            bridges: Vec::new(),
            grottoes: Vec::new(),
            fall: None,
            whale: None,
            tunnels: [Vec::new(), Vec::new()],
        };
        plan.cross(&mut dice);
        plan.hang(&mut dice);
        plan.dig(&mut dice);
        plan.freeze(&mut dice);
        plan
    }

    /// The middle of the crevasse, which leans to one side.
    pub fn mid(&self, x: f64, y: f64) -> f64 {
        let bend: f64 = self.bends.iter().map(|[size, turn, start]| (x * turn + start).sin() * size).sum();
        f64::from(MIDDLE[2]) + bend + (y - f64::from(LAKE)) * self.lean
    }
    /// The height of the roof without its bumps.
    pub fn top(&self, x: f64) -> f64 {
        let [start, end] = self.ends;
        self.tall - 9. * (1. - smooth((x - start) / 16.)) - 8. * (1. - smooth((end - x) / 12.))
    }
    /// How far the walls are from the middle, without their bumps: widest above the lake, closing towards the roof.
    pub fn half(&self, x: f64, y: f64, top: f64) -> f64 {
        let [start, end] = self.ends;
        let lake = f64::from(LAKE);
        let t = ((y - lake) / (top - lake)).clamp(0., 1.);
        let wide = if t < 0.3 { self.wide + t * 5. } else { self.wide + 1.5 - self.wide * ((t - 0.3) / 0.7).powf(0.8) };
        let taper = (0.35 + smooth((x - start + 1.) / 13.)).min(1.) * (0.3 + smooth((end - x) / 10.)).min(1.);
        wide * taper
    }
    fn rough(&self, x: f64, y: f64) -> f64 {
        self.half(x, y, self.top(x) + 4.)
    }
    /// The ground of the shelf. It runs along the wall with the smaller `z`, down to the lake.
    pub fn shelf(&self, x: f64) -> Option<i32> {
        let along = x - self.ends[0];
        let fall = f64::from(self.level - LAKE) * ((along - 6.) / self.descent).max(0.);
        let level = self.level - (fall + 0.5) as i32;
        (along > -1. && level > LAKE).then_some(level)
    }

    /// The first bridge starts on the shelf. The others cross well above or below it.
    fn cross(&mut self, dice: &mut Dice) {
        let [start, end] = self.ends;
        let x = (start + self.descent * mix(0.3, 0.55, dice.unit())) as i32;
        let y = self.shelf(f64::from(x)).unwrap_or(LAKE + 6);
        self.bridges.push(Bridge { x, y, wide: 3 });
        let count = dice.roll(2, 4) as usize;
        for _ in 0..60 {
            if self.bridges.len() == count {
                break;
            }
            let [x, y] = [dice.roll(start as i32 + 15, end as i32 - 17), dice.roll(LAKE + 6, LAKE + 20)];
            let far = self.bridges.iter().all(|b| (b.x - x).abs() > 13);
            let clear = self.shelf(f64::from(x)).is_none_or(|level| y >= level + 9 || y + 7 <= level);
            let roof = f64::from(y) + 11. < self.top(f64::from(x));
            if far && clear && roof {
                self.bridges.push(Bridge { x, y, wide: dice.roll(2, 3) });
            }
        }
    }

    /// A grotto behind the first bridge, and one or two beside the lake.
    fn hang(&mut self, dice: &mut Dice) {
        let Bridge { x, y, .. } = self.bridges[0];
        let [fx, fy] = [x, y].map(f64::from);
        let size = [mix(5.5, 7.5, dice.unit()), mix(4.5, 6., dice.unit()), mix(5., 6.5, dice.unit())];
        self.grottoes.push(Grotto { at: [fx + 1., fy, self.mid(fx, fy) + self.rough(fx, fy) + 1.5], size });
        let [start, end] = self.ends;
        let count = dice.roll(2, 3) as usize;
        for _ in 0..40 {
            if self.grottoes.len() == count {
                break;
            }
            let fx = mix(start + 16., end - 16., dice.unit());
            let lake = f64::from(LAKE);
            // The shelf ends on one side, so that wall is free only behind it.
            let side = if fx > start + self.descent + 6. && dice.unit() < 0.5 { -1. } else { 1. };
            if self.grottoes.iter().any(|g| (g.at[0] - fx).abs() < 15.) {
                continue;
            }
            let size = [mix(5., 8., dice.unit()), mix(4.5, 7., dice.unit()), mix(4.5, 6., dice.unit())];
            self.grottoes.push(Grotto { at: [fx, lake, self.mid(fx, lake) + side * self.rough(fx, lake + 2.)], size });
        }
    }

    /// One tunnel leads to the start of the shelf, the other leaves the shore at the far end.
    fn dig(&mut self, dice: &mut Dice) {
        let [start, end] = self.ends;
        let level = f64::from(self.level);
        let [x0, z0] = [start + 7., self.mid(start + 7., level) - 2.];
        let turn = mix(-7., 7., dice.unit());
        let rise = mix(-3., 4., dice.unit());
        self.tunnels[0] = (0..=dice.roll(23, 28))
            .map(|i| {
                let t = f64::from(i) / 24.;
                [x0 - f64::from(i), level + rise * smooth(t * 1.2 - 0.2), z0 + turn * smooth(t)]
            })
            .collect();
        let lake = f64::from(LAKE);
        let x0 = end - 19.;
        // It starts well inside, because the wall has bumps.
        let z0 = self.mid(x0, lake + 2.) + self.rough(x0, lake + 2.) - 5.;
        let rise = mix(1., 7., dice.unit());
        let turn = mix(8., 11.5, dice.unit());
        self.tunnels[1] = (0..=dice.roll(34, 40))
            .map(|i| {
                let t = f64::from(i);
                [x0 + t * 0.95, lake + rise * smooth((t - 5.) / 28.), z0 + turn * smooth(t / 9.)]
            })
            .collect();
    }

    /// Whether a bridge or a grotto is in the way of a whale that lies at `x` in the wall opposite the shelf.
    fn crosses(&self, b: &Bridge, x: i32) -> bool {
        b.y <= LAKE + PERCH * 2 + 6 && (b.x + 1 - x).abs() <= PANE + 1
    }
    fn hollows(&self, g: &Grotto, x: i32) -> bool {
        g.at[2] > self.mid(g.at[0], g.at[1]) && (g.at[0] - f64::from(x)).abs() <= g.size[0] + f64::from(PANE) - 2.
    }
    /// Makes room for it. A grotto that was there moves behind the end of the shelf, where somebody looks out at it.
    fn clear(&mut self, x: i32) {
        let bridges = std::mem::take(&mut self.bridges);
        self.bridges = bridges.into_iter().filter(|b| !self.crosses(b, x)).collect();
        let grottoes = std::mem::take(&mut self.grottoes);
        let (moved, kept): (Vec<_>, Vec<_>) = grottoes.into_iter().partition(|g| self.hollows(g, x));
        self.grottoes = kept;
        if let (1, Some(&Grotto { size, .. })) = (self.grottoes.len(), moved.first()) {
            let [start, end] = self.ends;
            let lake = f64::from(LAKE);
            let fx = (start + self.descent + 8. + size[0]).min(end - 17.);
            self.grottoes.push(Grotto { at: [fx, lake, self.mid(fx, lake) - self.rough(fx, lake + 2.)], size });
        }
    }

    fn freeze(&mut self, dice: &mut Dice) {
        let [start, end] = self.ends;
        // It lies straight, so it needs a place where the lake hardly bends.
        let bend = |x: i32, far: i32| {
            let at = |x: i32| self.mid(f64::from(x), f64::from(LAKE));
            (-far..=far).map(|d| (at(x + d) - at(x)).abs()).fold(0., f64::max)
        };
        let lake = || (start as i32 + 32..=end as i32 - 30).min_by(|a, b| bend(*a, 19).total_cmp(&bend(*b, 19)));
        // The first bridge and its grotto stay. The far tunnel starts in the same wall.
        let wall = || {
            let free = |x: &i32| !self.crosses(&self.bridges[0], *x) && !self.hollows(&self.grottoes[0], *x);
            let worse = |x: i32| bend(x, PANE) + self.bridges.iter().filter(|b| self.crosses(b, x)).count() as f64 * 2.;
            (start as i32 + 18..=end as i32 - 37).filter(free).min_by(|a, b| worse(*a).total_cmp(&worse(*b)))
        };
        let lies = |x: Option<i32>, whole| x.map(|x| Whale { x, whole });
        self.whale = match dice.unit() {
            ..0.5 => lies(lake(), None),
            0.5..0.6 => lies(lake(), Some(Bed::Lake)),
            0.6..0.7 => lies(wall(), Some(Bed::Wall)),
            _ => None,
        };
        if let Some(Whale { x, whole: Some(Bed::Wall) }) = self.whale {
            self.clear(x);
        }
        let peak = dice.roll(20, 26);
        let wide = dice.roll(5, 8);
        self.fall = match dice.roll(0, 5) {
            0 => None,
            1 | 2 => {
                // In the middle of the free wall, away from grottoes and bridges.
                let free = |x: &i32| {
                    let fx = f64::from(*x);
                    self.bridges.iter().all(|b| (b.x - x).abs() > wide + 4)
                        && self.grottoes.iter().all(|g| (g.at[0] - fx).abs() > g.size[0] + f64::from(wide) + 1.)
                        && self.whale.is_none_or(|w| w.whole != Some(Bed::Wall) || (w.x - x).abs() > PANE + wide + 1)
                };
                let places: Vec<_> = (start as i32 + 24..end as i32 - 26).filter(free).collect();
                let at = places.get((dice.unit() * places.len() as f64) as usize);
                at.map(|&x| Fall { at: [x, self.mid(f64::from(x), 14.) as i32], way: [0, -1], wide, peak })
            }
            _ => {
                let x = end as i32 - 11;
                Some(Fall { at: [x, self.mid(f64::from(x), 14.) as i32], way: [-1, 0], wide, peak: peak - 3 })
            }
        };
    }
}

/// Points in the crevasse that should all lie in Ice Caves.
pub fn probes(seed: u64) -> Vec<At> {
    let plan = Plan::new(seed);
    let at = |x: f64, y: i32| [x as i32, y, plan.mid(x, f64::from(y)) as i32];
    let [start, end] = plan.ends;
    let along = |t: f64| mix(start, end, t);
    let low = [0.1, 0.3, 0.5, 0.7, 0.9].map(|t| at(along(t), LAKE + 8));
    low.into_iter().chain([at(along(0.35), SIZE[1] - 18), at(along(0.65), SIZE[1] - 18)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Old bones are the usual find. A whole whale is rare, and it is in the lake as often as in the wall.
    #[test]
    fn whole_whales_are_rare() {
        let count = |found: fn(&Whale) -> bool| (0..2000).filter(|seed| Plan::new(seed * 7919).whale.as_ref().is_some_and(found)).count();
        let bones = count(|w| w.whole.is_none());
        let [lake, wall] = [count(|w| w.whole == Some(Bed::Lake)), count(|w| w.whole == Some(Bed::Wall))];
        assert!((900..1100).contains(&bones) && (140..260).contains(&lake) && (120..260).contains(&wall), "{bones} {lake} {wall}");
    }
}
