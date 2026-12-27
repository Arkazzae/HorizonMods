//! Claw prints are local decals, never blocks in a player's build.
use mod_api::*;
use std::sync::Mutex;
type Point = [f64; 3];
struct Print {
    id: u32,
    at: Point,
    step: [f64; 2],
    left: bool,
    born: i64,
}
static SNOW: Mutex<Vec<Print>> = Mutex::new(Vec::new());
pub fn reset() {
    SNOW.lock().unwrap().clear();
}
pub fn tick(host: &dyn ClientHost) {
    let Some(l) = host.client_session().client_level() else {
        return;
    };
    if l.dimension().id(host).as_deref() != Some("minecraft:overworld") {
        reset();
        return;
    }
    let Some(now) = l.game_time(host) else { return };
    if now % 3 != 0 {
        return;
    }
    let stage = super::stage();
    let mut snow = SNOW.lock().unwrap();
    snow.retain(|p| (0..360).contains(&(now - p.born)));
    for (&id, look) in &stage.looks {
        if look.skin != "postman" || !matches!(look.clip.as_str(), "walk" | "chase" | "bridge") {
            continue;
        }
        let Some(e) = host.entity(id) else { continue };
        let Some([x, y, z]) = e.position(host) else {
            continue;
        };
        let prev = snow.iter().rev().find(|p| p.id == id);
        let (dx, dz, left) = if let Some(p) = prev {
            let (dx, dz) = (x - p.at[0], z - p.at[2]);
            if dx.hypot(dz) < 0.98 {
                continue;
            }
            (dx, dz, !p.left)
        } else {
            let [a, _, b] = e.velocity(host).unwrap_or_default();
            (a, b, true)
        };
        let len = dx.hypot(dz);
        if len < 0.001 {
            continue;
        }
        let Some(hit) = l.clip(
            host,
            [x, y + 0.38, z],
            [x, y - 0.31, z],
            ClipBlock::Outline,
            ClipFluid::None,
        ) else {
            continue;
        };
        if hit.miss || hit.inside || hit.face != BlockFace::Up {
            continue;
        }
        let Some(block) = l.block_state(host, hit.block) else {
            continue;
        };
        let blocks = host.block_states();
        let Ok(name) = blocks.name(block.block()) else {
            continue;
        };
        if !matches!(
            name.as_ref(),
            "minecraft:snow" | "minecraft:snow_block" | "minecraft:powder_snow"
        ) {
            continue;
        }
        snow.push(Print {
            id,
            at: hit.location,
            step: [dx / len, dz / len],
            left,
            born: now,
        });
    }
    if snow.len() > 80 {
        let extra = snow.len() - 80;
        snow.drain(..extra);
    }
}
pub fn draw(e: &mut SubmitCustomGeometryEvent<'_>) {
    let snow = SNOW.lock().unwrap();
    if snow.is_empty() {
        return;
    }
    let mut quads = Vec::new();
    for p in snow.iter() {
        let alpha = ((p.born + 360 - e.view.game_time).clamp(0, 80) * 2) as u32;
        let [x, y, z] = p.at;
        let [dx, dz] = p.step;
        let point = |u: f64, v: f64| {
            let side = u + if p.left { 0.16 } else { -0.16 };
            [x + v * dx - side * dz, y + 0.008, z + v * dz + side * dx]
        };
        // A pad and three narrowing grooves. The middle toe reaches farthest.
        let mut mark = |q| {
            quads.push(WorldQuad::new(
                q,
                (alpha << 24) | 0x26202b,
                WorldDepth::Tested,
            ))
        };
        mark([
            point(-0.066, -0.092),
            point(-0.088, 0.07),
            point(0.088, 0.07),
            point(0.066, -0.092),
        ]);
        for side in [-1., 0., 1.] {
            let toe = side * 0.065;
            let tip = side * 0.154;
            let reach = if side == 0. { 0.36 } else { 0.273 };
            mark([
                point(toe - 0.032, 0.04),
                point(tip - 0.009, reach),
                point(tip + 0.009, reach),
                point(toe + 0.032, 0.04),
            ]);
        }
    }
    let _ = e.draw.quads(&quads);
}
