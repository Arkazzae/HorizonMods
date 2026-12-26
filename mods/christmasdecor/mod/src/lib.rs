mod interactive;

use mod_api::*;

#[derive(Default)]
struct ChristmasDecor;

#[mod_api::horizon_mod]
impl Hooks for ChristmasDecor {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for id in interactive::TOGGLES {
            let key = registrar.block_key(&format!("christmasdecor:{id}"));
            registrar.block_part(key, Switch);
        }
        for (metal, pitch) in [("brass", 1.0), ("silver", 1.27), ("copper", 0.8)] {
            let key = registrar.block_key(&format!("christmasdecor:bell_{metal}"));
            registrar.block_part(key, Chime(pitch));
        }
    }
}

fn toggle(state: &str) -> Option<String> {
    if state.contains("alternate=true") {
        Some(state.replace("alternate=true", "alternate=false"))
    } else if state.contains("alternate=false") {
        Some(state.replace("alternate=false", "alternate=true"))
    } else {
        None
    }
}

struct Switch;

#[mod_api::horizon_part]
impl BlockPart for Switch {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let current = host.block_state_string(event.state)?;
        let next = host.block_state_id(&toggle(&current)?)?;
        let level = host.player(click.player)?.entity().level(host)?;
        level
            .set_block(
                host,
                click.pos,
                next,
                BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
            )
            .ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

struct Chime(f32);

#[mod_api::horizon_part]
impl BlockPart for Chime {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let level = host.player(click.player)?.entity().level(host)?;
        let at = click.pos.map(|x| f64::from(x) + 0.5);
        level.play_sound(
            host,
            "minecraft:block.bell.use",
            at,
            SoundSource::Blocks,
            0.65,
            self.0,
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_the_model_preserves_direction() {
        for id in interactive::TOGGLES {
            for dir in ["south", "west", "north", "east"] {
                let base = format!("christmasdecor:{id}[alternate=false,facing={dir}]");
                let changed = toggle(&base).unwrap();
                assert_eq!(
                    changed,
                    format!("christmasdecor:{id}[alternate=true,facing={dir}]")
                );
                assert_eq!(toggle(&changed), Some(base));
            }
        }
        assert_eq!(toggle("minecraft:stone"), None);
    }
}
