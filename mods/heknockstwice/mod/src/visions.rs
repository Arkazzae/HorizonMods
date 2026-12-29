//! A sighting belongs to a player. It has no entity, hitbox, or server-side sound.
use crate::{MOD_ID, achievements::earn, hunt, nbt};
use mod_api::*;
use std::sync::Mutex;
mod art;
type Point = [f64; 3];

#[derive(Default, Copy, Clone, PartialEq, Debug)]
enum Kind {
    #[default]
    None,
    Smile,
    Shade,
    Peek,
    Reflection,
    Ceiling,
    Passenger,
    Letter,
    Knock,
    Steps,
    Roof,
    Wake,
    Mimic,
    Blink,
    Logout,
}
impl Kind {
    fn duration(self) -> i64 {
        match self {
            Self::None => 0,
            Self::Knock => 38,
            Self::Steps => 145,
            Self::Roof => 76,
            Self::Wake => 52,
            Self::Mimic => 90,
            Self::Blink => 92,
            Self::Logout => 68,
            Self::Letter => 103,
            Self::Shade => 145,
            Self::Passenger => 42,
            Self::Reflection => 70,
            Self::Ceiling => 90,
            _ => 100,
        }
    }
    fn from_id(id: i64) -> Self {
        [
            Self::None,
            Self::Smile,
            Self::Shade,
            Self::Peek,
            Self::Reflection,
            Self::Ceiling,
            Self::Passenger,
            Self::Letter,
            Self::Knock,
            Self::Steps,
            Self::Roof,
            Self::Wake,
            Self::Mimic,
            Self::Blink,
            Self::Logout,
        ]
        .get(id as usize)
        .copied()
        .unwrap_or_default()
    }
}
#[derive(Default, Copy, Clone, PartialEq)]
struct Scene {
    kind: Kind,
    actor: u32,
    name: [char; 16],
    start: i64,
    at: Point,
    normal: [f64; 2],
}
fn profile(name: &str) -> [char; 16] {
    let mut chars = name.chars();
    std::array::from_fn(|_| chars.next().unwrap_or_default())
}
impl Scene {
    fn profile(self) -> String {
        self.name.into_iter().take_while(|c| *c != '\0').collect()
    }
}
static SCENE: AttachmentType<Scene> = AttachmentType {
    namespace: MOD_ID,
    name: "sighting",
    default: Scene::default,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |s| {
            let mut out = Compound::from([
                ("kind".into(), Tag::Long(s.kind as i64)),
                ("actor".into(), Tag::Long(i64::from(s.actor))),
                ("name".into(), Tag::String(s.profile().as_str().into())),
                ("start".into(), Tag::Long(s.start)),
            ]);
            for (name, v) in ["x", "y", "z", "dx", "dz"]
                .into_iter()
                .zip(s.at.into_iter().chain(s.normal))
            {
                out.insert(name.into(), Tag::Long(v.to_bits() as i64));
            }
            Ok(out)
        },
        decode: |data| {
            let at = |key| nbt::long(data, key).map(|v| f64::from_bits(v as u64));
            Ok(Scene {
                name: profile(&nbt::text(data, "name").unwrap_or_default()),
                actor: nbt::long(data, "actor").unwrap_or(0) as u32,
                kind: Kind::from_id(nbt::long(data, "kind")?),
                start: nbt::long(data, "start")?,
                at: [at("x")?, at("y")?, at("z")?],
                normal: [at("dx")?, at("dz")?],
            })
        },
    }),
};
pub fn wake(host: &mut dyn ServerHost, l: LevelRef, p: PlayerRef, [x, y, z]: [i32; 3]) {
    let pos = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
    for n in [[0., 1.], [0., -1.], [1., 0.], [-1., 0.]] {
        let at = offset(pos, n, 1.8, 0., 1.1);
        let free = l.has_collisions(host, offset_box(at));
        if free == Some(false)
            && l.line_of_sight(host, offset(pos, n, 0., 0., 0.9), at) == Some(true)
        {
            let start = l.game_time(host).unwrap_or_default() + 4;
            let _ = SCENE.set(
                host,
                Holder::Player(p.uuid()),
                Scene {
                    kind: Kind::Wake,
                    actor: 0,
                    name: Default::default(),
                    at,
                    normal: n,
                    start,
                },
            );
            break;
        }
    }
}
fn offset_box([x, y, z]: Point) -> [f64; 6] {
    [x - 0.42, y - 1., z - 0.42, x + 0.42, y + 0.95, z + 0.42]
}
// Public cue for Voxtrail. Only a timestamp and a world position cross
// the mod boundary. Audio stays entirely in the listener's mixer.
static ECHO: AttachmentType<Compound> = AttachmentType {
    namespace: MOD_ID,
    name: "echo_v1",
    default: Compound::new,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |v| Ok(v.clone()),
        decode: |v| Ok(v.clone()),
    }),
};
pub(crate) fn echo(host: &mut dyn ServerHost, p: PlayerRef, start: i64, at: Point) {
    let mut cue = Compound::from([("start".into(), Tag::Long(start))]);
    for (key, n) in ["x", "y", "z"].into_iter().zip(at) {
        cue.insert(key.into(), Tag::Long(n.to_bits() as i64));
    }
    let _ = ECHO.set(host, Holder::Player(p.uuid()), cue);
}
pub fn clear(host: &mut dyn ServerHost, p: PlayerRef) {
    let _ = SCENE.set(host, Holder::Player(p.uuid()), Scene::default());
    let _ = ECHO.set(host, Holder::Player(p.uuid()), Compound::new());
}
fn offset([x, y, z]: Point, [dx, dz]: [f64; 2], forward: f64, right: f64, up: f64) -> Point {
    [
        x + dx * forward - dz * right,
        y + up,
        z + dz * forward + dx * right,
    ]
}
fn ray(host: &dyn Host, l: LevelRef, a: Point, b: Point) -> Option<ClipHit> {
    l.clip(host, a, b, ClipBlock::Collider, ClipFluid::None)
        .filter(|h| !h.miss && !h.inside)
}
fn site(
    host: &dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    kind: Kind,
    side: f64,
    manual: bool,
) -> Option<(Point, [f64; 2])> {
    let player = p.entity();
    let eye = player.eye_position(host)?;
    let v = player.view_vector(host)?;
    let yaw = v[0].atan2(v[2]);
    let front = [yaw.sin(), yaw.cos()];
    let back = front.map(|v| -v);
    match kind {
        Kind::Mimic => Some((offset(eye, front, -3.6, side * 2., -0.5), front)),
        Kind::Wake => [1.7, 1.35, 1.].into_iter().find_map(|d| {
            let at = offset(eye, front, d, 0., 0.07);
            (l.has_collisions(host, offset_box(at)) == Some(false)
                && l.line_of_sight(host, eye, at) == Some(true))
            .then_some((at, back))
        }),
        Kind::Steps => Some((offset(eye, front, -3., side, -1.45), front)),
        Kind::Ceiling | Kind::Roof => {
            for d in [2., 1., 0., 3.] {
                let base = offset(eye, front, d, 0., 0.);
                if l.line_of_sight(host, eye, base) != Some(true) {
                    continue;
                }
                let Some(hit) = ray(host, l, base, offset(base, front, 0., 0., 7.)) else {
                    continue;
                };
                let mut pos = hit.location;
                if kind == Kind::Roof {
                    pos[1] = f64::from(hit.block[1]) + 1.;
                    if l.can_see_sky(host, [hit.block[0], hit.block[1] + 1, hit.block[2]])
                        != Some(true)
                    {
                        continue;
                    }
                } else {
                    pos[1] -= 0.045;
                }
                return Some((pos, front));
            }
            None
        }
        Kind::Letter | Kind::Knock | Kind::Reflection | Kind::Peek => {
            for i in 0..32 {
                let a = yaw
                    + side
                        * (if i % 2 == 0 { 1. } else { -1. })
                        * f64::from((i + 1) / 2)
                        * std::f64::consts::PI
                        / 16.;
                let dir = [a.sin(), a.cos()];
                let Some(hit) = ray(host, l, eye, offset(eye, dir, 9., 0., 0.)) else {
                    continue;
                };
                let [x, y, z] = hit.block;
                let state = host.block_state_string(l.block_state(host, hit.block)?)?;
                let id = state.split('[').next()?;
                let normal = match hit.face {
                    BlockFace::East => [1., 0.],
                    BlockFace::West => [-1., 0.],
                    BlockFace::North => [0., -1.],
                    BlockFace::South => [0., 1.],
                    _ => continue,
                };
                let center = [x as f64 + 0.5, y as f64, z as f64 + 0.5];
                if matches!(kind, Kind::Letter | Kind::Knock)
                    && id.ends_with("_door")
                    && state.contains("open=false")
                {
                    let floor = y as f64 - if state.contains("half=upper") { 1. } else { 0. };
                    let mut pos = hit.location;
                    // The thin door sits on one edge of the block. Project to
                    // the contacted plane, not the centre of its voxel.
                    if normal[0] != 0. {
                        pos[2] = center[2];
                    } else {
                        pos[0] = center[0];
                    }
                    pos[1] = floor + 0.017;
                    if kind == Kind::Letter {
                        let inside = offset(pos, normal, 0.65, 0., 0.);
                        let Some(f) = ray(
                            host,
                            l,
                            offset(inside, normal, 0., 0., 0.25),
                            offset(inside, normal, 0., 0., -0.18),
                        ) else {
                            continue;
                        };
                        if (f.location[1] - floor).abs() > 0.05 {
                            continue;
                        }
                    }
                    return Some((pos, normal));
                }
                if kind == Kind::Reflection && (id.ends_with("glass") || id.ends_with("glass_pane"))
                {
                    return Some((offset(hit.location, normal, 0.04, 0., 0.), normal));
                }
                if kind == Kind::Peek
                    && (id.ends_with("_log")
                        || id.ends_with("_stem")
                        || id.ends_with("_planks")
                        || id.ends_with("_wood"))
                {
                    for sign in [side, -side] {
                        let pos = offset(center, normal, -0.36, 0.68 * sign, 0.56);
                        if l.line_of_sight(host, eye, pos) == Some(true) {
                            return Some((pos, normal));
                        }
                    }
                }
            }
            None
        }
        Kind::Passenger => {
            for other in host.players().server_players() {
                if other == p
                    || other.entity().level(host) != Some(l)
                    || other.is_spectator(host) != Some(false)
                {
                    continue;
                }
                let Some(at) = other.entity().eye_position(host) else {
                    continue;
                };
                let diff = [at[0] - eye[0], at[2] - eye[2]];
                let d = diff[0].hypot(diff[1]);
                if !(2.5..=22.).contains(&d) {
                    continue;
                }
                let dir = diff.map(|v| v / d);
                let shoulder = offset(at, dir, 0.65, side * 0.52, 0.24);
                if l.line_of_sight(host, eye, shoulder) == Some(true) {
                    return Some((shoulder, dir));
                }
            }
            None
        }
        Kind::Smile | Kind::Shade | Kind::Blink => {
            let smile = kind == Kind::Smile;
            let turn = if smile {
                0.56
            } else if kind == Kind::Blink {
                0.
            } else {
                0.3
            };
            for a in [
                yaw + side * turn,
                yaw - side * turn,
                yaw + side * 0.42,
                yaw - side * 0.42,
            ] {
                let dir = [a.sin(), a.cos()];
                for d in if smile {
                    [5., 3.5, 2.2]
                } else {
                    if kind == Kind::Blink {
                        [12., 9., 6.]
                    } else {
                        [31., 23., 13.]
                    }
                } {
                    let mut pos = offset(eye, dir, d, 0., 0.);
                    if !smile {
                        let Some(hit) = ray(
                            host,
                            l,
                            offset(pos, dir, 0., 0., 3.),
                            offset(pos, dir, 0., 0., -6.),
                        ) else {
                            continue;
                        };
                        pos[1] = hit.location[1] + 1.6;
                    }
                    if !manual
                        && smile
                        && l.brightness(host, LightLayer::Block, pos.map(|v| v.floor() as i32))? > 7
                    {
                        continue;
                    }
                    if l.line_of_sight(host, eye, pos) == Some(true) {
                        return Some((pos, back));
                    }
                }
            }
            None
        }
        Kind::None | Kind::Logout => None,
    }
}
pub fn start(
    host: &mut dyn ServerHost,
    l: LevelRef,
    p: PlayerRef,
    action: &str,
    now: i64,
    side: f64,
    manual: bool,
) -> bool {
    let kind = match action {
        "paralysis" => Kind::Wake,
        "mimic" => Kind::Mimic,
        "blink" => Kind::Blink,
        "logout" => Kind::Logout,
        "steps" => Kind::Steps,
        "knock" => Kind::Knock,
        "roof" => Kind::Roof,
        "letter" => Kind::Letter,
        "shade" => Kind::Shade,
        "smile" => Kind::Smile,
        "ceiling" => Kind::Ceiling,
        "reflection" => Kind::Reflection,
        "peek" => Kind::Peek,
        "passenger" => Kind::Passenger,
        _ => return false,
    };
    let (at, normal, actor, name) = if kind == Kind::Logout {
        let Some(eye) = p.entity().eye_position(host) else {
            return false;
        };
        let Some(view) = p.entity().view_vector(host) else {
            return false;
        };
        let Some((id, at, name)) = host
            .players()
            .server_players()
            .into_iter()
            .find_map(|other| {
                let e = other.entity();
                if p == other
                    || e.level(host) != Some(l)
                    || other.is_spectator(host) != Some(false)
                    || e.is_invisible(host) != Some(false)
                    || e.is_alive(host) != Some(true)
                {
                    return None;
                }
                let at = e.eye_position(host)?;
                let d = (at[0] - eye[0]).hypot(at[2] - eye[2]);
                let dot = (at[0] - eye[0]) * view[0] + (at[2] - eye[2]) * view[2];
                ((3.0..=18.).contains(&d)
                    && dot > 0.65 * d
                    && l.line_of_sight(host, eye, at) == Some(true))
                .then_some((e.id(), at, profile(&other.name(host)?)))
            })
        else {
            return false;
        };
        (at, [0., 1.], id, name)
    } else {
        let Some((at, normal)) = site(host, l, p, kind, side, manual) else {
            return false;
        };
        (
            at,
            normal,
            0,
            if kind == Kind::Letter {
                profile(&p.name(host).unwrap_or_default())
            } else {
                Default::default()
            },
        )
    };
    if manual {
        hunt::stop(host, p);
    }
    if matches!(kind, Kind::Mimic | Kind::Logout) {
        echo(host, p, now, at);
    }
    let scene = Scene {
        kind,
        actor,
        name,
        start: now,
        at,
        normal,
    };
    if SCENE.set(host, Holder::Player(p.uuid()), scene).is_err() {
        return false;
    }
    if matches!(kind, Kind::Knock | Kind::Letter) {
        hunt::knocked(host, l, p);
    }
    if kind == Kind::Letter {
        earn(host, p, "heknockstwice:letter");
    }
    true
}

#[derive(Default)]
struct Playback {
    scene: Scene,
    hidden: bool,
    named: bool,
    next_step: i64,
    extra_steps: u8,
    last_tick: Option<i64>,
    closer: Option<Point>,
    turned: bool,
    moves: u8,
}
static PLAY: Mutex<Option<Playback>> = Mutex::new(None);
pub fn reset() {
    *PLAY.lock().unwrap() = None;
}

fn sound(host: &dyn ClientHost, name: &str, at: Point, pitch: f32) {
    let mut s = SoundPlay::at(name, SoundSource::Hostile, at);
    s.volume = 0.72;
    s.pitch = pitch;
    host.play_local_sound(&s, 0);
}
fn current(host: &mut dyn ClientHost) -> Option<(Scene, EntityRef, i64)> {
    let p = host.local_player()?;
    let e = p.entity();
    if p.is_spectator(host) != Some(false) || e.is_alive(host) != Some(true) {
        return None;
    }
    let level = host.client_session().client_level()?;
    if level.dimension().id(host).as_deref() != Some("minecraft:overworld") {
        return None;
    }
    let scene = SCENE.get_existing(host, Holder::Player(p.uuid())).ok()??;
    let age = level.game_time(host)? - scene.start;
    (0..scene.kind.duration())
        .contains(&age)
        .then_some((scene, e, age))
}
pub fn hidden(id: u32) -> bool {
    PLAY.lock().unwrap().as_ref().is_some_and(|b| {
        b.scene.kind == Kind::Logout && b.named && !b.hidden && b.scene.actor == id
    })
}
pub fn hold(host: &dyn ClientHost, e: &mut MovementInputEvent) {
    if host.setting_choice("dread").unwrap_or(0) != 0 {
        return;
    }
    let mut lock = PLAY.lock().unwrap();
    let Some(b) = lock
        .as_mut()
        .filter(|b| b.scene.kind == Kind::Wake && !b.hidden && b.last_tick.unwrap_or(0) < 32)
    else {
        return;
    };
    if e.jump {
        b.hidden = true;
        return;
    }
    e.forward = 0.;
    e.strafe = 0.;
    e.forward_key = false;
    e.backward_key = false;
    e.left_key = false;
    e.right_key = false;
    e.sprint = false;
}
pub fn eyelids() -> f32 {
    let lock = PLAY.lock().unwrap();
    let Some(b) = lock.as_ref().filter(|b| !b.hidden) else {
        return 0.;
    };
    let t = b.last_tick.unwrap_or(0) as f32;
    match b.scene.kind {
        Kind::Blink => ((6. - (t - 38.).abs()) / 3.).clamp(0., 1.),
        Kind::Wake => 0.62 * (1. - t / 52.).max(0.),
        Kind::Logout => ((5. - (t - 9.).abs()) / 3.).clamp(0., 1.),
        _ => 0.,
    }
}
const LINE: &str = "heknockstwice_departure";
pub fn tick(host: &mut dyn ClientHost) {
    let Some((scene, e, t)) = current(host) else {
        let old = PLAY.lock().unwrap().take();
        if old.is_some_and(|b| b.named) {
            host.chat_remove_tagged(LINE);
        }
        return;
    };
    let mut lock = PLAY.lock().unwrap();
    let b = lock.get_or_insert_with(Default::default);
    if b.scene != scene {
        if b.named {
            host.chat_remove_tagged(LINE);
        }
        *b = Playback {
            scene,
            extra_steps: 2,
            ..Default::default()
        };
    }
    if b.last_tick == Some(t) || b.hidden {
        return;
    }
    b.last_tick = Some(t);
    let at = b.closer.unwrap_or(scene.at);
    let n = scene.normal;
    let Some(eye) = e.eye_position(host) else {
        return;
    };
    let v = e.view_vector(host).unwrap_or_default();
    let d = (at[0] - eye[0])
        .hypot(at[1] - eye[1])
        .hypot(at[2] - eye[2])
        .max(0.001);
    let dot = (0..3).map(|i| (at[i] - eye[i]) * v[i]).sum::<f64>() / d;
    match scene.kind {
        Kind::Logout => {
            if t >= 9 && !b.named {
                let name = scene.profile();
                if !name.is_empty() {
                    let _ = host.chat_line_tagged(
                        LINE,
                        Text::translate("multiplayer.player.left", vec![Text::literal(name)]),
                    );
                    b.named = true;
                }
            }
            if t == 19 {
                sound(host, "minecraft:block.wood.step", at, 0.55);
            }
        }
        Kind::Wake if !b.turned => {
            b.turned = true;
            let yaw = v[0].atan2(v[2]);
            let front = [yaw.sin(), yaw.cos()];
            if let Some(l) = host.client_session().client_level() {
                b.closer = [1.7, 1.35, 1.].into_iter().find_map(|d| {
                    let at = offset(eye, front, d, 0., 0.07);
                    (l.has_collisions(host, offset_box(at)) == Some(false)
                        && ray(host, l, eye, at).is_none())
                    .then_some(at)
                });
            }
        }
        Kind::Blink if t >= 38 && !b.turned => {
            b.turned = true;
            let near = std::array::from_fn(|i| eye[i] + (at[i] - eye[i]) * 0.47);
            if let Some(l) = host.client_session().client_level()
                && let Some(floor) = ray(
                    host,
                    l,
                    offset(near, n, 0., 0., 1.),
                    offset(near, n, 0., 0., -3.),
                )
                && floor.face == BlockFace::Up
            {
                let next = offset(floor.location, n, 0., 0., 1.61);
                if l.clip(host, eye, next, ClipBlock::Collider, ClipFluid::None)
                    .is_some_and(|h| h.miss)
                    && l.has_collisions(host, offset_box(next)) == Some(false)
                {
                    b.closer = Some(next);
                    sound(host, "minecraft:block.snow.step", next, 0.54);
                    return;
                }
            }
            b.hidden = true;
        }
        Kind::Mimic => {
            let sample = match t {
                5 => Some(("minecraft:block.chest.open", 0.9)),
                19 | 26 | 33 => Some(("minecraft:entity.generic.eat", 0.84)),
                45 => Some(("minecraft:block.chest.close", 0.8)),
                60 | 71 => Some(("minecraft:block.wood.place", 0.72)),
                _ => None,
            };
            if let Some((name, pitch)) = sample {
                sound(host, name, at, pitch);
            }
        }
        Kind::Steps => {
            let [x, _, z] = e.velocity(host).unwrap_or_default();
            if t >= b.next_step {
                let moving = x.hypot(z) > 0.03 && e.on_ground(host) == Some(true);
                if moving {
                    b.extra_steps = 2;
                } else if b.extra_steps > 0 {
                    b.extra_steps -= 1;
                } else {
                    return;
                }
                let pos = offset(eye, n, -3., 0.4, -1.5);
                sound(host, "minecraft:block.gravel.step", pos, 0.68);
                b.next_step = t + if moving { 7 } else { 10 };
            }
        }
        Kind::Knock if matches!(t, 7 | 18) => sound(
            host,
            "minecraft:block.wood.hit",
            offset(at, n, 0., 0., 1.4),
            0.56,
        ),
        Kind::Roof if matches!(t, 5 | 15 | 24 | 49 | 55) => sound(
            host,
            "minecraft:block.wood.step",
            offset(at, n, 0., t as f64 / 12. - 2., 0.),
            0.62,
        ),
        Kind::Letter => {
            if let Some(level) = host.client_session().client_level() {
                let from = offset(at, n, 0.12, 0., 0.36);
                let to = offset(at, n, -0.28, 0., 0.36);
                if ray(host, level, from, to).is_none() {
                    b.hidden = true;
                    return;
                }
            }
            if matches!(t, 8 | 18 | 82) {
                sound(
                    host,
                    "minecraft:item.book.page_turn",
                    at,
                    if t == 82 { 1.2 } else { 0.56 },
                );
            }
        }
        Kind::Shade => {
            if d < 9. {
                b.hidden = true;
            } else if dot < 0. && !b.turned && t > 14 {
                b.turned = true;
                if b.moves >= 2 {
                    b.hidden = true;
                    return;
                }
                let Some(l) = host.client_session().client_level() else {
                    return;
                };
                let nearer = std::array::from_fn(|i| eye[i] + (at[i] - eye[i]) * 0.69);
                let Some(floor) = ray(
                    host,
                    l,
                    offset(nearer, n, 0., 0., 1.2),
                    offset(nearer, n, 0., 0., -4.),
                ) else {
                    b.hidden = true;
                    return;
                };
                let next = offset(floor.location, n, 0., 0., 1.61);
                if l.clip(host, eye, next, ClipBlock::Collider, ClipFluid::None)
                    .is_some_and(|h| h.miss)
                    && l.has_collisions(host, offset_box(next)) == Some(false)
                {
                    b.closer = Some(next);
                    b.moves += 1;
                } else {
                    b.hidden = true;
                }
            } else if dot > 0.6 {
                b.turned = false;
            }
        }
        Kind::Smile | Kind::Peek | Kind::Ceiling | Kind::Passenger | Kind::Reflection => {
            let caught = match scene.kind {
                Kind::Smile => dot > 0.962,
                _ => dot > 0.991 && t > 21,
            };
            if caught {
                b.hidden = true;
            }
        }
        _ => {}
    }
}
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let scene = match PLAY.lock().unwrap().as_ref() {
        Some(b) if !b.hidden => Scene {
            at: b.closer.unwrap_or(b.scene.at),
            ..b.scene
        },
        _ => return,
    };
    let Some(camera) = host.camera() else { return };
    if camera.dimension != "minecraft:overworld" {
        return;
    }
    let age = (event.view.game_time - scene.start) as f64 + f64::from(event.view.partial_tick);
    if !(0.0..scene.kind.duration() as f64).contains(&age) {
        return;
    }
    if scene.kind == Kind::Logout && (age < 9. || !hidden(scene.actor)) {
        return;
    }
    let mut quads = art::draw(scene, camera.position, age);
    if scene.kind == Kind::Letter {
        art::sign(&mut quads, scene, age, &scene.profile());
    }
    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synced_sightings_keep_the_right_profile_and_actor() {
        let codec = SCENE.codec.as_ref().unwrap();
        for kind in [
            Kind::Letter,
            Kind::Logout,
            Kind::Blink,
            Kind::Mimic,
            Kind::Wake,
        ] {
            let s = Scene {
                kind,
                actor: 27,
                name: profile("Player_123"),
                start: 345,
                at: [-1.25, 150., 7.],
                normal: [0., 1.],
            };
            let mut data = (codec.encode)(&s).unwrap();
            let copy = (codec.decode)(&data).unwrap();
            assert!(s == copy);
            assert_eq!(copy.profile(), "Player_123");
            data.retain(|key, _| !matches!(key.to_string().as_deref(), Ok("name" | "actor")));
            let old = (codec.decode)(&data).unwrap();
            assert_eq!(old.actor, 0);
            assert!(old.profile().is_empty());
        }
    }
}
