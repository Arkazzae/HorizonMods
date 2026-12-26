mod body;

use crate::weather::{Climate, Weather};
use body::{Body, Conditions, Water};
use mod_api::{ClientHost, DrawContext, Heightmap, LevelRef, LightLayer};

pub const LAYER: &str = "weatherfront:exposure";

#[derive(Default)]
pub struct Exposure {
    body: Body,
    ticks: u8,
}

fn warmth(host: &dyn ClientHost, level: LevelRef, [x, y, z]: [i32; 3], sheltered: bool) -> f32 {
    // Skip the scan in unlit terrain. Only burning sources count, not torches or lamps.
    if level
        .brightness(host, LightLayer::Block, [x, y, z])
        .unwrap_or(0)
        == 0
    {
        return 0.;
    }
    let sources = [
        "fire",
        "soul_fire",
        "campfire",
        "soul_campfire",
        "lava",
        "furnace",
        "blast_furnace",
        "smoker",
        "magma_block",
    ]
    .map(|name| host.block_key(&format!("minecraft:{name}")));
    let radius = if sheltered { 10 } else { 7 };
    let mut best = radius * radius;
    for dy in -3..=3 {
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d = dx * dx + dy * dy + dz * dz;
                if d >= best {
                    continue;
                }
                let pos = [x + dx, y + dy, z + dz];
                let Some(key) = level.block(host, pos) else {
                    continue;
                };
                if sources.contains(&Some(key))
                    && level.block_property(host, pos, "lit").as_deref() != Some("false")
                {
                    if d <= 6 {
                        return 1.;
                    }
                    best = d;
                }
            }
        }
    }
    let distance = (best as f32).sqrt();
    let t = ((distance - 2.5) / (radius as f32 - 2.5)).clamp(0., 1.);
    1. - t * t * (3. - 2. * t)
}

impl Exposure {
    pub fn tick(
        &mut self,
        host: &dyn ClientHost,
        climate: Climate,
        weather: Weather,
        eye: [i32; 3],
    ) {
        self.ticks = (self.ticks + 1) % 20;
        if self.ticks != 0 {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        if player.is_spectator(host) != Some(false) {
            self.body = Body::default();
            return;
        }
        let entity = player.entity();
        let Some(level) = host.client_session().client_level() else {
            return;
        };
        let [x, y, z] = eye;
        let sheltered = host
            .client_surface_heights(&[(x, z)], Heightmap::MotionBlocking)
            .ok()
            .and_then(|v| v.into_iter().next().flatten())
            .is_some_and(|top| top > y);
        let water = if entity.is_under_water(host) == Some(true) {
            Water::Submerged
        } else if entity.is_in_water(host) == Some(true) {
            Water::Wading
        } else {
            Water::Dry
        };
        let heat = warmth(host, level, eye, sheltered);
        self.body.step(Conditions {
            cold: climate == Climate::Cold,
            sheltered,
            snow: weather.snow,
            rain: weather.rain,
            storm: weather.storm,
            water,
            heat,
        });
    }

    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext) {
        let b = self.body;
        if host.local_player().and_then(|p| p.is_spectator(host)) != Some(false) {
            return;
        }
        let [w, h] = draw.size().map(f32::floor);
        let right = host
            .hud_layer_bounds("minecraft:hotbar")
            .map_or((w / 2.).floor() + 91., |[x, _, width, _]| x + width);
        let (x, y) = if right + 75. <= w {
            (right + 5., h - 21.)
        } else {
            (w - 69., h - 53.)
        };
        draw.fill([x, y, 65., 18.], 0xc410141d);
        let icon = if b.warming {
            "weatherfront:exposure/flame"
        } else {
            "weatherfront:exposure/snowflake"
        };
        draw.sprite(icon, [0., 0., 11., 11.], [x + 3., y + 3., 11., 11.], None);
        let color = if b.warmth <= 0.25 {
            0xffff6558
        } else if b.warmth < 0.5 {
            0xff94d8ff
        } else {
            0xffffb54c
        };
        for (dy, amount, tint) in [(4., b.warmth, color), (11., b.wetness, 0xff69bfff)] {
            draw.fill([x + 18., y + dy, 43., 4.], 0xff353d4c);
            if amount > 0. {
                draw.fill([x + 18., y + dy, (43. * amount).round().max(1.), 4.], tint);
            }
        }
        for i in 0..(b.wetness * 3.).ceil() as i32 {
            draw.sprite(
                "weatherfront:exposure/drop",
                [0., 0., 5., 8.],
                [x + 11. - 5. * i as f32, y + 9., 5., 8.],
                None,
            );
        }
    }
}
