// What the engine side needs to know of the sea: how deep it is in a chunk and how high it stands at a place.
use super::{Dim, Game, Uploads};
use horizon_client::blocks::Fluid;
use hydroflow::sea::{self, At, Depths, MOST, REST, TOP};

/// Blocks above the surface that have to be free. Anything lower calms the waves, so that they never cut through it.
const ROOM: i32 = 4;
/// This much above it makes it a lake in a cave. Bridges, decks and trees over the sea are thinner.
const ROOF: usize = 6;
const DEEP: i32 = sea::SEEN as i32;
/// As `mesher::FLUID_BIT`: clear on water and lava while a shader pack draws the terrain.
const SOLID_BIT: u32 = 0x0800_0000;

fn depths(game: &Game<'_>, [cx, cz]: At) -> Option<Depths> {
    let chunk = game.world.chunks.get(&(cx, cz))?;
    let facts = game.res.facts();
    Some(std::array::from_fn(|i| {
        let (x, z) = (i as i32 & 15, i as i32 >> 4);
        let water = chunk.block(x, TOP, z);
        let top = facts.get(water);
        if top.fluid != Fluid::Water || top.fluid_level != 8 || top.fluid_falling || &*top.name != "minecraft:water" {
            return 0;
        }
        if (1..=ROOM).any(|up| chunk.block(x, TOP + up, z) != game.world.air) {
            return 0;
        }
        let sky = game.world_surface(cx * 16 + x, cz * 16 + z);
        if (TOP + ROOM + 1..sky).filter(|&y| chunk.block(x, y, z) != game.world.air).nth(ROOF - 1).is_some() {
            return 0;
        }
        // Kelp and seagrass count as ground. They calm the waves in the real sea too, and a trough would bare them here.
        (1..DEEP).take_while(|down| chunk.block(x, TOP - down, z) == water).count() as u8 + 1
    }))
}

/// The two lowest bits of each colour.
const HIDDEN: u32 = 0x0003_0303;

/// Stores how open the sea is in the two lowest bits of each colour of its surface. All other water gets a zero there, or
/// the shader would take a river a few blocks above for a part of the sea.
pub fn mark(mut uploads: Uploads, game: &Game<'_>) -> Uploads {
    // Also with the waves switched off and while the shader pack still loads. The pack takes whatever it finds in these bits
    // once it is there, and the meshes are not made again for it.
    if uploads.is_empty() || !matches!(game.dim, Dim::Overworld) {
        return uploads;
    }
    let mut side = sea::side(true);
    let now = game.world.game_time;
    for ((cx, section, cz), mesh) in &mut uploads {
        let bottom = game.world.layout().min_y() + *section * 16;
        for vertex in mesh.translucent.iter_mut().filter(|vertex| vertex.color & SOLID_BIT == 0) {
            vertex.color &= !HIDDEN;
        }
        if bottom != TOP & !15 || mesh.translucent.is_empty() {
            continue;
        }
        let at = [*cx, *cz];
        if let Some(depths) = depths(game, at) {
            side.charts.sound(at, depths, now);
        }
        let chart = side.charts.chart(at, now, &|at| depths(game, at));
        let rest = (REST - f64::from(bottom)) as f32;
        let mut open = 0;
        for vertex in &mut mesh.translucent {
            if vertex.color & SOLID_BIT != 0 || (vertex.pos[1] - rest).abs() > 0.02 {
                continue;
            }
            let corner = |v: f32| (v.round() as usize).min(16);
            let value = chart.0[corner(vertex.pos[2])][corner(vertex.pos[0])].min(MOST);
            let bits = u32::from(value >> 4) | u32::from(value >> 2 & 3) << 8 | u32::from(value & 3) << 16;
            vertex.color |= bits;
            open = open.max(value);
        }
        if open > 0 && let Some([low, high]) = &mut mesh.bounds {
            low.y -= 3.5;
            high.y += 4.5;
        }
        side.charts.show(at, chart);
    }
    uploads
}

/// Sends chunks back to the mesher once the coast around them is known.
pub fn refresh(game: &mut Game<'_>) {
    if game.renderer.is_none() {
        return;
    }
    let now = game.world.game_time;
    let outdated = {
        let mut side = sea::side(true);
        if now % 200 == 0 {
            side.charts.retain(|[cx, cz]| game.world.chunks.contains_key(&(cx, cz)));
        }
        side.charts.outdated(6, now, &|at| depths(game, at))
    };
    let section = (TOP - game.world.layout().min_y()) >> 4;
    for [cx, cz] in outdated {
        game.world.dirty_sections.insert((cx, section, cz));
    }
}

/// How high the sea stands at a place, `ahead` ticks from now, or `None` away from it.
pub fn surface(game: &Game<'_>, [x, z]: [f64; 2], ahead: f64) -> Option<f64> {
    let mut side = sea::side(game.remote.is_some());
    if !side.awake {
        return None;
    }
    let at = [x, z].map(|v| (v / 16.).floor() as i32);
    let now = game.world.game_time;
    side.charts.chart(at, now, &|at| depths(game, at));
    side.wave(x, z, now as f64 + ahead).map(|wave| REST + wave)
}
