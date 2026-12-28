//! Draw behind the menu so snow never captures a click or covers a label.
use crate::layout::Layout;
use mod_api::{ClientHost, DrawContext};
use std::{cell::RefCell, time::Instant};

mod panorama;

const BINS: usize = 160;
const LIMIT: f32 = 12.;

struct Flake {
    x: f32,
    y: f32,
    speed: f32,
    vx: f32,
    vy: f32,
    depth: f32,
}

struct Snow {
    last: Instant,
    mouse: Option<[f32; 2]>,
    flakes: Vec<Flake>,
    bank: [f32; BINS],
    seed: u32,
}

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
impl Snow {
    fn new(count: u16) -> Self {
        let mut seed = 83268;
        let flakes = (0..count)
            .map(|_| {
                let depth = random(&mut seed);
                Flake {
                    x: random(&mut seed) * 480.,
                    y: random(&mut seed) * 270.,
                    speed: 8. + depth * 20.,
                    vx: 0.,
                    vy: 0.,
                    depth,
                }
            })
            .collect();
        Self {
            last: Instant::now(),
            mouse: None,
            flakes,
            bank: std::array::from_fn(|_| random(&mut seed) * 2.),
            seed,
        }
    }

    fn update(&mut self, dt: f32, mouse: [f32; 2], radius: f32) {
        let [mx, my] = mouse;
        let [px, py] = self.mouse.replace(mouse).unwrap_or(mouse);
        let dx = mx - px;
        let dy = my - py;
        let motion = dx.hypot(dy);
        let sweep = radius > 0. && motion > 0. && motion < 200.;
        for f in &mut self.flakes {
            if sweep {
                // Use the nearest point of the whole stroke, even at low FPS.
                let t = (((f.x - px) * dx + (f.y - py) * dy) / (motion * motion)).clamp(0., 1.);
                let x = f.x - px - dx * t;
                let y = f.y - py - dy * t;
                let distance = x.hypot(y);
                let impulse = (1. - distance / radius).max(0.) * motion.min(20.) * 2.;
                f.vx = (f.vx + (dx / motion + x / distance.max(1.)) * impulse).clamp(-130., 130.);
                f.vy = (f.vy + (dy / motion + y / distance.max(1.)) * impulse).clamp(-90., 90.);
            }
            f.vx *= (-3.2 * dt).exp();
            f.vy *= (-3.2 * dt).exp();
            f.y += (f.speed + f.vy) * dt;
            f.x =
                (f.x + (f.vx + 3. + (f.y * 0.06 + f.depth * 10.).sin() * 6.) * dt).rem_euclid(480.);
            let bin = ((f.x / 3.) as usize).min(BINS - 1);
            if f.y >= 270. - self.bank[bin] {
                self.bank[bin] = (self.bank[bin] + 0.3 + f.depth).min(LIMIT);
                f.x = random(&mut self.seed) * 480.;
                f.y = -2.;
                f.vx = 0.;
                f.vy = 0.;
            }
        }
        for i in 0..BINS - 1 {
            let flux = (self.bank[i + 1] - self.bank[i]) * (dt * 4.).min(0.45);
            self.bank[i] += flux;
            self.bank[i + 1] -= flux;
        }
        if sweep && my > 270. - radius.min(20.) {
            let side = if dx >= 0. { 1 } else { -1 };
            let edge = ((mx / 3.) as i32 + side * 6).clamp(0, BINS as i32 - 1) as usize;
            for i in 0..BINS {
                let x = i as f32 * 3.;
                if x >= px.min(mx) - 9. && x <= px.max(mx) + 9. && i != edge {
                    let amount = self.bank[i] * 0.7;
                    self.bank[i] -= amount;
                    self.bank[edge] = (self.bank[edge] + amount).min(LIMIT);
                }
            }
        }
    }
}

thread_local! { static STORM:RefCell<Option<Snow>>=const{RefCell::new(None)}; }

pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    cfg: &Layout,
    mouse: [f32; 2],
    paused: bool,
) {
    let [w, h] = draw.size();
    if w < 1. || h < 1. {
        return;
    }
    let screen = [0., 0., w, h];
    if paused {
        draw.fill(screen, 0x92101c30);
    } else if !crate::media::draw(draw) {
        if cfg.panorama && cfg.alpine {
            panorama::draw(host, draw, [w, h]);
        } else if !cfg.panorama {
            draw.fill(screen, cfg.background | 0xff000000);
            if cfg.landscape {
                let s = (w / 480.).max(h / 270.);
                draw.sprite(
                    "frostui:range",
                    [0., 0., 480., 270.],
                    [
                        (w - 480. * s) * 0.5,
                        (h - 270. * s) * 0.5,
                        480. * s,
                        270. * s,
                    ],
                    None,
                );
            }
        }
    }
    if !cfg.winter || cfg.snow == 0 {
        return;
    }
    STORM.with_borrow_mut(|state| {
        if state
            .as_ref()
            .is_some_and(|s| s.flakes.len() != cfg.snow as usize)
        {
            *state = None;
        }
        let snow = state.get_or_insert_with(|| Snow::new(cfg.snow));
        let dt = snow.last.elapsed().as_secs_f32().min(0.05);
        snow.last = Instant::now();
        let sx = w / 480.;
        let sy = h / 270.;
        snow.update(dt, [mouse[0] / sx, mouse[1] / sy], cfg.push as f32);
        for f in &snow.flakes {
            let d = sy * (0.6 + f.depth * f.depth * 1.6);
            let alpha = (68. + f.depth * 177.) as u32;
            draw.fill([f.x * sx, f.y * sy, d, d], (alpha << 24) | 0xeffaff);
        }
        for (i, &height) in snow.bank.iter().enumerate() {
            draw.fill(
                [
                    i as f32 * 3. * sx,
                    h - height * sy,
                    3. * sx + 0.1,
                    height * sy,
                ],
                0xffdaeefa,
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_pushes_without_adding_flakes() {
        let mut snow = Snow::new(1);
        snow.flakes[0].x = 240.;
        snow.flakes[0].y = 230.;
        snow.update(0., [210., 230.], 30.);
        snow.update(0.01, [275., 230.], 30.);
        assert!(snow.flakes[0].vx > 0.);
        snow.bank.fill(6.);
        snow.update(0., [240., 269.], 30.);
        assert!(snow.bank[83] < 6.);
        for _ in 0..6000 {
            snow.update(0.04, [240., 269.], 30.);
        }
        assert!(snow.bank.iter().all(|h| (0.0..=LIMIT).contains(h)));
        assert_eq!(snow.flakes.len(), 1);
    }
}
