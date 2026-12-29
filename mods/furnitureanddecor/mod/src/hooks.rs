//! Two support faces hold a strand. No blocks occupy the space between them.
use crate::interactive::MAX_SPAN;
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
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hook {
    pub pos: Pos,
    pub face: usize,
}
impl Hook {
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
struct Preview {
    x: i32,
    y: i32,
    z: i32,
    face: i32,
    style: i32,
}
static GUIDE: OnceLock<ToClient<Preview>> = OnceLock::new();
static VISIBLE: Mutex<Option<Preview>> = Mutex::new(None);
pub fn reset_preview() {
    *VISIBLE.lock().unwrap() = None;
}

fn guide(host: &mut dyn ServerHost, player: PlayerRef, hook: Hook, item: Option<&str>) {
    let [x, y, z] = hook.pos;
    let style = item
        .and_then(|id| crate::interactive::STRANDS.iter().position(|p| p.0 == id))
        .map_or(-1, |i| i as i32);
    if let Some(sender) = GUIDE.get() {
        let _ = sender.send(
            host,
            player,
            &Preview {
                x,
                y,
                z,
                style,
                face: hook.face as i32,
            },
        );
    }
}

// Until the second click the free end follows the targeted face, or the hand
// when the player looks out into the air. Only the builder sees the guide.
pub fn preview(host: &dyn ClientHost) -> Option<(Hook, [f64; 3], usize)> {
    let p = (*VISIBLE.lock().ok()?)?;
    let style = p.style as usize;
    let name = crate::interactive::STRANDS.get(style)?.0;
    let entity = host.local_player()?.entity();
    let item = LivingRef::new(entity).hand_item(host, Hand::Main)?;
    if item.item().id(host) != format!("furnitureanddecor:{name}") {
        return None;
    }
    let start = Hook {
        pos: [p.x, p.y, p.z],
        face: p.face as usize,
    };
    let eye = entity.eye_position(host)?;
    let hand = || {
        let [yaw, _] = host.local_rotation().unwrap_or_default();
        let angle = (yaw as f64).to_radians();
        [
            eye[0] - angle.sin() * 0.8 - angle.cos() * 0.32,
            eye[1] - 0.45,
            eye[2] + angle.cos() * 0.8 - angle.sin() * 0.32,
        ]
    };
    let end = if let Some(CrosshairTarget::Block { pos, hit, .. }) = host.crosshair_target() {
        let cell = [pos.x, pos.y, pos.z];
        let target = Hook {
            pos: std::array::from_fn(|i| cell[i] + hit.face[i]),
            face: FACES.iter().position(|f| f.1 == hit.face)?,
        };
        if target.pos == start.pos {
            hand()
        } else {
            target.point()
        }
    } else {
        hand()
    };
    Some((start, end, style))
}

static MARKER: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut handler = payloads.registrar("1");
    let down = handler.play_to_client_typed::<Preview>(
        PayloadId("furnitureanddecor:guide".into()),
        |packet, _| {
            *VISIBLE.lock().unwrap() =
                (packet.style >= 0 && (packet.face as usize) < FACES.len()).then_some(packet);
            Ok(())
        },
    );
    let _ = GUIDE.set(down);
    drop(handler);
    drop(payloads);
    let _ = MARKER.set(r.particle_key("minecraft:end_rod"));
    for &(name, _) in crate::interactive::STRANDS {
        let id = format!("furnitureanddecor:{name}");
        let key = r.item_key(&id);
        r.item_part(key, Spool(name));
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
    for (uuid, selection) in expired {
        if let Some(player) = host.player(uuid) {
            guide(host, player, selection.hook, None);
        }
    }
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
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

fn message(host: &mut dyn ServerHost, player: PlayerRef, key: &str) -> InteractionResult {
    if matches!(key, "cancel" | "done") {
        guide(
            host,
            player,
            Hook {
                pos: [0; 3],
                face: 0,
            },
            None,
        );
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

fn valid_length(a: Hook, b: Hook) -> bool {
    (1.0..=f64::from(MAX_SPAN)).contains(&distance(a, b))
}

// Test the settled curve, including its sag, before consuming a strand.
fn clear_path(host: &dyn ServerHost, level: LevelRef, a: Hook, b: Hook) -> bool {
    let base = a.point();
    let delta = std::array::from_fn(|i| (b.point()[i] - base[i]) as f32);
    let rope = crate::rope::Rope::between(distance(a, b).round() as usize, delta);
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

struct Spool(&'static str);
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
                guide(host, player, s.hook, None);
            }
            valid
        });
        if player.is_secondary_use_active(host)? {
            return first.map(|_| message(host, player, "cancel"));
        }
        let end = Hook {
            pos: std::array::from_fn(|i| click.pos[i] + click.hit.face[i]),
            face: FACES.iter().position(|f| f.1 == click.hit.face)?,
        };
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
            guide(host, player, end, Some(self.0));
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
                level.set_block(host, hook.pos, state, flags).ok()?;
                placed.push((hook.pos, old));
                let entity = host.block_entity(level, hook.pos)?;
                let data = Compound::from([
                    ("other_hook".into(), Tag::IntArray(other.pos.to_vec())),
                    ("other_face".into(), Tag::Int(other.face as i32)),
                ]);
                entity.merge_data(host, data).ok()?;
                if peer(&entity.data(host)?) != Some(other.pos) {
                    return None;
                }
                host.block_entity_sync(hook.pos);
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
            guide(host, player, start, None);
            for (pos, old) in placed {
                let _ = level.set_block(host, pos, old, flags);
            }
            return Some(message(host, player, "blocked"));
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
        Some(message(host, player, "done"))
    }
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
        let lost = level
            .block_entity_data_at(pos)
            .and_then(|d| peer(&d))
            .is_none_or(|p| {
                level.is_loaded(p)
                    && (level
                        .block_state(p)
                        .is_none_or(|s| s.block() != e.state.block())
                        || level.block_entity_data_at(p).and_then(|d| peer(&d)) != Some(pos))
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
