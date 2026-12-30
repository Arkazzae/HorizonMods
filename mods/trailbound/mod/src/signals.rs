//! Server-owned projectiles and landing signals. Clients only interpolate.
mod flare;
pub mod view;

use super::{Deed, lock, ours, queue, sound};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

static DUST: OnceLock<ParticleKey> = OnceLock::new();
static SMOKE: OnceLock<ParticleKey> = OnceLock::new();
const HUES: [(&str, u32); 4] = [
    ("red", 0xff4531),
    ("golden", 0xffce36),
    ("green", 0x6dff88),
    ("blue", 0x588eff),
];
struct Signal {
    level: LevelRef,
    start: i64,
    hue: usize,
    kind: Kind,
}
enum Kind {
    Rocket { origin: [f64; 3], height: f64 },
    Flare(flare::Flare),
}
static ACTIVE: Mutex<Vec<Signal>> = Mutex::new(Vec::new());
struct Ignite {
    flare: bool,
}
#[mod_api::horizon_part]
impl ItemPart for Ignite {
    fn use_item(&self, host: HostSide, e: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Server(_)) {
            queue(e.player, Deed::Signal(e.hand))
        }
        // A flare swings at release, after it has sparked in the hand.
        Some(if self.flare {
            InteractionResult::Consume
        } else {
            InteractionResult::Success
        })
    }
}
pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:dust"));
    let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
    for (name, _) in HUES {
        for ending in ["flare", "signal_rocket"] {
            let key = r.item_key(&format!("trailbound:{name}_{ending}"));
            r.item_part(
                key,
                Ignite {
                    flare: ending == "flare",
                },
            );
        }
    }
    view::register(r);
}
fn consume(h: &mut dyn ServerHost, p: PlayerRef, hand: Hand, stack: ItemStack) -> bool {
    p.has_infinite_materials(h) == Some(true)
        || LivingRef::new(p.entity()).set_hand_item(h, hand, stack.shrink(1)) == Ok(true)
}
pub fn fire(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, hand: Hand) {
    let e = p.entity();
    let Some(stack) = LivingRef::new(e).hand_item(h, hand) else {
        return;
    };
    let Some(id) = ours(h, &stack) else { return };
    let Some((name, kind)) = id.split_once('_') else {
        return;
    };
    let Some(hue) = HUES.iter().position(|(v, _)| *v == name) else {
        return;
    };
    let (Some(eye), Some(start)) = (e.eye_position(h), l.game_time(h)) else {
        return;
    };
    {
        let active = lock(&ACTIVE);
        if active.len() >= 96
            || active
                .iter()
                .any(|s| matches!(&s.kind, Kind::Flare(f) if f.lighting(p)))
        {
            return;
        }
    }
    let kind = match kind {
        "signal_rocket" => {
            let Some(roof) = l.clip(
                h,
                eye,
                [eye[0], eye[1] + 50., eye[2]],
                ClipBlock::Collider,
                ClipFluid::None,
            ) else {
                return;
            };
            let top = if roof.miss {
                50.
            } else {
                roof.location[1] - eye[1] - 0.5
            };
            if top < 3. || !consume(h, p, hand, stack) {
                return;
            }
            sound(h, l, eye, "minecraft:entity.firework_rocket.launch");
            Kind::Rocket {
                origin: eye,
                height: top,
            }
        }
        "flare" => {
            sound(h, l, eye, "minecraft:item.flintandsteel.use");
            view::ignite(h, p, hand);
            Kind::Flare(flare::Flare::new(p, hand, stack.item()))
        }
        _ => return,
    };
    lock(&ACTIVE).push(Signal {
        level: l,
        start,
        kind,
        hue,
    });
}

fn dust(
    h: &mut dyn ServerHost,
    l: LevelRef,
    hue: usize,
    spot: [f64; 3],
    spread: [f64; 3],
    scale: f32,
    count: i32,
) {
    let Some(key) = DUST.get() else { return };
    let [_, r, g, b] = HUES[hue].1.to_be_bytes().map(|x| f32::from(x) / 255.);
    let particle = ParticleOptions {
        color: [r, g, b, 1.],
        scale,
        ..ParticleOptions::simple(*key)
    };
    l.send_particles_forced(h, &particle, None, spot, spread, 0.03, count);
}
fn altitude(height: f64, t: i64) -> Option<f64> {
    if t >= 640 {
        return None;
    }
    Some(if t < 40 {
        height * t as f64 / 40.
    } else {
        height * (1. - (t - 40) as f64 / 600.)
    })
}
/// Whether a rocket is still right in front of the eyes of whoever fired it.
fn in_the_face(height: f64, t: i64) -> bool {
    t < 40 && altitude(height, t).is_some_and(|y| y < 1.5)
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if lock(&ACTIVE).is_empty() {
        return;
    }
    let Some(now) = l.game_time(h) else { return };
    lock(&ACTIVE).retain_mut(|s| {
        if s.level != l {
            return true;
        }
        let t = now - s.start;
        let (mut spot, height) = match &mut s.kind {
            Kind::Flare(f) => return f.tick(h, l, s.hue, t),
            Kind::Rocket { origin, height } => (*origin, *height),
        };
        let Some(y) = altitude(height, t) else {
            return false;
        };
        if t % 4 == 0 && !in_the_face(height, t) {
            spot[1] += y;
            if t == 40 {
                sound(h, l, spot, "minecraft:entity.firework_rocket.blast");
                dust(h, l, s.hue, spot, [1.2; 3], 3., 80);
            } else {
                dust(h, l, s.hue, spot, [0.07, 0.2, 0.07], 1.6, 5);
            }
        }
        true
    });
}
pub fn closed() {
    lock(&ACTIVE).clear()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rocket_falls_after_ascent() {
        assert_eq!(altitude(40., 40), Some(40.));
        assert_eq!(altitude(40., 340), Some(20.));
        assert!(altitude(40., 640).is_none());
    }
    #[test]
    fn dust_starts_above_the_eyes() {
        assert!(in_the_face(50., 0) && !in_the_face(50., 4));
        assert!(in_the_face(3., 16) && !in_the_face(3., 40));
    }
}
