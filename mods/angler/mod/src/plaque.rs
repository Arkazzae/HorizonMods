//! The record board on the wall shows world records one at a time.
use crate::{records::Board, waters};
use mod_api::*;
use std::sync::{LazyLock, Mutex};

const SECONDS: i64 = 5;
/// The client's copy of the world records.
static SHOWN: LazyLock<Mutex<Board>> = LazyLock::new(Default::default);

pub fn receive(bytes: &[u8]) -> Option<()> {
    *SHOWN.lock().unwrap() = Board::decode(bytes)?;
    Some(())
}
pub fn reset() {
    *SHOWN.lock().unwrap() = Board::default()
}
pub fn register(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type("board")
        .blocks(&["angler:board"])
        .build();
    r.block_entity_part(&kind, Plaque)
        .expect("registered record board");
}

/// Boards next to each other start from different records.
fn pick(board: &Board, [x, y, z]: [i32; 3], time: i64) -> Option<usize> {
    let held: Vec<_> = (0..waters::TOTAL).filter(|&i| board.0[i].1 > 0).collect();
    let turn = time.div_euclid(20 * SECONDS) + i64::from(x) + i64::from(y) + i64::from(z);
    (!held.is_empty()).then(|| held[turn.rem_euclid(held.len() as i64) as usize])
}

struct Plaque;
#[mod_api::horizon_part]
impl BlockPart for Plaque {}
#[mod_api::horizon_part]
impl BlockEntityPart for Plaque {
    fn block_entity_submit(&self, h: &dyn ClientHost, e: &mut BlockEntitySubmitEvent<'_>) {
        let angle = match e.state.property(&h.block_states(), "facing").ok().flatten() {
            Some("west") => -90.,
            Some("north") => 180.,
            Some("east") => 90.,
            _ => 0.,
        };
        let draw = &mut e.draw;
        let (id, lines) = {
            let board = SHOWN.lock().unwrap();
            match pick(&board, e.pos, draw.game_time()) {
                Some(i) => {
                    let (who, mm) = &board.0[i];
                    let size = format!("{:.1} cm", f32::from(*mm) / 10.);
                    (
                        waters::species(i).id,
                        vec![Text::literal(who.clone()), Text::literal(size)],
                    )
                }
                None => (
                    "angler:hook",
                    vec![Text::translate("gui.angler.empty", vec![])],
                ),
            }
        };
        draw.push();
        draw.rotate_about([0., 1., 0.], angle, [0.5, 0., 0.5]);
        if let Some(key) = Identifier::parse(id).ok().and_then(|id| h.item_key(&id)) {
            draw.push();
            draw.translate([0.5, 10.5 / 16., 1.5 / 16.]);
            draw.scale([0.5; 3]);
            draw.item(&ItemStack::of(key), ItemDisplayContext::Gui, None, 0);
            draw.pop();
        }
        // The plate is 12 by 4 pixels. Long names shrink to fit.
        let row = 4. / 16. / lines.len() as f32;
        for (i, line) in lines.iter().enumerate() {
            let Ok(width) = draw.text_width(line) else {
                continue;
            };
            let scale = (0.7 / width.max(1.)).min(0.0105);
            draw.push();
            draw.translate([0.5, 6. / 16. - row * (i as f32 + 0.5), 2.05 / 16.]);
            draw.scale([scale, -scale, scale]);
            let _ = draw.text(line, [-width / 2., -4.], 0x29190e, false, None);
            draw.pop();
        }
        draw.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boards_rotate_through_records_that_exist() {
        let mut b = Board::default();
        assert_eq!(pick(&b, [0; 3], 0), None);
        for i in [2, 7, 30] {
            b.0[i] = ("Ola".into(), 300);
        }
        let turn = 20 * SECONDS;
        let seen = [0, turn, 2 * turn, 3 * turn].map(|t| pick(&b, [0; 3], t).unwrap());
        assert_eq!(seen, [2, 7, 30, 2]);
        assert_eq!(pick(&b, [0; 3], turn - 1), Some(2));
        assert_ne!(pick(&b, [-9, 64, 5], 0), pick(&b, [-8, 64, 5], 0));
    }
}
