//! Food and other small things laid straight on a table. Every block of a table
//! has a place in each quarter of its top, with room for one dish.
use crate::achievements::earn;
use crate::footprint::segments;
use crate::interactive::TABLES;
use crate::slots;
use mod_api::*;

const PLACES: usize = 4;
/// The items that stand on their base, as any mod may list them. The rest lie flat.
pub const UPRIGHT: &str = "c:stands_upright";
const TURNS: &str = "turns";
/// The Christmas dinner table, and how many dishes make a Christmas Eve supper.
const FEAST: &str = "furnitureanddecor:table_feast[";
const SUPPER: usize = 12;
/// How high above the top a click still counts as aimed at a dish.
const REACH: f64 = 0.25;

type Pos = [i32; 3];

pub fn register(r: &mut dyn Registrar) {
    for &name in TABLES {
        let id = format!("furnitureanddecor:{name}");
        let block = r.block_key(&id);
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        r.block_entity_part(&kind, Top)
            .expect("registered table storage");
        r.block_container(
            &block,
            ModContainer {
                slots: PLACES,
                faces: Default::default(),
                inputs: vec![],
                outputs: vec![],
                menu: None,
            },
        );
    }
}

fn is_table(state: &str) -> bool {
    state
        .strip_prefix("furnitureanddecor:")
        .and_then(|s| s.split('[').next())
        .is_some_and(|name| TABLES.contains(&name))
}

/// The middle of a place on the top of its block.
fn middle(place: usize) -> [f64; 2] {
    [place & 1, place >> 1].map(|half| 0.25 + 0.5 * half as f64)
}

/// The block and the place under a point of the world.
fn place_at([x, y, z]: [f64; 3]) -> (Pos, usize) {
    let half = |v: f64| usize::from(v - v.floor() >= 0.5);
    ([x, y, z].map(|v| v.floor() as i32), half(x) + 2 * half(z))
}

/// Points along the look over the top, the nearest to the eye first.
fn over_top(eye: [f64; 3], hit: [f64; 3]) -> impl Iterator<Item = [f64; 3]> {
    const STEPS: usize = 32;
    let look: [f64; 3] = std::array::from_fn(|i| eye[i] - hit[i]);
    let far = if look[1] > REACH { REACH / look[1] } else { 1. };
    (0..=STEPS).rev().map(move |i| {
        let t = far * i as f64 / STEPS as f64;
        // Stay inside the block below the surface.
        std::array::from_fn(|i| {
            if i == 1 {
                hit[1] - 0.01
            } else {
                hit[i] + t * look[i]
            }
        })
    })
}

/// Tables stop short of the edge of some of their blocks.
fn has_top(host: &dyn Host, state: BlockState, place: usize) -> bool {
    let [x, z] = middle(place);
    host.state_outline(state).is_some_and(|boxes| {
        boxes
            .iter()
            .any(|b| b[4] > 0.99 && (b[0]..b[3]).contains(&x) && (b[2]..b[5]).contains(&z))
    })
}

fn table(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<BlockState> {
    let state = level.block_state(host, pos)?;
    is_table(&host.block_state_string(state)?).then_some(state)
}

/// Tables from older saves have no storage. The game adds it to a block that is new
/// in its place, so take the block out and put it back. `footprint` looks at a wide
/// table only after the tick and finds it whole.
fn storage(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<BlockEntityRef> {
    if let Some(entity) = host.block_entity(level, pos) {
        return Some(entity);
    }
    let state = table(host, level, pos)?;
    for state in [host.block_state_id("minecraft:air")?, state] {
        level
            .set_block(host, pos, state, BlockUpdateFlags::CLIENTS)
            .ok()?;
    }
    host.block_entity(level, pos)
}

fn turns(data: &Compound) -> [i32; PLACES] {
    match data.get(&TURNS.into()) {
        Some(Tag::IntArray(saved)) => {
            std::array::from_fn(|i| saved.get(i).copied().unwrap_or_default())
        }
        _ => [0; PLACES],
    }
}

/// Blocks are placed as usual, unless they can be eaten.
pub fn fits(host: &dyn Host, stack: &ItemStack) -> bool {
    let item = stack.item();
    host.item_block(item).is_none()
        || host
            .item_default_component(item, "minecraft:food")
            .is_some()
}

enum Aim {
    Lay(usize),
    Take(Pos, usize),
    Full,
}

/// What a click on a table is about to do. Both sides ask it, so a player
/// doesn't start to eat the food that goes on the table.
fn aim(host: &dyn Host, click: &BlockClick<'_>) -> Option<Aim> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let state = table(host, level, click.pos)?;
    if !slots::may_touch(host, player) {
        return None;
    }
    let hit = click.hit.point;
    let Some(stack) = click.stack else {
        if click.hand != Hand::Main || click.hit.face != [0, 1, 0] {
            return None;
        }
        return over_top(player.entity().eye_position(host)?, hit).find_map(|point| {
            let (pos, place) = place_at(point);
            table(host, level, pos)?;
            slots::is_taken(host, level, pos, place).then_some(Aim::Take(pos, place))
        });
    };
    let [x, y, z] = click.pos;
    let above = level.block_state(host, [x, y + 1, z])?;
    if click.hit.face == [0, -1, 0]
        || !fits(host, stack)
        || host.block_states().is_air(above) != Some(true)
    {
        return None;
    }
    // Step inside from the clicked face, then prefer the nearest free place.
    let at = [0, 2].map(|i| hit[i] - 0.01 * f64::from(click.hit.face[i]) - f64::from(click.pos[i]));
    let away = |place: &usize| {
        let [x, z] = middle(*place);
        (x - at[0]).powi(2) + (z - at[1]).powi(2)
    };
    let free = (0..PLACES)
        .filter(|&place| {
            has_top(host, state, place) && !slots::is_taken(host, level, click.pos, place)
        })
        .min_by(|a, b| away(a).total_cmp(&away(b)));
    Some(free.map_or(Aim::Full, Aim::Lay))
}

/// The blocks act on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::Block || aim(host, event.click).is_none() {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

fn act(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    match aim(host, click)? {
        Aim::Full => return Some(InteractionResult::Consume),
        Aim::Lay(place) => {
            let entity = storage(host, level, click.pos)?;
            let [yaw, _] = player.entity().rotation(host)?;
            let mut turned = turns(&entity.data(host)?);
            turned[place] = quarter(yaw);
            let turned = Compound::from([(TURNS.into(), Tag::IntArray(turned.to_vec()))]);
            slots::put(host, click, entity, place, turned)?;
            if supper(host, level, click.pos).is_some_and(|dishes| dishes >= SUPPER) {
                earn(host, player, "furnitureanddecor:feast");
            }
        }
        Aim::Take(pos, place) => {
            let entity = host.block_entity(level, pos)?;
            slots::take(host, player, entity, place)?;
        }
    }
    Some(InteractionResult::SuccessServer)
}

/// How many things to eat or drink lie on a whole Christmas dinner table.
fn supper(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<usize> {
    let state = host.block_state_string(level.block_state(host, pos)?)?;
    if !state.starts_with(FEAST) {
        return None;
    }
    let tops = segments(&state, pos)?.into_iter();
    let dishes = tops
        .filter_map(|pos| host.block_entity(level, pos))
        .flat_map(|entity| (0..PLACES).map(move |place| (entity, place)))
        .filter_map(|(entity, place)| entity.item_slot(host, place as u32).ok()?)
        .filter(|stack| {
            let meal = host.item_default_component(stack.item(), "minecraft:consumable");
            meal.is_some()
        });
    Some(dishes.count())
}

/// Quarter turns that show the front to somebody who looks along `yaw`.
fn quarter(yaw: f32) -> i32 {
    ((yaw / 90.).round() as i32 + 2).rem_euclid(4)
}

struct Top;
#[mod_api::horizon_part]
impl BlockPart for Top {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        act(host, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        act(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Top {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = slots::tag(&event.entity.items);
        let turned = turns(&event.entity.nbt).to_vec();
        tag.insert(TURNS.into(), Tag::IntArray(turned));
        Some(tag)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let turned = turns(&event.entity.nbt);
        for place in 0..PLACES {
            let Some(stack) = slots::shown(host, &event.entity.nbt, place) else {
                continue;
            };
            let stands = slots::is_in(host, &stack, UPRIGHT);
            let [x, z] = middle(place).map(|v| v as f32);
            let draw = &mut event.draw;
            draw.push();
            draw.translate([x, 1., z]);
            // The front of an item looks north in this view, as in an item frame.
            draw.rotate_about([0., 1., 0.], 180. - 90. * turned[place] as f32, [0.; 3]);
            if stands {
                draw.translate([0., 0.205, 0.]);
                draw.scale([0.6; 3]);
            } else {
                draw.translate([0., 0.019, 0.]);
                draw.rotate_about([1., 0., 0.], 90., [0.; 3]);
                draw.scale([0.5; 3]);
            }
            draw.item(&stack, ItemDisplayContext::Fixed, None, place as i32);
            draw.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_place_is_found_from_a_point_above_it() {
        for place in 0..PLACES {
            let [x, z] = middle(place);
            assert_eq!(place_at([x - 3., 64.9, z + 7.]), ([-3, 64, 7], place));
        }
    }

    #[test]
    fn a_look_meets_the_front_dish_before_the_spot_behind_it() {
        // The eye is south of the table and looks north and down.
        let points: Vec<_> = over_top([0.25, 66., 3.], [0.25, 65., 0.4]).collect();
        let places: Vec<_> = points.iter().map(|&p| place_at(p)).collect();
        assert_eq!(places.first(), Some(&([0, 64, 1], 0)));
        assert_eq!(places.last(), Some(&([0, 64, 0], 0)));
        assert!(places.contains(&([0, 64, 0], 2)));
    }

    #[test]
    fn dishes_face_the_player_who_laid_them() {
        // Yaw 0 looks south, so the front has to look north.
        for (yaw, turns) in [(0., 2), (90., 3), (180., 0), (-90., 1), (359., 2)] {
            assert_eq!(quarter(yaw), turns, "{yaw}");
        }
    }

    #[test]
    fn only_tables_hold_dishes() {
        for name in TABLES {
            assert!(is_table(&format!("furnitureanddecor:{name}[facing=south]")));
        }
        assert!(!is_table("furnitureanddecor:spruce_shelf[facing=south]"));
        assert!(!is_table("minecraft:crafting_table"));
    }
}
