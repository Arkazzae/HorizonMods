use crate::{
    Packet, TO_CLIENT,
    achievements::{earn, step},
    bench::{self, Order},
    catalog::POLES,
    gear, records,
    reel::{ReelChunk, Replay},
    rng::Rng,
    rules::{self, Prize, Rig},
    server_activity::fallen,
    wire::*,
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{
    LazyLock, Mutex, OnceLock,
    atomic::{AtomicU32, Ordering},
};
static SERIAL: AtomicU32 = AtomicU32::new(1);

static PEERS: LazyLock<Mutex<HashMap<u128, Peer>>> = LazyLock::new(Default::default);
static SPLASH: OnceLock<[ParticleKey; 5]> = OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = SPLASH.set(
        ["splash", "flame", "portal", "splash", "dust"]
            .map(|k| r.particle_key(&format!("minecraft:{k}"))),
    );
    for pole in &POLES {
        if pole.id.starts_with("angler:") {
            let k = r.item_key(pole.id);
            r.item_part(k, gear::RodItem)
        }
    }
}
#[derive(Default)]
struct Peer {
    request: Option<Request>,
    cast: Option<Cast>,
    bench: Option<(LevelRef, [i32; 3], gear::Snapshot)>,
    order: Option<Order>,
}
enum Request {
    Cast,
    Book,
    Block([i32; 3]),
}
struct Cast {
    pole: usize,
    level: LevelRef,
    hook: Option<EntityRef>,
    pos: [f64; 3],
    age: u16,
    stalled: u8,
    serial: u32,
    phase: Phase,
}
enum Phase {
    Flight,
    Waiting {
        delay: u16,
        window: u16,
        prize: Prize,
    },
    Bite {
        left: u16,
        prize: Prize,
    },
    Fight {
        replay: Replay,
        prize: Prize,
    },
}
pub fn close() {
    PEERS.lock().unwrap().clear();
    records::reset()
}
pub fn left(uuid: u128) {
    PEERS.lock().unwrap().remove(&uuid);
}
fn request(uuid: u128, action: Request) {
    // A single click can report both block and held item use.
    let mut peers = PEERS.lock().unwrap();
    let peer = peers.entry(uuid).or_default();
    if !matches!(peer.request, Some(Request::Block(_))) {
        peer.request = Some(action)
    }
}
pub fn block(side: HostSide<'_>, e: &mut RightClickBlockEvent<'_>) -> Flow {
    // The client answers as well, or it would go on to use the item in the other hand.
    let used = match side {
        HostSide::Client(host) => host.local_player().is_some_and(|p| opens(host, p, e.click)),
        HostSide::Server(host) => {
            let Some(p) = host.player(e.click.player) else {
                return Flow::Continue;
            };
            let used = opens(host, p, e.click);
            if used {
                request(p.uuid(), Request::Block(e.click.pos))
            }
            used
        }
    };
    if used {
        *e.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
fn opens(host: &dyn Host, p: PlayerRef, click: &BlockClick<'_>) -> bool {
    click.hand == Hand::Main
        && p.is_secondary_use_active(host) != Some(true)
        && p.entity()
            .level(host)
            .is_some_and(|level| station(host, level, click.pos).is_some())
}
fn station(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<u8> {
    let key = level.block(host, pos)?;
    if host.block_key("angler:bench") == Some(key) {
        Some(BENCH)
    } else if host.block_key("angler:board") == Some(key) {
        Some(BOARD)
    } else {
        None
    }
}
pub fn item(side: HostSide<'_>, e: &mut RightClickItemEvent<'_>) -> Flow {
    let HostSide::Server(host) = side else {
        return Flow::Continue;
    };
    let id = e.click.stack.item().id(host).to_string();
    if id == "angler:album" {
        request(e.click.player, Request::Book);
        *e.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    if e.click.hand == Hand::Main && gear::rod(&id).is_some() {
        let mut peers = PEERS.lock().unwrap();
        let peer = peers.entry(e.click.player).or_default();
        if matches!(peer.request, Some(Request::Block(_))) {
            *e.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        if let Some(c) = &peer.cast
            && matches!(c.phase, Phase::Fight { .. } | Phase::Bite { .. })
        {
            return Flow::Cancel;
        }
        peer.request = Some(Request::Cast);
        if peer.cast.as_ref().is_some_and(|c| c.hook.is_none()) {
            *e.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
    }
    Flow::Continue
}
pub fn hook(_: &mut dyn ServerHost, e: &mut PlayerFishEvent<'_>) -> Flow {
    if e.state == 0 {
        return Flow::Continue;
    }
    let mut peers = PEERS.lock().unwrap();
    let Some(peer) = peers.get_mut(&e.player) else {
        return Flow::Continue;
    };
    let Some(cast) = &peer.cast else {
        return Flow::Continue;
    };
    if e.state == 1 || matches!(cast.phase, Phase::Bite { .. } | Phase::Fight { .. }) {
        return Flow::Cancel;
    }
    if e.state == 4 {
        peer.request = None
    }
    if e.state == 2 {
        return Flow::Cancel;
    }
    Flow::Continue
}
pub fn receive(p: PlayerRef, bytes: &[u8]) -> Option<()> {
    let mut r = Reader(bytes);
    let tag = r.u8()?;
    let mut peers = PEERS.lock().unwrap();
    let peer = peers.get_mut(&p.uuid())?;
    if tag == CLOSE {
        peer.bench = None;
        peer.order = None;
        return Some(());
    }
    if matches!(tag, FIT | CRAFT) {
        let (_, _, snapshot) = peer.bench.as_ref()?;
        let order = Order::read(tag, &mut r)?;
        if order.serial != snapshot.serial || peer.order.is_some() {
            return None;
        }
        peer.order = Some(order);
        return Some(());
    }
    let c = peer.cast.as_mut()?;
    if r.u32()? != c.serial {
        return None;
    }
    match (&mut c.phase, tag) {
        (Phase::Bite { .. }, STRIKE) => {
            let Phase::Bite { prize, .. } = std::mem::replace(&mut c.phase, Phase::Flight) else {
                unreachable!()
            };
            c.phase = Phase::Fight {
                replay: Replay::new(prize.setup),
                prize,
            }
        }
        (Phase::Fight { replay, .. }, CHUNK) => replay.receive(&ReelChunk {
            from: r.u32()?,
            count: r.u8()?,
            held: r.u64()?,
        }),
        _ => return None,
    }
    Some(())
}
fn send(host: &mut dyn ServerHost, p: PlayerRef, w: Writer) {
    if let Some(token) = TO_CLIENT.get() {
        let _ = token.send(host, p, &Packet { data: w.0 });
    }
}
pub fn show_records(host: &mut dyn ServerHost, players: &[PlayerRef]) {
    let table = records::table(host);
    for &p in players {
        send(host, p, Writer(table.0.clone()))
    }
}
fn say(host: &mut dyn ServerHost, p: PlayerRef, key: &str) {
    let _ = p.tell(host, Text::translate(format!("gui.angler.{key}"), vec![]));
}
fn open_album(host: &mut dyn ServerHost, p: PlayerRef, kind: u8) {
    if let Some(w) = records::screen(host, p, kind) {
        send(host, p, w);
    } else {
        say(host, p, "album_error");
    }
}
fn stage(host: &mut dyn ServerHost, p: PlayerRef) -> usize {
    if p.is_creative(host) == Some(true) {
        4
    } else {
        records::album(host, p).stage()
    }
}
fn near(host: &dyn Host, p: PlayerRef, pos: [i32; 3]) -> bool {
    p.entity()
        .position(host)
        .is_some_and(|at| distance(at, pos.map(|x| f64::from(x) + 0.5)) < 36.)
}
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if PEERS.lock().unwrap().is_empty() {
        return;
    }
    for p in host.players().server_players() {
        if p.entity().level(host) != Some(level) {
            continue;
        }
        let Some(mut peer) = PEERS.lock().unwrap().remove(&p.uuid()) else {
            continue;
        };
        if p.is_spectator(host) == Some(true)
            || p.entity().is_alive(host) != Some(true)
            || fallen(host, p.uuid())
        {
            if let Some(c) = peer.cast {
                c.stop(host, p, STOP)
            }
            continue;
        }
        if let Some(action) = peer.request.take() {
            match action {
                Request::Book => open_album(host, p, BOOK),
                Request::Block(pos) => {
                    if near(host, p, pos) {
                        match station(host, level, pos) {
                            Some(BOARD) => open_album(host, p, BOARD),
                            Some(BENCH) => {
                                let stage = stage(host, p);
                                let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
                                let (snapshot, w) =
                                    gear::menu(host, p, stage, serial, 0, bench::NONE);
                                peer.bench = Some((level, pos, snapshot));
                                peer.order = None;
                                send(host, p, w)
                            }
                            _ => {}
                        }
                    }
                }
                Request::Cast => {
                    if let Some(c) = peer.cast.take() {
                        c.stop(host, p, STOP)
                    } else {
                        peer.cast =
                            Cast::start(host, p, level, SERIAL.fetch_add(1, Ordering::Relaxed))
                    }
                }
            }
        }
        if let Some((world, pos, snapshot)) = &mut peer.bench {
            if level != *world || !near(host, p, *pos) || station(host, level, *pos) != Some(BENCH)
            {
                peer.bench = None;
                peer.order = None;
            } else if let Some(order) = peer.order.take() {
                let stage = stage(host, p);
                let (status, selected) = match gear::apply(host, p, stage, snapshot, order) {
                    Some(slot) => (if order.fit.is_some() { FIT } else { CRAFT }, slot),
                    None => (REJECT, bench::NONE),
                };
                let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
                let (next, w) = gear::menu(host, p, stage, serial, status, selected);
                *snapshot = next;
                send(host, p, w);
            }
        }
        if let Some(mut c) = peer.cast.take() {
            if let Some(result) = c.step(host, p, level) {
                c.stop(host, p, result)
            } else {
                peer.cast = Some(c)
            }
        }
        if peer.cast.is_some() || peer.bench.is_some() {
            PEERS.lock().unwrap().insert(p.uuid(), peer);
        }
    }
}

fn held(host: &dyn ServerHost, p: PlayerRef) -> Option<(usize, ItemStack)> {
    let s = LivingRef::new(p.entity()).equipment(host, EquipmentSlot::MainHand)?;
    Some((gear::rod(&s.item().id(host).to_string())?, s))
}
fn find_hook(host: &dyn ServerHost, p: PlayerRef, level: LevelRef) -> Option<EntityRef> {
    let at = p.entity().position(host)?;
    level
        .entities_in(host, at.map(|n| n - 32.), at.map(|n| n + 32.))?
        .into_iter()
        .find(|e| host.fishing_hook(*e).and_then(|h| h.player_owner(host)) == Some(p.entity()))
}
/// Non-living entities may lack a collision flag. A hook pinned against a
/// wall stays still for consecutive ticks, unlike a cast at its apex.
fn dry_landing(stalled: &mut u8, grounded: bool, moved_sq: f64) -> bool {
    *stalled = if moved_sq < 0.0001 {
        stalled.saturating_add(1)
    } else {
        0
    };
    grounded || *stalled >= 2
}

fn touches_surface([x, y, z]: [f64; 3], mut wet: impl FnMut([i32; 3]) -> Result<bool, ()>) -> bool {
    let at = [x, y, z].map(|v| v.floor() as i32);
    // The vanilla hook bobs a little above a full fluid block.
    match wet(at) {
        Ok(false) if y - y.floor() <= 0.35 => wet([at[0], at[1] - 1, at[2]]) == Ok(true),
        result => result == Ok(true),
    }
}

impl Cast {
    fn start(
        host: &mut dyn ServerHost,
        p: PlayerRef,
        level: LevelRef,
        serial: u32,
    ) -> Option<Self> {
        let (pole, _) = held(host, p)?;
        let plan = &POLES[pole];
        let scene = plan.scene;
        let valid = match level.dimension().id(host)?.as_str() {
            "minecraft:overworld" => scene == 0 || scene == rules::ACID,
            "minecraft:the_nether" => scene == 1,
            "minecraft:the_end" => scene >= 2,
            _ => false,
        };
        let hook = find_hook(host, p, level);
        let locked = stage(host, p) < plan.stage as usize;
        if !valid || locked {
            if let Some(h) = hook {
                h.discard(host);
            }
            say(host, p, if locked { "locked" } else { "wrong" });
            return None;
        }
        let pos = p.entity().eye_position(host)?;
        Some(Self {
            pole,
            level,
            hook,
            pos,
            age: 0,
            stalled: 0,
            serial,
            phase: Phase::Flight,
        })
    }
    fn stop(self, host: &mut dyn ServerHost, p: PlayerRef, status: u8) {
        if let Some(h) = self.hook {
            h.discard(host);
        }
        if status != WIN {
            send(host, p, Writer(vec![status]))
        }
    }
    fn spray(&self, host: &mut dyn ServerHost, count: i32) {
        let scene = POLES[self.pole].scene as usize;
        if let Some(keys) = SPLASH.get() {
            self.level.send_particles(
                host,
                &if scene == rules::ACID as usize {
                    ParticleOptions::dust(keys[scene], [0.77, 0.87, 0.2], 1.)
                } else {
                    ParticleOptions::simple(keys[scene])
                },
                None,
                self.pos,
                [0.12, 0., 0.12],
                0.07,
                count,
            );
        }
    }
    fn flight(&mut self, host: &mut dyn ServerHost, p: PlayerRef, scene: u8) -> Result<bool, ()> {
        let announce = self.age == 1 || self.hook.is_none();
        let previous = self.pos;
        if self.hook.is_none() && self.age <= 3 {
            self.hook = find_hook(host, p, self.level)
        }
        if let Some(h) = self.hook {
            if announce {
                let mut packet = Writer(vec![LAUNCH, self.pole as u8]);
                packet.u32(h.id());
                send(host, p, packet);
            }
            if host
                .fishing_hook(h)
                .is_some_and(|r| r.hooked_in(host).is_some())
            {
                return Ok(false);
            }
            self.pos = h.position(host).ok_or(())?;
        } else {
            if self.age > 4 {
                return Err(());
            }
            return Ok(false);
        }
        let grounded = self.hook.is_some_and(|h| h.on_ground(host) == Some(true));
        let at = self.pos.map(|x| x.floor() as i32);
        let [x, y, z] = at;
        if scene == 2 {
            if dry_landing(&mut self.stalled, grounded, distance(previous, self.pos)) {
                return Err(());
            }
            if self.age < 6 || self.pos[1] > p.entity().position(host).ok_or(())?[1] - 1. {
                return Ok(false);
            }
            // Only an open column down to the build floor counts as void.
            let (min, _) = self.level.height(host).ok_or(())?;
            let air = host.block_key("minecraft:air").ok_or(())?;
            if y < min || (min..=y).any(|h| self.level.block(host, [x, h, z]) != Some(air)) {
                return Err(());
            }
            return Ok(true);
        }
        if self.water(host, scene, at)? {
            self.pos[1] = y as f64 + 0.9;
            Ok(true)
        } else if dry_landing(&mut self.stalled, grounded, distance(previous, self.pos)) {
            Err(())
        } else {
            Ok(false)
        }
    }

    fn water(&self, host: &dyn Host, scene: u8, at: [i32; 3]) -> Result<bool, ()> {
        if let Some(f) = self.level.fluid_state(host, at).filter(|f| !f.is_empty()) {
            let ids = match scene {
                1 => ["minecraft:lava", "minecraft:flowing_lava"],
                rules::ACID => ["deepwild:acid", "deepwild:flowing_acid"],
                _ => ["minecraft:water", "minecraft:flowing_water"],
            };
            if !ids.iter().any(|id| host.fluid_key(id) == Some(f.fluid)) {
                return Err(());
            }
            // Nothing lives in acid that somebody has poured out elsewhere.
            if scene == rules::ACID
                && self.level.biome_at(host, at).as_deref() != Some("deepwild:brood_warrens")
            {
                return Err(());
            }
            return Ok(true);
        }

        Ok(false)
    }
    fn still_fishing(&mut self, host: &dyn Host, scene: u8) -> bool {
        if scene == 2 {
            return true;
        }
        if let Some(h) = self.hook {
            let Some(pos) = h.position(host) else {
                return false;
            };
            if h.on_ground(host) == Some(true) {
                return false;
            }
            self.pos = pos;
        }
        touches_surface(self.pos, |at| self.water(host, scene, at))
    }
    fn splash(
        &mut self,
        host: &mut dyn ServerHost,
        p: PlayerRef,
        stack: &ItemStack,
    ) -> Option<Phase> {
        let scene = POLES[self.pole].scene;
        let biome = self
            .level
            .biome_at(host, self.pos.map(|n| n.floor() as i32))?;
        let spot = if scene == rules::ACID {
            u8::from(crate::waters::by_the_mother(host, self.level, self.pos))
        } else {
            rules::habitat(scene, &biome)
        };
        let mut levels = gear::levels(stack);
        if !rules::legal(stage(host, p), self.pole, levels) {
            levels = [0; 3]
        }
        let bonus = if scene == 0 {
            crate::waters::at(host, self.level, self.pos, &biome)
        } else {
            None
        };
        let mut bait = None;
        if let Some(off) = LivingRef::new(p.entity()).equipment(host, EquipmentSlot::OffHand) {
            let id = off.item().id(host).to_string();
            if let Some(i) = rules::bait_for(&id, scene, spot, bonus)
                && (p.is_creative(host) == Some(true)
                    || p.set_inventory_slot(host, 40, off.shrink(1)).is_ok())
            {
                bait = Some(i)
            }
        }
        let rig = Rig {
            pole: self.pole,
            levels,
            spot,
            bait,
            magic: gear::magic(stack),
        };
        let mut rng = Rng::at(
            p.uuid() as u64,
            self.serial as i32,
            self.level.game_time(host)? as i32,
            spot as i32,
        );
        let prize = rig.draw_local(
            &records::album(host, p),
            &mut rng,
            bonus,
            bonus.is_some() && crate::waters::larva_available(host),
        );
        let delay = rig.wait(&mut rng);
        let window = rig.strike() + (p.latency(host).unwrap_or(0).clamp(0, 1000) / 50) as u16;
        self.spray(host, 6);
        let mut w = Writer(vec![WAIT, scene]);
        for coord in self.pos {
            w.u64(coord.to_bits());
        }
        send(host, p, w);
        Some(Phase::Waiting {
            delay,
            window,
            prize,
        })
    }
    fn step(&mut self, host: &mut dyn ServerHost, p: PlayerRef, level: LevelRef) -> Option<u8> {
        self.age += 1;
        let Some((index, stack)) = held(host, p) else {
            return Some(STOP);
        };
        if index != self.pole
            || self.level != level
            || self.age > 2200
            || p.entity()
                .position(host)
                .is_none_or(|a| distance(a, self.pos) > 1024.)
        {
            return Some(STOP);
        }
        let scene = POLES[index].scene;
        if let Some(h) = self.hook
            && h.is_alive(host) != Some(true)
        {
            return Some(STOP);
        }
        if !matches!(self.phase, Phase::Flight) && !self.still_fishing(host, scene) {
            return Some(STOP);
        }
        if self.hook.is_none() && scene > 0 && self.age.is_multiple_of(6) {
            self.spray(host, 2)
        }
        self.phase = match std::mem::replace(&mut self.phase, Phase::Flight) {
            Phase::Flight => {
                if self.age > 100 {
                    return Some(STOP);
                }
                match self.flight(host, p, scene) {
                    Err(()) => {
                        say(host, p, "wrong");
                        return Some(STOP);
                    }
                    Ok(false) => Phase::Flight,
                    Ok(true) => {
                        if matches!(scene, 1 | 2 | rules::ACID)
                            && let Some(h) = self.hook.take()
                        {
                            h.discard(host);
                        }
                        let Some(phase) = self.splash(host, p, &stack) else {
                            return Some(STOP);
                        };
                        phase
                    }
                }
            }
            Phase::Waiting {
                delay,
                window,
                prize,
            } => {
                if delay == 16 {
                    self.spray(host, 5);
                    send(host, p, Writer(vec![NIBBLE]));
                }
                if delay > 1 {
                    Phase::Waiting {
                        delay: delay - 1,
                        window,
                        prize,
                    }
                } else {
                    self.spray(host, 18);
                    let mut w = Writer(vec![BITE, scene]);
                    w.u32(self.serial);
                    w.setup(prize.setup);
                    send(host, p, w);
                    Phase::Bite {
                        left: window,
                        prize,
                    }
                }
            }
            Phase::Bite { left, prize } => {
                if left == 0 {
                    return Some(LOST);
                } else {
                    Phase::Bite {
                        left: left - 1,
                        prize,
                    }
                }
            }
            Phase::Fight { mut replay, prize } => {
                if let Some(end) = replay.tick() {
                    use crate::fight::FightEnd;
                    if p.is_creative(host) != Some(true) {
                        LivingRef::new(p.entity()).hurt_and_break(host, EquipmentSlot::MainHand, 1);
                    }
                    if end == FightEnd::Landed {
                        award(host, p, level, prize, scene, replay.fight.clean());
                        return Some(WIN);
                    }
                    if end == FightEnd::Snapped {
                        earn(host, p, "angler:snapped");
                        return Some(SNAP);
                    }
                    return Some(LOST);
                }
                Phase::Fight { replay, prize }
            }
        };
        None
    }
}
/// Players who fished before these achievements existed get them from their album.
pub fn welcome(host: &mut dyn ServerHost, p: PlayerRef) {
    for (i, (count, _)) in records::album(host, p).entries.into_iter().enumerate() {
        if count > 0 {
            recorded(host, p, i)
        }
    }
}
fn recorded(host: &mut dyn ServerHost, p: PlayerRef, fish: usize) {
    let species = crate::waters::species(fish);
    earn(host, p, "angler:first_catch");
    step(host, p, "angler:album", species.id);
    if species.dim == 1 {
        earn(host, p, "angler:lava")
    }
}
fn award(
    host: &mut dyn ServerHost,
    p: PlayerRef,
    level: LevelRef,
    prize: Prize,
    scene: u8,
    quality: f64,
) {
    let Some(mut stack) = gear::stack(host, prize.id, 1) else {
        return;
    };
    if prize.id == "minecraft:enchanted_book" {
        let keys = [
            "minecraft:lure",
            "minecraft:luck_of_the_sea",
            "minecraft:unbreaking",
            "minecraft:mending",
            "angler:collector",
            "angler:trophy",
        ];
        let key = keys[prize.setup.seed as usize % keys.len()];
        let levels = [(key.into(), Tag::Int(1))].into_iter().collect();
        let _ = stack.apply_components(
            &[(
                "minecraft:stored_enchantments".into(),
                Tag::Compound(levels),
            )]
            .into_iter()
            .collect(),
        );
    }
    // The hook never reaches the game's own catch, which counts these.
    let fishes = Identifier::parse("minecraft:fishes")
        .ok()
        .and_then(|id| host.tags().key(&id));
    if fishes.and_then(|tag| host.tags().is_in_tag(stack.item(), tag)) == Some(true) {
        p.award_stat(host, StatType::Custom, "minecraft:fish_caught", 1);
    }
    gear::give(host, p, stack);
    if prize.id == "angler:greenland_shark"
        && let Some(tooth) = gear::stack(host, "angler:shark_tooth", 1)
    {
        gear::give(host, p, tooth);
    }
    let (new, record) = prize
        .fish
        .map_or((None, None), |i| records::caught(host, p, i, prize.mm));
    if let Some(i) = prize.fish {
        if new.is_some() {
            recorded(host, p, i);
        } else {
            say(host, p, "album_error");
        }
        if scene == 2 {
            earn(host, p, "angler:void")
        }
        // The first entry of a species has no record to beat.
        if record.is_some_and(|before| before > 0) {
            earn(host, p, "angler:record")
        }
        if crate::wardrobe::fisher(host, p) {
            earn(host, p, "wardrobe:fisher")
        }
    }
    let record = record.is_some();
    if record {
        let players = host.players().server_players();
        show_records(host, &players)
    }
    if let Some([x, y, z]) = p.entity().position(host) {
        level.award_experience(host, x, y, z, 1 + (quality * 6.) as u32);
    }
    let mut w = Writer(vec![WIN]);
    w.text(prize.id);
    w.u16(prize.mm);
    w.u8(new.unwrap_or(false) as u8);
    w.u8(record as u8);
    send(host, p, w)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dry_land_stops_the_cast_but_flying_over_a_dock_does_not() {
        let mut stalled = 0;
        for moved in [1.0, 0.2, 0.0, 0.002, 0.4] {
            assert!(!dry_landing(&mut stalled, false, moved));
        }
        assert!(dry_landing(&mut stalled, true, 0.1));
        assert!(!dry_landing(&mut stalled, false, 0.));
        assert!(dry_landing(&mut stalled, false, 0.));
    }
    #[test]
    fn a_hook_can_bob_above_water_but_cannot_drift_onto_the_bank() {
        let wet = |at| Ok(at == [-2, 63, 1]);
        assert!(touches_surface([-1.9, 63.8, 1.5], wet));
        assert!(touches_surface([-1.9, 64.1, 1.5], wet));
        assert!(!touches_surface([-0.9, 64.1, 1.5], wet));
        assert!(!touches_surface([-1.9, 65.0, 1.5], wet));
        assert!(!touches_surface([-1.9, 63.8, 1.5], |_| Ok(false)));
        assert!(!touches_surface([-1.9, 64.1, 1.5], |at| if at[1] == 64 {
            Err(())
        } else {
            wet(at)
        }));
    }
    #[test]
    fn using_album_on_board_prioritizes_the_board() {
        let player = u128::MAX;
        request(player, Request::Block([1, 2, 3]));
        request(player, Request::Book);
        let peer = PEERS.lock().unwrap().remove(&player).unwrap();
        assert!(matches!(peer.request, Some(Request::Block([1, 2, 3]))));
    }
}
