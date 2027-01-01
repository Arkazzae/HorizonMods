//! Lights made of fulgurite. The day lamp takes in daylight, under an open end of glass or under the sky, and gives it
//! back when it is dark, so crops in a cave have light all day long. The sconce is a weak light that never goes out.
use super::{
    beam::{AXES, BEAM},
    light::{self, SHAFT, SIDES, TUBE, beside},
};
use crate::{Pos, halls::OnWall, place::mix};
use mod_api::*;

const LAMP: &str = "deepwild:day_lamp";
const SCONCE: &str = "deepwild:shard_sconce";
const FULL: u8 = 4;
/// Ticks between two looks, and looks for a quarter of a charge by day and by night. Four of them last a whole night.
const LOOKS: i64 = 100;
const FILLS: i64 = 10;
const DRAINS: i64 = 30;

pub fn register(r: &mut dyn Registrar) {
    let key = r.block_key(LAMP);
    r.block_part(key, DayLamp);
    let key = r.block_key(SCONCE);
    r.block_part(key, OnWall);
}

struct DayLamp;
/// The charge after a look, which is the `look`th one since the world began.
fn next(charge: u8, day: bool, look: i64) -> u8 {
    match day {
        true if look % FILLS == 0 => (charge + 1).min(FULL),
        false if look % DRAINS == 0 => charge.saturating_sub(1),
        _ => charge,
    }
}
/// Glass this bright fills a lamp.
fn fills(glow: &str) -> bool {
    matches!(glow, "high" | "day")
}
/// Whether a lamp shines under glass that is so bright. It begins while the sun is still up, for crops cannot wait.
pub fn shines(charge: u8, glow: &str) -> bool {
    charge > 0 && glow != "day"
}
/// The light that reaches a lamp, as the glow of the glass around it or of the sky above it.
fn light_at(level: &dyn LevelHost, at: Pos) -> &str {
    let glass = SIDES.iter().enumerate().find_map(|(side, (_, by))| {
        let state = level.block_state(beside(at, *by))?;
        let block = level.state_block(state);
        let falls_on = match block {
            Some(TUBE) => true,
            Some(SHAFT) => side == 0,
            Some(BEAM) => level.state_property(state, "axis") == Some(AXES[side / 2]),
            _ => false,
        };
        falls_on.then(|| level.state_property(state, "glow"))?.filter(|glow| *glow != "signal")
    });
    let sky = || if level.brightness(LightLayer::Sky, beside(at, [0, 1, 0])) == 15 { light::now() } else { "dark" };
    glass.filter(|glow| *glow != "dark").unwrap_or_else(sky)
}
/// A lamp as the glass knows it, with every charge, dark and lit.
pub fn states(h: &dyn ServerHost) -> Option<Vec<[BlockState; 2]>> {
    let state = |charge, lit| h.block_state_id(&format!("{LAMP}[charge={charge},lit={lit}]"));
    (0..=FULL).map(|charge| Some([state(charge, false)?, state(charge, true)?])).collect()
}

#[mod_api::horizon_part]
impl BlockPart for DayLamp {
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        // Every lamp has its own moment, so a field of them lights up one by one.
        let at = [e.pos.x, e.pos.y, e.pos.z];
        level.schedule_block_tick(at, e.state.block(), 10 + (mix(at) % (LOOKS as u32 - 10)) as i32);
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        let at = [e.pos.x, e.pos.y, e.pos.z];
        level.schedule_block_tick(at, e.state.block(), LOOKS as i32);
        let (Some(time), Some(charge)) = (level.game_time(), level.state_property(e.state, "charge").and_then(|c| c.parse().ok())) else {
            return Flow::Continue;
        };
        let glow = light_at(level, at);
        if glow == "flash" {
            return Flow::Continue;
        }
        let charge = next(charge, fills(glow), time / LOOKS);
        let lit = super::flag(shines(charge, glow));
        if let Some(state) = level.block_state_id(&format!("{LAMP}[charge={charge},lit={lit}]")).filter(|state| *state != e.state) {
            level.set_block(at, state, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::SKIP_ON_PLACE);
        }
        Flow::Continue
    }
}

#[test]
fn a_full_lamp_lasts_a_night() {
    let ticks = |mut charge: u8, day: bool, goal: u8| {
        let looks = (1..).find(|look| {
            charge = next(charge, day, *look);
            charge == goal
        });
        looks.unwrap() * LOOKS
    };
    assert_eq!(ticks(0, true, FULL), 4_000);
    // From the time when mobs come out until they burn.
    assert!(ticks(FULL, false, 0) >= 11_000);
    assert_eq!([next(FULL, true, 0), next(0, false, 0)], [FULL, 0]);
    assert_eq!(["day", "high", "dusk", "storm", "dark"].map(|glow| shines(1, glow)), [false, true, true, true, true]);
    assert!(!shines(0, "night"));
}
