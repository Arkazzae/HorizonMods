//! Two support faces hold a strand. No blocks occupy the space between them.
use crate::interactive::{MAX_SPAN, STRANDS};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

pub type Pos = [i32; 3];
/// A strand this long earns an achievement.
const LONG_SPAN: f64 = 32.;
pub const FACES: [(&str, Pos); 6] = [
    ("up", [0, 1, 0]),
    ("down", [0, -1, 0]),
    ("east", [1, 0, 0]),
    ("west", [-1, 0, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hook {
    pub pos: Pos,
    pub face: usize,
}
impl Hook {
    fn on_face(cell: Pos, normal: Pos) -> Option<Self> {
        Some(Self {
            pos: std::array::from_fn(|i| cell[i] + normal[i]),
            face: FACES.iter().position(|f| f.1 == normal)?,
        })
    }

    pub fn ordered(self, other: Self) -> (Self, Self) {
        if self.pos < other.pos {
            (self, other)
        } else {
            (other, self)
        }
    }
    fn link(self) -> Compound {
        Compound::from([
            ("other_hook".into(), Tag::IntArray(self.pos.to_vec())),
            ("other_face".into(), Tag::Int(self.face as i32)),
        ])
    }

    pub fn point(self) -> [f64; 3] {
        std::array::from_fn(|i| self.pos[i] as f64 + 0.5 - 0.42 * FACES[self.face].1[i] as f64)
    }
    fn support(self) -> Pos {
        std::array::from_fn(|i| self.pos[i] - FACES[self.face].1[i])
    }
    fn can_hold(self, host: &dyn ServerHost, player: PlayerRef, level: LevelRef) -> bool {
        let support = self.support();
        let empty = |pos| {
            level
                .block_state(host, pos)
                .and_then(|s| host.block_states().is_air(s))
        };
        level.is_loaded(host, self.pos)
            && level.is_loaded(host, support)
            && player.may_interact(host, self.pos) == Some(true)
            && empty(self.pos) == Some(true)
            && empty(support) == Some(false)
    }
}
struct Selection {
    hook: Hook,
    item: &'static str,
    world: &'static str,
    until: i64,
}
static SELECTIONS: LazyLock<Mutex<HashMap<u128, Selection>>> = LazyLock::new(Default::default);
#[derive(Clone, Copy, Debug, PayloadCodec)]
struct Anchor(i32, i32, i32, u8);

impl From<Hook> for Anchor {
    fn from(hook: Hook) -> Self {
        let [x, y, z] = hook.pos;
        Self(x, y, z, hook.face as u8)
    }
}
impl Anchor {
    fn hook(self) -> Option<Hook> {
        let face = self.3 as usize;
        FACES.get(face)?;
        Some(Hook {
            pos: [self.0, self.1, self.2],
            face,
        })
    }
}

#[derive(Clone, Copy, Debug, PayloadCodec)]
enum Guide {
    Start(Anchor, u8),
    Attached(Anchor, Anchor, u8),
    Clear,
}

#[derive(Clone, Copy)]
struct Preview {
    start: Hook,
    style: usize,
    attached: Option<Hook>,
    ticks: u16,
}

impl Guide {
    fn preview(self) -> Option<Preview> {
        let (start, style, attached, ticks) = match self {
            Self::Start(a, style) => (a.hook()?, style, None, 1200),
            // The final strand can arrive a few frames after the confirmation
            // and after the last item has already left the player's hand.
            Self::Attached(a, b, style) => {
                let (a, b) = a.hook()?.ordered(b.hook()?);
                if !valid_length(a, b) {
                    return None;
                }
                (a, style, Some(b), 20)
            }
            Self::Clear => return None,
        };
        let style = style as usize;
        STRANDS.get(style)?;
        Some(Preview {
            start,
            style,
            attached,
            ticks,
        })
    }
}
static GUIDE: OnceLock<ToClient<Guide>> = OnceLock::new();
static VISIBLE: Mutex<Option<Preview>> = Mutex::new(None);
pub fn reset_preview() {
    *VISIBLE.lock().unwrap() = None;
}

pub fn client_tick() {
    let mut visible = VISIBLE.lock().unwrap();
    if let Some(p) = visible.as_mut() {
        p.ticks -= 1;
        if p.ticks == 0 {
            *visible = None;
        }
    }
}

fn guide(host: &mut dyn ServerHost, player: PlayerRef, packet: Guide) {
    if let Some(sender) = GUIDE.get() {
        let _ = sender.send(host, player, &packet);
    }
}

fn strand(host: &dyn Host, item: &ItemStack) -> Option<usize> {
    let id = item.item().id(host);
    let name = id.strip_prefix("furnitureanddecor:")?;
    STRANDS.iter().position(|s| s.0 == name)
}

// The strand is also a block item. Only predict a single row when sneaking
// without an active selection. Otherwise the server handles both clicks.
pub fn predict(host: &dyn ClientHost, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let click = event.click;
    if event.phase == UsePhase::ItemBeforeBlock
        && let Some(style) = click.stack.and_then(|s| strand(host, s))
        && let Some(player) = host.local_player()
        && (player.is_secondary_use_active(host) == Some(false)
            || VISIBLE
                .lock()
                .unwrap()
                .is_some_and(|p| p.attached.is_none() && p.style == style))
    {
        *event.cancellation_result = InteractionResult::Consume;
        return Flow::Cancel;
    }
    Flow::Continue
}

fn hand_point(eye: [f64; 3], [yaw, pitch]: [f32; 2], hand: Hand, main: MainHand) -> [f64; 3] {
    let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
    let (sp, cp) = f64::from(pitch).to_radians().sin_cos();
    let side = if (hand == Hand::Main) == (main == MainHand::Right) {
        0.32
    } else {
        -0.32
    };
    let forward = 0.8 * cp - 0.38 * sp;
    [
        eye[0] - sy * forward - cy * side,
        eye[1] - 0.8 * sp - 0.38 * cp,
        eye[2] + cy * forward - sy * side,
    ]
}

pub enum FreeEnd {
    Held([f64; 3]),
    Target(Hook),
}

// Only the builder receives the guide. It follows either hand and snaps to
// exactly the face the server would use for the second click.
pub fn preview(host: &dyn ClientHost, view: &WorldRenderView) -> Option<(Hook, FreeEnd, usize)> {
    let p = (*VISIBLE.lock().ok()?)?;
    if let Some(end) = p.attached {
        return Some((p.start, FreeEnd::Target(end), p.style));
    }
    let entity = host.local_player()?.entity();
    let living = LivingRef::new(entity);
    let hand = Hand::BOTH.into_iter().find(|&hand| {
        living.hand_item(host, hand).and_then(|s| strand(host, &s)) == Some(p.style)
    })?;
    if let Some(CrosshairTarget::Block { pos, hit, .. }) = host.crosshair_target()
        && let Some(end) = Hook::on_face([pos.x, pos.y, pos.z], hit.face)
        && end.pos != p.start.pos
        && valid_length(p.start, end)
        && let Some(level) = host.client_session().client_level()
        && level
            .block_state(host, end.pos)
            .and_then(|s| host.block_states().is_air(s))
            == Some(true)
    {
        let (a, b) = p.start.ordered(end);
        return Some((a, FreeEnd::Target(b), p.style));
    }
    let eye = if host.camera_type().is_first_person() {
        view.camera
    } else {
        let mut eye = entity.eye_position(host)?;
        if let (Some(at), Some(old)) = (entity.position(host), entity.previous_position(host)) {
            for i in 0..3 {
                eye[i] += (old[i] - at[i]) * (1. - f64::from(view.partial_tick));
            }
        }
        eye
    };
    let pos = hand_point(
        eye,
        host.local_rotation()?,
        hand,
        entity.main_arm(host).unwrap_or(MainHand::Right),
    );
    Some((p.start, FreeEnd::Held(pos), p.style))
}

static MARKER: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut handler = payloads.registrar("2");
    let down = handler.play_to_client_typed::<Guide>(
        PayloadId("furnitureanddecor:guide".into()),
        |packet, _| {
            *VISIBLE.lock().unwrap() = packet.preview();
            Ok(())
        },
    );
    let _ = GUIDE.set(down);
    drop(handler);
    drop(payloads);
    let _ = MARKER.set(r.particle_key("minecraft:end_rod"));
    for (style, &(name, _)) in STRANDS.iter().enumerate() {
        let id = format!("furnitureanddecor:{name}");
        let key = r.item_key(&id);
        r.item_part(key, Spool(name, style as u8));
        let kind = r.block_entity_type(name).blocks(&[&id]).build();
        r.block_entity_part(&kind, Connection)
            .expect("strand connection");
    }
}
pub fn expire(host: &mut dyn ServerHost, level: LevelRef) {
    let Ok(mut pending) = SELECTIONS.lock() else {
        return;
    };
    if pending.is_empty() {
        return;
    }
    let Some(now) = level.game_time(host) else {
        return;
    };
    if now % 20 != 0 {
        return;
    }
    let expired: Vec<_> = pending
        .extract_if(|_, s| s.world == level.dimension_id() && s.until <= now)
        .collect();
    drop(pending);
    for (uuid, _) in expired {
        if let Some(player) = host.player(uuid) {
            guide(host, player, Guide::Clear);
        }
    }
}
pub fn leave(player: u128) {
    SELECTIONS.lock().unwrap().remove(&player);
}
pub fn close() {
    SELECTIONS.lock().unwrap().clear();
}

pub fn peer(data: &Compound) -> Option<Pos> {
    let Tag::IntArray(v) = data.get(&"other_hook".into())? else {
        return None;
    };
    v.as_slice().try_into().ok()
}

// A long strand can extend past the last section the client has meshed.
pub fn saved_peer(data: &Compound) -> Option<Hook> {
    let Tag::Int(face) = data.get(&"other_face".into())? else {
        return None;
    };
    let face = *face as usize;
    FACES.get(face)?;
    Some(Hook {
        pos: peer(data)?,
        face,
    })
}

struct Connection;
#[mod_api::horizon_part]
impl BlockEntityPart for Connection {
    fn block_entity_on_load(&self, side: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        if let HostSide::Client(_) = side {
            crate::lights::locate(event.pos);
        }
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        if let Some(pos) = event.entity.position(host) {
            crate::lights::locate(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

fn message(host: &mut dyn ServerHost, player: PlayerRef, key: &str) -> InteractionResult {
    if key == "cancel" {
        guide(host, player, Guide::Clear);
    }
    let _ = player.action_bar(
        host,
        Text::translate(&format!("furnitureanddecor.strand.{key}"), vec![]),
    );
    InteractionResult::SuccessServer
}
fn distance(a: Hook, b: Hook) -> f64 {
    // Subtract block coordinates before applying the face offsets. This
    // keeps an exact whole-block span at the limit even far from spawn.
    (0..3)
        .map(|i| {
            let cells = f64::from(b.pos[i]) - f64::from(a.pos[i]);
            let faces = FACES[b.face].1[i] - FACES[a.face].1[i];
            (cells - 0.42 * f64::from(faces)).powi(2)
        })
        .sum::<f64>()
        .sqrt()
}

pub fn valid_length(a: Hook, b: Hook) -> bool {
    (1.0..=f64::from(MAX_SPAN)).contains(&distance(a, b))
}

// Shared by collision checks, the targeted preview and the finished strand.
pub fn settled(a: Hook, b: Hook) -> crate::rope::Rope {
    let (a, b) = a.ordered(b);
    let (start, end) = (a.point(), b.point());
    let delta = std::array::from_fn(|i| (end[i] - start[i]) as f32);
    crate::rope::Rope::between(distance(a, b).round() as usize, delta)
}

// Test the settled curve, including its sag, before consuming a strand.
fn clear_path(host: &dyn ServerHost, level: LevelRef, a: Hook, b: Hook) -> bool {
    let base = a.ordered(b).0.point();
    let rope = settled(a, b);
    rope.at.windows(2).all(|pair| {
        let bounds = std::array::from_fn(|index| {
            let i = index % 3;
            let (a, b) = (pair[0][i], pair[1][i]);
            base[i]
                + if index < 3 {
                    a.min(b) as f64 - 0.03
                } else {
                    a.max(b) as f64 + 0.03
                }
        });
        level
            .collision_boxes(host, bounds)
            .is_some_and(|boxes| boxes.is_empty())
    })
}

struct Spool(&'static str, u8);
#[mod_api::horizon_part]
impl ItemPart for Spool {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.entity().level(host)?;
        if player.may_build(host) != Some(true) || player.is_spectator(host) != Some(false) {
            return Some(InteractionResult::Fail);
        }
        let time = level.game_time(host)?;
        let world = level.dimension_id();
        let first = SELECTIONS.lock().ok()?.remove(&click.player);
        let first = first.filter(|s| {
            let valid = s.item == self.0 && s.world == world && s.until >= time;
            if !valid {
                guide(host, player, Guide::Clear);
            }
            valid
        });
        if player.is_secondary_use_active(host)? {
            return first.map(|_| message(host, player, "cancel"));
        }
        let end = Hook::on_face(click.pos, click.hit.face)?;
        if first.as_ref().is_some_and(|s| s.hook.pos == end.pos) {
            return Some(message(host, player, "cancel"));
        }
        if !end.can_hold(host, player, level) {
            if let Some(first) = first {
                SELECTIONS.lock().ok()?.insert(click.player, first);
            }
            return Some(message(host, player, "blocked"));
        }
        let Some(first) = first else {
            SELECTIONS.lock().ok()?.insert(
                click.player,
                Selection {
                    hook: end,
                    item: self.0,
                    world,
                    until: time + 1200,
                },
            );
            guide(host, player, Guide::Start(end.into(), self.1));
            if let Some(&key) = MARKER.get() {
                level.send_particles(
                    host,
                    &ParticleOptions::simple(key),
                    None,
                    end.point(),
                    [0.05; 3],
                    0.01,
                    8,
                );
            }
            level.play_sound(
                host,
                "minecraft:block.chain.place",
                end.point(),
                SoundSource::Blocks,
                0.65,
                1.3,
            );
            return Some(message(host, player, "start"));
        };
        let start = first.hook;
        if !valid_length(start, end) {
            SELECTIONS.lock().ok()?.insert(click.player, first);
            return Some(message(host, player, "length"));
        }
        if !start.can_hold(host, player, level) {
            return Some(message(host, player, "cancel"));
        }
        if !clear_path(host, level, start, end) {
            SELECTIONS.lock().ok()?.insert(click.player, first);
            return Some(message(host, player, "blocked"));
        }
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
        let mut placed = Vec::new();
        let ok = (|| -> Option<()> {
            for (hook, other) in [(start, end), (end, start)] {
                let state = host.block_state_id(&format!(
                    "furnitureanddecor:{}[alternate=false,facing=south,mount={}]",
                    self.0, FACES[hook.face].0
                ))?;
                let old = level.block_state(host, hook.pos)?;
                if host.block_states().is_air(old) != Some(true) {
                    return None;
                }
                level
                    .set_block(host, hook.pos, state, flags)
                    .ok()?
                    .then_some(())?;
                placed.push((hook.pos, old));
                let entity = host.block_entity(level, hook.pos)?;
                entity.merge_data_quiet(host, other.link()).ok()?;
                if saved_peer(&entity.data(host)?) != Some(other) {
                    return None;
                }
            }
            if !player.has_infinite_materials(host)? {
                LivingRef::new(player.entity())
                    .set_hand_item(host, click.hand, event.stack.clone().shrink(1))
                    .ok()?
                    .then_some(())?;
            }
            Some(())
        })();
        if ok.is_none() {
            guide(host, player, Guide::Clear);
            for (pos, old) in placed {
                let _ = level.set_block(host, pos, old, flags);
            }
            return Some(message(host, player, "blocked"));
        }
        for hook in [start, end] {
            level.send_block_updated(host, hook.pos);
        }
        level.play_sound(
            host,
            "minecraft:block.chain.place",
            end.point(),
            SoundSource::Blocks,
            0.8,
            0.95,
        );
        if distance(start, end).round() >= LONG_SPAN {
            crate::achievements::earn(host, player, "furnitureanddecor:strand");
        }
        guide(
            host,
            player,
            Guide::Attached(start.into(), end.into(), self.1),
        );
        Some(message(host, player, "done"))
    }
}

// Block and block entity data can arrive on different ticks when a chunk
// loads. Only a confirmed replacement or a different partner breaks a link.
fn disconnected(
    pos: Pos,
    other: Option<Pos>,
    lookup: impl FnOnce(Pos) -> Option<(bool, Option<Pos>)>,
) -> bool {
    other
        .and_then(lookup)
        .is_some_and(|(same, back)| !same || back.is_some_and(|p| p != pos))
}

#[mod_api::horizon_part]
impl BlockPart for Connection {
    fn on_place(&self, level: &mut dyn LevelWriteHost, e: &mut OnPlaceEvent) -> Flow {
        if level.state_property(e.state, "mount") != Some("row") {
            level.schedule_block_tick([e.pos.x, e.pos.y, e.pos.z], e.state.block(), 8);
        }
        Flow::Continue
    }
    fn tick_block(&self, level: &mut dyn LevelWriteHost, e: &mut TickBlockEvent) -> Flow {
        let pos = [e.pos.x, e.pos.y, e.pos.z];
        let Some(face) = FACES
            .iter()
            .position(|f| level.state_property(e.state, "mount") == Some(f.0))
        else {
            return Flow::Continue;
        };
        let support = Hook { pos, face }.support();
        let gone = level.is_loaded(support)
            && level
                .block_state(support)
                .and_then(|s| level.block_states().is_air(s))
                == Some(true);
        let other = level.block_entity_data_at(pos).and_then(|d| peer(&d));
        let lost = disconnected(pos, other, |p| {
            if !level.is_loaded(p) {
                return None;
            }
            let state = level.block_state(p)?;
            let same = state.block() == e.state.block()
                && level.state_property(state, "mount") != Some("row");
            Some((same, level.block_entity_data_at(p).and_then(|d| peer(&d))))
        });
        if gone || lost {
            level.remove_block(pos, false);
        } else {
            level.schedule_block_tick(pos, e.state.block(), 10);
        }
        Flow::Continue
    }
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        e: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = e.click;
        if c.hand != Hand::Main || c.stack.is_some() {
            return None;
        }
        let level = host.player(c.player)?.entity().level(host)?;
        let state = host.block_state_string(e.state)?;
        let next = host.block_state_id(&crate::toggle(&state)?)?;
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
        if !state.contains("mount=row") {
            let other = peer(&host.block_entity(level, c.pos)?.data(host)?)?;
            if peer(&host.block_entity(level, other)?.data(host)?)? != c.pos {
                return None;
            }
            let remote = host.block_state_string(level.block_state(host, other)?)?;
            let remote = host.block_state_id(&crate::toggle(&remote)?)?;
            level.set_block(host, other, remote, flags).ok()?;
        }
        level.set_block(host, c.pos, next, flags).ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

#[test]
fn hooks_sit_outside_the_selected_face() {
    let support = [-12, 96, 7];
    for (face, (_, normal)) in FACES.iter().enumerate() {
        let pos = std::array::from_fn(|i| support[i] + normal[i]);
        let hook = Hook { pos, face };
        assert_eq!(hook.support(), support);
        for i in 0..3 {
            let expected = support[i] as f64 + 0.5 + 0.58 * normal[i] as f64;
            assert!((hook.point()[i] - expected).abs() < 1e-6);
        }
    }
}

#[test]
fn a_link_needs_three_coordinates() {
    for v in [vec![], vec![5, 7], vec![1, 2, 3], vec![1, 2, 3, 4]] {
        let expected = (v.len() == 3).then_some([1, 2, 3]);
        let data = Compound::from([("other_hook".into(), Tag::IntArray(v))]);
        assert_eq!(peer(&data), expected);
    }
}

#[test]
fn span_limit_counts_height_and_lateral_distance() {
    let start = Hook {
        pos: [-5, 90, 8],
        face: 0,
    };
    for axis in 0..3 {
        let mut end = start;
        end.pos[axis] += MAX_SPAN as i32;
        assert!(valid_length(start, end));
        end.pos[(axis + 1) % 3] += 1;
        assert!(!valid_length(start, end));
    }
}

#[test]
fn keep_links_while_loading_but_remove_the_other_half_after_a_break() {
    let pos = [15, 69, -1];
    let other = Some([16, 74, 3]);
    assert!(!disconnected(pos, None, |_| unreachable!()));
    assert!(!disconnected(pos, other, |_| None));
    assert!(!disconnected(pos, other, |_| Some((true, None))));
    assert!(!disconnected(pos, other, |_| Some((true, Some(pos)))));
    assert!(disconnected(pos, other, |_| Some((false, None))));
    assert!(disconnected(pos, other, |_| Some((
        true,
        Some([12, 74, 3])
    ))));
}

#[test]
fn preview_and_saved_hooks_span_the_same_curve_in_either_direction() {
    let a = Hook::on_face([18, 78, -1], [-1, 0, 0]).unwrap();
    let b = Hook::on_face([12, 74, 3], [0, 1, 0]).unwrap();
    let first = Guide::Start(a.into(), 0).preview().unwrap();
    assert_eq!((first.start, first.attached), (a, None));
    let placed = Guide::Attached(a.into(), b.into(), 0).preview().unwrap();
    let saved_a = saved_peer(&a.link()).unwrap();
    let saved_b = saved_peer(&b.link()).unwrap();
    assert_eq!(
        (placed.start, placed.attached.unwrap()),
        saved_a.ordered(saved_b)
    );
    assert_eq!(settled(a, b).at, settled(saved_b, saved_a).at);
    assert!(Guide::Clear.preview().is_none());
    assert!(Guide::Start(Anchor(0, 0, 0, 255), 0).preview().is_none());
    assert!(Guide::Attached(a.into(), a.into(), 0).preview().is_none());
}

#[test]
fn the_free_end_tracks_look_pitch_and_the_hand_holding_the_strand() {
    let eye = [0., 1.62, 0.];
    let right = hand_point(eye, [0., 0.], Hand::Main, MainHand::Right);
    let left = hand_point(eye, [0., 0.], Hand::Off, MainHand::Right);
    assert!(right[0] < 0. && right[0] == -left[0]);
    assert_eq!(left, hand_point(eye, [0., 0.], Hand::Main, MainHand::Left));
    for pitch in [-90., 90.] {
        let p = hand_point(eye, [39., pitch], Hand::Off, MainHand::Left);
        assert!(p.into_iter().all(f64::is_finite));
        assert_eq!(p[1] > eye[1], pitch < 0.);
    }
}
