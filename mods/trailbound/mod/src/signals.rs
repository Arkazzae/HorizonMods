//! Mark a position with coloured dust. Rocket bursts stop below a solid ceiling.
use super::{Deed, lock, ours, queue, sound};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

static DUST: OnceLock<ParticleKey> = OnceLock::new();
const HUES: [(&str, u32); 4] = [
    ("red", 0xff4531),
    ("golden", 0xffce36),
    ("green", 0x6dff88),
    ("blue", 0x588eff),
];
struct Signal {
    level: LevelRef,
    start: i64,
    origin: [f64; 3],
    height: f64,
    rgb: u32,
}
static ACTIVE: Mutex<Vec<Signal>> = Mutex::new(Vec::new());
struct Ignite;
#[mod_api::horizon_part]
impl ItemPart for Ignite {
    fn use_item(&self, host: HostSide, e: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Server(_)) {
            queue(e.player, Deed::Signal(e.hand))
        }
        Some(InteractionResult::Success)
    }
}
pub fn register(r: &mut dyn Registrar) {
    let _ = DUST.set(r.particle_key("minecraft:dust"));
    for (name, _) in HUES {
        for ending in ["flare", "signal_rocket"] {
            let key = r.item_key(&format!("trailbound:{name}_{ending}"));
            r.item_part(key, Ignite);
        }
    }
}
pub fn fire(h: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, hand: Hand) {
    let e = p.entity();
    let living = LivingRef::new(e);
    let Some(stack) = living.hand_item(h, hand) else {
        return;
    };
    let Some(id) = ours(h, &stack) else { return };
    let Some((name, kind)) = id.split_once('_') else {
        return;
    };
    let Some((_, rgb)) = HUES.into_iter().find(|(v, _)| *v == name) else {
        return;
    };
    let (Some(eye), Some(view), Some(start)) =
        (e.eye_position(h), e.view_vector(h), l.game_time(h))
    else {
        return;
    };
    let (origin, height) = match kind {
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
            if top < 3. {
                return;
            }
            (eye, top)
        }
        "flare" => {
            let to = std::array::from_fn(|i| eye[i] + view[i] * 9.);
            let Some(hit) = l.clip(h, eye, to, ClipBlock::Collider, ClipFluid::None) else {
                return;
            };
            let mut at = if hit.miss {
                to
            } else {
                std::array::from_fn(|i| hit.location[i] - view[i] * 0.1)
            };
            if let Some(ground) = l.clip(
                h,
                at,
                [at[0], at[1] - 32., at[2]],
                ClipBlock::Collider,
                ClipFluid::None,
            ) && !ground.miss
            {
                at[1] = ground.location[1] + 0.18
            }
            (at, 0.)
        }
        _ => return,
    };
    if lock(&ACTIVE).len() >= 96 {
        return;
    }
    if p.has_infinite_materials(h) != Some(true)
        && living.set_hand_item(h, hand, stack.shrink(1)) != Ok(true)
    {
        return;
    }
    sound(
        h,
        l,
        eye,
        if height > 0. {
            "minecraft:entity.firework_rocket.launch"
        } else {
            "minecraft:item.flintandsteel.use"
        },
    );
    lock(&ACTIVE).push(Signal {
        level: l,
        start,
        origin,
        height,
        rgb,
    });
}
fn altitude(height: f64, t: i64) -> Option<f64> {
    if height == 0. {
        return (t < 3600).then_some(0.);
    }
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
    t < 40 && altitude(height, t).is_some_and(|y| height > 0. && y < 1.5)
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    if lock(&ACTIVE).is_empty() {
        return;
    }
    let (Some(now), Some(key)) = (l.game_time(h), DUST.get()) else {
        return;
    };
    lock(&ACTIVE).retain(|s| {
        if s.level != l {
            return true;
        }
        let t = now - s.start;
        let Some(y) = altitude(s.height, t) else {
            return false;
        };
        if t % 4 == 0 && !in_the_face(s.height, t) {
            let [_, r, g, b] = s.rgb.to_be_bytes().map(|x| f32::from(x) / 255.);
            let mut spot = s.origin;
            spot[1] += y;
            let burst = s.height > 0. && t == 40;
            if burst {
                sound(h, l, spot, "minecraft:entity.firework_rocket.blast");
            }
            let particle = ParticleOptions {
                color: [r, g, b, 1.],
                scale: if burst { 3. } else { 1.6 },
                ..ParticleOptions::simple(*key)
            };
            l.send_particles_forced(
                h,
                &particle,
                None,
                spot,
                if burst { [1.2; 3] } else { [0.07, 0.2, 0.07] },
                0.03,
                if burst { 80 } else { 5 },
            );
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
        assert!(altitude(0., 3600).is_none());
    }
    #[test]
    fn dust_starts_above_the_eyes() {
        assert!(in_the_face(50., 0) && !in_the_face(50., 4));
        assert!(in_the_face(3., 16) && !in_the_face(3., 40));
        assert!(!in_the_face(0., 0));
    }
}
