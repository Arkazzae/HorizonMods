//! Draws the shapes from `crate::models` and plays their clips. The server only says what a mob does and wears; without a
//! word from it a mob stands, walks, runs and swims by itself.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock, PoisonError},
};

use crate::MOD_ID;
use crate::models::{Glow, MODELS, Model, Quad, blend};
use mod_api::{
    AnimationChannel, AnimationTarget, AttachmentCodec, AttachmentError, AttachmentHolder,
    AttachmentQueries, AttachmentType, BlockEntityDrawContext, ClientHost, Compound, EntityRef,
    EntityRenderState, EntityRenderer, Flow, Holder, Identifier, LightLayer, LivingRenderState, ModelPart,
    ModelPolygon, ModelVertex, PartPose, RegisterEntityRenderersEvent, RenderNonLivingPreEvent, ServerHost, Tag,
};

use super::nbt;

const TICKS_PER_SECOND: f32 = 20.0;
/// Blocks a second at which the game's walking speed (0 to 1) is 1.
const FULL_SPEED: f32 = 5.0;
/// Walking speed (0 to 1) from which a mob walks and from which it runs.
const WALKS: f32 = 0.08;
const RUNS: f32 = 0.85;
/// How much slower and faster than in the prototype the legs may go.
const PACES: (f32, f32) = (0.5, 2.5);
/// A baby's head is bigger than the rest of it.
const BABY_HEAD: f32 = 1.35;
/// Tint of a mob that has just been hurt.
const HURT: u32 = 0xff7a7a;
/// Ticks after which a mob nobody has drawn is forgotten.
const FORGET: f64 = 200.0;
/// Mobs much longer than they are wide, and where their middle is. The game draws a mob only while its own narrow box is in view, so an empty
/// `minecraft:item_display` with a box as big as the whole animal goes with it and draws it ([`draw_body`]).
const LONG: [(&str, f32); 2] = [("whale", 1.3), ("leviathan", 1.8)];
fn long(model: &Model) -> Option<f32> {
    LONG.iter().find(|(id, _)| *id == model.id).map(|(_, middle)| *middle)
}
/// Which of them an entity of this kind is.
fn long_kind(kind: &str) -> Option<&'static str> {
    let own = kind.strip_prefix(MOD_ID)?.strip_prefix(':')?;
    LONG.iter().find(|(id, _)| *id == own).map(|(id, _)| *id)
}

/// What a mob does and wears, for everybody who sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// A clip of its model. Empty: the mob picks one itself.
    pub clip: String,
    /// Game time at which the clip started.
    pub since: i64,
    /// The mob stays at this second of the clip.
    pub still: Option<f32>,
    /// Empty: the first look of the model.
    pub skin: String,
    pub rooted: bool,
    /// The entity it hunts. A mob with [`Limbs`] reaches for its eyes.
    pub prey: Option<u32>,
    /// Options of the model that are on. `None`: as the model comes.
    pub wears: Option<Vec<String>>,
    /// The mob that is drawn in place of this entity. See [`LONG`].
    pub draws: Option<u32>,
}

static LOOK: AttachmentType<Look> = AttachmentType {
    namespace: MOD_ID,
    name: "look",
    default: Look::default,
    codec: Some(AttachmentCodec {
        encode: |look| Ok(look.encode()),
        decode: |data| Ok(Look::decode(data)),
    }),
    copy_on_death: false,
    sync: true,
};

impl Look {
    fn encode(&self) -> Compound {
        let mut data = Compound::from([
            ("clip".into(), Tag::String(self.clip.as_str().into())),
            ("since".into(), Tag::Long(self.since)),
            ("rooted".into(), Tag::Byte(self.rooted as i8)),
            ("skin".into(), Tag::String(self.skin.as_str().into())),
        ]);
        if let Some(prey) = self.prey {
            data.insert("prey".into(), Tag::Int(prey as i32));
        }
        if let Some(mob) = self.draws {
            data.insert("draws".into(), Tag::Int(mob as i32));
        }
        if let Some(second) = self.still {
            data.insert("still".into(), Tag::Float(second.to_bits()));
        }
        if let Some(wears) = &self.wears {
            data.insert(
                "wears".into(),
                Tag::List(
                    wears
                        .iter()
                        .map(|w| Tag::String(w.as_str().into()))
                        .collect(),
                ),
            );
        }
        data
    }

    /// Every field may be missing: a look written by hand in a command says only what matters.
    fn decode(data: &Compound) -> Self {
        let text = |tag: Option<&Tag>| match tag {
            Some(Tag::String(text)) => text.to_string().unwrap_or_default(),
            _ => String::new(),
        };
        Self {
            clip: text(data.get(&"clip".into())),
            since: nbt::long(data, "since").unwrap_or(0),
            still: nbt::float(data, "still").ok(),
            prey: match data.get(&"prey".into()) {
                Some(Tag::Int(id)) => u32::try_from(*id).ok(),
                _ => None,
            },
            rooted: matches!(data.get(&"rooted".into()), Some(Tag::Byte(1))),
            skin: text(data.get(&"skin".into())),
            wears: match data.get(&"wears".into()) {
                Some(Tag::List(wears)) => Some(wears.iter().map(|w| text(Some(w))).collect()),
                _ => None,
            },
            draws: match data.get(&"draws".into()) {
                Some(Tag::Int(mob)) => Some(*mob as u32),
                _ => None,
            },
        }
    }
}

/// Changes what a mob does or wears. Nothing is sent when nothing changes.
pub fn look(
    host: &mut dyn ServerHost,
    mob: EntityRef,
    change: impl FnOnce(&mut Look),
) -> Result<(), AttachmentError> {
    let holder = Holder::Entity(mob.id());
    let old = LOOK.get_existing(host, holder)?.unwrap_or_default();
    let mut new = old.clone();
    change(&mut new);
    if new == old {
        Ok(())
    } else {
        LOOK.set(host, holder, new)
    }
}

/// Bones that a mod lays by itself on top of the clips, because they reach for somebody.
/// A mob that has them turns its limbs and not its body.
pub trait Limbs: Send {
    fn place(&mut self, frame: &Frame<'_>, poses: &mut [Pose]);
}

/// What [`Limbs`] know about the picture that is being drawn.
#[allow(dead_code)]
pub struct Frame<'a> {
    /// The mob, where it is in the world, and how far its model is turned.
    pub id: u32,
    pub place: Option<[f64; 3]>,
    pub yaw: f32,
    pub clip: &'a str,
    /// Ticks since the clip began, on a clock of the mob's own, and since the last frame.
    pub age: f32,
    pub now: f32,
    pub dt: f32,
    pub rooted: bool,
    /// The eyes of its prey in the space of the model.
    pub prey: Option<[f32; 3]>,
    /// The camera looks out of those eyes.
    pub own: bool,
}

type MakeLimbs = fn(&'static Model) -> Option<Box<dyn Limbs>>;
static LIMBS: OnceLock<MakeLimbs> = OnceLock::new();

/// Says which models have limbs. Belongs to `client_setup`.
#[allow(dead_code)]
pub fn limbs(make: MakeLimbs) {
    let _ = LIMBS.set(make);
}

/// Everything the client keeps between frames.
#[derive(Default)]
struct Stage {
    /// Channels of every clip, by model and then in the order of its clips.
    clips: HashMap<&'static str, Vec<Moves>>,
    looks: HashMap<u32, Look>,
    acts: HashMap<u32, Act>,
    /// The eyes of everybody who is hunted, a tick ago and now.
    eyes: HashMap<u32, [[f64; 3]; 2]>,
    /// The player whose eyes the camera is in.
    own: Option<u32>,
    /// Long mobs by the displays that draw them.
    bodies: HashMap<u32, Body>,
    /// Where the long mobs have been, by the same displays.
    trails: HashMap<u32, Trail>,
    /// What the game last said about the long mobs, and when.
    living: HashMap<u32, (f64, LivingRenderState)>,
}

#[derive(Clone, Copy)]
struct Body {
    mob: u32,
    model: &'static str,
    /// Where the mob was a tick ago and where it is.
    at: [[f64; 3]; 2],
    yaw: f32,
    light: u32,
}

/// What a clip does with the bones: index of the bone and its channels.
type Moves = Vec<(usize, Vec<AnimationChannel>)>;

/// Keep the actual pose at interruption, even halfway through another transition.
struct Act {
    now: Part,
    before: Vec<Pose>,
    yaw: f32,
    pitch: f32,
    bank: f32,
    /// When the clip changed and when the mob was last drawn, in ticks.
    changed: f64,
    drawn: f64,
    /// Seconds of the walking clip behind it.
    walked: f32,
    /// The model it is drawn as. A mob of many forms changes it.
    model: &'static str,
    limbs: Option<Box<dyn Limbs>>,
    /// When it was drawn for the first time.
    born: f64,
}

#[derive(Clone, Copy, PartialEq)]
struct Part {
    clip: usize,
    time: Time,
}

/// What moves a clip.
#[derive(Clone, Copy, PartialEq)]
enum Time {
    /// The clock, from this tick on.
    Since(i64),
    /// It stays at this second.
    At(f32),
    /// The steps the mob makes.
    Steps,
}

static STAGE: LazyLock<Mutex<Stage>> = LazyLock::new(Mutex::default);

fn stage() -> MutexGuard<'static, Stage> {
    STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Fetches the clips again. Belongs to `client_setup` and `client_resources_reloaded`.
pub fn load_clips(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let mut missing = Vec::new();
    let mut moves = |model: &Model, clip: &str| -> Moves {
        let id = format!("{MOD_ID}:{}/{clip}", model.id);
        let Some(clip) = Identifier::parse(&id)
            .ok()
            .and_then(|id| assets.animation(&id))
        else {
            missing.push(id);
            return Vec::new();
        };
        clip.bones
            .iter()
            .filter_map(|(bone, channels)| Some((model.bone(bone)?, channels.clone())))
            .collect()
    };
    let clips = crate::models::all()
        .map(|m| (m.id, m.clips.iter().map(|c| moves(m, c.name)).collect()))
        .collect();
    if let Some(first) = missing.first() {
        eprintln!(
            "{MOD_ID}: {} clips of mobs are missing, the first is {first}",
            missing.len()
        );
    }
    stage().clips = clips;
}

/// Copies what the server said about the mobs around. Belongs to `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    let mut stage = stage();
    stage.looks.clear();
    if let Ok(looks) = host.query(&LOOK) {
        for row in looks.iter().flatten() {
            if let AttachmentHolder::Entity(mob) = row.holder {
                stage.looks.insert(mob.id(), row.value.clone());
            }
        }
    }
    let hunted: Vec<_> = stage.looks.values().filter_map(|look| look.prey).collect();
    let eyes = hunted
        .into_iter()
        .filter_map(|id| {
            let now = host.entity(id)?.eye_position(host)?;
            Some((id, [stage.eyes.get(&id).map_or(now, |eye| eye[1]), now]))
        })
        .collect();
    stage.eyes = eyes;
    stage.own = host
        .local_player()
        .filter(|_| host.camera_type().is_first_person())
        .map(|player| player.entity().id());
    let old = &stage.bodies;
    let bodies = stage.looks.iter().filter_map(|(id, look)| Some((*id, body(host, look.draws?, old.get(id))?)));
    stage.bodies = bodies.collect();
    let Stage { bodies, trails, .. } = &mut *stage;
    trails.retain(|id, _| bodies.contains_key(id));
    for (id, body) in bodies {
        trails.entry(*id).or_default().follow(body.at[0], body.yaw);
    }
    let newest = stage.acts.values().map(|act| act.drawn).fold(0.0, f64::max);
    stage
        .acts
        .retain(|_, act| (newest - act.drawn).abs() < FORGET);
    stage
        .living
        .retain(|_, (told, _)| (newest - *told).abs() < FORGET);
}

fn body(host: &dyn ClientHost, mob: u32, old: Option<&Body>) -> Option<Body> {
    let entity = host.entity(mob)?;
    let model = long_kind(&entity.kind(host)?.id(host).to_string())?;
    let now = entity.position(host)?;
    let level = host.client_session().client_level()?;
    let light = |layer: LightLayer| {
        let over = [1.5, 3.2].map(|up| [now[0], now[1] + up, now[2]].map(|v| v.floor() as i32));
        let light = over.into_iter().filter_map(|at| level.brightness(host, layer, at));
        light.max().unwrap_or(0) as u32 * 16
    };
    Some(Body {
        mob,
        model,
        at: [old.filter(|old| old.mob == mob).map_or(now, |old| old.at[1]), now],
        yaw: entity.rotation(host)?[0],
        light: light(LightLayer::Sky) | light(LightLayer::Block) << 8,
    })
}

/// Draws a long mob in place of its display. Belongs to `render_non_living_pre`, which it cancels then.
#[allow(dead_code)]
pub fn draw_body(event: &mut RenderNonLivingPreEvent<'_>) -> Flow {
    if event.kind != "minecraft:item_display" {
        return Flow::Continue;
    }
    let Some(model) = stage().bodies.get(&event.entity.id).map(|body| body.model) else {
        return Flow::Continue;
    };
    let Some(renderer) = renderer(model) else {
        return Flow::Continue;
    };
    if let Err(error) = renderer.submit(event.entity, event.draw) {
        eprintln!("{MOD_ID}: a long mob could not be drawn: {error}");
    }
    Flow::Cancel
}
static RENDERERS: LazyLock<Vec<Arc<MobRenderer>>> = LazyLock::new(|| MODELS.iter().map(|model| Arc::new(MobRenderer::new(model, 1.))).collect());
fn renderer(model: &str) -> Option<&'static MobRenderer> {
    RENDERERS.iter().find(|renderer| renderer.puppet.model.id == model).map(|renderer| &**renderer)
}

/// Where a long mob has come from, the newest place first. Its spine, the bones `s1`, `s2` and so on, lies along it.
#[derive(Default)]
struct Trail(VecDeque<[f64; 3]>);
/// Blocks between two places of a trail, and how many of them are kept.
const TRAIL_STEP: f64 = 0.8;
const TRAIL_KEEPS: usize = 90;
/// It has jumped when it is this far from where it was.
const TRAIL_JUMP: f64 = 9.;
/// The most that a bone turns away from the one before it.
const SPINE_BENDS: f32 = 0.5;
type Turn = [[f32; 3]; 3];

impl Trail {
    fn follow(&mut self, at: [f64; 3], yaw: f32) {
        let far = self.0.front().map(|old| (0..3).map(|i| (at[i] - old[i]).powi(2)).sum::<f64>().sqrt());
        match far {
            Some(far) if far < TRAIL_STEP => {}
            Some(far) if far < TRAIL_JUMP => {
                self.0.push_front(at);
                self.0.truncate(TRAIL_KEEPS);
            }
            _ => {
                let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
                self.0 = VecDeque::from([at, [at[0] + sin * 80., at[1], at[2] - cos * 80.]]);
            }
        }
    }
    /// The place so many blocks behind another one that is in front of the trail.
    fn behind(&self, at: [f64; 3], far: f64) -> [f64; 3] {
        let (mut from, mut left) = (at, far);
        for to in &self.0 {
            let way = [0, 1, 2].map(|i| to[i] - from[i]);
            let long = way.iter().map(|v| v * v).sum::<f64>().sqrt();
            if long >= left && long > 0. {
                return [0, 1, 2].map(|i| from[i] + way[i] * left / long);
            }
            (from, left) = (*to, left - long);
        }
        from
    }
    /// Turns the bones of the spine so that the body lies where the head has been. `size` is a pixel in blocks.
    fn bend(&self, model: &Model, poses: &mut [Pose], at: [f64; 3], [yaw, pitch, bank]: [f32; 3], size: f32) {
        let bones: Vec<usize> = (1..).map_while(|n| model.bone(&format!("s{n}"))).collect();
        let front = |i: usize| -model.bones[bones[i]].pivot[2] * size;
        let count = bones.len();
        if count < 2 {
            return;
        }
        let mut old = turn([-yaw, pitch, bank].map(f32::to_radians));
        let mut heading = [-yaw, pitch].map(f32::to_radians);
        let mut joint = [0, 1, 2].map(|i| at[i] - f64::from(old[i][2] * front(0)));
        for (i, &bone) in bones.iter().enumerate() {
            let next = if i + 1 < count { front(i + 1) } else { 2. * front(i) - front(i - 1) };
            let goal = self.behind(at, f64::from(next));
            let way = [0, 1, 2].map(|i| (joint[i] - goal[i]) as f32);
            let flat = way[0].hypot(way[2]);
            if flat.hypot(way[1]) > 0.05 {
                let toward = |from: f32, to: f32| from + (to - from).sin().atan2((to - from).cos()).clamp(-SPINE_BENDS, SPINE_BENDS);
                heading = [toward(heading[0], way[0].atan2(way[2])), toward(heading[1], -way[1].atan2(flat))];
            }
            let new = turn([heading[0], heading[1], bank.to_radians() * (1. - (i + 1) as f32 / count as f32)]);
            let by = angles(&old, &new);
            poses[bone].turn = [0, 1, 2].map(|i| poses[bone].turn[i] + by[i]);
            joint = [0, 1, 2].map(|axis| joint[axis] - f64::from(new[axis][2] * (next - front(i))));
            old = new;
        }
    }
}
/// The turn of a body: first around its length, then up or down, then to the side.
fn turn([yaw, pitch, bank]: [f32; 3]) -> Turn {
    let ((sy, cy), (sp, cp), (sb, cb)) = (yaw.sin_cos(), pitch.sin_cos(), bank.sin_cos());
    [
        [cy * cb + sy * sp * sb, sy * sp * cb - cy * sb, sy * cp],
        [cp * sb, cp * cb, -sp],
        [cy * sp * sb - sy * cb, sy * sb + cy * sp * cb, cy * cp],
    ]
}
/// How a bone is turned in its parent, in the way that the game turns bones.
fn angles(parent: &Turn, own: &Turn) -> [f32; 3] {
    let part = |row: usize, column: usize| (0..3).map(|k| parent[k][row] * own[k][column]).sum::<f32>();
    [part(2, 1).atan2(part(2, 2)), -part(2, 0).clamp(-1., 1.).asin(), part(1, 0).atan2(part(0, 0))]
}

/// Who hunts this entity, and what the hunter does.
#[allow(dead_code)]
pub fn hunter(prey: u32) -> Option<(u32, Look)> {
    let stage = stage();
    let mut hunters = stage.looks.iter().filter(|(_, look)| look.prey == Some(prey));
    hunters.next().map(|(id, look)| (*id, look.clone()))
}

/// Belongs to `register_entity_renderers`.
pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    for renderer in RENDERERS.iter() {
        event.renderers.register(format!("{MOD_ID}:{}", renderer.puppet.model.id), renderer.clone());
    }
}

/// A model that stands still, for a block that looks like a mob.
#[allow(dead_code)]
pub struct Statue(Puppet);

#[allow(dead_code)]
impl Statue {
    pub fn new(model: &'static Model) -> Self {
        Self(Puppet::new(model))
    }
    /// Draws it with its feet at the origin of the pose.
    pub fn draw(&self, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let model = self.0.model;
        let poses: Vec<_> = (0..model.bones.len()).map(|bone| Pose::rest(model, bone)).collect();
        let shown = model.shown(model.default_options());
        self.0.draw(draw, &poses, &shown, 0, 0xffffff, 0.)
    }
}

struct MobRenderer {
    puppet: Puppet,
    rooted: Option<Puppet>,
    size: f32,
}

impl MobRenderer {
    fn new(model: &'static Model, size: f32) -> Self {
        Self {
            puppet: Puppet::new(model),
            rooted: crate::models::all()
                .find(|other| other.id.strip_suffix("_ground") == Some(model.id))
                .map(Puppet::new),
            size,
        }
    }
}

impl EntityRenderer for MobRenderer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let ticks = draw.game_time() as f64 + f64::from(draw.partial());

        let mut stage = stage();
        let stage = &mut *stage;
        let mut living = entity.living;
        let mut body = None;
        if long(self.puppet.model).is_some() {
            body = stage.bodies.get(&entity.id).copied();
            if let Some(body) = body {
                let told = stage.living.get(&body.mob);
                living = told.filter(|(at, _)| (ticks - at).abs() < 2.).map(|(_, living)| *living);
            } else if let Some(told) = living {
                if stage.bodies.values().any(|body| body.mob == entity.id) {
                    stage.living.insert(entity.id, (ticks, told));
                    return Ok(());
                }
            }
        }
        let living = living.as_ref();
        let (id, heading) = body.map_or((entity.id, entity.yaw), |body| (body.mob, body.yaw));
        let wet = body.is_some() || living.is_some_and(|l| l.is_in_water);
        let look = stage.looks.get(&id);
        let puppet = self
            .rooted
            .as_ref()
            .filter(|_| look.is_some_and(|l| l.rooted))
            .unwrap_or(&self.puppet);
        let model = puppet.model;
        // What it did in another form says nothing about this one.
        let old = stage
            .acts
            .get(&id)
            .filter(|a| a.model == model.id && ticks >= a.drawn && ticks - a.drawn < 10.);
        let part = choose(model, look, living, wet, id, old.map(|a| a.now));
        if old.is_none() {
            stage
                .acts
                .insert(id, Act::new(model, part, id, ticks));
        }
        let act = stage.acts.get_mut(&id).unwrap();
        let dt = (ticks - act.drawn).clamp(0., 5.) as f32;
        let step = |from: [f64; 3], to: [f64; 3]| [0, 1, 2].map(|i| (to[i] - from[i]) as f32);
        let delta = match body {
            Some(body) => Some(step(body.at[0], body.at[1])),
            None => draw.entity_transform().map(|tr| step(tr.previous_position, tr.position)),
        };
        let horizontal = delta.map(|v| v[0].hypot(v[2]) * TICKS_PER_SECOND);
        if let Some(living) = living {
            let speed = horizontal.unwrap_or(living.walk_animation_speed * FULL_SPEED);
            let pace = speed / (model.pace * living.age_scale * self.size).max(0.01);
            act.walked += pace.clamp(PACES.0, PACES.1) * dt / TICKS_PER_SECOND;
        }
        act.drawn = ticks;
        let clips = stage.clips.get(model.id).map_or(&[][..], Vec::as_slice);
        if act.now != part {
            act.before = act.poses(model, clips, ticks);
            act.now = part;
            act.changed = ticks;
        }
        let mut poses = act.poses(model, clips, ticks);
        let dead = living.is_some_and(|l| l.death_time > 0.0);
        let red = living.is_some_and(|l| l.has_red_overlay);
        if let (Some(living), Some(head)) = (living, model.bone("head")) {
            poses[head].turn[1] -= living.y_rot.clamp(-42., 42.).to_radians();
            if model.id == "penguin" {
                // Both flat faces meet at the yaw pivot. Tip the whole bird to look up.
                let limit = 45_f32.to_radians();
                poses[head].turn[1] = poses[head].turn[1].clamp(-limit, limit);
                if let Some(body) = model.bone("body") {
                    poses[body].turn[0] += living.x_rot.clamp(-20., 20.).to_radians() * 0.15;
                }
            } else {
                poses[head].turn[0] += living.x_rot.clamp(-28., 30.).to_radians();
            }
            if living.is_baby && long(model).is_none() {
                poses[head].size = poses[head].size.map(|s| s * BABY_HEAD);
            }
        }
        let swimming = wet && crate::models::swims(model.id);
        let flying = matches!(model.id, "echo_bat" | "candle_bee");
        let directed = swimming || flying;
        let target = if directed {
            heading
        } else {
            living.map_or(heading, |l| l.body_rot)
        };
        if !act.yaw.is_finite() {
            act.yaw = target;
        }
        let turn = angle_delta(act.yaw, target);
        let response = 1. - (-dt * if directed { 0.25 } else { 0.9 }).exp();
        act.yaw += turn * response;
        // A leaping whale stands almost upright and falls back on its belly.
        let leaps = model.clips[part.clip].name == "breach";
        let (up, down) = if leaps { (65., 16.) } else { (24., 24.) };
        let pitch = delta.filter(|_| directed).map_or(0., |[x, y, z]| {
            -(y.atan2(x.hypot(z).max(0.04)).to_degrees().clamp(-down, up))
        });
        act.pitch += (pitch - act.pitch) * response;
        let bank = if directed {
            (turn * 0.23).clamp(-17., 17.)
        } else {
            0.
        };
        act.bank += (bank - act.bank) * response;
        if directed {
            // Let the tail lag behind the steering body, never rotate the entire animal around its nose.
            for (i, key) in ["tail", "tail0", "tail1", "tail2", "tail3"]
                .iter()
                .enumerate()
            {
                if let Some(b) = model.bone(key) {
                    poses[b].turn[1] +=
                        (turn * 0.13).clamp(-11., 11.).to_radians() / (1. + i as f32 * 0.15);
                }
            }
        }
        let mut yaw = act.yaw;
        let young = body.is_some() && look.is_some_and(|look| look.skin == "calf");
        let size = living.map_or(if young { 0.5 } else { 1.0 }, |l| l.scale * l.age_scale * self.size);
        if let Some(limbs) = &mut act.limbs {
            yaw = (id.wrapping_mul(97) % 360) as f32;
            let prey = look.and_then(|look| look.prey);
            let place = draw.entity_transform().map(|tr| tr.position_at(entity.partial));
            let eyes = prey.and_then(|id| stage.eyes.get(&id)).zip(place);
            let frame = Frame {
                id: entity.id,
                place,
                yaw,
                clip: model.clips[part.clip].name,
                age: match part.time {
                    Time::Since(tick) => (ticks - tick as f64).max(0.) as f32,
                    Time::At(second) => second * TICKS_PER_SECOND,
                    Time::Steps => 0.,
                },
                // Two of them side by side don't move in step.
                now: (ticks - act.born) as f32 + (id % 97) as f32 * 13.,
                dt,
                rooted: look.is_some_and(|look| look.rooted),
                prey: eyes.map(|([before, now], place)| {
                    let to_model = 16. / (model.scale * size).max(0.01);
                    let [x, y, z] = [0, 1, 2].map(|i| {
                        let eye = before[i] + (now[i] - before[i]) * f64::from(entity.partial);
                        (eye - place[i]) as f32 * to_model
                    });
                    let (sin, cos) = yaw.to_radians().sin_cos();
                    [x * cos + z * sin, y, z * cos - x * sin]
                }),
                own: prey.is_some() && prey == stage.own,
            };
            limbs.place(&frame, &mut poses);
        }
        let tilt = [act.pitch, act.bank];
        if let Some((body, trail)) = body.zip(stage.trails.get(&entity.id)) {
            let partial = f64::from(entity.partial);
            let at = [0, 1, 2].map(|i| body.at[0][i] + (body.at[1][i] - body.at[0][i]) * partial);
            trail.bend(model, &mut poses, at, [act.yaw, act.pitch, act.bank], model.scale * size / 16.);
        }
        let skin = look.and_then(|look| model.skin(&look.skin)).unwrap_or(0);
        let shown = model.shown(look.and_then(|look| look.wears.as_ref()).map_or(
            model.default_options(),
            |wears| {
                wears
                    .iter()
                    .filter_map(|name| model.option(name))
                    .fold(0, |bits, bit| bits | bit)
            },
        ));

        draw.push();
        if let Some(body) = body {
            if let Some(tr) = draw.entity_transform() {
                let partial = f64::from(entity.partial);
                let at = [0, 1, 2].map(|i| body.at[0][i] + (body.at[1][i] - body.at[0][i]) * partial);
                draw.translate(step(tr.position_at(entity.partial), at));
            }
            draw.set_light(body.light);
        }
        draw.rotate_about([0.0, 1.0, 0.0], -yaw, [0.0; 3]);
        if tilt[0].abs() + tilt[1].abs() > 0.01 {
            let pivot = [0., long(model).map_or(0.45, |middle| middle * size), 0.];
            draw.rotate_about([1., 0., 0.], tilt[0], pivot);
            draw.rotate_about([0., 0., 1.], tilt[1], pivot);
        }
        if let Some(living) = living
            && dead
            && model.clip("die").is_none()
        {
            draw.rotate_about(
                [0.0, 0.0, 1.0],
                (living.death_time / TICKS_PER_SECOND).min(1.0) * 90.0,
                [0.0; 3],
            );
        }
        draw.scale([size; 3]);
        let tint = if red { HURT } else { 0xffffff };
        let drawn = puppet.draw(
            draw,
            &poses,
            &shown,
            skin,
            tint,
            (ticks / f64::from(TICKS_PER_SECOND)) as f32,
        );
        draw.pop();
        drawn
    }
}

/// What the mob plays now: what the server says, or whatever fits the way it moves.
fn choose(
    model: &Model,
    look: Option<&Look>,
    living: Option<&LivingRenderState>,
    wet: bool,
    id: u32,
    now: Option<Part>,
) -> Part {
    let told = look.and_then(|look| {
        Some(Part {
            clip: model.clip(&look.clip)?,
            time: look.still.map_or(Time::Since(look.since), Time::At),
        })
    });
    let dead_for = living.map_or(0.0, |l| l.death_time) / TICKS_PER_SECOND;
    if dead_for > 0.0
        && let Some(clip) = model.clip("die")
    {
        return Part {
            clip,
            time: Time::At(dead_for.min(model.clips[clip].seconds)),
        };
    }
    // A blow shakes the legs as if the mob ran, so a hurt one goes on with what it did.
    let shaken = now.filter(|_| living.is_some_and(|l| l.has_red_overlay));
    told.or(shaken).unwrap_or_else(|| {
        let speed = living.map_or(0.0, |l| l.walk_animation_speed);
        let was = now.map(|p| model.clips[p.clip].name);
        let walk = if was == Some("walk") {
            WALKS * 0.5
        } else {
            WALKS
        };
        let run = if was == Some("run") {
            RUNS * 0.82
        } else {
            RUNS
        };
        let names = [
            (wet, "swim", false),
            (speed > run, "run", true),
            (speed > walk, "walk", true),
            (true, "idle", false),
        ];
        let fitting = names.into_iter().filter(|(fits, ..)| *fits);
        let (clip, steps) = fitting
            .filter_map(|(_, name, steps)| Some((model.clip(name)?, steps)))
            .next()
            .unwrap_or((0, false));
        // A herd doesn't breathe in step.
        Part {
            clip,
            time: if steps {
                Time::Steps
            } else {
                Time::Since(-i64::from(id % 97) * 13)
            },
        }
    })
}

impl Part {
    fn seconds(self, model: &Model, ticks: f64, walked: f32) -> f32 {
        let clip = &model.clips[self.clip];
        let seconds = match self.time {
            Time::At(second) => return second,
            Time::Since(tick) => ((ticks - tick as f64) / f64::from(TICKS_PER_SECOND)).max(0.0),
            Time::Steps => f64::from(walked),
        };
        if clip.looped {
            (seconds % f64::from(clip.seconds)) as f32
        } else {
            seconds.min(f64::from(clip.seconds)) as f32
        }
    }
}

fn angle_delta(from: f32, to: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}

impl Act {
    fn new(model: &'static Model, now: Part, mob: u32, ticks: f64) -> Self {
        Self {
            now,
            before: Vec::new(),
            yaw: f32::NAN,
            pitch: 0.,
            bank: 0.,
            changed: ticks,
            drawn: ticks,
            walked: (mob % 97) as f32,
            model: model.id,
            limbs: LIMBS.get().and_then(|make| make(model)),
            born: ticks,
        }
    }

    fn poses(&self, model: &Model, clips: &[Moves], ticks: f64) -> Vec<Pose> {
        let mut poses: Vec<_> = (0..model.bones.len())
            .map(|bone| Pose::rest(model, bone))
            .collect();
        let part = self.now;
        let clip = &model.clips[part.clip];
        if let Some(moves) = clips.get(part.clip) {
            let seconds = part.seconds(model, ticks, self.walked);
            for (bone, channels) in moves {
                for channel in channels {
                    let Some(by) = channel.sample(seconds, 1.) else {
                        continue;
                    };
                    let pose = &mut poses[*bone];
                    let target = match channel.target {
                        AnimationTarget::Position => &mut pose.at,
                        AnimationTarget::Rotation => &mut pose.turn,
                        AnimationTarget::Scale => &mut pose.size,
                        _ => continue,
                    };
                    *target = [0, 1, 2].map(|i| target[i] + by[i]);
                }
            }
        }
        if !self.before.is_empty() && !matches!(part.time, Time::At(_)) {
            let elapsed = (ticks - self.changed) as f32 / TICKS_PER_SECOND;
            let response = if clip.looped {
                1.
            } else {
                (1.2 / clip.seconds).max(1.8)
            };
            let weight = blend(elapsed * response);
            if weight < 1. {
                for (pose, old) in poses.iter_mut().zip(&self.before) {
                    for i in 0..3 {
                        pose.at[i] = old.at[i] + (pose.at[i] - old.at[i]) * weight;
                        pose.size[i] = old.size[i] + (pose.size[i] - old.size[i]) * weight;
                        let delta = pose.turn[i] - old.turn[i];
                        pose.turn[i] = old.turn[i] + delta.sin().atan2(delta.cos()) * weight;
                    }
                }
            }
        }
        poses
    }
}

/// Where a bone is in its parent (sixteenths of a block), how it is turned (radians) and its size.
#[derive(Clone, Copy)]
pub struct Pose {
    pub at: [f32; 3],
    pub turn: [f32; 3],
    pub size: [f32; 3],
}

impl Pose {
    pub fn rest(model: &Model, bone: usize) -> Self {
        let b = &model.bones[bone];
        let parent = b.parent.map_or([0.0; 3], |p| model.bones[p as usize].pivot);
        Self {
            at: [0, 1, 2].map(|i| b.pivot[i] - parent[i] + b.shift[i]),
            turn: b.turn.map(f32::to_radians),
            size: [1.0; 3],
        }
    }

    fn part(&self) -> PartPose {
        let ([x, y, z], [x_rot, y_rot, z_rot]) = (self.at, self.turn);
        let mut pose = PartPose::offset_and_rotation(x, y, z, x_rot, y_rot, z_rot);
        [pose.x_scale, pose.y_scale, pose.z_scale] = self.size;
        pose
    }
}

/// A model cut into the pieces the game can draw: one tree of bones for every texture and every kind of light.
pub struct Puppet {
    pub model: &'static Model,
    sheets: Mutex<Vec<Sheet>>,
}

struct Sheet {
    paper: Paper,
    light: Light,
    tree: ModelPart,
    /// The bones of the tree in the order in which it is walked.
    bones: Vec<usize>,
}

/// Where the faces of a sheet take their picture from.
#[derive(Clone, Copy, PartialEq)]
enum Paper {
    Own,
    Glow,
    /// A texture of the game and its tint.
    Game(&'static str, u32),
}

#[derive(Clone, Copy, PartialEq)]
enum Light {
    /// The light of the place where the mob stands.
    Place,
    /// Never darker than this level. From [`STRONG`] on it is equally bright from every side.
    AtLeast(u8),
    Full,
}

/// Light level from which a glowing face outshines the shadows on it: crystals do, ice doesn't.
const STRONG: u8 = 10;

impl Puppet {
    pub fn new(model: &'static Model) -> Self {
        let mut faces: Vec<(Paper, Light, Vec<(Quad, [[f32; 2]; 4])>)> = Vec::new();
        for quad in model.mesh() {
            let paint = &model.paints[quad.paint];
            let whole = quad.pixels.map(|p| p.map(|v| v / crate::models::TILE));
            let glow =
                |tile| Model::on_atlas(tile, model.glow_atlas.unwrap_or([1, 1]), quad.pixels);
            let mut put =
                |paper, light, uv| match faces.iter_mut().find(|f| f.0 == paper && f.1 == light) {
                    Some(sheet) => sheet.2.push((quad, uv)),
                    None => faces.push((paper, light, vec![(quad, uv)])),
                };
            if let Some(tile) = paint.tile {
                put(
                    Paper::Own,
                    Light::Place,
                    Model::on_atlas(tile, model.atlas, quad.pixels),
                );
            }
            if let Some((texture, tint)) = paint.game {
                put(
                    Paper::Game(texture, tint),
                    if paint.glow == Glow::Game {
                        Light::Full
                    } else {
                        Light::Place
                    },
                    whole,
                );
            }
            match paint.glow {
                Glow::Never | Glow::Game => {}
                Glow::Shine { tile, level } => put(Paper::Glow, Light::AtLeast(level), glow(tile)),
                Glow::Full(tile) => put(Paper::Glow, Light::Full, glow(tile)),
            }
        }
        let sheets = faces
            .into_iter()
            .map(|(paper, light, faces)| Sheet::new(model, paper, light, &faces))
            .collect();
        Self {
            model,
            sheets: Mutex::new(sheets),
        }
    }

    /// Draws the model at the feet of the pose it is given. An error names a picture the game doesn't have.
    pub fn draw(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        poses: &[Pose],
        shown: &[bool],
        skin: usize,
        tint: u32,
        _seconds: f32,
    ) -> Result<(), String> {
        let place = draw.light();
        draw.push();
        draw.translate([0.0, self.model.lift, 0.0]);
        draw.scale([self.model.scale; 3]);
        let mut missing = None;
        for sheet in self
            .sheets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter_mut()
        {
            match sheet.light {
                Light::Full => draw.unlit(true),
                Light::AtLeast(level) => {
                    draw.set_light(place & 0xff | (place >> 8).max(u32::from(level) * 16) << 8);
                    draw.set_shade(level < STRONG);
                }
                Light::Place => {}
            }
            pose(&mut sheet.tree, &mut sheet.bones.iter(), poses, shown);
            let (sprite, tint) = match sheet.paper {
                Paper::Own => (
                    format!("{MOD_ID}:{}", self.model.texture(skin, false)),
                    tint,
                ),
                Paper::Glow => (format!("{MOD_ID}:{}", self.model.texture(skin, true)), tint),
                Paper::Game(texture, own) => (texture.to_owned(), multiply(own, tint)),
            };
            if !draw.model_part(&sheet.tree, &sprite, tint) {
                missing = Some(sprite);
            }
            draw.unlit(false);
            draw.set_light(place);
            draw.set_shade(true);
        }
        draw.pop();
        missing.map_or(Ok(()), |sprite| Err(format!("no picture {sprite}")))
    }
}

impl Sheet {
    fn new(model: &Model, paper: Paper, light: Light, faces: &[(Quad, [[f32; 2]; 4])]) -> Self {
        // Only the bones on the way to a face: the rest would be walked every frame for nothing.
        let mut needed = vec![false; model.bones.len()];
        for (quad, _) in faces {
            let mut at = Some(quad.bone);
            while let Some(bone) = at {
                needed[bone] = true;
                at = model.bones[bone].parent.map(usize::from);
            }
        }
        let mut bones = Vec::new();
        let children = branch(model, None, faces, &needed, &mut bones);
        Self {
            paper,
            light,
            tree: ModelPart::new(Vec::new(), children, PartPose::ZERO),
            bones,
        }
    }
}

fn branch(
    model: &Model,
    parent: Option<usize>,
    faces: &[(Quad, [[f32; 2]; 4])],
    needed: &[bool],
    order: &mut Vec<usize>,
) -> Vec<(String, ModelPart)> {
    let mut parts = Vec::new();
    for (i, bone) in model.bones.iter().enumerate() {
        if !needed[i] || bone.parent.map(usize::from) != parent {
            continue;
        }
        order.push(i);
        let polygons = faces
            .iter()
            .filter(|(quad, _)| quad.bone == i)
            .map(|(quad, uv)| polygon(quad, *uv))
            .collect();
        let children = branch(model, Some(i), faces, needed, order);
        parts.push((
            bone.name.to_owned(),
            ModelPart::new(polygons, children, Pose::rest(model, i).part()),
        ));
    }
    parts
}

fn polygon(quad: &Quad, uv: [[f32; 2]; 4]) -> ModelPolygon {
    let c = quad.corners;
    let [a, b] = [1, 2].map(|i| [0, 1, 2].map(|k| c[i][k] - c[0][k]));
    let normal = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
    ModelPolygon::new(
        [0, 1, 2, 3].map(|i| ModelVertex::new(c[i], uv[i][0], uv[i][1])),
        normal.map(|v| v / length),
    )
}

fn pose(
    part: &mut ModelPart,
    order: &mut std::slice::Iter<'_, usize>,
    poses: &[Pose],
    shown: &[bool],
) {
    for (_, child) in part.children_mut() {
        let Some(&bone) = order.next() else { return };
        child.load_pose(poses[bone].part());
        // The prototype hides a part by making it nothing.
        child.visible = shown[bone] && poses[bone].size.iter().all(|s| s.abs() > 0.001);
        pose(child, order, poses, shown);
    }
}

fn multiply(a: u32, b: u32) -> u32 {
    [16, 8, 0]
        .iter()
        .map(|shift| ((a >> shift & 255) * (b >> shift & 255) / 255) << shift)
        .sum()
}

#[test]
fn every_long_mob_is_drawn_as_itself() {
    for (id, _) in LONG {
        let model = long_kind(&format!("{MOD_ID}:{id}")).unwrap();
        assert_eq!(renderer(model).unwrap().puppet.model.id, id);
    }
    assert_eq!(long_kind("minecraft:whale"), None);
}
#[test]
fn a_spine_lies_where_the_head_has_been() {
    let mut trail = Trail::default();
    trail.follow([0., 0., 0.], 0.);
    // Straight behind at first: it looks to the south.
    assert_eq!(trail.behind([0., 0., 1.], 11.), [0., 0., -10.]);
    for n in 1..=10 {
        trail.follow([f64::from(n), 0., 0.], -90.);
    }
    assert_eq!(trail.behind([10., 0., 0.], 4.), [6., 0., 0.]);
    assert_eq!(trail.behind([10., 0., 0.], 15.), [0., 0., -5.]);
    trail.follow([90., 0., 0.], 0.);
    assert_eq!(trail.0.len(), 2);
}
#[test]
fn a_bone_turns_from_one_way_to_another() {
    let [old, new] = [[0.3, -0.2, 0.1], [1.1, 0.4, -0.3]].map(turn);
    let [x, y, z] = angles(&old, &new);
    let ((sx, cx), (sy, cy), (sz, cz)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
    // Where the front of the bone points in its parent, and from there in the world.
    let front = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    for row in 0..3 {
        let world: f32 = (0..3).map(|k| old[row][k] * front[k]).sum();
        assert!((world - new[row][2]).abs() < 1e-5);
    }
}
