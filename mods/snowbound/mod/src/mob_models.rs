//! Draws the shapes from `crate::models` and plays their clips. The server only says what a mob does and wears; without a
//! word from it a mob stands, walks, runs and swims by itself.

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
};

use crate::MOD_ID;
use crate::models::{Glow, MODELS, Model, Quad, blend};
use mod_api::{
    AnimationChannel, AnimationTarget, AttachmentCodec, AttachmentError, AttachmentHolder,
    AttachmentQueries, AttachmentType, BlockEntityDrawContext, ClientHost, Compound, EntityRef,
    EntityRenderState, EntityRenderer, Holder, Identifier, LivingRenderState, ModelPart,
    ModelPolygon, ModelVertex, PartPose, RegisterEntityRenderersEvent, ServerHost, Tag,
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

/// What a mob does and wears, for everybody who sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// Positive for dogs, -1 for a reindeer.
    pub team: i8,
    /// A clip of its model. Empty: the mob picks one itself.
    pub clip: String,
    /// Game time at which the clip started.
    pub since: i64,
    /// The mob stays at this second of the clip.
    pub still: Option<f32>,
    /// Empty: the first look of the model.
    pub skin: String,
    /// Options of the model that are on. `None`: as the model comes.
    pub wears: Option<Vec<String>>,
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
            ("team".into(), Tag::Long(i64::from(self.team))),
            ("skin".into(), Tag::String(self.skin.as_str().into())),
        ]);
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
            team: nbt::long(data, "team").unwrap_or(0).clamp(-1, 4) as i8,
            still: nbt::float(data, "still").ok(),
            skin: text(data.get(&"skin".into())),
            wears: match data.get(&"wears".into()) {
                Some(Tag::List(wears)) => Some(wears.iter().map(|w| text(Some(w))).collect()),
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

/// Everything the client keeps between frames.
#[derive(Default)]
struct Stage {
    /// Channels of every clip, by model and then in the order of its clips.
    clips: HashMap<&'static str, Vec<Moves>>,
    looks: HashMap<u32, Look>,
    acts: HashMap<u32, Act>,
}

/// What a clip does with the bones: index of the bone and its channels.
type Moves = Vec<(usize, Vec<AnimationChannel>)>;

/// What a mob plays now and what it played before.
#[derive(Clone, Copy)]
struct Act {
    now: Part,
    before: Option<Part>,
    /// When the clip changed and when the mob was last drawn, in ticks.
    changed: f64,
    drawn: f64,
    /// Seconds of the walking clip behind it.
    walked: f32,
    /// The model it is drawn as. A mob of many forms changes it.
    model: &'static str,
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
    let clips = MODELS
        .iter()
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
    let newest = stage.acts.values().map(|act| act.drawn).fold(0.0, f64::max);
    stage
        .acts
        .retain(|_, act| (newest - act.drawn).abs() < FORGET);
}

/// Belongs to `register_entity_renderers`.
pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    let twins = [("dog_sled", Model::find("sled").unwrap(), 1.0)];
    for (id, model, size) in MODELS
        .iter()
        .map(|&model| (model.id, model, 1.0))
        .chain(twins)
    {
        event.renderers.register(
            format!("{MOD_ID}:{id}").as_str().into(),
            Arc::new(MobRenderer::new(model, size)),
        );
    }
}

struct MobRenderer {
    puppet: Puppet,
    size: f32,
}

impl MobRenderer {
    fn new(model: &'static Model, size: f32) -> Self {
        Self {
            puppet: Puppet::new(model),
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
        // A vehicle isn't alive, but it is drawn the same way.
        let living = entity.living.as_ref();
        let ticks = draw.game_time() as f64 + f64::from(draw.partial());

        let mut stage = stage();
        let stage = &mut *stage;
        let look = stage.looks.get(&entity.id);
        let puppet = &self.puppet;
        let model = puppet.model;
        // What it did in another form says nothing about this one.
        let old = stage
            .acts
            .get(&entity.id)
            .filter(|act| act.model == model.id)
            .copied();
        let part = choose(model, look, living, entity.id, old.map(|act| act.now));
        let act = stage
            .acts
            .entry(entity.id)
            .insert_entry(old.unwrap_or(Act::new(model, part, entity.id, ticks)))
            .into_mut();
        if let Some(living) = living {
            let pace = living.walk_animation_speed * FULL_SPEED
                / model.pace
                / (living.age_scale * self.size);
            act.walked += pace.clamp(PACES.0, PACES.1) * (ticks - act.drawn).clamp(0.0, 5.0) as f32
                / TICKS_PER_SECOND;
        }
        act.drawn = ticks;
        if act.now != part {
            let before = Some(act.now);
            (act.now, act.before, act.changed) = (part, before, ticks);
        }
        let clips = stage.clips.get(model.id).map_or(&[][..], Vec::as_slice);
        let mut poses = act.poses(model, clips, ticks);
        let dead = living.is_some_and(|l| l.death_time > 0.0);
        let red = living.is_some_and(|l| l.has_red_overlay);
        if let (Some(living), Some(head)) = (living, model.bone("head")) {
            poses[head].turn[0] += living.x_rot.to_radians();
            poses[head].turn[1] -= living.y_rot.to_radians();
            if living.is_baby {
                poses[head].size = poses[head].size.map(|s| s * BABY_HEAD);
            }
        }
        let yaw = living.map_or(entity.yaw, |l| l.body_rot);
        let size = living.map_or(1.0, |l| l.scale * l.age_scale * self.size);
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
        draw.rotate_about([0.0, 1.0, 0.0], -yaw, [0.0; 3]);
        if let Some(living) = living {
            if dead && model.clip("die").is_none() {
                draw.rotate_about(
                    [0.0, 0.0, 1.0],
                    (living.death_time / TICKS_PER_SECOND).min(1.0) * 90.0,
                    [0.0; 3],
                );
            }
            draw.scale([size; 3]);
        }
        let tint = if red { HURT } else { 0xffffff };
        let drawn = puppet.draw(
            draw,
            &poses,
            &shown,
            skin,
            tint,
            (ticks / f64::from(TICKS_PER_SECOND)) as f32,
        );
        if model.id == "sled" {
            crate::transport::traces::draw(
                draw,
                entity.id,
                look.map_or(0, |l| l.team),
                0.,
                0.,
                None,
            );
        }
        draw.pop();
        drawn
    }
}

/// The skin the server gave a mob, on this client. Empty: the first one.
pub(super) fn skin_of(mob: u32) -> String {
    stage()
        .looks
        .get(&mob)
        .map(|look| look.skin.clone())
        .unwrap_or_default()
}

/// Draws a model for somebody else, its feet at the pose's origin and facing +z, at a second of one of its clips.
pub(super) fn draw_model(
    id: &str,
    draw: &mut dyn BlockEntityDrawContext,
    clip: &str,
    seconds: f32,
    wears: &[&str],
    skin: &str,
) -> Result<Vec<Pose>, String> {
    static PUPPETS: LazyLock<Mutex<HashMap<&'static str, Arc<Puppet>>>> =
        LazyLock::new(Mutex::default);
    let Some(model) = Model::find(id) else {
        return Err(format!("unknown team model {id}"));
    };
    let puppet = PUPPETS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(model.id)
        .or_insert_with(|| Arc::new(Puppet::new(model)))
        .clone();
    let mut poses: Vec<Pose> = match model.clip(clip) {
        Some(clip) => {
            let time = Time::At(seconds % model.clips[clip].seconds);
            let act = Act::new(model, Part { clip, time }, 0, 0.0);
            act.poses(
                model,
                stage().clips.get(model.id).map_or(&[][..], Vec::as_slice),
                0.0,
            )
        }
        None => puppet.rest(),
    };
    // A free gallop lifts the pommel into the rider's view. Keep the leg stride
    // and soften the motion of the back and neck under a rider or harness.
    if id == "reindeer" && clip == "run" {
        let ridden = !wears.contains(&"harness");
        if let Some(i) = model.bone("body") {
            let rest = Pose::rest(model, i);
            let gain = if ridden { 0.14 } else { 0.48 };
            poses[i].at[1] = rest.at[1] + (poses[i].at[1] - rest.at[1]) * gain;
            poses[i].turn[0] *= gain;
        }
        if ridden && let Some(i) = model.bone("neck") {
            let mean = Pose::rest(model, i).turn[0] + 16.0_f32.to_radians();
            poses[i].turn[0] = mean + (poses[i].turn[0] - mean) * 0.25;
        }
    }
    let options = wears
        .iter()
        .filter_map(|name| model.option(name))
        .fold(0, |bits, bit| bits | bit);
    puppet.draw(
        draw,
        &poses,
        &model.shown(options),
        model.skin(skin).unwrap_or(0),
        0xffffff,
        seconds,
    )?;
    Ok(poses)
}

/// What the mob plays now: what the server says, or whatever fits the way it moves.
fn choose(
    model: &Model,
    look: Option<&Look>,
    living: Option<&LivingRenderState>,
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
        let names = [
            (living.is_some_and(|l| l.is_in_water), "swim", false),
            (speed > RUNS, "run", false),
            (speed > WALKS, "walk", true),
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

impl Act {
    fn new(model: &Model, now: Part, mob: u32, ticks: f64) -> Self {
        Self {
            now,
            before: None,
            changed: ticks,
            drawn: ticks,
            walked: (mob % 97) as f32,
            model: model.id,
        }
    }

    fn poses(&self, model: &Model, clips: &[Moves], ticks: f64) -> Vec<Pose> {
        let mut poses: Vec<_> = (0..model.bones.len())
            .map(|bone| Pose::rest(model, bone))
            .collect();
        // A clip driven second by second has nothing to turn from.
        let weight = match self.before {
            Some(_) if !matches!(self.now.time, Time::At(_)) => {
                blend((ticks - self.changed) as f32 / TICKS_PER_SECOND)
            }
            _ => 1.0,
        };
        let mut add = |part: Part, weight: f32| {
            let Some(moves) = clips.get(part.clip) else {
                return;
            };
            let seconds = part.seconds(model, ticks, self.walked);
            for (bone, channels) in moves {
                for channel in channels {
                    let Some(by) = channel.sample(seconds, weight) else {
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
        };
        add(self.now, weight);
        if let Some(before) = self.before
            && weight < 1.0
        {
            add(before, 1.0 - weight);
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
    fn rest(model: &Model, bone: usize) -> Self {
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
struct Puppet {
    model: &'static Model,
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
    fn new(model: &'static Model) -> Self {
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

    fn rest(&self) -> Vec<Pose> {
        (0..self.model.bones.len())
            .map(|bone| Pose::rest(self.model, bone))
            .collect()
    }

    /// Draws the model at the feet of the pose it is given. An error names a picture the game doesn't have.
    fn draw(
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

pub(super) fn glowing(mob: u32) -> bool {
    stage()
        .looks
        .get(&mob)
        .and_then(|l| l.wears.as_ref())
        .is_some_and(|w| w.iter().any(|name| name == "glowing_nose"))
}
