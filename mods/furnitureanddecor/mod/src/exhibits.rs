//! Pieces that show what players put on them: dishes behind glass, coats on
//! pegs, weapons, trophies and flowers.
use crate::achievements::earn;
use crate::household::angle;
use crate::interactive::{DISPLAYS, EXHIBITS, NAMEPLATE};
use crate::standing::stands;
use crate::{serving, slots};
use mod_api::*;

type Pos = [i32; 3];
type Point = [f64; 3];

const CABINET: &str = "china_cabinet";
const TROPHIES: &str = "trophy_board";
/// Marks the storage that is on show.
const ON_SHOW: &str = "on_show";
/// How far the plants reach over their block.
const HEIGHT: f32 = 0.75;
/// The height at which a dish stands, for a dish of its full size.
const DISH: f32 = 0.342;
/// The pictures of items fill more of a shelf than the models of dishes.
const FLAT: f32 = 0.7;
/// The letters on a name plate, in blocks for each pixel of the font.
const LETTER: f32 = 1. / 96.;
const INK: u32 = 0xff3b_2410;

/// How a piece holds a thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    /// On its base.
    Stands,
    /// By its upper edge.
    Hangs,
    /// From left to right.
    Lies,
    /// By its middle, with its front to the viewer.
    Faces,
    /// As a plant in soil.
    Grows,
}

impl Pose {
    /// From the place to the middle of a thing as large as a block.
    fn rise(self) -> f32 {
        match self {
            Pose::Stands | Pose::Grows => 0.5,
            Pose::Hangs => -0.4375,
            Pose::Lies | Pose::Faces => 0.,
        }
    }
}

/// A point of a block that looks south, and the size of the thing there.
pub struct Place {
    pub pose: Pose,
    pub at: [f32; 3],
    pub scale: f32,
}

/// What a block shows, in the states with this property.
pub struct Exhibit {
    pub block: &'static str,
    pub state: &'static str,
    pub places: &'static [Place],
}

pub fn register(r: &mut dyn Registrar) {
    for &(name, slots) in DISPLAYS {
        let id = format!("furnitureanddecor:{name}");
        let block = r.block_key(&id);
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        r.block_entity_part(&kind, Display(name))
            .expect("registered display");
        r.block_container(
            &block,
            ModContainer {
                slots,
                faces: Default::default(),
                inputs: vec![],
                outputs: vec![],
                menu: (name == CABINET).then(|| "minecraft:generic_9x3".into()),
            },
        );
    }
}

fn name_of(state: &str) -> Option<&str> {
    state.strip_prefix("furnitureanddecor:")?.split('[').next()
}
fn property<'a>(state: &'a str, name: &str) -> Option<&'a str> {
    let (_, list) = state.trim_end_matches(']').split_once('[')?;
    list.split(',')
        .find_map(|part| part.strip_prefix(name)?.strip_prefix('='))
}

fn places(state: &str) -> &'static [Place] {
    let Some(name) = name_of(state) else {
        return &[];
    };
    let found = EXHIBITS.iter().find(|e| {
        e.block == name
            && e.state
                .split_once('=')
                .is_none_or(|(key, value)| property(state, key) == Some(value))
    });
    found.map_or(&[], |e| e.places)
}

/// A point of the world as the piece sees it that looks south.
fn local(point: Point, pos: Pos, facing: &str) -> Point {
    let [x, y, z]: Point = std::array::from_fn(|i| point[i] - f64::from(pos[i]));
    let (x, z) = (x - 0.5, z - 0.5);
    let (x, z) = match facing {
        "west" => (z, -x),
        "north" => (-x, -z),
        "east" => (-z, x),
        _ => (x, z),
    };
    [x + 0.5, y, z + 0.5]
}

impl Place {
    /// The middle of the thing.
    fn middle(&self) -> Point {
        let [x, y, z] = self.at;
        [x, y + self.pose.rise() * self.scale, z].map(f64::from)
    }
}

/// How far a point is from the look of the player, squared.
fn aside(eye: Point, hit: Point, point: Point) -> f64 {
    let sum = |a: Point, b: Point| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let look: Point = std::array::from_fn(|i| hit[i] - eye[i]);
    let to: Point = std::array::from_fn(|i| point[i] - hit[i]);
    let along = sum(to, look) / sum(look, look).max(1e-9);
    let off: Point = std::array::from_fn(|i| to[i] - along * look[i]);
    sum(off, off)
}

/// Hats go on the board over the pegs, and everything else that is worn below it.
/// Mods with slots of their own, such as Wardrobe, list their clothes in tags.
fn is_hat(host: &dyn Host, stack: &ItemStack) -> Option<bool> {
    if slots::is_in(host, stack, "c:hats") {
        return Some(true);
    }
    if slots::is_in(host, stack, "c:clothes") {
        return Some(false);
    }
    let worn = host.item_default_component(stack.item(), "minecraft:equippable")?;
    let Tag::Compound(worn) = worn else {
        return None;
    };
    let Some(Tag::String(slot)) = worn.get(&"slot".into()) else {
        return None;
    };
    Some(slot.to_string_lossy() == "head")
}

fn suits(host: &dyn Host, piece: &str, place: &Place, stack: &ItemStack) -> bool {
    match piece {
        "coat_rack" => is_hat(host, stack) == Some(place.pose == Pose::Stands),
        TROPHIES => slots::is_in(host, stack, "furnitureanddecor:trophies"),
        "flower_box" => slots::is_in(host, stack, "furnitureanddecor:window_plants"),
        _ => serving::fits(host, stack),
    }
}

enum Aim {
    Lay(usize),
    Take(usize),
    Open(Pos),
    Nothing,
}

/// What a click on a display is about to do. Both sides ask it, so a player
/// doesn't use or place the thing that goes on show.
fn aim(host: &dyn Host, click: &BlockClick<'_>) -> Option<Aim> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let state = host.block_state_string(level.block_state(host, click.pos)?)?;
    let name = name_of(&state).filter(|name| DISPLAYS.iter().any(|d| d.0 == *name))?;
    let places = places(&state);
    if places.is_empty() {
        return Some(Aim::Open(crate::footprint::center(&state, click.pos)?));
    }
    // The cabinet has a menu, and only its lower half may open it.
    let nothing = (name == CABINET).then_some(Aim::Nothing);
    if !slots::may_touch(host, player) || click.stack.is_none() && click.hand != Hand::Main {
        return nothing;
    }
    let facing = property(&state, "facing")?;
    let eye = local(player.entity().eye_position(host)?, click.pos, facing);
    let hit = local(click.hit.point, click.pos, facing);
    let nearest = |taken: bool| {
        (0..places.len())
            .filter(|&i| {
                click
                    .stack
                    .is_none_or(|stack| suits(host, name, &places[i], stack))
                    && slots::is_taken(host, level, click.pos, i) == taken
            })
            .min_by(|&a, &b| {
                let off = |i: usize| aside(eye, hit, places[i].middle());
                off(a).total_cmp(&off(b))
            })
    };
    match click.stack {
        None => nearest(true).map(Aim::Take).or(nothing),
        // A full piece keeps the thing in the hand from being used by accident.
        Some(_) => nearest(false)
            .map(Aim::Lay)
            .or_else(|| nearest(true).map(|_| Aim::Nothing))
            .or(nothing),
    }
}

/// The blocks act on the server alone. End the click here on the client.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::Block || aim(host, event.click).is_none() {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Consume;
    Flow::Cancel
}

/// Angler's album is an achievement with a criterion for every species. Finds one in the
/// progress of a player, which the game gives as JSON.
fn in_album(progress: &str, fish: &str) -> bool {
    let album = progress
        .split_once("\"angler:album\"")
        .and_then(|(_, album)| album.split_once('}'));
    album.is_some_and(|(species, _)| species.contains(&format!("\"{fish}\"")))
}

fn act(
    host: &mut dyn ServerHost,
    piece: &str,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let aim = aim(host, click)?;
    let at = if let Aim::Open(center) = aim {
        center
    } else {
        click.pos
    };
    let Some(entity) = host.block_entity(level, at) else {
        return Some(InteractionResult::Consume);
    };
    match aim {
        Aim::Nothing => return Some(InteractionResult::Consume),
        Aim::Open(_) => {
            if player.open_menu(host, entity) != Ok(true) {
                return Some(InteractionResult::Consume);
            }
        }
        Aim::Lay(place) => {
            let mark = Compound::from([(ON_SHOW.into(), Tag::Byte(1))]);
            slots::put(host, click, entity, place, mark)?;
            let fish = click.stack?.item().id(host).to_string();
            if piece == TROPHIES
                && let Some(progress) = player.advancements(host)
                && in_album(&progress, &fish)
            {
                earn(host, player, "furnitureanddecor:trophy");
            }
        }
        Aim::Take(place) => slots::take(host, player, entity, place)?,
    }
    Some(InteractionResult::SuccessServer)
}

struct Display(&'static str);

#[mod_api::horizon_part]
impl BlockPart for Display {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        act(host, self.0, event.click)
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        act(host, self.0, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Display {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let shown = EXHIBITS.iter().filter(|e| e.block == self.0);
        let count = shown.map(|e| e.places.len()).max()?;
        // The lower half of a cabinet keeps its contents to itself.
        let shown = event.entity.nbt.contains_key(&ON_SHOW.into());
        let count = if shown { count } else { 0 };
        let items = &event.entity.items;
        Some(slots::tag(&items[..count.min(items.len())]))
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        event.bounds[4] += HEIGHT;
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(state) = host.block_state_string(event.state) else {
            return;
        };
        let draw = &mut *event.draw;
        draw.push();
        let turned = angle(property(&state, "facing").unwrap_or_default());
        draw.rotate_about([0., 1., 0.], turned, [0.5, 0., 0.5]);
        for (i, place) in places(&state).iter().enumerate() {
            if let Some(stack) = slots::shown(host, &event.entity.nbt, i) {
                draw.push();
                show(host, draw, place, &stack, self.0 == CABINET, i as i32);
                draw.pop();
                if self.0 == TROPHIES {
                    label(host, draw, &stack);
                }
            }
        }
        draw.pop();
    }
}

fn show(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    place: &Place,
    stack: &ItemStack,
    behind_glass: bool,
    seed: i32,
) {
    draw.translate(place.at);
    if place.pose == Pose::Grows {
        let (scale, half) = (place.scale, 0.5 * place.scale);
        if let Some(block) = host.item_block(stack.item()) {
            draw.translate([-half, 0., -half]);
            draw.scale([scale; 3]);
            draw.block(block, &[]);
        }
        return;
    }
    let dish = place.pose == Pose::Stands && stands(host, stack);
    let scale = if behind_glass && !dish {
        FLAT * place.scale
    } else {
        place.scale
    };
    let rise = if dish { DISH } else { place.pose.rise() };
    draw.translate([0., rise * scale, 0.]);
    if place.pose == Pose::Lies {
        let lean = if slots::is_in(host, stack, "furnitureanddecor:lies_diagonally") {
            -45.
        } else if slots::is_in(host, stack, "furnitureanddecor:leans_left") {
            -135.
        } else {
            0.
        };
        draw.rotate_about([0., 0., 1.], lean, [0.; 3]);
    }
    // The front of an item looks north in this view, as in an item frame.
    draw.rotate_about([0., 1., 0.], 180., [0.; 3]);
    draw.scale([scale; 3]);
    draw.item(stack, ItemDisplayContext::Fixed, None, seed);
}

/// The name of a trophy on the plate under it.
fn label(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext, stack: &ItemStack) {
    let (at, [width, _]) = NAMEPLATE;
    let name = Text::literal(host.hover_name(stack));
    let Ok(length) = draw.text_width(&name) else {
        return;
    };
    let size = LETTER.min((width - 0.04) / length.max(1.));
    draw.push();
    draw.translate([at[0], at[1], at[2] + 0.002]);
    draw.scale([size, -size, size]);
    let _ = draw.text(&name, [-length / 2., -4.], INK, false, None);
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDES: [&str; 4] = ["south", "west", "north", "east"];

    #[test]
    fn every_display_has_room_for_what_it_shows() {
        for exhibit in EXHIBITS {
            let slots = DISPLAYS.iter().find(|d| d.0 == exhibit.block).unwrap().1;
            assert!(
                (1..=slots).contains(&exhibit.places.len()),
                "{}",
                exhibit.block
            );
        }
    }

    #[test]
    fn a_trophy_is_a_species_from_the_own_album() {
        let progress = r#"{
          "furnitureanddecor:sit": { "criteria": { "earned": "2026-12-29" }, "done": true },
          "angler:album": { "criteria": { "angler:vendace": "2026-12-29" }, "done": false },
          "minecraft:husbandry/fishy_business": { "criteria": { "minecraft:cod": "2026-12-29" } }
        }"#;
        assert!(in_album(progress, "angler:vendace"));
        assert!(!in_album(progress, "minecraft:cod"));
        assert!(!in_album("{}", "angler:vendace"));
    }

    #[test]
    fn a_state_has_its_own_places() {
        let of = |state: &str| places(&format!("furnitureanddecor:{state}"));
        let shelf = of("china_cabinet[alternate=false,facing=south,segment=upper]");
        let other = of("china_cabinet[alternate=false,facing=south,segment=upper_right]");
        assert!(!shelf.is_empty() && !other.is_empty());
        assert_ne!(shelf[0].at, other[0].at);
        assert!(of("china_cabinet[alternate=false,facing=south,segment=center]").is_empty());
        assert!(!of("trophy_board[facing=south]").is_empty());
        assert!(places("minecraft:stone").is_empty());
    }

    #[test]
    fn a_piece_sees_its_front_in_the_south() {
        // A point just in front of the piece, and one to its left.
        let front = [[0.5, 1.5], [-0.5, 0.5], [0.5, -0.5], [1.5, 0.5]];
        let left = [[-0.5, 0.5], [0.5, -0.5], [1.5, 0.5], [0.5, 1.5]];
        for (i, side) in SIDES.into_iter().enumerate() {
            let of = |[x, z]: [f64; 2]| local([x - 3., 64.25, z + 7.], [-3, 64, 7], side);
            assert_eq!(of(front[i]), [0.5, 0.25, 1.5], "{side}");
            assert_eq!(of(left[i]), [-0.5, 0.25, 0.5], "{side}");
        }
    }

    #[test]
    fn a_look_picks_the_place_it_passes() {
        for exhibit in EXHIBITS {
            for (i, place) in exhibit.places.iter().enumerate() {
                let middle = place.middle();
                let eye = [middle[0] + 0.3, middle[1] + 0.4, 3.];
                // The click lands on the outline in front of the thing.
                let hit = std::array::from_fn(|n| middle[n] + 0.2 * (eye[n] - middle[n]));
                let off = |p: &Place| aside(eye, hit, p.middle());
                let nearest = (0..exhibit.places.len())
                    .min_by(|&a, &b| off(&exhibit.places[a]).total_cmp(&off(&exhibit.places[b])));
                assert_eq!(nearest, Some(i), "{}", exhibit.block);
            }
        }
    }
}
