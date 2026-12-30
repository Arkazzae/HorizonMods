//! First-person feedback comes from accepted server actions. Switching items or
//! a refused teleport must never trigger the success animation.
use super::{CHARGE, meeting};
use crate::{lock, ours};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

#[derive(PayloadCodec)]
pub(super) enum Effect {
    Charge { offhand: bool },
    Cancel,
    Arrive,
}

static DOWN: OnceLock<ToClient<Effect>> = OnceLock::new();
static ACTIVE: Mutex<Option<(Effect, i64)>> = Mutex::new(None);

pub(super) fn register(r: &mut dyn Registrar) {
    let mut handlers = r.payload_handlers();
    let mut view = handlers.registrar("1");
    let _ = DOWN.set(view.play_to_client_typed::<Effect>(
        PayloadId("trailbound:meeting_effect".into()),
        |effect, cx| {
            let h = cx.client_host().map_err(|e| format!("{e:?}"))?;
            reset();
            if matches!(effect, Effect::Cancel) {
                return Ok(());
            }
            if matches!(effect, Effect::Arrive)
                && let Some(key) =
                    h.item_key(&Identifier::parse("trailbound:meeting_crystal").unwrap())
            {
                h.show_item_activation(&ItemStack::of(key));
            }
            if let Some(now) = time(h) {
                *lock(&ACTIVE) = Some((effect, now));
            }
            Ok(())
        },
    ));
}
pub(super) fn send(h: &mut dyn ServerHost, p: PlayerRef, effect: Effect) {
    if let Some(down) = DOWN.get() {
        let _ = down.send(h, p, &effect);
    }
}
pub fn reset() {
    *lock(&ACTIVE) = None;
}
fn time(h: &dyn ClientHost) -> Option<i64> {
    h.client_session().client_level()?.game_time(h)
}
pub fn hand(h: &dyn ClientHost, render: &mut HandRender<'_>) {
    let active = lock(&ACTIVE);
    let Some((Effect::Charge { offhand }, start)) = active.as_ref() else {
        return;
    };
    if *offhand != (render.hand == Hand::Off)
        || render.stack.and_then(|s| ours(h, s)).as_deref() != Some(meeting::ITEM)
    {
        return;
    }
    let Some(now) = time(h) else { return };
    let t = (now - start) as f32 + render.partial;
    if (0.0..CHARGE as f32).contains(&t) {
        let pulse = (t * std::f32::consts::PI / 12.).sin().powi(2);
        render.scale *= 1. + 0.075 * pulse;
        render.translation[1] += 0.025 * pulse;
    }
}
pub fn sparks(h: &dyn ClientHost, e: &mut GuiRenderPostEvent<'_>) {
    if e.gui_hidden {
        return;
    }
    let mut active = lock(&ACTIVE);
    let Some((Effect::Arrive, start)) = active.as_ref() else {
        return;
    };
    let Some(now) = time(h) else { return };
    // Vanilla spins the item for 40 ticks. Let the sparks outlast its retreat.
    let age = now - start;
    if age >= 46 {
        *active = None;
        return;
    }
    if age < 28 {
        return;
    }
    let [x, y] = e.batch.size().map(|n| n * 0.5);
    let t = (age - 28) as f32 / 18.;
    for i in 0..28 {
        let a = i as f32 * 2.4;
        let r = y.min(x) * (0.10 + t.sqrt() * (0.22 + 0.08 * (i % 5) as f32));
        let color = [0x58ecde, 0x98fff8, 0xe7fff9][i % 3];
        let alpha = (255. * (1. - t * t)) as u32;
        let size = 1. + (i % 3) as f32 * (1. - t);
        e.batch.fill(
            [x + a.cos() * r, y + a.sin() * r + 10. * t * t, size, size],
            alpha << 24 | color,
        );
    }
}
