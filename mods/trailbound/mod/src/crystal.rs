//! Shared travel, safe landing and payment for both kinds of crystal.
pub mod activation;
mod book;
use crate::achievements::{earn, step};
use crate::boards::{PICTURES, SIGNPOST};
use crate::landing::{is_air, landing_offset};
use crate::server_activity::{CRYSTAL as CHARGING, fallen, mark};
use crate::{Deed, Pos, distance, lock, ours, queue, say, sound};
use crate::{meeting, panel};
use activation::Effect;
pub use book::{Book, SignChange};
use mod_api::*;
use std::sync::{Mutex, OnceLock};

pub const CRYSTAL: &str = "return_crystal";
const BOND: &str = "trailbound:bond";
const WAYPOINT: &str = "trailbound:waypoint";
const CUSTOM: &str = "minecraft:custom_data";
const CHARGE: i64 = 60;
const COOLDOWN: i64 = 60 * 20;
// Keep the deadline on the visitor, including across relogs. A vanilla item
// cooldown would also block the permissions screen and remaining-time message.
static NEXT_VISIT: AttachmentType<i64> = AttachmentType {
    namespace: crate::MOD_ID,
    name: "next_visit",
    default: || 0,
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |tick| Ok(Compound::from([("tick".into(), Tag::Long(*tick))])),
        decode: |data| match data.get(&"tick".into()) {
            Some(Tag::Long(tick)) => Ok(*tick),
            _ => Err(AttachmentError::Decode),
        },
    }),
};

fn remaining(deadline: i64, now: i64) -> u64 {
    (deadline.saturating_sub(now).max(0) as u64).div_ceil(20)
}
static CONTROLLER: OnceLock<TicketController> = OnceLock::new();
static PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
static PENDING: Mutex<Vec<Return>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    activation::register(r);
    let _ = CONTROLLER.set(r.register_ticket_controller("return_crystal", false));
    let _ = PARTICLE.set(r.particle_key("minecraft:portal"));
    let item = r.item_key("trailbound:return_crystal");
    r.item_part(item, Crystal);
    let item = r.item_key("trailbound:meeting_crystal");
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
    matches!(
        id,
        SIGNPOST | "trailbound:mine_sign" | "trailbound:mine_sign_left"
    )
}

#[derive(Clone, Debug, PartialEq, Eq, PayloadCodec)]
pub struct Waypoint {
    pub label: Option<String>,
    pub icon: Option<String>,
    pub dimension: String,
    pub block: String,
    // What a signpost showed when it was saved. A blank one and an arrow have none.
    pub picture: Option<String>,
    x: i32,
    y: i32,
    z: i32,
}

impl Waypoint {
    fn new(dimension: String, block: String, [x, y, z]: Pos) -> Self {
        Self {
            label: None,
            icon: None,
            dimension,
            block,
            picture: None,
            x,
            y,
            z,
        }
    }
    pub fn pos(&self) -> Pos {
        [self.x, self.y, self.z]
    }
    pub const NAME_LIMIT: usize = 32;
    // Store item IDs, so reordering the picker never changes an existing crystal.
    pub const ICONS: [&'static str; 10] = [
        "minecraft:diamond",
        "minecraft:iron_ingot",
        "minecraft:gold_ingot",
        "minecraft:emerald",
        "minecraft:copper_ingot",
        "minecraft:coal",
        "minecraft:redstone",
        "minecraft:lapis_lazuli",
        "minecraft:amethyst_shard",
        "minecraft:quartz",
    ];
    fn showing(mut self, picture: Option<&str>) -> Self {
        self.picture = picture
            .filter(|name| PICTURES[1..].contains(name))
            .map(str::to_owned);
        self
    }
    /// The translation key of the name that a sign has until the player writes another.
    pub fn title(&self) -> String {
        match &self.picture {
            Some(picture) => format!("gui.trailbound.picture.{picture}"),
            None => format!("block.{}", self.block.replace(':', ".")),
        }
    }
    fn valid_icon(id: &str) -> bool {
        Self::ICONS.contains(&id)
    }
    fn clean_label(raw: &str) -> Option<String> {
        use mod_api::client::widgets::{filter_text, utf16_prefix};
        let clean = filter_text(raw, false);
        let short = utf16_prefix(clean.trim(), Self::NAME_LIMIT);
        let name = short.trim();
        (!name.is_empty()).then(|| name.to_owned())
    }
    fn encode(&self) -> Tag {
        let [x, y, z] = self.pos();
        let mut data = Compound::from([
            (
                "dimension".into(),
                Tag::String(self.dimension.as_str().into()),
            ),
            ("block".into(), Tag::String(self.block.as_str().into())),
            ("x".into(), Tag::Int(x)),
            ("y".into(), Tag::Int(y)),
            ("z".into(), Tag::Int(z)),
        ]);
        if let Some(picture) = &self.picture {
            data.insert("picture".into(), Tag::String(picture.as_str().into()));
        }
        if let Some(name) = &self.label {
            data.insert("label".into(), Tag::String(name.as_str().into()));
        }
        if let Some(icon) = &self.icon {
            data.insert("icon".into(), Tag::String(icon.as_str().into()));
        }
        Tag::Compound(data)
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
        let mut sign =
            Self::new(text("dimension")?, block, pos).showing(text("picture").as_deref());
        sign.label = text("label").as_deref().and_then(Self::clean_label);
        sign.icon = text("icon").filter(|id| Self::valid_icon(id));
        Some(sign)
    }
    fn name(&self) -> Text {
        if let Some(label) = &self.label {
            return Text::literal(label);
        }
        Text::translate(self.title(), vec![])
    }
    fn coordinates(&self) -> Text {
        let [x, y, z] = self.pos();
        Text::literal(format!("{x}, {y}, {z}"))
    }
}
// Replace only Trailbound's data and lore, preserving anvil names and enchantments.
pub fn write_link(
    h: &dyn Host,
    stack: &mut ItemStack,
    key: &str,
    value: Tag,
    lines: impl IntoIterator<Item = Text>,
) -> Option<()> {
    let mut data = custom(stack).cloned().unwrap_or_default();
    data.insert(key.into(), value);
    apply_link(h, stack, data, lines)
}
fn apply_link(
    h: &dyn Host,
    stack: &mut ItemStack,
    data: Compound,
    lines: impl IntoIterator<Item = Text>,
) -> Option<()> {
    let lore = lines
        .into_iter()
        .zip(["aqua", "gray", "gray", "gray"])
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
pub(super) fn custom(stack: &ItemStack) -> Option<&Compound> {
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
fn pearls(h: &dyn Host, p: PlayerRef, count: u32) -> Option<Vec<(u32, Option<ItemStack>)>> {
    let mut left = count;
    let mut writes = Vec::new();
    for (slot, stack) in p.inventory_slots(h)? {
        if (slot < 36 || slot == 40) && stack.item().id(h) == "minecraft:ender_pearl" {
            let take = left.min(stack.count());
            writes.push((slot, stack.shrink(take)));
            left -= take;
            if left == 0 {
                return Some(writes);
            }
        }
    }
    None
}

enum Destination {
    Sign(Waypoint),
    Player(u128),
}
impl Destination {
    fn cost(&self, item: &ItemStack) -> u32 {
        match self {
            Self::Player(_) => 2,
            Self::Sign(_) => u32::from(bonded(item)),
        }
    }
    fn missing(&self) -> &'static str {
        match self {
            Self::Player(_) => "meeting_pearl",
            Self::Sign(_) => "no_pearl",
        }
    }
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
    let Some(mut item) = living.hand_item(h, hand) else {
        return;
    };
    let id = ours(h, &item);
    if id.as_deref() == Some(meeting::ITEM) {
        if entity.is_shift_key_down(h) == Some(true) {
            meeting::interact(h, l, p, hand, item, clicked.is_none());
            return;
        }
        let Some(to) = custom(&item).and_then(meeting::read) else {
            say(h, p, "meeting_unbound", vec![]);
            return;
        };
        start(h, l, p, hand, item, Destination::Player(to));
        return;
    }
    if id.as_deref() != Some(CRYSTAL) {
        return;
    }
    if clicked.is_none() && entity.is_shift_key_down(h) == Some(true) {
        let book = Book::read(h, &item);
        panel::show_book(h, p, hand, book);
        return;
    }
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
        let picture = l.block_property(h, pos, "picture");
        let target = Waypoint::new(h.dimension().into(), id, pos).showing(picture.as_deref());
        let mut book = Book::read(h, &item);
        let saved = book.save(target);
        let feedback = vec![saved.name(), saved.coordinates()];
        cancel(h, p.uuid());
        if book.write(h, &mut item).is_some()
            && living.set_hand_item(h, hand, Some(item)) == Ok(true)
        {
            sound(h, l, center, "minecraft:block.amethyst_block.chime");
            say(h, p, "linked", feedback);
            for n in 1..=book.signs.len().min(10) {
                step(h, p, "trailbound:ten", &n.to_string());
            }
        } else {
            say(h, p, "unavailable", vec![]);
        }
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
    start(h, l, p, hand, item, Destination::Sign(target))
}
fn start(
    h: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    hand: Hand,
    item: ItemStack,
    target: Destination,
) {
    if lock(&PENDING).iter().any(|r| r.player == p.uuid()) {
        return;
    }
    let Some(start) = l.game_time(h) else { return };
    let partner = if let Destination::Player(to) = target {
        if let Ok(Some(deadline)) = NEXT_VISIT.get_existing(h, Holder::Player(p.uuid()))
            && remaining(deadline, start) > 0
        {
            say(
                h,
                p,
                "meeting_wait",
                vec![Text::literal(remaining(deadline, start).to_string())],
            );
            return;
        }
        match meeting::partner(h, p, to) {
            Ok(other) => Some(other),
            Err(why) => {
                say(h, p, why, vec![]);
                return;
            }
        }
    } else {
        None
    };
    let cost = target.cost(&item);
    if cost > 0 && p.has_infinite_materials(h) != Some(true) && pearls(h, p, cost).is_none() {
        say(h, p, target.missing(), vec![]);
        return;
    }
    // A player's position is resolved at arrival. Only distant signs need tickets.
    let ticket = if let Destination::Sign(at) = &target
        && !l.is_loaded(h, at.pos())
    {
        let [x, _, z] = at.pos();
        let Some(ticket) = CONTROLLER
            .get()
            .and_then(|c| l.request_chunk(h, [x >> 4, z >> 4], *c, false))
        else {
            say(h, p, "unavailable", vec![]);
            return;
        };
        Some(ticket)
    } else {
        None
    };
    mark(h, &CHARGING, p.uuid(), true);
    if let Some(other) = partner {
        other.play_sound(
            h,
            "minecraft:block.amethyst_block.chime",
            SoundSource::Players,
            0.6,
            1.15,
        );
        activation::send(
            h,
            p,
            Effect::Charge {
                offhand: hand == Hand::Off,
            },
        );
    }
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
    target: Destination,
    start: i64,
    ticket: Option<ChunkRequestTicket>,
}

impl Return {
    fn release(self, h: &mut dyn ServerHost) {
        mark(h, &CHARGING, self.player, false);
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
            || fallen(h, p.uuid())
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
                    if matches!(self.target, Destination::Player(_)) {
                        "meeting_charge"
                    } else {
                        "charge"
                    },
                    vec![Text::literal(((CHARGE - age) / 20).to_string())],
                );
                if matches!(self.target, Destination::Player(_)) {
                    p.play_sound(
                        h,
                        "minecraft:block.amethyst_block.hit",
                        SoundSource::Players,
                        0.8,
                        1.,
                    );
                } else {
                    sound(h, l, here, "minecraft:block.amethyst_block.hit");
                }
            }
            if age % 5 == 0 {
                sparkle(h, l, here, 5);
            }
            return Ok(false);
        }
        let (pos, partner) = match &self.target {
            Destination::Player(to) => {
                let other = meeting::partner(h, p, *to)?;
                let position = other.entity().position(h).ok_or("meeting_offline")?;
                (position.map(|c| c.floor() as i32), Some(other))
            }
            Destination::Sign(target) => {
                if !l.is_loaded(h, target.pos()) {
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
                if l.block(h, target.pos())
                    .is_none_or(|key| key.id(h) != target.block.as_str())
                {
                    return Err("sign_gone");
                }
                (target.pos(), None)
            }
        };
        let dest = landing(h, l, pos, partner, p).ok_or(if partner.is_some() {
            "meeting_blocked"
        } else {
            "obstructed"
        })?;
        let free = p.has_infinite_materials(h) == Some(true);
        let rotation = if let Some(other) = partner {
            face(
                dest,
                other.entity().eye_position(h).ok_or("meeting_offline")?,
            )
        } else {
            face(dest, pos.map(|n| f64::from(n) + 0.5))
        };
        // Roll the debit back if the game refuses the move.
        h.transaction(|h, _| {
            if !free {
                let cost = self.target.cost(&self.item);
                if cost > 0 {
                    let writes = pearls(h, p, cost).ok_or(self.target.missing())?;
                    for (slot, remaining) in writes {
                        p.set_inventory_slot(h, slot, remaining)
                            .map_err(|_| "interrupted")?;
                    }
                } else if living.set_hand_item(h, self.hand, None) != Ok(true) {
                    return Err("interrupted");
                }
            }
            entity
                .teleport_to(h, dest, Some(rotation))
                .then_some(())
                .ok_or("unavailable")
        })?;
        entity.reset_fall_distance(h);
        sound(h, l, here, "minecraft:entity.enderman.teleport");
        sound(h, l, dest, "minecraft:entity.enderman.teleport");
        sparkle(h, l, dest, 36);
        if let Some(other) = partner {
            let _ = NEXT_VISIT.set(h, Holder::Player(p.uuid()), self.start + age + COOLDOWN);
            activation::send(h, p, Effect::Arrive);
            let theirs = Text::literal(other.name(h).unwrap_or_default());
            let mine = Text::literal(p.name(h).unwrap_or_default());
            say(h, p, "meeting_arrival", vec![theirs]);
            earn(h, p, "trailbound:visit");
            say(h, other, "meeting_visitor", vec![mine]);
        } else if let Destination::Sign(at) = &self.target {
            say(h, p, "returned", vec![at.name()]);
            earn(h, p, "trailbound:return");
        }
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
fn face([x, y, z]: [f64; 3], [sx, sy, sz]: [f64; 3]) -> [f32; 2] {
    let (dx, dz) = (sx - x, sz - z);
    [
        (-dx).atan2(dz).to_degrees() as f32,
        (y + 1.62 - sy).atan2(dx.hypot(dz)).to_degrees() as f32,
    ]
}

fn places([x, y, z]: Pos, radius: i32) -> impl Iterator<Item = Pos> {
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
        .map(move |[dx, dz]| [x + radius * dx, y + dy, z + radius * dz])
    })
}

fn candidates(pos: Pos, visiting: bool) -> impl Iterator<Item = Pos> {
    // Leave room to see the other player. Tight spaces still get a close search.
    visiting
        .then_some(2)
        .into_iter()
        .chain([1])
        .flat_map(move |r| places(pos, r))
}

fn landing(
    h: &dyn Host,
    l: LevelRef,
    pos: Pos,
    partner: Option<PlayerRef>,
    visitor: PlayerRef,
) -> Option<[f64; 3]> {
    let [min_x, min_z, max_x, max_z] = l.world_border(h)?;
    let air = |at| {
        l.block(h, at)
            .is_some_and(|key| is_air(&key.id(h).to_string()))
    };
    for [x, y, z] in candidates(pos, partner.is_some()) {
        let floor = [x, y - 1, z];
        if f64::from(x) < min_x
            || f64::from(z) < min_z
            || f64::from(x + 1) > max_x
            || f64::from(z + 1) > max_z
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
        let Some(feet) = l.block_state(h, [x, y, z]) else {
            continue;
        };
        // Weatherfront covers the ground around a sign with snow.
        let Some(height) = landing_offset(
            &feet.block().id(h).to_string(),
            || h.block_states().collision(feet),
            |dy| air([x, y + dy, z]),
        ) else {
            continue;
        };
        let dest = [
            f64::from(x) + 0.5,
            f64::from(y) + height,
            f64::from(z) + 0.5,
        ];
        if let Some(other) = partner {
            let [x, y, z] = dest;
            let ray = l.clip(
                h,
                [x, y + 1.62, z],
                other.entity().eye_position(h)?,
                ClipBlock::Collider,
                ClipFluid::None,
            )?;
            if !ray.miss
                || l.entities_in(h, [x - 0.3, y, z - 0.3], [x + 0.3, y + 1.8, z + 0.3])?
                    .into_iter()
                    .any(|e| e != visitor.entity() && LivingRef::new(e).player(h).is_some())
            {
                continue;
            }
        }
        return Some(dest);
    }
    None
}

pub fn cancel(h: &mut dyn ServerHost, player: u128) {
    let pending = lock(&PENDING)
        .extract_if(.., |r| r.player == player)
        .collect::<Vec<_>>();
    for r in pending {
        if matches!(r.target, Destination::Player(_))
            && let Some(p) = h.player(player)
        {
            activation::send(h, p, Effect::Cancel);
        }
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
                Err(why) => {
                    if matches!(r.target, Destination::Player(_)) {
                        activation::send(h, p, Effect::Cancel);
                    }
                    say(h, p, why, vec![]);
                }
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
    fn visit_wait_counts_from_arrival_and_rounds_up_the_last_second() {
        let arrival = 100 + CHARGE;
        let deadline = arrival + COOLDOWN;
        assert_eq!(remaining(deadline, arrival), 60);
        assert_eq!(remaining(deadline, arrival + 20), 59);
        assert_eq!(remaining(deadline, deadline - 1), 1);
        assert_eq!(remaining(deadline, deadline), 0);
        assert_eq!(remaining(deadline, deadline + 1), 0);
        let codec = NEXT_VISIT.codec.as_ref().unwrap();
        assert_eq!(
            (codec.decode)(&(codec.encode)(&deadline).unwrap()).unwrap(),
            deadline
        );
    }
    #[test]
    fn crystal_round_trips_signed_coordinates_and_sign_kind() {
        for (block, picture) in [
            (SIGNPOST, None),
            (SIGNPOST, Some("mine")),
            ("trailbound:mine_sign", None),
            ("trailbound:mine_sign_left", None),
        ] {
            let at = Waypoint {
                picture: picture.map(str::to_owned),
                label: None,
                icon: None,
                dimension: "minecraft:overworld".into(),
                x: -326,
                y: -43,
                z: 215,
                block: block.into(),
            };
            assert_eq!(Waypoint::decode(&at.encode()), Some(at));
        }
    }
    #[test]
    fn a_saved_sign_is_named_after_its_picture() {
        let post = |picture| {
            Waypoint::new("minecraft:overworld".into(), SIGNPOST.into(), [0; 3]).showing(picture)
        };
        assert_eq!(post(Some("mine")).title(), "gui.trailbound.picture.mine");
        for plain in [None, Some("blank"), Some("nonsense")] {
            assert_eq!(post(plain).title(), "block.trailbound.trail_sign");
        }
    }
    #[test]
    fn malformed_waypoints_cannot_start_a_return() {
        let mut at = Waypoint {
            picture: None,
            label: None,
            icon: None,
            dimension: "minecraft:overworld".into(),
            x: i32::MIN,
            y: 90,
            z: 4,
            block: SIGNPOST.into(),
        };
        assert!(Waypoint::decode(&at.encode()).is_none());
        at.x = 0;
        at.block = "minecraft:stone".into();
        assert!(Waypoint::decode(&at.encode()).is_none());
        assert!(Waypoint::decode(&Tag::Compound(Compound::default())).is_none());
    }
    #[test]
    fn visits_prefer_a_clear_view_and_can_use_tight_spaces() {
        let options: Vec<_> = candidates([0, 79, -32], true).collect();
        assert_eq!(options[0], [0, 79, -30]);
        assert_eq!(options[24], [0, 79, -31]);
        assert_eq!(
            options[24..],
            candidates([0, 79, -32], false).collect::<Vec<_>>()
        );
        assert_eq!(face([0.5, 79., -29.5], [0.5, 80.62, -31.5])[1], 0.);
    }
    #[test]
    fn search_checks_neighbours_first_and_never_uses_the_sign_cell() {
        let candidates: Vec<_> = places([-1, 90, -32], 1).collect();
        assert_eq!(candidates.len(), 24);
        assert!(candidates[..8].iter().all(|p| p[1] == 90));
        assert!(candidates.iter().all(|[x, _, z]| *x != -1 || *z != -32));
        assert_eq!(face([-1.5, 90., -31.5], [-0.5, 90.5, -31.5])[0], -90.);
    }
}
