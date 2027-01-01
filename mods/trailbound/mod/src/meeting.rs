//! Consent belongs to the player being visited. The item remembers the
//! destination UUID, but possession of the item alone grants no permission.
use crate::panel;

use crate::{MOD_ID, crystal, distance, lock, say};
use mod_api::text::TextClick;
use mod_api::*;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const ITEM: &str = "meeting_crystal";
const LINK: &str = "trailbound:meeting";
const TTL: Duration = Duration::from_secs(60);
type Guests = Vec<(u128, String)>;

fn decode(data: &Compound) -> Result<Guests, AttachmentError> {
    let Some(Tag::List(entries)) = data.get(&"players".into()) else {
        return Err(AttachmentError::Decode);
    };
    entries
        .iter()
        .map(|tag| {
            let Tag::Compound(entry) = tag else {
                return Err(AttachmentError::Decode);
            };
            let (Some(Tag::String(id)), Some(Tag::String(name))) =
                (entry.get(&"uuid".into()), entry.get(&"name".into()))
            else {
                return Err(AttachmentError::Decode);
            };
            Ok((
                id.to_string_lossy()
                    .parse()
                    .map_err(|_| AttachmentError::Decode)?,
                name.to_string().map_err(|_| AttachmentError::Decode)?,
            ))
        })
        .collect()
}
static GUESTS: AttachmentType<Guests> = AttachmentType {
    namespace: MOD_ID,
    name: "meeting_guests",
    default: Vec::new,
    copy_on_death: true,
    sync: false,
    codec: Some(AttachmentCodec {
        encode: |guests| {
            let entries = guests
                .iter()
                .map(|(id, name)| {
                    Tag::Compound(Compound::from([
                        ("uuid".into(), Tag::String(id.to_string().as_str().into())),
                        ("name".into(), Tag::String(name.as_str().into())),
                    ]))
                })
                .collect();
            Ok(Compound::from([("players".into(), Tag::List(entries))]))
        },
        decode,
    }),
};

struct Request {
    from: u128,
    to: u128,
    hand: Hand,
    stack: ItemStack,
    created: Instant,
}
static REQUESTS: Mutex<Vec<Request>> = Mutex::new(Vec::new());
pub fn left(h: &mut dyn ServerHost, player: u128) {
    let recipient = {
        let mut requests = lock(&REQUESTS);
        let to = requests.iter().find(|q| q.from == player).map(|q| q.to);
        requests.retain(|q| q.from != player && q.to != player);
        to
    };
    if let Some(p) = recipient.and_then(|id| h.player(id)) {
        panel::send(h, p, None);
    }
}
pub fn closed() {
    lock(&REQUESTS).clear();
}

// Player clicks fall through to Item.use on LAN. Resolve the visible target
// on the server, limiting the entity ray to the first solid obstruction.
fn aimed_at(h: &dyn Host, level: LevelRef, from: PlayerRef) -> Option<PlayerRef> {
    let source = from.entity();
    let eye = source.eye_position(h)?;
    let view = source.view_vector(h)?;
    let reach = if from.has_infinite_materials(h)? {
        5.
    } else {
        3.
    };
    let end = std::array::from_fn(|i| eye[i] + reach * view[i]);
    let hit = level.clip(h, eye, end, ClipBlock::Collider, ClipFluid::None)?;
    let limit = if hit.miss { end } else { hit.location };
    let target = level
        .ray_trace_entities(h, eye, limit, 0.01, Some(source))?
        .into_iter()
        .next()?
        .entity;
    LivingRef::new(target).player(h)
}

fn near(h: &dyn Host, from: PlayerRef, to: PlayerRef) -> bool {
    let (a, b) = (from.entity(), to.entity());
    from.uuid() != to.uuid()
        && a.level(h) == b.level(h)
        && [from, to]
            .iter()
            .all(|p| p.entity().is_alive(h) == Some(true) && p.is_spectator(h) == Some(false))
        && a.position(h)
            .zip(b.position(h))
            .is_some_and(|(x, y)| distance(x, y) <= 5.)
}
fn button(action: &str, name: &str, color: &str) -> Text {
    let mut button = Text::translate(format!("message.trailbound.meeting_{action}"), vec![]);
    button.style.color = Some(color.into());
    button.style.click = Some(TextClick::RunCommand(format!("/meeting {action} {name}")));
    Text::literal(" ").append(button)
}
fn tell(h: &mut dyn ServerHost, p: PlayerRef, key: &str) {
    let _ = p.tell(
        h,
        Text::translate(format!("message.trailbound.{key}"), vec![]),
    );
}

pub fn interact(
    h: &mut dyn ServerHost,
    level: LevelRef,
    from: PlayerRef,
    hand: Hand,
    stack: ItemStack,
    in_air: bool,
) {
    let Some(target) = aimed_at(h, level, from).filter(|p| near(h, from, *p)) else {
        if in_air {
            panel::send(h, from, Some(hand));
        } else {
            say(h, from, "meeting_unbound", vec![]);
        }
        return;
    };
    let to = target.uuid();
    let (Some(name), Some(other)) = (from.name(h), target.name(h)) else {
        return;
    };
    let mut requests = lock(&REQUESTS);
    requests.retain(|q| q.created.elapsed() < TTL);
    if requests.iter().any(|q| q.from == from.uuid()) {
        drop(requests);
        say(h, from, "meeting_pending", vec![]);
        return;
    }
    requests.push(Request {
        from: from.uuid(),
        to,
        hand,
        stack,
        created: Instant::now(),
    });
    drop(requests);
    let msg = Text::translate(
        "message.trailbound.meeting_request",
        vec![Text::literal(&name)],
    )
    .append(button("accept", &name, "green"))
    .append(button("deny", &name, "red"));
    let _ = target.tell(h, msg);
    panel::send(h, target, None);
    say(h, from, "meeting_sent", vec![Text::literal(other)]);
}

pub fn visitors(h: &mut dyn ServerHost, p: PlayerRef) -> Option<Vec<panel::Row>> {
    let Ok(guests) = GUESTS.get_existing(h, Holder::Player(p.uuid())) else {
        return None;
    };
    let requests: Vec<_> = lock(&REQUESTS)
        .iter()
        .filter(|q| q.to == p.uuid())
        .filter_map(|q| Some((q.from, TTL.checked_sub(q.created.elapsed())?)))
        .collect();
    let mut rows: Vec<_> = requests
        .into_iter()
        .filter_map(|(id, remaining)| {
            Some(panel::Row::new(
                id,
                h.player(id)?.name(h)?,
                Some(remaining.as_secs_f32().ceil() as u8),
            ))
        })
        .collect();
    let mut guests = guests.unwrap_or_default();
    guests.sort_by(|a, b| a.1.cmp(&b.1));
    rows.extend(
        guests
            .into_iter()
            .map(|(id, name)| panel::Row::new(id, name, None)),
    );
    Some(rows)
}

pub fn commands(event: &mut RegisterCommandsEvent<'_>) {
    for usage in [
        "meeting accept <name:word>",
        "meeting deny <name:word>",
        "meeting revoke <name:word>",
    ] {
        event.commands.push(Command::new(usage));
    }
}

fn allowed(name: &str) -> Text {
    Text::translate(
        "message.trailbound.meeting_allowed",
        vec![Text::literal(name)],
    )
    .append(button("revoke", name, "red"))
}
pub fn command(h: &mut dyn ServerHost, cmd: &CommandInvocation) -> Flow {
    if cmd.literals.first().map(String::as_str) != Some("meeting") {
        return Flow::Continue;
    }
    let Some(p) = cmd.player() else {
        return Flow::Cancel;
    };
    // The chat buttons also work for recipients without their own crystal.
    let action = match cmd.literals.get(1).map(String::as_str) {
        Some("accept") => Action::Accept,
        Some("deny") => Action::Deny,
        Some("revoke") => Action::Revoke,
        _ => return Flow::Continue,
    };
    let Some(CommandArgumentValue::String(name)) = cmd.argument("name") else {
        return Flow::Cancel;
    };
    let id = if action == Action::Revoke {
        GUESTS
            .get_existing(h, Holder::Player(p.uuid()))
            .ok()
            .flatten()
            .and_then(|list| {
                list.into_iter()
                    .find(|(_, n)| n.eq_ignore_ascii_case(name))
                    .map(|(id, _)| id)
            })
    } else {
        h.players()
            .server_players()
            .into_iter()
            .find(|other| other.name(h).is_some_and(|n| n.eq_ignore_ascii_case(name)))
            .map(|from| from.uuid())
    };
    if let Some(id) = id {
        decide(h, p, action, id);
    } else {
        tell(h, p, "meeting_missing");
    }
    Flow::Cancel
}

#[derive(Clone, Copy, PartialEq, Eq, PayloadCodec)]
pub enum Action {
    Accept,
    Deny,
    Revoke,
}

pub fn decide(h: &mut dyn ServerHost, p: PlayerRef, action: Action, id: u128) {
    if let Err(why) = respond(h, p, action, id) {
        tell(h, p, why);
    }
    panel::send(h, p, None);
}

fn respond(
    h: &mut dyn ServerHost,
    p: PlayerRef,
    action: Action,
    id: u128,
) -> Result<(), &'static str> {
    let holder = Holder::Player(p.uuid());
    let mut guests = GUESTS
        .get_existing(h, holder)
        .map_err(|_| "interrupted")?
        .unwrap_or_default();
    if action == Action::Revoke {
        let len = guests.len();
        guests.retain(|(guest, _)| *guest != id);
        if guests.len() == len {
            return Err("meeting_missing");
        }
        GUESTS.set(h, holder, guests).map_err(|_| "interrupted")?;
        tell(h, p, "meeting_revoked");
        return Ok(());
    }
    let from = h.player(id).ok_or("meeting_missing")?;
    let q = {
        let mut requests = lock(&REQUESTS);
        let i = requests
            .iter()
            .position(|q| q.from == from.uuid() && q.to == p.uuid())
            .ok_or("meeting_missing")?;
        requests.swap_remove(i)
    };
    if action == Action::Deny {
        tell(h, p, "meeting_denied");
        say(h, from, "meeting_denied", vec![]);
        return Ok(());
    }
    let living = LivingRef::new(from.entity());
    let mut stack = living
        .hand_item(h, q.hand)
        .filter(|s| s.is_stackable_with(&q.stack))
        .ok_or("meeting_expired")?;
    if q.created.elapsed() >= TTL || !near(h, from, p) {
        return Err("meeting_expired");
    }
    let other = p.name(h).ok_or("meeting_expired")?;
    let guest = from.name(h).ok_or("meeting_expired")?;
    write_target(h, &mut stack, p.uuid(), &other)?;
    guests.retain(|(id, _)| *id != from.uuid());
    guests.push((from.uuid(), guest.clone()));
    h.transaction(|h, _| {
        GUESTS.set(h, holder, guests).map_err(|_| "interrupted")?;
        if living.set_hand_item(h, q.hand, Some(stack)) != Ok(true) {
            return Err("interrupted");
        }
        Ok(())
    })?;
    crystal::cancel(h, from.uuid());
    let _ = p.tell(h, allowed(&guest));
    say(h, from, "meeting_linked", vec![Text::literal(other)]);
    Ok(())
}

pub fn write_target(
    h: &dyn Host,
    stack: &mut ItemStack,
    id: u128,
    name: &str,
) -> Result<(), &'static str> {
    let lore = [
        Text::translate("tip.trailbound.partner", vec![Text::literal(name)]),
        Text::translate("tip.trailbound.meeting_cost", vec![]),
        Text::translate("tip.trailbound.meeting_panel", vec![]),
    ];
    crystal::write_link(
        h,
        stack,
        LINK,
        Tag::String(id.to_string().as_str().into()),
        lore,
    )
    .ok_or("interrupted")
}

pub fn read(data: &Compound) -> Option<u128> {
    let Tag::String(id) = data.get(&LINK.into())? else {
        return None;
    };
    id.to_string_lossy().parse().ok()
}

pub fn partner(
    h: &mut dyn ServerHost,
    from: PlayerRef,
    to: u128,
) -> Result<PlayerRef, &'static str> {
    let player = h.player(to).ok_or("meeting_offline")?;
    let e = player.entity();
    if from.uuid() == to
        || e.level(h) != from.entity().level(h)
        || e.is_alive(h) != Some(true)
        || player.is_spectator(h) != Some(false)
        || LivingRef::new(e).is_sleeping(h) == Some(true)
    {
        return Err("meeting_offline");
    }
    if !GUESTS
        .get_existing(h, Holder::Player(to))
        .ok()
        .flatten()
        .is_some_and(|list| list.iter().any(|(id, _)| *id == from.uuid()))
    {
        return Err("meeting_forbidden");
    }
    Ok(player)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guest_list_round_trips_full_player_ids_and_revocation() {
        let codec = GUESTS.codec.as_ref().unwrap();
        for list in [
            vec![(u128::MAX, "Reader".to_owned()), (19, "Writer".to_owned())],
            vec![],
        ] {
            let saved = (codec.encode)(&list).unwrap();
            assert_eq!((codec.decode)(&saved).unwrap(), list);
        }
    }

    #[test]
    fn malformed_lists_and_other_crystals_grant_no_visits() {
        let bad = Compound::from([(
            "players".into(),
            Tag::List(vec![Tag::String("Reader".into())]),
        )]);
        assert!(decode(&bad).is_err());
        let mut data = Compound::from([("trailbound:waypoint".into(), Tag::String("42".into()))]);
        assert_eq!(read(&data), None);
        data.insert(LINK.into(), Tag::String("Writer".into()));
        assert_eq!(read(&data), None);
        data.insert(LINK.into(), Tag::String("42".into()));
        assert_eq!(read(&data), Some(42));
    }
}
