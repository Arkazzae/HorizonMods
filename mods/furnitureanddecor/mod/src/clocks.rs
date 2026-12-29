//! Clocks show the sky of the current hour, like the game's own clock. A click
//! with an empty hand tells the exact time.
use crate::interactive::{CLOCKS, SKIES};
use mod_api::*;
use std::sync::RwLock;

/// Ticks from one sunrise to the next. The sun rises at six.
const DAY: i64 = 24_000;
const HOUR: i64 = DAY / 24;
/// How long the cuckoo looks out on the hour, without a sound.
const PEEK: i64 = 40;
/// The two notes of the cuckoo: its state, the pitch and the ticks until the next step.
const CALL: [(&str, f32, i32); 2] = [("high", 1.5, 7), ("low", 1.2, 16)];

struct Parts {
    skies: Vec<ModelRef>,
    pendulum: ModelRef,
    cuckoo: ModelRef,
}
static PARTS: RwLock<Option<Parts>> = RwLock::new(None);

fn path(name: &str) -> String {
    format!("furnitureanddecor:hanging/{name}")
}
fn sky(i: usize) -> String {
    path(&format!("sky_{i}"))
}

pub fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event.models.extend((0..SKIES).map(sky));
    event.models.extend(["pendulum", "cuckoo"].map(path));
}

pub fn load(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let model = |name: String| {
        let id = Identifier::parse(&name).ok()?;
        let found = assets.model(&id);
        found.map_err(|why| eprintln!("{name}: {why:?}")).ok()
    };
    let parts = (|| {
        Some(Parts {
            skies: (0..SKIES).map(|i| model(sky(i))).collect::<Option<_>>()?,
            pendulum: model(path("pendulum"))?,
            cuckoo: model(path("cuckoo"))?,
        })
    })();
    *PARTS.write().unwrap() = parts;
}

pub fn register(r: &mut dyn Registrar) {
    for &(name, sky, pendulum) in CLOCKS {
        let id = format!("furnitureanddecor:{name}");
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        r.block_entity_part(&kind, Dial { sky, pendulum })
            .expect("registered clock");
    }
}

/// The picture closest to this time of day. The first one shows the sunrise.
fn picture(day_time: i64) -> usize {
    let count = SKIES as i64;
    ((day_time.rem_euclid(DAY) * count + DAY / 2) / DAY % count) as usize
}
fn hours(day_time: i64) -> [i64; 2] {
    let since_midnight = (day_time + 6 * HOUR).rem_euclid(DAY);
    [since_midnight / HOUR, since_midnight % HOUR * 60 / HOUR]
}

/// The corner of the sky and the joint of the pendulum, in sixteenths of a block.
struct Dial {
    sky: [f32; 3],
    pendulum: Option<[f32; 3]>,
}

#[mod_api::horizon_part]
impl BlockPart for Dial {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let player = host.player(click.player)?;
        let level = player.entity().level(host)?;
        let time = hours(level.day_time(host)?).map(|n| Text::literal(format!("{n:02}")));
        let text = Text::translate("furnitureanddecor.clock.time", time.into());
        let _ = player.action_bar(host, text);
        let states = host.block_states();
        match event.state.property(&states, "call").ok().flatten() {
            Some("none") => {
                let next = event.state.with(&states, "call", CALL[0].0).ok()?;
                let _ = level.set_block(host, click.pos, next, BlockUpdateFlags::CLIENTS);
            }
            Some(_) => {}
            None => {
                let at = click.pos.map(|v| f64::from(v) + 0.5);
                let tall = event.state.property(&states, "segment").ok().flatten();
                let pitch = if tall.is_some() { 0.6 } else { 1.2 };
                let sound = "minecraft:block.note_block.bell";
                level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, pitch);
            }
        }
        Some(InteractionResult::SuccessServer)
    }

    // The state holds the note, so a cuckoo caught by a restart still goes back in.
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        let call = level.state_property(e.state, "call");
        if let Some(&(_, pitch, ticks)) = CALL.iter().find(|note| call == Some(note.0)) {
            let pos = [e.pos.x, e.pos.y, e.pos.z];
            let at = pos.map(|v| f64::from(v) + 0.5);
            let sound = "minecraft:block.note_block.flute";
            level.play_sound(sound, at, SoundSource::Blocks as usize, 0.8, pitch);
            level.schedule_block_tick(pos, e.state.block(), ticks);
        }
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        let next = match level.state_property(e.state, "call") {
            Some("high") => "low",
            Some("low") => "none",
            _ => return Flow::Continue,
        };
        if let Some(state) = level.state_with_property(e.state, "call", next) {
            let pos = [e.pos.x, e.pos.y, e.pos.z];
            level.set_block(pos, state, BlockUpdateFlags::CLIENTS);
        }
        Flow::Continue
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Dial {
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        event.bounds[4] = event.bounds[4].max(self.sky[1] / 16. + 1.);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let states = host.block_states();
        let property = |name| event.state.property(&states, name).ok().flatten();
        if property("segment").is_some_and(|part| part != "center") {
            return;
        }
        let (Some(time), Ok(parts)) = (host.clock(), PARTS.read()) else {
            return;
        };
        let Some(parts) = parts.as_ref() else { return };
        let angle = match property("facing") {
            Some("west") => -90.,
            Some("north") => 180.,
            Some("east") => 90.,
            _ => 0.,
        };
        let out = property("call")
            .is_some_and(|call| call != "none" || time.day_time.rem_euclid(HOUR) < PEEK);
        let draw = &mut event.draw;
        let options = TerrainModelOptions::default;
        draw.push();
        draw.rotate_about([0., 1., 0.], angle, [0.5, 0., 0.5]);
        if out {
            let _ = draw.terrain_model(parts.cuckoo, options());
        }
        if let Some(joint) = self.pendulum {
            // One swing to each side takes a second.
            let swing = (draw.animation_time() * std::f64::consts::PI / 20.).sin();
            draw.push();
            draw.translate(joint.map(|v| v / 16.));
            draw.rotate_about([0., 0., 1.], swing as f32 * 5.5, [0.; 3]);
            let _ = draw.terrain_model(parts.pendulum, options());
            draw.pop();
        }
        draw.translate(self.sky.map(|v| v / 16.));
        let _ = draw.terrain_model(parts.skies[picture(time.day_time)], options());
        draw.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_starts_at_six_and_keeps_counting() {
        assert_eq!(hours(0), [6, 0]);
        assert_eq!(hours(6 * HOUR), [12, 0]);
        assert_eq!(hours(18 * HOUR), [0, 0]);
        assert_eq!(hours(3 * DAY + 1_750), [7, 45]);
        assert_eq!(hours(-1), [5, 59]);
    }

    #[test]
    fn the_sky_turns_once_a_day() {
        assert_eq!(picture(0), 0);
        assert_eq!(picture(6 * HOUR), SKIES / 4);
        assert_eq!(picture(DAY - 1), 0);
        assert_eq!(picture(-6 * HOUR), SKIES * 3 / 4);
        let seen: std::collections::HashSet<_> = (0..DAY).map(picture).collect();
        assert_eq!(seen.len(), SKIES);
    }
}
