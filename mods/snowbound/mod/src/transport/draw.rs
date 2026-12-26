//! Draws what a driver rides, under the driver: it can't lag behind them.

use crate::physics::Vehicle;
use mod_api::{
    BlockEntityDrawContext, EntityRenderLayer, EntityRenderState, LayerTarget, PlayerModel,
    PosedParts,
};

use super::{
    client::{client, yaw},
    feel, parked, team,
};
use crate::mob_models;

pub const PLAYERS: [LayerTarget; 2] = [
    LayerTarget::Player(PlayerModel::Wide),
    LayerTarget::Player(PlayerModel::Slim),
];

/// Degrees by which a sled leans into a sharp turn.
const LEAN: f32 = 6.0;
/// The second of a running reindeer's clip with its legs stretched out.
const STRIDE: f32 = 0.15;

pub struct Under;

impl EntityRenderLayer for Under {
    fn submit(
        &self,
        entity: &EntityRenderState,
        _parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let (driving, seen, offset) = {
            let client = client();
            let Some(driving) = client.drivers.get(&entity.id) else {
                return Ok(());
            };
            let Some(seen) = client.seen.get(&entity.id) else {
                return Ok(());
            };
            (
                *driving,
                seen.at(entity.partial),
                client.model_offset(entity.id, entity.partial),
            )
        };
        let pace = seen.speed.abs();
        let vehicle = driving.vehicle();
        let body_yaw = entity.living.map_or(entity.yaw, |l| l.body_rot);
        let seconds = ((draw.game_time() as f64 + f64::from(draw.partial())) / 20.0) as f32;

        draw.push();
        // over the steps of the ground, not up and down with every one
        draw.translate([0.0, feel::lift(entity.id, entity.partial) as f32, 0.0]);
        // out of the body's turn and into the ride's; the driver's feet are where the ride's entity is
        draw.rotate_about([0.0, 1.0, 0.0], body_yaw, [0.0; 3]);
        draw.translate(offset);
        draw.rotate_about([0.0, 1.0, 0.0], -yaw(seen.heading), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], seen.pitch, [0.0; 3]);
        let into_turn = if vehicle.astride() {
            0.0
        } else {
            seen.steer * (pace / 10.0).min(1.0) * LEAN
        };
        draw.rotate_about([0.0, 0.0, 1.0], seen.roll - into_turn, [0.0; 3]);
        let drawn = match vehicle {
            Vehicle::Reindeer => {
                // the clip of a jump lifts the whole animal into its rider: in the air it holds one stride instead
                let flies = seen.air > 0.5;
                let seconds = if flies { STRIDE } else { seconds };
                let clip = match () {
                    () if flies || pace > 6.0 => "run",
                    () if pace > 0.5 => "walk",
                    () => "idle",
                };
                let saddle =
                    team::saddle_name(driving.saddle()).map(|name| format!("saddle_{name}"));
                let mut wears: Vec<&str> = saddle.iter().map(String::as_str).collect();
                if mob_models::glowing(driving.mount) {
                    wears.push("glowing_nose");
                }
                let mount = mob_models::draw_model("reindeer", draw, clip, seconds, &wears, "");
                if let Ok(poses) = &mount {
                    super::traces::reins(draw, poses);
                }
                mount
            }
            _ => {
                // the other clips of the sled are a show of what it can do, here its real moves do that
                let clip = "idle";
                let wears: &[&str] = if driving.cargo {
                    &["red", "cargo"]
                } else {
                    &["red"]
                };
                let sled = mob_models::draw_model("sled", draw, clip, seconds, wears, "");
                let count = match vehicle {
                    Vehicle::DogSled => 4,
                    Vehicle::ReindeerSleigh => -1,
                    _ => 0,
                };
                let mut anchors = super::traces::Anchors::default();
                let (animal, fast) = if vehicle == Vehicle::DogSled {
                    ("husky", 4.0)
                } else {
                    ("reindeer", 6.0)
                };
                let clip = match () {
                    () if pace > fast => "run",
                    () if pace > 0.4 => "walk",
                    () => "idle",
                };
                let ahead = parked::ahead(vehicle);
                for (i, (mob, [left, front])) in driving
                    .dogs
                    .into_iter()
                    .zip(team::places(vehicle))
                    .enumerate()
                {
                    let skin = mob_models::skin_of(mob);
                    let step = seconds + i as f32 * 0.13;
                    draw.push();
                    draw.translate([(left / 16.0) as f32, 0.0, (ahead + front / 16.0) as f32]);
                    let gear: &[&str] = if mob_models::glowing(mob) {
                        &["harness", "glowing_nose"]
                    } else {
                        &["harness"]
                    };
                    let out = mob_models::draw_model(animal, draw, clip, step, gear, &skin);
                    draw.pop();
                    let poses = match out {
                        Ok(poses) => poses,
                        Err(err) => {
                            draw.pop();
                            return Err(err);
                        }
                    };
                    anchors.attach(animal, i, &poses);
                }
                super::traces::draw(
                    draw,
                    driving.mount,
                    count,
                    seen.speed,
                    seen.steer,
                    Some(&anchors),
                );
                sled
            }
        };
        draw.pop();
        drawn.map(|_| ())
    }
}
