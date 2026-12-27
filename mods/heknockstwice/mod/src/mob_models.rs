//! Draws the shapes from `mcc_models` and plays their clips. The server only says what a mob does and wears; without a
//! word from it a mob stands, walks, runs and swims by itself.

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
};

use crate::MOD_ID;
use mcc_models::{Glow, MODELS, Model, Quad, Trail, blend, blinks};

use mod_api::{
    AnimationChannel, AnimationTarget, AttachmentCodec, AttachmentError, AttachmentHolder,
    AttachmentQueries, AttachmentType, BlockEntityDrawContext, ClientHost, Compound, EntityRef,
    EntityRenderState, EntityRenderer, Holder, Identifier, LivingRenderState, ModelPart,
    ModelPolygon, ModelVertex, PartPose, RegisterEntityRenderersEvent, ServerHost, Tag,
};

use super::nbt;

mod crossing;
pub(crate) mod dread;
mod forms;
mod possessed;
mod spider;
pub(crate) const LIFT_TICKS: i64 = 44;
pub(crate) const LOWER_TICKS: i64 = 20;
pub(crate) const BRACE_TICKS: i64 = 10;
pub(crate) const BRIDGE_TICKS: i64 = 36;
pub(crate) mod tracks;
pub use crossing::Crossing;
pub use forms::censor;

const TICKS_PER_SECOND: f32 = 20.0;
/// Walking speed (0 to 1) from which a mob walks and from which it runs.
const WALKS: f32 = 0.08;
const RUNS: f32 = 0.85;
/// A baby's head is bigger than the rest of it.
const BABY_HEAD: f32 = 1.35;
/// Tint of a mob that has just been hurt.
const HURT: u32 = 0xff7a7a;
/// Ticks after which a mob nobody has drawn is forgotten.
const FORGET: f64 = 200.0;

/// What a mob does and wears, for everybody who sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// A clip of its model. Empty: the mob picks one itself.
    pub clip: String,
    /// Game time at which the clip started.
    pub since: i64,
    /// Head angles in degrees relative to the stationary shoulders.
    pub gaze: [i16; 2],
    /// Keep the Sack supported across the reach, bite and swallow clips.
    pub braced: bool,
    /// The final walk through the seam, shared by every observer.
    pub into_tear: Option<Crossing>,
    /// The mob stays at this second of the clip: a statue, a frozen elf.
    pub still: Option<f32>,
    /// Empty: the first look of the model. It can also be the name of one of its [`mcc_models::FORMS`].
    pub skin: String,
    /// Options of the model that are on. `None`: as the model comes.
    pub wears: Option<Vec<String>>,
    /// A mob that can pass for something else shows what it is.
    pub revealed: bool,
    /// An animal has something for whoever asks with an empty hand.
    pub ready: bool,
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
            ("skin".into(), Tag::String(self.skin.as_str().into())),
        ]);
        if self.gaze != [0; 2] {
            data.insert("look_yaw".into(), Tag::Long(self.gaze[0].into()));
            data.insert("look_pitch".into(), Tag::Long(self.gaze[1].into()));
        }
        if let Some(crossing) = self.into_tear {
            crossing.write(&mut data);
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
        for (key, on) in [
            ("revealed", self.revealed),
            ("ready", self.ready),
            ("braced", self.braced),
        ] {
            if on {
                data.insert(key.into(), Tag::Long(1));
            }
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
            braced: nbt::long(data, "braced").is_ok(),
            gaze: ["look_yaw", "look_pitch"].map(|k| nbt::long(data, k).unwrap_or(0) as i16),
            into_tear: Crossing::read(data),
            since: nbt::long(data, "since").unwrap_or(0),
            still: nbt::float(data, "still").ok(),
            skin: text(data.get(&"skin".into())),
            wears: match data.get(&"wears".into()) {
                Some(Tag::List(wears)) => Some(wears.iter().map(|w| text(Some(w))).collect()),
                _ => None,
            },
            revealed: nbt::long(data, "revealed").is_ok(),
            ready: nbt::long(data, "ready").is_ok(),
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

pub fn postman_form(host: &mut dyn ServerHost, mob: EntityRef) -> bool {
    LOOK.get_existing(host, Holder::Entity(mob.id()))
        .ok()
        .flatten()
        .is_some_and(|l| l.skin == "postman" && l.into_tear.is_none())
}

/// Plays a clip from its start. A clip that goes round and is already playing goes on.
pub fn play(host: &mut dyn ServerHost, mob: EntityRef, clip: &str) -> Result<(), AttachmentError> {
    let now = mob
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    let kind = mob
        .kind(host)
        .map(|kind| kind.id(host).to_string())
        .unwrap_or_default();
    let model = kind.split_once(':').and_then(|(_, id)| Model::find(id));
    let looped = model
        .and_then(|m| Some(m.clips[m.clip(clip)?].looped))
        .unwrap_or(true);
    look(host, mob, |look| {
        if look.clip != clip || !looped {
            look.since = now;
            look.gaze = [0; 2];
        }
        match clip {
            "sack_brace" => look.braced = true,
            "sack_tuck" | "sack_lower" | "sack_fold" => look.braced = false,
            _ => {}
        }
        look.clip = clip.into();
        look.still = None;
    })
}

/// Lets the mob pick its clips itself again.
pub fn stop(host: &mut dyn ServerHost, mob: EntityRef) -> Result<(), AttachmentError> {
    look(host, mob, |look| {
        look.clip.clear();
        look.braced = false;
        look.gaze = [0; 2];
        look.still = None;
    })
}

/// The clip the server has told a mob to play. Empty: none.
pub fn playing(host: &mut dyn ServerHost, mob: EntityRef) -> String {
    LOOK.get_existing(host, Holder::Entity(mob.id()))
        .ok()
        .flatten()
        .map(|look| look.clip)
        .unwrap_or_default()
}

/// Everything the client keeps between frames.
#[derive(Default)]
struct Stage {
    /// Channels of every clip, by model and then in the order of its clips.
    clips: HashMap<&'static str, Vec<Moves>>,
    looks: HashMap<u32, Look>,
    acts: HashMap<u32, Act>,
    trails: HashMap<u32, Tracked>,
    lists: HashMap<u32, mcc_models::Paper>,
    bars: HashMap<u32, forms::Bar>,
    /// Where the camera was in the last frame.
    eye: Option<[f64; 3]>,
}

/// A mob whose long body follows its head, also when nobody looks at it.
struct Tracked {
    yaw: f32,
    length: f64,
    /// `None` until the next tick says where the mob is.
    trail: Option<Trail>,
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
    feet: Option<[f64; 3]>,
    /// Seconds of the walking clip behind it.
    walked: f32,
    /// The model it is drawn as. A mob of many forms changes it.
    model: &'static str,
    /// The way it is drawn, where it was then, whether it was red and when that began. Only [`forms`] need them.
    yaw: Option<f32>,
    at: Option<[f64; 3]>,
    red: bool,
    struck: Option<f64>,
    tracked_eyes: Option<([f64; 3], f64)>,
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
            // The Postman has a separate facial performance. The source
            // clips otherwise open his jaw on every movement cycle.
            .filter(|(bone, _)| {
                model.id != "krampus_postman"
                    || !matches!(bone.as_str(), "jaw" | "lip" | "furrow" | "grin")
            })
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

/// Remembers where the camera is. Belongs to `render_frame_pre`.
pub fn frame(host: &dyn ClientHost) {
    stage().eye = host.camera().map(|camera| camera.position);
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
    if !stage.lists.is_empty() {
        let Stage { lists, looks, .. } = &mut *stage;
        lists.retain(|mob, paper| {
            if !looks.get(mob).is_some_and(|look| look.skin == "postman") {
                return false;
            }
            forms::terrain(host, paper);
            true
        });
    }
    stage.trails.retain(|&mob, tracked| {
        let Some(at) = host.entity(mob).and_then(|mob| mob.position(host)) else {
            return false;
        };
        match &mut tracked.trail {
            Some(trail) => trail.follow(at),
            None => tracked.trail = Some(Trail::new(at, tracked.yaw, tracked.length)),
        }
        true
    });
    let newest = stage.acts.values().map(|act| act.drawn).fold(0.0, f64::max);
    stage
        .acts
        .retain(|_, act| (newest - act.drawn).abs() < FORGET);
}

pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    let model = Model::find("krampus").unwrap();
    event.renderers.register(
        "heknockstwice:intruder".into(),
        Arc::new(MobRenderer::new(model, 0.52)),
    );
    event.renderers.register(
        "heknockstwice:krampus".into(),
        Arc::new(MobRenderer::new(model, 1.0)),
    );
}

struct MobRenderer {
    puppet: Puppet,
    /// What it looks like in its other forms, by skin.
    forms: Vec<(&'static str, Puppet)>,
    size: f32,
    /// Pieces of a long body and their lengths in blocks.
    body: Vec<usize>,
    pieces: Vec<f64>,
}

impl MobRenderer {
    fn new(model: &'static Model, size: f32) -> Self {
        let body = model.body();
        let front = |bone: usize| f64::from(model.bones[bone].pivot[2] * model.scale) / 16.0;
        let mut pieces: Vec<_> = body
            .windows(2)
            .map(|pair| front(pair[0]) - front(pair[1]))
            .collect();
        // The tail is about as long as the piece before it.
        pieces.extend(pieces.last().copied());
        let forms = model
            .forms()
            .map(|(skin, model)| (skin, Puppet::new(model)))
            .collect();
        Self {
            puppet: Puppet::new(model),
            forms,
            size,
            body,
            pieces,
        }
    }

    fn puppet(&self, look: Option<&Look>) -> &Puppet {
        let form = look.and_then(|look| self.forms.iter().find(|(skin, _)| *skin == look.skin));
        form.map_or(&self.puppet, |(_, puppet)| puppet)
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
        let puppet = self.puppet(look);
        let crossing = look.and_then(|l| l.into_tear).and_then(|path| {
            let at = draw.entity_transform()?.position_at(draw.partial());
            Some(path.frame(at, ticks))
        });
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
        if let Some(t) = draw.entity_transform() {
            let at = t.position_at(draw.partial());
            let scale = living.map_or(1., |l| l.age_scale) * self.size;
            act.stride(at, ticks, model.pace * scale);
        }
        act.drawn = ticks;
        if act.now != part {
            let before = (!forms::is_cut(model)).then_some(act.now);
            (act.now, act.before, act.changed) = (part, before, ticks);
        }
        let clips = stage.clips.get(model.id).map_or(&[][..], Vec::as_slice);
        let mut poses = act.poses(model, clips, ticks);
        if let Some(frame) = &crossing {
            if let Some(clip) = model.clip("walk").filter(|_| frame.weight > 0.0) {
                let time = Time::At((frame.stride / model.pace + 0.2) % model.clips[clip].seconds);
                let walk = Act::new(model, Part { clip, time }, entity.id, ticks)
                    .poses(model, clips, ticks);
                for (pose, step) in poses.iter_mut().zip(walk) {
                    let mix = |a: [f32; 3], b: [f32; 3]| {
                        [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * frame.weight)
                    };
                    pose.at = mix(pose.at, step.at);
                    pose.turn = mix(pose.turn, step.turn);
                    pose.size = mix(pose.size, step.size);
                }
            }
            frame.pose(model, &mut poses);
        }
        let dead = living.is_some_and(|l| l.death_time > 0.0);
        let red = living.is_some_and(|l| l.has_red_overlay);
        if !self.forms.is_empty()
            && let Some((clip, seconds)) = forms::flinch(act, model, red && !dead, ticks)
        {
            put_over(&mut poses, clips, clip, seconds);
        }
        if let (Some(living), Some(head)) =
            (living, model.bone("head").filter(|_| !forms::is_cut(model)))
        {
            poses[head].turn[0] += living.x_rot.to_radians();
            poses[head].turn[1] -= living.y_rot.to_radians();
            if living.is_baby {
                poses[head].size = poses[head].size.map(|s| s * BABY_HEAD);
            }
        }
        if !dead
            && (crossing.is_none() || model.id == "krampus_sack")
            && let Some(l) = look
        {
            possessed::apply(
                model,
                &mut poses,
                &l.clip,
                (ticks - l.since as f64) as f32,
                l.gaze,
                act.walked * model.pace,
                entity.id,
            );
        }
        let legs = look
            .filter(|_| model.id == "krampus_sack" && !dead)
            .and_then(|l| {
                spider::build(
                    model,
                    &mut poses,
                    l,
                    (ticks - l.since as f64) as f32,
                    act.walked * model.pace,
                )
            });
        let directed =
            model.id == "krampus_postman" && look.is_some_and(|l| l.clip.starts_with("post_"));
        let mut yaw = if directed {
            entity.yaw
        } else {
            living.map_or(entity.yaw, |l| l.body_rot)
        };
        let size = living.map_or(1.0, |l| l.scale * l.age_scale * self.size);
        if !self.forms.is_empty() {
            let at = draw
                .entity_transform()
                .map(|transform| transform.position_at(draw.partial()));
            if let Some(frame) = &crossing {
                yaw = frame.yaw;
            } else if forms::is_cut(model) {
                yaw = forms::turned(act, model, yaw, at, ticks);
            }
            if model.id == "krampus_postman"
                && let Some(at) = at
            {
                if crossing.as_ref().is_none_or(|frame| frame.gap > 0.95)
                    && let Some(bar) = forms::track(act, model, &poses, at, yaw, size, ticks)
                {
                    stage.bars.insert(entity.id, bar);
                }
                let ready = forms::drag(
                    stage.lists.entry(entity.id).or_default(),
                    model,
                    &mut poses,
                    at,
                    yaw,
                    size,
                    ticks,
                );
                if !ready {
                    stage.lists.remove(&entity.id);
                }
            }
            if let Some((eye, at)) = stage.eye.zip(at) {
                let [x, y, z] = [0, 1, 2].map(|i| (eye[i] - at[i]) / f64::from(size));
                let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
                forms::face(model, &mut poses, [x * cos + z * sin, y, z * cos - x * sin]);
            }
        }
        if let Some(&neck) = self.body.first()
            && !matches!(act.now.time, Time::At(_))
        {
            let head = model.bones[neck]
                .parent
                .map_or([0.0; 3], |head| poses[head as usize].turn);
            let length = self.pieces.iter().sum();
            let tracked = stage.trails.entry(entity.id).or_insert(Tracked {
                yaw,
                length,
                trail: None,
            });
            let bends = tracked
                .trail
                .iter()
                .flat_map(|trail| trail.bends(entity.partial, yaw, head, &self.pieces));
            for (&piece, bend) in self.body.iter().zip(bends) {
                poses[piece].turn = [0, 1, 2].map(|i| poses[piece].turn[i] + bend[i]);
            }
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
        let plane = crossing
            .filter(|f| f.gap < 2.0)
            .map(|f| f.plane(size * model.scale));
        let seconds = (ticks / f64::from(TICKS_PER_SECOND)) as f32;
        let mut drawn = puppet.draw(draw, &poses, &shown, skin, tint, seconds, plane);
        if let Some(mut legs) = legs {
            if let Some(plane) = plane {
                plane.cut(&mut legs);
            }
            let sprite = format!("{MOD_ID}:{}", model.texture(skin, false));
            if !draw.model_part(&legs, &sprite, tint) {
                drawn = Err(format!("no picture {sprite}"));
            }
        }
        draw.pop();
        drawn
    }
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
        let clip = if look.clip == "bridge" {
            "chase"
        } else {
            look.clip.as_str()
        };
        Some(Part {
            clip: model.clip(clip)?,
            time: look.still.map_or_else(
                || match clip {
                    "walk" | "chase" => Time::Steps,
                    _ => Time::Since(look.since),
                },
                Time::At,
            ),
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
            Time::Steps => {
                // Both clips have different stride lengths and periods. A full
                // Postman gait covers roughly two blocks walking, 2.6 running.
                let pace = match (model.id, clip.name) {
                    ("krampus_postman", "walk") => 2.0 / 1.2,
                    ("krampus_postman", "chase") => 2.6 / 0.6,
                    _ => model.pace,
                };
                f64::from(walked * model.pace / pace)
            }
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
            feet: None,
            walked: if model.id == "krampus_sack" {
                0.
            } else {
                (mob % 97) as f32
            },
            model: model.id,
            yaw: None,
            at: None,
            red: false,
            struck: None,
            tracked_eyes: None,
        }
    }

    // Feet advance by horizontal travel, even when the server explicitly
    // selected walk or chase. A repeated shadow pass cannot add a step.
    fn stride(&mut self, at: [f64; 3], ticks: f64, pace: f32) {
        if let Some(last) = self.feet
            && ticks > self.drawn
            && ticks - self.drawn <= 5.
            && pace > 0.
        {
            let d = (at[0] - last[0]).hypot(at[2] - last[2]);
            if d < 1.6 {
                self.walked += d as f32 / pace;
            }
        }
        self.feet = Some(at);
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

/// Adds a clip to what a mob does. A part that either of them hides stays hidden.
fn put_over(poses: &mut [Pose], clips: &[Moves], clip: usize, seconds: f32) {
    for (bone, channels) in clips.get(clip).into_iter().flatten() {
        for channel in channels {
            let Some(by) = channel.sample(seconds, 1.0) else {
                continue;
            };
            let pose = &mut poses[*bone];
            match channel.target {
                AnimationTarget::Position => pose.at = [0, 1, 2].map(|i| pose.at[i] + by[i]),
                AnimationTarget::Rotation => pose.turn = [0, 1, 2].map(|i| pose.turn[i] + by[i]),
                AnimationTarget::Scale => {
                    pose.size = [0, 1, 2].map(|i| pose.size[i] * (1.0 + by[i]))
                }
                _ => {}
            }
        }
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
    /// Full light that goes on and off in one of a few rhythms.
    Blinks(usize),
}

/// Light level from which a glowing face outshines the shadows on it: crystals do, ice doesn't.
const STRONG: u8 = 10;
/// Lights that blink in their own rhythm.
const RHYTHMS: usize = 4;

impl Puppet {
    fn new(model: &'static Model) -> Self {
        let mut faces: Vec<(Paper, Light, Vec<(Quad, [[f32; 2]; 4])>)> = Vec::new();
        for quad in model.mesh() {
            let paint = &model.paints[quad.paint];
            let whole = quad.pixels.map(|p| p.map(|v| v / mcc_models::TILE));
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
                Glow::Blink(tile) => {
                    put(Paper::Glow, Light::Blinks(quad.cube % RHYTHMS), glow(tile))
                }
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
    fn draw(
        &self,
        draw: &mut dyn BlockEntityDrawContext,
        poses: &[Pose],
        shown: &[bool],
        skin: usize,
        tint: u32,
        seconds: f32,
        plane: Option<crossing::Plane>,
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
                Light::Blinks(rhythm) if !blinks(rhythm, seconds) => continue,
                Light::Full | Light::Blinks(_) => draw.unlit(true),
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
            // The same baked sheet draws every Krampus. Only cut a temporary copy.
            let mut cut;
            let tree = if let Some(plane) = plane {
                cut = sheet.tree.clone();
                plane.cut(&mut cut);
                &cut
            } else {
                &sheet.tree
            };
            if !draw.model_part(tree, &sprite, tint) {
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

pub fn portals(host: &dyn ClientHost, event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
    use mod_api::{WorldDepth, WorldQuad};
    let paths: Vec<_> = stage()
        .looks
        .iter()
        .filter_map(|(&id, l)| Some((id, l.into_tear?)))
        .collect();
    for (id, path) in paths {
        let Some([_, y, _]) = host.entity(id).and_then(|e| e.position(host)) else {
            continue;
        };
        let t = (event.view.game_time as f64 - path.start as f64) as f32 + event.view.partial_tick;
        let at = [path.center[0] as f64, y, path.center[1] as f64];
        let quads = crate::tear::quads(
            at,
            ((t + 18.) / 16.).min((29. - t) / 7.),
            t / 20.,
            path.plane_yaw,
        );
        let faces: Vec<_> = quads
            .iter()
            .flat_map(|&([a, b, c, d], color)| {
                [[a, b, c, d], [d, c, b, a]].map(|q| WorldQuad::new(q, color, WorldDepth::Tested))
            })
            .collect();
        let _ = event.draw.quads(&faces);
    }
}

#[cfg(test)]
mod stride_tests {
    use super::*;
    #[test]
    fn only_actual_travel_advances_the_feet() {
        let model = Model::find("krampus_postman").unwrap();
        for (name, distance, duration) in [("walk", 2., 1.2), ("chase", 2.6, 0.6)] {
            let part = Part {
                clip: model.clip(name).unwrap(),
                time: Time::Steps,
            };
            let mut act = Act::new(model, part, 0, 0.);
            for (tick, x) in [
                (0., 0.),
                (1., 0.),
                (2., distance / 2.),
                (2., distance / 2.),
                (3., distance),
                (4., 17.),
                (5., 17.),
            ] {
                act.stride([x, 0., 0.], tick, model.pace);
                act.drawn = tick;
            }
            assert!((part.seconds(model, 5., act.walked) - duration).abs() < 0.001);
        }
    }
}
