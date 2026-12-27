//! A waypoint belongs to the item. Only the short return countdown lives on the server.
use crate::{Deed, Pos, distance, lock, ours, queue, say, sound};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

const CRYSTAL: &str = "return_crystal";
const BOND: &str = "trailbound:bond";
const WAYPOINT: &str = "trailbound:waypoint";
const CUSTOM: &str = "minecraft:custom_data";
const CHARGE: i64 = 60;
static CONTROLLER: OnceLock<TicketController> = OnceLock::new();
static PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static PENDING: Mutex<Vec<Return>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let _ = CONTROLLER.set(r.register_ticket_controller("return_crystal", false));
    let _ = PARTICLE.set(r.particle_key("minecraft:portal"));
    let item = r.item_key("trailbound:return_crystal");
    r.item_part(item, Crystal);
}

struct Crystal;
#[mod_api::horizon_part]
impl ItemPart for Crystal {
    fn use_on(&self, host: HostSide, e: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Server(_)) {
            queue(e.player, Deed::Crystal(e.hand, Some(e.pos)));
        }
        Some(InteractionResult::Success)
    }
    fn use_item(&self, host: HostSide, e: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if matches!(host, HostSide::Server(_)) {
            queue(e.player, Deed::Crystal(e.hand, None));
        }
        Some(InteractionResult::Success)
    }
}

pub fn sign(id: &str) -> bool {
    id.starts_with("trailbound:trail_sign_")
        || matches!(id, "trailbound:mine_sign" | "trailbound:mine_sign_left")
}

#[derive(Debug, PartialEq, Eq)]
struct Waypoint {
    dimension: String,
    pos: Pos,
    block: String,
}

impl Waypoint {
    fn encode(&self) -> Tag {
        let [x, y, z] = self.pos;
        Tag::Compound(Compound::from([
            (
                "dimension".into(),
                Tag::String(self.dimension.as_str().into()),
            ),
            ("block".into(), Tag::String(self.block.as_str().into())),
            ("x".into(), Tag::Int(x)),
            ("y".into(), Tag::Int(y)),
            ("z".into(), Tag::Int(z)),
        ]))
    }
    fn decode(tag: &Tag) -> Option<Self> {
        let Tag::Compound(data) = tag else {
            return None;
        };
        let text = |key: &str| match data.get(&key.into())? {
            Tag::String(s) => s.to_string().ok(),
            _ => None,
        };
        let int = |key: &str| match data.get(&key.into())? {
            Tag::Int(v) => Some(*v),
            _ => None,
        };
        let block = text("block")?;
        let pos = [int("x")?, int("y")?, int("z")?];
        if !sign(&block) || pos.iter().any(|v| v.unsigned_abs() >= 30_000_000) {
            return None;
        }
        Some(Self {
            dimension: text("dimension")?,
            pos,
            block,
        })
    }
    fn name(&self) -> Text {
        Text::translate(format!("block.{}", self.block.replace(':', ".")), vec![])
    }
    fn coordinates(&self) -> Text {
        let [x, y, z] = self.pos;
        Text::literal(format!("{x}, {y}, {z}"))
    }
    fn write(&self, h: &dyn Host, stack: &mut ItemStack) -> Option<()> {
        let mut data = custom(stack).cloned().unwrap_or_default();
        data.insert(WAYPOINT.into(), self.encode());
        // Preserve the item's enchantments, anvil name and unrelated custom data.
        let lore = [
            self.name(),
            self.coordinates(),
            Text::translate("tip.trailbound.bound", vec![]),
        ]
        .into_iter()
        .zip(["aqua", "gray", "gray"])
        .map(|(mut line, color)| {
            line.style.color = Some(color.into());
            line.style.italic = Some(false);
            h.text_to_nbt(&line)
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
        stack
            .apply_components(&Compound::from([
                (CUSTOM.into(), Tag::Compound(data)),
                ("minecraft:lore".into(), Tag::List(lore)),
            ]))
            .ok()
    }
}
fn custom(stack: &ItemStack) -> Option<&Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM.into())? {
        Tag::Compound(data) => Some(data),
        _ => None,
    }
}
fn bonded(stack: &ItemStack) -> bool {
    stack
        .enchantments()
        .iter()
        .any(|(id, n)| id == BOND && *n > 0)
}
fn pearl(h: &dyn Host, p: PlayerRef) -> Option<(u32, ItemStack)> {
    p.inventory_slots(h)?.into_iter().find(|(slot, stack)| {
        (*slot < 36 || *slot == 40) && stack.item().id(h) == "minecraft:ender_pearl"
    })
}
pub fn activate(
    h: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    hand: Hand,
    clicked: Option<Pos>,
) {
    let entity = p.entity();
    let living = LivingRef::new(entity);
    let Some(mut item) = living
        .hand_item(h, hand)
        .filter(|s| ours(h, s).as_deref() == Some(CRYSTAL))
    else {
        return;
    };
    if let Some(pos) = clicked
        && let Some(id) = l
            .block(h, pos)
            .map(|key| key.id(h).to_string())
            .filter(|id| sign(id))
    {
        let center = pos.map(|n| f64::from(n) + 0.5);
        if p.may_interact(h, pos) != Some(true)
            || !entity
                .eye_position(h)
                .is_some_and(|eye| distance(eye, center) <= 6.)
        {
            return;
        }
        let target = Waypoint {
            dimension: h.dimension().into(),
            pos,
            block: id,
        };
        cancel(h, p.uuid());
        if target.write(h, &mut item).is_some()
            && living.set_hand_item(h, hand, Some(item)) == Ok(true)
        {
            sound(h, l, center, "minecraft:block.amethyst_block.chime");
            say(h, p, "linked", vec![target.name(), target.coordinates()]);
        } else {
            say(h, p, "unavailable", vec![]);
        }
        return;
    }
    if lock(&PENDING).iter().any(|r| r.player == p.uuid()) {
        return;
    }
    let Some(target) = custom(&item)
        .and_then(|d| d.get(&WAYPOINT.into()))
        .and_then(Waypoint::decode)
    else {
        say(h, p, "unbound", vec![]);
        return;
    };
    if target.dimension != h.dimension() {
        say(h, p, "dimension", vec![]);
        return;
    }
    if bonded(&item) && p.has_infinite_materials(h) != Some(true) && pearl(h, p).is_none() {
        say(h, p, "no_pearl", vec![]);
        return;
    }
    let Some(start) = l.game_time(h) else { return };
    let [x, _, z] = target.pos;
    // Load only a visited chunk. Do not generate terrain or permanently force a chunk.
    let ticket = if l.is_loaded(h, target.pos) {
        None
    } else {
        let Some(ticket) = CONTROLLER
            .get()
            .and_then(|c| l.request_chunk(h, [x >> 4, z >> 4], *c, false))
        else {
            say(h, p, "unavailable", vec![]);
            return;
        };
        Some(ticket)
    };
    lock(&PENDING).push(Return {
        player: p.uuid(),
        level: l,
        hand,
        item,
        target,
        start,
        ticket,
    });
}

struct Return {
    player: u128,
    level: LevelRef,
    hand: Hand,
    item: ItemStack,
    target: Waypoint,
    start: i64,
    ticket: Option<ChunkRequestTicket>,
}

impl Return {
    fn release(self, h: &mut dyn ServerHost) {
        if let Some(ticket) = self.ticket {
            ticket.release(h);
        }
    }
    fn advance(
        &self,
        h: &mut dyn ServerHost,
        p: PlayerRef,
        age: i64,
    ) -> Result<bool, &'static str> {
        let entity = p.entity();
        let living = LivingRef::new(entity);
        if entity.is_alive(h) != Some(true)
            || p.is_spectator(h) != Some(false)
            || living.is_sleeping(h) == Some(true)
            || !living
                .hand_item(h, self.hand)
                .is_some_and(|s| self.item.is_stackable_with(&s))
        {
            return Err("interrupted");
        }
        let here = entity.position(h).ok_or("interrupted")?;
        let l = self.level;
        if age < CHARGE {
            if age % 20 == 0 {
                say(
                    h,
                    p,
                    "charge",
                    vec![Text::literal(((CHARGE - age) / 20).to_string())],
                );
                sound(h, l, here, "minecraft:block.amethyst_block.hit");
            }
            if age % 5 == 0 {
                sparkle(h, l, here, 5);
            }
            return Ok(false);
        }
        let target = &self.target;
        if !l.is_loaded(h, target.pos) {
            if age < CHARGE + 100
                && self.ticket.and_then(|t| t.state(h)) == Some(ChunkTicketState::Pending)
            {
                if age == CHARGE {
                    say(h, p, "loading", vec![]);
                }
                return Ok(false);
            }
            return Err("unavailable");
        }
        if l.block(h, target.pos)
            .is_none_or(|key| key.id(h) != target.block.as_str())
        {
            return Err("sign_gone");
        }
        let dest = landing(h, l, target.pos).ok_or("obstructed")?;
        let free = p.has_infinite_materials(h) == Some(true);
        // Roll the debit back if the game refuses the move.
        h.transaction(|h, _| {
            if !free {
                if bonded(&self.item) {
                    let (slot, pearls) = pearl(h, p).ok_or("no_pearl")?;
                    p.set_inventory_slot(h, slot, pearls.shrink(1))
                        .map_err(|_| "interrupted")?;
                } else if living.set_hand_item(h, self.hand, None) != Ok(true) {
                    return Err("interrupted");
                }
            }
            entity
                .teleport_to(h, dest, Some(face_sign(dest, target.pos)))
                .then_some(())
                .ok_or("unavailable")
        })?;
        entity.reset_fall_distance(h);
        sound(h, l, here, "minecraft:entity.enderman.teleport");
        sound(h, l, dest, "minecraft:entity.enderman.teleport");
        sparkle(h, l, dest, 36);
        say(h, p, "returned", vec![target.name()]);
        Ok(true)
    }
}

fn sparkle(h: &mut dyn ServerHost, l: LevelRef, [x, y, z]: [f64; 3], n: i32) {
    if let Some(key) = PARTICLE.get() {
        l.send_particles_forced(
            h,
            &ParticleOptions::simple(*key),
            None,
            [x, y + 0.9, z],
            [0.35, 0.6, 0.35],
            0.12,
            n,
        );
    }
}

// Players often start a return looking at the sky. Face the marker on arrival.
fn face_sign([x, y, z]: [f64; 3], pos: Pos) -> [f32; 2] {
    let [sx, sy, sz] = pos.map(|n| f64::from(n) + 0.5);
    let (dx, dz) = (sx - x, sz - z);
    [
        (-dx).atan2(dz).to_degrees() as f32,
        (y + 1.62 - sy).atan2(dx.hypot(dz)).to_degrees() as f32,
    ]
}

fn places([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    [0, 1, -1].into_iter().flat_map(move |dy| {
        [
            [0, 1],
            [1, 0],
            [0, -1],
            [-1, 0],
            [1, 1],
            [1, -1],
            [-1, 1],
            [-1, -1],
        ]
        .into_iter()
        .map(move |[dx, dz]| [x + dx, y + dy, z + dz])
    })
}

fn landing(h: &dyn Host, l: LevelRef, pos: Pos) -> Option<[f64; 3]> {
    let [min_x, min_z, max_x, max_z] = l.world_border(h)?;
    let air = |at| {
        l.block(h, at).is_some_and(|key| {
            matches!(
                key.id(h).to_string().as_str(),
                "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
            )
        })
    };
    for [x, y, z] in places(pos) {
        let floor = [x, y - 1, z];
        if f64::from(x) < min_x
            || f64::from(z) < min_z
            || f64::from(x + 1) > max_x
            || f64::from(z + 1) > max_z
            || !air([x, y, z])
            || !air([x, y + 1, z])
            || l.block_face_sturdy(h, floor, BlockFace::Up, SupportType::Full) != Some(true)
            || l.block(h, floor).is_none_or(|b| {
                matches!(
                    b.id(h).to_string().as_str(),
                    "minecraft:magma_block" | "minecraft:cactus" | "minecraft:powder_snow"
                )
            })
        {
            continue;
        }
        return Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]);
    }
    None
}

pub fn cancel(h: &mut dyn ServerHost, player: u128) {
    let pending = lock(&PENDING)
        .extract_if(.., |r| r.player == player)
        .collect::<Vec<_>>();
    for r in pending {
        r.release(h);
    }
}
pub fn closed() {
    lock(&PENDING).clear();
}
pub fn tick(h: &mut dyn ServerHost, l: LevelRef, players: &[PlayerRef]) {
    if lock(&PENDING).is_empty() {
        return;
    }
    let Some(now) = l.game_time(h) else { return };
    let pending = lock(&PENDING)
        .extract_if(.., |r| r.level == l)
        .collect::<Vec<_>>();
    for r in pending {
        if let Some(&p) = players.iter().find(|p| p.uuid() == r.player) {
            match r.advance(h, p, now - r.start) {
                Ok(false) => {
                    lock(&PENDING).push(r);
                    continue;
                }
                Err(why) => say(h, p, why, vec![]),
                Ok(true) => {}
            }
        }
        r.release(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crystal_round_trips_signed_coordinates_and_sign_kind() {
        for block in [
            "trailbound:trail_sign_mine",
            "trailbound:mine_sign",
            "trailbound:mine_sign_left",
        ] {
            let at = Waypoint {
                dimension: "minecraft:overworld".into(),
                pos: [-326, -43, 215],
                block: block.into(),
            };
            assert_eq!(Waypoint::decode(&at.encode()), Some(at));
        }
    }
    #[test]
    fn malformed_waypoints_cannot_start_a_return() {
        let mut at = Waypoint {
            dimension: "minecraft:overworld".into(),
            pos: [i32::MIN, 90, 4],
            block: "trailbound:trail_sign_lake".into(),
        };
        assert!(Waypoint::decode(&at.encode()).is_none());
        at.pos = [0, 65, 0];
        at.block = "minecraft:stone".into();
        assert!(Waypoint::decode(&at.encode()).is_none());
        assert!(Waypoint::decode(&Tag::Compound(Compound::default())).is_none());
    }
    #[test]
    fn search_checks_neighbours_first_and_never_uses_the_sign_cell() {
        let candidates: Vec<_> = places([-1, 90, -32]).collect();
        assert_eq!(candidates.len(), 24);
        assert!(candidates[..8].iter().all(|p| p[1] == 90));
        assert!(candidates.iter().all(|[x, _, z]| *x != -1 || *z != -32));
        assert_eq!(face_sign([-1.5, 90., -31.5], [-1, 90, -32])[0], -90.);
    }
}
