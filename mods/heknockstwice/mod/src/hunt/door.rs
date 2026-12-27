//! Only a clear, open passage can admit the hunched Postman.
use super::{Point, face};
use mod_api::{EntityRef, LevelRef, ServerHost};

pub const ID: &str = "heknockstwice:intruder";

pub struct Entry {
    pub start: Point,
    pub end: Point,
    block: [i32; 3],
}
fn open(host: &dyn ServerHost, l: LevelRef, pos: [i32; 3]) -> Option<[f64; 2]> {
    let state = host.block_state_string(l.block_state(host, pos)?)?;
    if !state.split('[').next()?.ends_with("_door")
        || !state.contains("open=true")
        || !state.contains("half=lower")
    {
        return None;
    }
    Some(
        if state.contains("facing=north") || state.contains("facing=south") {
            [0., 1.]
        } else {
            [1., 0.]
        },
    )
}
fn space(host: &dyn ServerHost, l: LevelRef, [x, y, z]: Point) -> bool {
    l.has_collisions(
        host,
        [x - 0.35, y + 0.01, z - 0.35, x + 0.35, y + 1.92, z + 0.35],
    ) == Some(false)
        && l.has_collisions(
            host,
            [x - 0.16, y - 0.16, z - 0.16, x + 0.16, y - 0.01, z + 0.16],
        ) == Some(true)
}

pub fn find(host: &dyn ServerHost, l: LevelRef, p: Point) -> Option<Entry> {
    let [x, y, z] = p.map(|v| v.floor() as i32);
    for r in 1_i32..=6 {
        for a in -r..=r {
            for b in -r..=r {
                if a.abs().max(b.abs()) != r {
                    continue;
                }
                let block = [x + a, y, z + b];
                let Some([dx, dz]) = open(host, l, block) else {
                    continue;
                };
                let [u, _, v] = block.map(|n| n as f64 + 0.5);
                let dist = (p[0] - u) * dx + (p[2] - v) * dz;
                if dist.abs() < 1.9 {
                    continue;
                }
                let sign = dist.signum();
                // An open vanilla panel still occupies 3/16 of the aperture.
                for side in [-0.095, 0.095] {
                    let at = |d: f64| {
                        [
                            u + dx * sign * d + dz * side,
                            y as f64,
                            v + dz * sign * d - dx * side,
                        ]
                    };
                    if (0..=12).all(|n| space(host, l, at(-1.5 + n as f64 * 0.25)))
                        && l.line_of_sight(host, super::high(p, 1.55), super::high(at(0.), 1.3))
                            == Some(true)
                    {
                        return Some(Entry {
                            block,
                            start: at(-1.5),
                            end: at(1.5),
                        });
                    }
                }
            }
        }
    }
    None
}

impl Entry {
    pub fn walk(
        &self,
        host: &mut dyn ServerHost,
        l: LevelRef,
        e: EntityRef,
        at: Point,
        age: i64,
    ) -> Option<bool> {
        let [x, _, z] = [0, 1, 2].map(|i| self.end[i] - at[i]);
        let d = x.hypot(z);
        if d < 0.15 {
            return None;
        }
        if age > 78 || open(host, l, self.block).is_none() || !space(host, l, at) {
            return Some(false);
        }
        let speed = (age as f64 * 0.009).min(0.078).min(d * 0.24);
        face(host, e, (-x).atan2(z).to_degrees() as f32);
        e.set_velocity(host, [x / d * speed, 0., z / d * speed]);
        Some(true)
    }
}
