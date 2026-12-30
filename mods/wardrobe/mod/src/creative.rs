//! Horizon's InventorySlot covers Survival. In Creative the armor tab has
//! its own cursor, so send only a catalog number and a slot to the server.
use crate::back_slot::GLIDER;
use crate::{Action, lock, look, model, queue, slots::Place};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

// Reserve one catalog value for the only non-Wardrobe item Creative can copy.
const WING: u8 = u8::MAX;

#[derive(PayloadCodec)]
struct Click {
    slot: u8,
    style: u8,
}
static CLICK: OnceLock<ToServer<Click>> = OnceLock::new();
static PENDING: Mutex<Vec<Click>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel =
        view.play_to_server_typed::<Click>(PayloadId("wardrobe:creative".into()), |click, cx| {
            let p = cx.player().map_err(|why| format!("{why:?}"))?;
            if let Some(&slot) = Place::ALL.iter().find(|place| **place as u8 == click.slot) {
                let next = match click.style {
                    0 => None,
                    WING if slot == Place::Back => Some(GLIDER),
                    n => match model::by_number(n) {
                        Some(g) if g.slot.equipped() == slot => Some(g.id),
                        _ => return Ok(()),
                    },
                };
                queue(p.uuid(), Action::Creative(slot, next));
            }
            Ok(())
        });
    let _ = CLICK.set(channel);
}
pub fn clear() {
    lock(&PENDING).clear();
}
pub fn send(h: &mut dyn ClientHost) {
    let batch = std::mem::take(&mut *lock(&PENDING));
    if let Some(channel) = CLICK.get() {
        for click in batch {
            let _ = channel.send(h, &click);
        }
    }
}

fn origin(h: &dyn ClientHost, s: &ScreenView<'_>) -> Option<[f32; 2]> {
    if s.id != "creative" || s.menu.is_some() {
        return None;
    }
    let slots = h.local_player()?.container_menu(h)?.slot_boxes(h)?;
    let [x, y, ..] = (*slots.get(5)?)?;
    Some([x - 54., y - 6.])
}
fn at(slot: Place, [x, y]: [f32; 2]) -> [f32; 2] {
    let [a, b] = slot.creative();
    [x + f32::from(a), y + f32::from(b)]
}
fn hit(pos: [f32; 2], mouse: [f32; 2]) -> Option<Place> {
    Place::ALL.into_iter().find(|&slot| {
        let [x, y] = at(slot, pos);
        (x - 1. ..x + 17.).contains(&mouse[0]) && (y - 1. ..y + 17.).contains(&mouse[1])
    })
}
fn carried(h: &dyn ClientHost) -> Option<Option<ItemStack>> {
    h.local_player()?.container_menu(h)?.carried(h)
}
pub fn render(h: &dyn ClientHost, e: &mut ScreenRenderForegroundEvent<'_>) {
    let Some(pos) = origin(h, e.screen) else {
        return;
    };
    let look = look::own(h).unwrap_or_default();
    let hovered = hit(pos, e.screen.mouse);
    let draw = &mut *e.draw;
    for slot in Place::ALL {
        let [x, y] = at(slot, pos);
        draw.sprite(
            "minecraft:container/slot",
            [0., 0., 18., 18.],
            [x - 1., y - 1., 18., 18.],
            None,
        );
        if slot == Place::Back && look.pack {
            draw.sprite(
                "trailbound:slot/backpack",
                [0., 0., 16., 16.],
                [x, y, 16., 16.],
                None,
            );
            continue;
        }
        let piece = if slot == Place::Back && look.glider {
            Some(GLIDER)
        } else {
            look.equipped[slot as usize].map(|g| g.id)
        };
        if let Some(id) = piece {
            if let Some(item) = Identifier::parse(id).ok().and_then(|id| h.item_key(&id)) {
                draw.item_stack(&ItemStack::of(item), [x, y], 16.);
            }
        } else {
            draw.sprite(
                &format!("wardrobe:slot/{}", slot.sprite()),
                [0., 0., 16., 16.],
                [x, y, 16., 16.],
                None,
            );
        }
        if hovered == Some(slot) {
            draw.sprite(
                "minecraft:container/slot_highlight_front",
                [0., 0., 24., 24.],
                [x - 4., y - 4., 24., 24.],
                None,
            );
        }
    }
    if let Some(slot) = hovered
        && matches!(carried(h), Some(None))
    {
        let key = match look.equipped[slot as usize] {
            Some(g) => format!("item.{}", g.id.replace(':', ".")),
            None if slot == Place::Back && look.glider => "item.toysandgadgets.glider".into(),
            None => format!("gui.{}", slot.provider().replace(':', ".")),
        };
        let _ = draw.gui_tooltip(&[Text::translate(key, Vec::new())], e.screen.mouse);
    }
}
pub fn pressed(h: &dyn ClientHost, e: &ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let Some(slot) = origin(h, e.screen).and_then(|p| hit(p, e.screen.mouse)) else {
        return Flow::Continue;
    };
    if matches!(e.button, 0 | 1)
        && let Some(carried) = carried(h)
    {
        let style = if let Some(stack) = carried {
            if slot == Place::Back && crate::back_slot::glider(h, &stack) {
                WING
            } else if let Some(n) = model::number(&stack.item().id(h).to_string()) {
                n
            } else {
                return Flow::Cancel;
            }
        } else {
            0
        };
        let mut pending = lock(&PENDING);
        if pending.len() < 8 {
            pending.push(Click {
                slot: slot as u8,
                style,
            });
        }
    }
    Flow::Cancel
}

#[test]
fn the_glider_does_not_replace_a_catalog_entry() {
    assert!(model::by_number(WING).is_none());
}
