use crate::*;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const UNSAFE: Bad = Bad(
    "No safe landing was found.",
    "Brak bezpiecznego miejsca do lądowania.",
);
const STOPPED: Bad = Bad("Teleport cancelled.", "Teleportacja anulowana.");
const BUSY: Bad = Bad(
    "Teleport pending or on cooldown.",
    "Teleportacja trwa lub jest jeszcze niedostępna.",
);
static TICKETS: OnceLock<TicketController> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = TICKETS.set(r.register_ticket_controller("travel", false));
}

pub fn here(h: &dyn ServerHost, p: PlayerRef) -> Result<Place> {
    let e = p.entity();
    if e.is_alive(h) != Some(true) {
        return Err(MISSING);
    }
    Ok(Place {
        dimension: p.dimension(h).ok_or(MISSING)?.to_string(),
        pos: e.position(h).ok_or(MISSING)?,
        rotation: e.rotation(h).unwrap_or_default(),
    })
}
pub fn spawn(h: &dyn ServerHost, c: &Settings) -> Result<Place> {
    if let Some(place) = &c.spawn {
        return Ok(place.clone());
    }
    let data = h
        .level(OVERWORLD)
        .and_then(|l| l.respawn_data(h))
        .ok_or(UNSAFE)?;
    Ok(Place {
        dimension: OVERWORLD.into(),
        pos: data.pos.map(f64::from),
        rotation: [data.yaw, data.pitch],
    })
}
fn level(h: &dyn ServerHost, d: &Place) -> Result<LevelRef> {
    if !d.valid() {
        return Err(UNSAFE);
    }
    let l = h.level(&d.dimension).ok_or(UNSAFE)?;
    let [a, b, c, e] = l.world_border(h).ok_or(UNSAFE)?;
    let [x, _, z] = d.pos;
    if !(a..c).contains(&x) || !(b..e).contains(&z) {
        return Err(UNSAFE);
    }
    Ok(l)
}
fn block(pos: [f64; 3]) -> [i32; 3] {
    pos.map(|x| x.floor() as i32)
}
fn chunk([x, _, z]: [i32; 3]) -> [i32; 2] {
    [x >> 4, z >> 4]
}
fn near(a: [f64; 3], b: [f64; 3], range: f64) -> bool {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>()
        <= range * range
}
fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}
fn landing_offset(
    feet: &str,
    collision: impl FnOnce() -> Option<StateCollision>,
    air_above: impl Fn(i32) -> bool,
) -> Option<f64> {
    let height = match feet {
        id if is_air(id) => 0.0,
        "minecraft:snow" => {
            // The first layer has no collision. Use the actual surface for deeper snow.
            let StateCollision::Fixed(boxes) = collision()? else {
                return None;
            };
            match boxes.as_slice() {
                [] => 0.0,
                &[[0.0, 0.0, 0.0, 1.0, top, 1.0]] if (0.0..1.0).contains(&top) => top,
                _ => return None,
            }
        }
        _ => return None,
    };
    // Two clear blocks measured from raised feet also reach into the next cell.
    (air_above(1) && (height == 0.0 || air_above(2))).then_some(height)
}
fn landing(
    h: &dyn ServerHost,
    l: LevelRef,
    d: &Place,
    partner: Option<PlayerRef>,
) -> Result<Place> {
    let [cx, cy, cz] = block(d.pos);
    let [left, top, right, bottom] = l.world_border(h).ok_or(UNSAFE)?;
    let air = |at| l.block(h, at).is_some_and(|b| is_air(&b.id(h).to_string()));
    for radius in 0i32..=3 {
        for dy in [0, 1, -1, 2, -2, 3, -3] {
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx.abs().max(dz.abs()) != radius || (partner.is_some() && radius == 0) {
                        continue;
                    }
                    let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                    let floor = [x, y - 1, z];
                    if f64::from(x) < left
                        || f64::from(x + 1) > right
                        || f64::from(z) < top
                        || f64::from(z + 1) > bottom
                    {
                        continue;
                    }
                    let Some(feet) = l.block_state(h, [x, y, z]) else {
                        continue;
                    };
                    let Some(height) = landing_offset(
                        &feet.block().id(h).to_string(),
                        || h.block_states().collision(feet),
                        |dy| air([x, y + dy, z]),
                    ) else {
                        continue;
                    };
                    if l.block_face_sturdy(h, floor, BlockFace::Up, SupportType::Full) != Some(true)
                        || l.block(h, floor).is_none_or(|b| {
                            matches!(
                                b.id(h).to_string().as_str(),
                                "minecraft:magma_block"
                                    | "minecraft:cactus"
                                    | "minecraft:powder_snow"
                                    | "minecraft:campfire"
                                    | "minecraft:soul_campfire"
                            )
                        })
                    {
                        continue;
                    }
                    let pos = [
                        f64::from(x) + 0.5,
                        f64::from(y) + height,
                        f64::from(z) + 0.5,
                    ];
                    if let Some(other) = partner {
                        let eye = other.entity().eye_position(h).ok_or(MISSING)?;
                        if l.clip(
                            h,
                            [pos[0], pos[1] + 1.62, pos[2]],
                            eye,
                            ClipBlock::Collider,
                            ClipFluid::None,
                        )
                        .is_none_or(|ray| !ray.miss)
                        {
                            continue;
                        }
                    }
                    return Ok(Place { pos, ..d.clone() });
                }
            }
        }
    }
    Err(UNSAFE)
}
pub fn evac_point(h: &mut dyn ServerHost, c: &Settings) -> Result<Place> {
    let dest = spawn(h, c)?;
    let l = level(h, &dest)?;
    let at = block(dest.pos);
    if !l.is_loaded(h, at) && !l.load_chunk(h, chunk(at)) {
        return Err(UNSAFE);
    }
    landing(h, l, &dest, None)
}
pub fn excluded(h: &dyn ServerHost, c: &Settings) -> Vec<PlayerRef> {
    h.players()
        .server_players()
        .into_iter()
        .filter(|p| {
            p.dimension(h)
                .is_some_and(|d| !c.entry(p.uuid(), base(h, *p), &d.to_string()))
        })
        .collect()
}
pub fn evacuate(h: &mut dyn ServerHost, c: &Settings, players: Vec<PlayerRef>) -> Result {
    if players.is_empty() {
        return Ok(());
    }
    let dest = evac_point(h, c)?;
    for p in players {
        if !p
            .entity()
            .teleport_to_level(h, OVERWORLD, dest.pos, Some(dest.rotation))
        {
            return Err(UNSAFE);
        }
    }
    Ok(())
}

pub enum To {
    Point(Place),
    Player(u128),
}
struct Trip {
    issuer: Option<u128>,
    traveler: u128,
    command: String,
    start: Place,
    to: To,
    ready: Instant,
    ticket: Option<ChunkRequestTicket>,
    sent: Option<(Instant, Place)>,
}
impl Trip {
    fn involves(&self, id: u128) -> bool {
        self.issuer == Some(id) || self.traveler == id || matches!(self.to,To::Player(t) if t==id)
    }
    fn release(&mut self, h: &mut dyn ServerHost) {
        if let Some(t) = self.ticket.take() {
            t.release(h);
        }
    }
    fn check(
        &self,
        h: &mut dyn ServerHost,
        c: &Settings,
        activity: &compat::Activities,
    ) -> Result<(PlayerRef, Place, Option<PlayerRef>)> {
        let mover = h.player(self.traveler).ok_or(MISSING)?;
        let rule = &c.commands[&self.command];
        if !rule.enabled {
            return Err(DENIED);
        }
        if let Some(id) = self.issuer {
            let actor = h.player(id).ok_or(MISSING)?;
            let permission = |key| c.allows(id, base(h, actor), key);
            if !permission(&self.command)
                || (matches!(self.command.as_str(), "tp" | "tphere")
                    && self.traveler != id
                    && !permission("move_others"))
            {
                return Err(DENIED);
            }
        }
        activity.traveler(h, mover)?;
        let current = here(h, mover)?;
        if current.dimension != self.start.dimension
            || (rule.movement && !near(current.pos, self.start.pos, 0.12))
        {
            return Err(STOPPED);
        }
        let (place, partner) = match &self.to {
            To::Point(p) => (p.clone(), None),
            To::Player(id) => {
                let other = h.player(*id).ok_or(MISSING)?;
                if other == mover {
                    return Err(INVALID);
                }
                activity.traveler(h, other)?;
                (here(h, other)?, Some(other))
            }
        };
        compat::outside_encounter(&place.dimension)?;
        if !rule.cross && place.dimension != current.dimension
            || !c.entry(mover.uuid(), base(h, mover), &place.dimension)
        {
            return Err(DENIED);
        }
        if matches!(self.command.as_str(), "tpa" | "tpahere") {
            let receiver = if self.command == "tpa" {
                partner.ok_or(MISSING)?
            } else {
                mover
            };
            if !c.allows(receiver.uuid(), base(h, receiver), "tpaccept") {
                return Err(DENIED);
            }
        }
        Ok((mover, place, partner))
    }
    // Cross-level travel is deferred. Success from teleport_to_level alone can
    // also mean a different mod cancelled the event.
    fn advance(
        &mut self,
        h: &mut dyn ServerHost,
        c: &Settings,
        hurt: &HashSet<u32>,
        activity: &compat::Activities,
    ) -> Result<bool> {
        if let Some((sent, d)) = &self.sent {
            let at = here(h, h.player(self.traveler).ok_or(MISSING)?)?;
            if at.dimension == d.dimension && near(at.pos, d.pos, 1.) {
                return Ok(true);
            }
            if sent.elapsed() > Duration::from_secs(3) {
                return Err(STOPPED);
            }
            return Ok(false);
        }
        let (mover, d, partner) = self.check(h, c, activity)?;
        let rule = &c.commands[&self.command];
        if rule.damage && hurt.contains(&mover.entity().id()) {
            return Err(STOPPED);
        }
        if Instant::now() < self.ready {
            return Ok(false);
        }
        let l = level(h, &d)?;
        let pos = block(d.pos);
        if !l.is_loaded(h, pos) {
            if self.ready.elapsed() > Duration::from_secs(10) {
                return Err(UNSAFE);
            }
            if self.ticket.is_none() {
                self.ticket = Some(
                    l.request_chunk(h, chunk(pos), *TICKETS.get().ok_or(UNSAFE)?, false)
                        .ok_or(UNSAFE)?,
                );
            }
            return Ok(false);
        }
        let point = landing(h, l, &d, partner)?;
        let ok = if d.dimension == self.start.dimension {
            mover
                .entity()
                .teleport_to(h, point.pos, Some(point.rotation))
        } else {
            mover
                .entity()
                .teleport_to_level(h, &point.dimension, point.pos, Some(point.rotation))
        };
        if !ok {
            return Err(STOPPED);
        }
        self.sent = Some((Instant::now(), point));
        Ok(false)
    }
}

pub struct Request {
    pub from: u128,
    pub to: u128,
    pub here: bool,
    pub expires: Instant,
    pub token: u64,
}
#[derive(Default)]
pub struct Travel {
    pub activity: compat::Activities,
    trips: Vec<Trip>,
    pub requests: Vec<Request>,
    cooldowns: HashMap<(u128, String), Instant>,
    pub back: HashMap<u128, Place>,
    pub afk: HashMap<u128, Place>,
}
impl Travel {
    pub fn answer(
        &mut self,
        recipient: u128,
        from: Option<u128>,
        token: Option<u64>,
        now: Instant,
    ) -> Result<Request> {
        let mut matches = self.requests.iter().enumerate().filter(|(_, q)| {
            q.expires > now
                && q.to == recipient
                && from.is_none_or(|v| q.from == v)
                && token.is_none_or(|t| t == q.token)
        });
        let (index, _) = matches.next().ok_or(store::STALE)?;
        if matches.next().is_some() {
            return Err(Bad("Specify the sender.", "Podaj nadawcę."));
        }
        Ok(self.requests.remove(index))
    }
    pub fn available(&self, issuer: Option<u128>, key: &str) -> Result {
        if let Some(id) = issuer
            && (self.trips.iter().any(|t| t.issuer == Some(id))
                || self
                    .cooldowns
                    .get(&(id, key.to_string()))
                    .is_some_and(|t| Instant::now() < *t))
        {
            return Err(BUSY);
        }
        Ok(())
    }
    pub fn start(
        &mut self,
        h: &mut dyn ServerHost,
        c: &Settings,
        actor: Actor,
        command: &str,
        mover: PlayerRef,
        to: To,
    ) -> Result {
        self.available(actor.id(), command)?;
        if self.trips.iter().any(|t| t.traveler == mover.uuid()) {
            return Err(BUSY);
        }
        let delay = c.commands[command].delay;
        let trip = Trip {
            issuer: actor.id(),
            traveler: mover.uuid(),
            command: command.into(),
            start: here(h, mover)?,
            to,
            ready: Instant::now() + Duration::from_secs(delay.into()),
            ticket: None,
            sent: None,
        };
        trip.check(h, c, &self.activity)?;
        self.trips.push(trip);
        let _ = mover.tell(
            h,
            Text::literal(format!(
                "{} {delay}s",
                actor.lang.t("Teleport in", "Teleportacja za")
            )),
        );
        Ok(())
    }
    pub fn leave(&mut self, h: &mut dyn ServerHost, id: u128) {
        self.requests.retain(|q| q.from != id && q.to != id);
        self.trips.retain_mut(|t| {
            if !t.involves(id) {
                return true;
            }
            t.release(h);
            false
        });
        if self.afk.remove(&id).is_some()
            && let Some(p) = h.player(id)
        {
            p.set_sleep_ignored(h, false);
        }
    }
    pub fn tick(
        &mut self,
        h: &mut dyn ServerHost,
        c: &Settings,
        hurt: &HashSet<u32>,
        languages: &HashMap<u128, Lang>,
    ) {
        let now = Instant::now();
        self.requests.retain(|q| q.expires > now);
        self.cooldowns.retain(|_, t| *t > now);
        self.afk.retain(|id, start| {
            let Some(p) = h.player(*id) else { return true };
            if c.allows(*id, base(h, p), "afk")
                && here(h, p).is_ok_and(|at| {
                    at.dimension == start.dimension && near(at.pos, start.pos, 0.15)
                })
            {
                return true;
            }
            p.set_sleep_ignored(h, false);
            false
        });
        self.trips.retain_mut(|t| {
            let status = t.advance(h, c, hurt, &self.activity);
            if status == Ok(false) {
                return true;
            }
            t.release(h);
            if status.is_ok() {
                self.back.insert(t.traveler, t.start.clone());
                if let Some(issuer) = t.issuer {
                    let seconds = c.commands[&t.command].cooldown;
                    self.cooldowns.insert(
                        (issuer, t.command.clone()),
                        now + Duration::from_secs(seconds.into()),
                    );
                }
            }
            for id in std::iter::once(t.traveler).chain(t.issuer.filter(|id| *id != t.traveler)) {
                let lang = languages.get(&id).copied().unwrap_or_default();
                if let Some(p) = h.player(id) {
                    let msg = match status {
                        Ok(_) => lang.t("Arrived.", "Na miejscu."),
                        Err(e) => lang.error(e),
                    };
                    let _ = p.tell(h, Text::literal(msg));
                }
            }
            false
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_follows_snow_collision_and_keeps_two_blocks_clear() {
        let snow = "minecraft:snow";
        let dusting = || Some(StateCollision::Fixed(vec![]));
        let three_layers = || Some(StateCollision::Fixed(vec![[0.0, 0.0, 0.0, 1.0, 0.25, 1.0]]));
        assert_eq!(landing_offset(snow, dusting, |dy| dy == 1), Some(0.0));
        assert_eq!(landing_offset(snow, three_layers, |_| true), Some(0.25));
        assert_eq!(landing_offset(snow, three_layers, |dy| dy == 1), None);
        assert_eq!(landing_offset(snow, three_layers, |dy| dy == 2), None);
        for id in ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"] {
            assert_eq!(landing_offset(id, || None, |dy| dy == 1), Some(0.0));
            assert_eq!(landing_offset(id, || None, |_| false), None);
        }
    }

    #[test]
    fn landing_rejects_other_blocks_and_uncertain_snow_shapes() {
        for id in ["minecraft:powder_snow", "minecraft:lava", "other:snow"] {
            assert_eq!(
                landing_offset(id, || Some(StateCollision::Fixed(vec![])), |_| true),
                None
            );
        }
        for shape in [
            None,
            Some(StateCollision::Positional),
            Some(StateCollision::Contextual(vec![])),
            Some(StateCollision::Fixed(vec![[0.0, 0.0, 0.0, 0.5, 0.25, 1.0]])),
        ] {
            assert_eq!(landing_offset("minecraft:snow", || shape, |_| true), None);
        }
    }

    #[test]
    fn consent_is_bound_to_sender_recipient_and_request_and_expires() {
        let mut travel = Travel::default();
        let now = Instant::now();
        for from in [1, 2] {
            travel.requests.push(Request {
                from,
                to: 3,
                token: from as u64 + 10,
                expires: now + Duration::from_secs(60),
                here: false,
            });
        }
        assert!(travel.answer(3, None, None, now).is_err());
        assert!(travel.answer(4, Some(1), Some(11), now).is_err());
        assert!(travel.answer(3, Some(1), Some(12), now).is_err());
        assert_eq!(travel.answer(3, Some(1), Some(11), now).unwrap().from, 1);
        assert!(travel.answer(3, Some(1), Some(11), now).is_err());
        assert!(
            travel
                .answer(3, None, None, now + Duration::from_secs(60))
                .is_err()
        );
    }
}
