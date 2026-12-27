//! The panel of a fight after MerryChristmasCraft: the string of lights, the line and the shadow of the fish.
use crate::{
    fight::{Fight, Phase},
    fish::Style,
    tuning as t,
};
use mod_api::DrawContext;
use std::f32::consts::PI;

pub const SIZE: [f32; 2] = [300., 94.];
/// The water inside the frame, and where the line goes into it.
const WATER: [f32; 4] = [6., 12., 288., 76.];
const HOLE: [f32; 2] = [30., 12.];
const LAMPS: usize = 20;
const LINE: [u32; 4] = [0xff9fc4e8, 0xfff4f8fb, 0xffffc04a, 0xffff4a3c];
const GLOW: [u32; 4] = [0x553f8fe0, 0x552fae58, 0x55e8a02a, 0x55e0303a];

/// Slack, good, careful, about to snap.
fn band(tension: f64) -> usize {
    [t::GREEN_FROM, t::YELLOW_FROM, t::RED_FROM]
        .into_iter()
        .filter(|&edge| tension >= edge)
        .count()
}
/// Each light has its own tension, from which it is on.
fn lamp(i: usize) -> f64 {
    (i as f64 + 0.4) * 0.055
}
/// The share of the line that is on the spool, from the strike to the catch.
pub fn reeled(distance: f64) -> f32 {
    ((t::START_DISTANCE - distance) / (t::START_DISTANCE - t::LANDED_DISTANCE)).clamp(0., 1.) as f32
}
fn lump(f: &Fight) -> bool {
    matches!(f.setup.style, Style::DeadWeight | Style::Contrary)
}
fn noise(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9e37_79b1) ^ (b as u32).wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    (h >> 8) as f32 / (1u32 << 24) as f32
}
fn rgba(rgb: u32, alpha: f32) -> u32 {
    ((alpha.clamp(0., 1.) * 255.) as u32) << 24 | rgb
}

/// What moves on the panel but has no part in the result.
#[derive(Default)]
pub struct Look {
    /// 1 is towards the line, -1 away.
    facing: f32,
    /// Place, size and phase.
    bubbles: Vec<[f32; 4]>,
}
impl Look {
    pub fn new() -> Self {
        Self {
            facing: 1.,
            bubbles: Vec::new(),
        }
    }
    pub fn step(&mut self, f: &Fight, dt: f32) {
        let dives = f.phase == Phase::Warning && f.setup.style == Style::Diving;
        let goal = if f.pull > 0.55 || dives { -1. } else { 1. };
        self.facing += (goal - self.facing) * (1. - (-13.4 * dt).exp());
        let rate = match f.phase {
            Phase::Sham => 9.,
            Phase::Warning if f.setup.style == Style::Shamming => 15.,
            Phase::Warning => 3.,
            Phase::Dive => 7.5,
            Phase::Jerk => 12.,
            _ => 0.6,
        };
        let tick = f.steps as i32;
        if noise(tick, 41) < rate * dt {
            let [x, y] = place(f);
            let size = if noise(tick, 42) < 0.3 { 2. } else { 1. };
            self.bubbles.push([
                x + noise(tick, 43) * 8. - 4.,
                y - 3.,
                size,
                noise(tick, 44) * 6.,
            ]);
        }
        for b in &mut self.bubbles {
            b[1] -= 27. * dt;
            b[0] += (f.time as f32 * 6. + b[3]).sin() * 9. * dt;
        }
        self.bubbles.retain(|b| b[1] > 14.);
    }
}
/// The middle of the fish on the panel.
fn place(f: &Fight) -> [f32; 2] {
    [
        38. + (f.distance + f.lunge) as f32 * 230.,
        27. + f.depth as f32 * 48.,
    ]
}

/// Half the height of the fish above and below its middle, from the nose (0) to the tail (1).
fn outline(q: f32, height: f32) -> [f32; 2] {
    let body = if q < 0.8 {
        (PI * (q / 0.84).powf(0.72)).sin()
    } else {
        0.
    };
    let tail = ((q - 0.74) / 0.26).max(0.);
    let down = (height * 0.5 * body).max(tail * height * 0.52).max(1.);
    let fin = if (0.34..0.58).contains(&q) {
        (height * 0.2 * (1. - (q - 0.46).abs() * 8.)).max(0.)
    } else {
        0.
    };
    [down + fin, down]
}

pub fn draw(d: &mut dyn DrawContext, scene: u8, f: &Fight, look: &Look, [x, y]: [f32; 2]) {
    let part = |d: &mut dyn DrawContext, name: &str| {
        let [w, h] = SIZE;
        d.sprite(name, [0., 0., w, h], [x, y, w, h], None);
    };
    part(d, &format!("angler:fight_{scene}"));
    let clipped = d
        .push_clip([x + WATER[0], y + WATER[1], WATER[2], WATER[3]])
        .is_ok();
    for b in &look.bubbles {
        d.fill(
            [x + b[0].floor(), y + b[1].floor(), b[2], b[2]],
            DUST[usize::from(scene.min(3))],
        );
    }
    // The line goes behind a fish that has turned away.
    let pose = Pose::of(f, look);
    line(d, f, pose.mouth(), [x, y]);
    shadow(d, scene, f, &pose, [x, y]);
    if clipped {
        let _ = d.pop_clip();
    }
    part(d, &format!("angler:fight_frame_{scene}"));
    lamps(d, f, [x, y]);
    // How much of the line is in, along the lower beam.
    d.fill([x + 9., y + 89., 282., 3.], 0xff161720);
    d.fill(
        [x + 9., y + 89., (282. * reeled(f.distance)).round(), 3.],
        0xff8ef3bf,
    );
}

/// How the fish lies in the water in this moment.
struct Pose {
    at: [f32; 2],
    length: f32,
    height: f32,
    /// 1 towards the line, -1 away.
    dir: f32,
    swim: f32,
    dive: f32,
}
impl Pose {
    fn of(f: &Fight, look: &Look) -> Self {
        let (style, time) = (f.setup.style, f.time as f32);
        let class = f.setup.class as usize;
        let warns = f.phase == Phase::Warning;
        let [mut x, mut y] = place(f);
        if warns && style == Style::Jerky {
            x += (time * 60.).sin()
        }
        if f.phase == Phase::Sham {
            y += (time * 2.).sin() * 1.5
        }
        Self {
            at: [x, y],
            length: [17., 27., 41., 58.][class],
            height: [7., 10., 14., 19.][class],
            dir: if look.facing >= 0. { 1. } else { -1. },
            swim: match f.phase {
                Phase::Sham => 0.,
                Phase::Jerk => 2.6,
                Phase::BreakAway => 3.,
                Phase::Dive => 1.8,
                Phase::Warning if style == Style::Jerky => 2.,
                Phase::Warning => 0.6,
                _ => 1.,
            },
            dive: match f.phase {
                Phase::Dive => 0.8,
                Phase::Warning if style == Style::Diving => 0.55,
                _ => 0.,
            },
        }
    }
    /// Where the line holds on to it.
    fn mouth(&self) -> [f32; 2] {
        let half = self.length / 2.;
        [
            self.at[0] - (half - 1.) * self.dir,
            self.at[1] + self.dive * half * 0.55,
        ]
    }
}

/// Bubbles in water, embers in lava, and glowing dust in the void.
const DUST: [u32; 4] = [0xccc8ebfa, 0xccffd763, 0xccd9a8f2, 0xccc8ebfa];
const INK: u32 = 0x030912;
/// Light from the water on the back and the fins, in each scene.
const RIM: [u32; 4] = [0x4fa3b8, 0xc45a30, 0x8468ab, 0x6f86bd];

/// The size and the way it swims, but no details of the species.
fn shadow(d: &mut dyn DrawContext, scene: u8, f: &Fight, pose: &Pose, [ox, oy]: [f32; 2]) {
    let time = f.time as f32;
    let class = f.setup.class as usize;
    let &Pose {
        at: [x, y],
        length,
        height,
        dir,
        swim,
        dive,
    } = pose;
    let (lump, belly_up) = (lump(f), f.phase == Phase::Sham);
    let ink = 0.8 + 0.14 * (1. - f.distance as f32);
    let rim = RIM[usize::from(scene.min(3))];
    let mut fill = |x: f32, top: f32, bottom: f32, colour: u32| {
        if bottom > top {
            d.fill([ox + x, oy + top, 1., bottom - top], colour)
        }
    };
    for i in 0..length as i32 {
        let i = i as f32;
        let q = i / (length - 1.);
        let [mut up, mut down] = if lump {
            let e = (1. - (q * 2. - 1.).powi(2)).max(0.).sqrt() * height * 0.62;
            [
                e * (1. + 0.18 * (i * 1.7 + class as f32).sin()),
                e * (1. + 0.14 * (i * 1.1).sin()),
            ]
        } else {
            outline(q, height)
        };
        if belly_up {
            std::mem::swap(&mut up, &mut down)
        }
        let wave = if lump {
            0.
        } else {
            (q * 4.2 - time * 9. * swim).sin() * swim * q * height * 0.2
        };
        let left = (x + (i - length / 2.) * dir).round();
        let middle = y + wave + dive * (length / 2. - i) * 0.55;
        let top = (middle - up).round();
        let bottom = (middle + down).round().max(top + 1.);
        // The end of the tail is forked.
        let fork = if lump {
            0.
        } else {
            ((q - 0.88) / 0.12).max(0.) * height * 0.3
        };
        let (upper, lower) = ((middle - fork).round(), (middle + fork).round());
        if fork >= 1. {
            fill(left, top, upper, rgba(INK, ink));
            fill(left, lower, bottom, rgba(INK, ink));
        } else {
            fill(left, top, bottom, rgba(INK, ink));
        }
        fill(left, top, top + 1., rgba(rim, 0.6));
        if lump || class == 0 {
            continue;
        }
        let tall = bottom - top;
        // Rays of the tail, the gill, and a paler belly.
        if q > 0.8 && i as i32 % 2 == 0 {
            fill(left, top + 1., upper, rgba(rim, 0.28));
            fill(left, lower, bottom, rgba(rim, 0.28));
        } else if (i - (length * 0.25).round()).abs() < 0.5 {
            fill(
                left,
                (middle - height * 0.22).round(),
                (middle + height * 0.26).round(),
                rgba(rim, 0.5),
            );
        } else if q < 0.7 && tall > 5. {
            let pale = (tall * 0.28).round();
            if belly_up {
                fill(left, top + 1., top + 1. + pale, rgba(rim, 0.22));
            } else {
                fill(left, bottom - pale, bottom, rgba(rim, 0.22));
            }
        }
        // The fin on its side beats.
        let along = (q - 0.32) / 0.16;
        if (0. ..=1.).contains(&along) && !belly_up {
            let beat = 0.75 + 0.25 * (time * 7. * swim.max(0.5)).sin();
            let from = middle + height * 0.08 + along * height * 0.16 * beat;
            fill(
                left,
                from.round(),
                (from + (1. - along) * height * 0.16).round() + 1.,
                rgba(rim, 0.55),
            );
        }
    }
    if !lump {
        // It opens wide when a fish that played dead is about to break away.
        let wide = f.phase == Phase::Warning && f.setup.style == Style::Shamming;
        let size = if class > 1 { 2. } else { 1. };
        let u = ox + (x - length * 0.36 * dir).round();
        let v = oy + (y - height * 0.1 + dive * length * 0.2).round();
        if wide {
            d.fill([u - 1., v - 1., size + 2., size + 2.], 0x59ffdc82);
        }
        if !belly_up {
            d.fill([u, v, size, size], 0xffffe9ab);
        }
    } else if f.setup.glints && f.distance < 0.5 && (time * 5.).sin() > 0.3 {
        let (a, b) = (ox + x.round() + 2., oy + y.round() - 2.);
        d.fill([a - 2., b, 5., 1.], 0xffffe9ab);
        d.fill([a, b - 2., 1., 5.], 0xffffe9ab);
    }
}

/// It hangs when it is slack, trembles when it is tight, and has holes before it snaps.
fn line(d: &mut dyn DrawContext, f: &Fight, to: [f32; 2], [ox, oy]: [f32; 2]) {
    let (time, tension, fray) = (f.time as f32, f.tension as f32, f.fray as f32);
    let band = band(f.tension);
    let colour = if band == 3 && (time * 40.).sin() <= 0. {
        0xffffd0b0
    } else {
        LINE[band]
    };
    let sag = ((0.32 - tension) / 0.32).clamp(0., 1.) * 14.;
    let strain = tension - t::YELLOW_FROM as f32;
    let tremble = if strain > 0. { 1. + strain * 5. } else { 0. };
    let n = ((to[0] - HOLE[0]).hypot(to[1] - HOLE[1]) * 1.2)
        .ceil()
        .max(2.) as i32;
    let mut last = [f32::NAN; 2];
    for i in 0..=n {
        let q = i as f32 / n as f32;
        let arc = (q * PI).sin();
        let shake = (q * 21. + time * 70.).sin() * tremble * arc;
        let at = [
            (HOLE[0] + (to[0] - HOLE[0]) * q + shake).round(),
            (HOLE[1] + (to[1] - HOLE[1]) * q + arc * sag).round(),
        ];
        if at == last || fray > 0. && (i as f32 * 1.9).sin() > 1. - fray * 0.9 {
            continue;
        }
        last = at;
        d.fill([ox + at[0], oy + at[1], 1., 1.], colour);
    }
}

fn lamps(d: &mut dyn DrawContext, f: &Fight, [x, y]: [f32; 2]) {
    let blinks = (f.time as f32 * 40.).sin() < -0.4;
    for i in 0..LAMPS {
        let at = lamp(i);
        let band = band(at);
        let on = f.tension >= at && !(band == 3 && blinks);
        let left = x + (8. + 14.2 * (i as f32 + 0.5)).round() - 3.;
        if on {
            d.fill([left - 1., y + 7., 8., 8.], GLOW[band]);
        }
        d.sprite(
            "angler:fight_lamps",
            [12. * band as f32 + if on { 6. } else { 0. }, 0., 6., 7.],
            [left, y + 7., 6., 7.],
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_lights_change_colour_where_the_rules_do() {
        let bands: Vec<_> = (0..LAMPS).map(|i| band(lamp(i))).collect();
        assert!(bands.is_sorted());
        assert_eq!(
            [0, 1, 2, 3].map(|b| bands.iter().filter(|&&x| x == b).count()),
            [3, 11, 2, 4]
        );
        for (tension, colour) in [(0.1, 0), (0.18, 1), (0.5, 1), (0.8, 2), (0.9, 3), (1.3, 3)] {
            assert_eq!(band(tension), colour);
        }
        assert!(lamp(LAMPS - 1) < 1.3);
    }
    #[test]
    fn the_bar_goes_from_empty_to_full() {
        assert_eq!(reeled(t::START_DISTANCE), 0.);
        assert_eq!(reeled(1.), 0.);
        assert_eq!(reeled(t::LANDED_DISTANCE), 1.);
        assert!((reeled(0.47) - 0.5).abs() < 1e-6);
    }
    #[test]
    fn the_fish_has_a_body_a_narrow_wrist_and_a_wide_tail() {
        let tall = |q| outline(q, 19.).iter().sum::<f32>();
        assert!(tall(0.) < 4. && tall(0.4) > 18. && tall(0.79) < 8. && tall(1.) > 18.);
        // The fin is on its back only.
        assert!(outline(0.46, 19.)[0] > outline(0.46, 19.)[1]);
    }
}
