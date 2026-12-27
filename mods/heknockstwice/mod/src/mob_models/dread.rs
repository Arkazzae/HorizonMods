//! Player-local peripheral cues. No sampled world colour, no extra depth copy.
use crate::{MOD_ID, nbt, realm};
use mod_api::{
    AttachmentCodec, AttachmentType, CameraShakeEvent, ClientHost, Compound, Holder, Identifier,
    PipelineBlend, PlayerRef, RegisterRenderPipelinesEvent, RenderLevelStage,
    RenderLevelStageEvent, RenderPipeline, ServerHost, Tag, WorldDepth,
};
use std::sync::Mutex;

// Only the carrier and timing go to the client. The return ticket stays on the server.
static MOMENT: AttachmentType<[i64; 3]> = AttachmentType {
    namespace: MOD_ID,
    name: "moment",
    default: || [0; 3],
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |v| {
            Ok(Compound::from([
                ("carrier".into(), Tag::Long(v[0])),
                ("time".into(), Tag::Long(v[1])),
                ("preview".into(), Tag::Long(v[2])),
            ]))
        },
        decode: |d| {
            Ok([
                nbt::long(d, "carrier")?,
                nbt::long(d, "time")?,
                nbt::long(d, "preview").unwrap_or(0),
            ])
        },
    }),
};
pub fn moment(host: &mut dyn ServerHost, p: PlayerRef, carrier: Option<u32>, time: i64) {
    let _ = MOMENT.set(
        host,
        Holder::Player(p.uuid()),
        [carrier.map_or(0, |id| i64::from(id) + 1), time, 0],
    );
}

pub fn preview(host: &mut dyn ServerHost, p: PlayerRef, end: i64, now: i64) {
    let _ = MOMENT.set(host, Holder::Player(p.uuid()), [0, end, now.max(1)]);
}
pub fn clock(host: &mut dyn ClientHost, p: PlayerRef) -> Option<(i64, i64)> {
    let [carrier, end, preview] = MOMENT.get_existing(host, Holder::Player(p.uuid())).ok()??;
    (carrier == 0 && end > 0).then_some((end, preview))
}
#[derive(Default, Clone, Copy)]
struct Cue {
    pressure: f32,
    knock: f32,
    watch: f32,
    overhead: f32,
    cover: f32,
    danger: f32,
    side: f32,
    reduced: bool,
}
impl Cue {
    fn visible(self) -> bool {
        self.pressure > 0.005
            || self.watch > 0.005
            || self.cover.abs() > 0.005
            || self.danger > 0.005
            || self.knock > 0.005
    }
    fn ease(self, mut next: Self) -> Self {
        let drift = |a: f32, b: f32| a + (b - a) * if b > a { 0.24 } else { 0.13 };
        next.pressure = drift(self.pressure, next.pressure);
        next.watch = drift(self.watch, next.watch);
        next.overhead = drift(self.overhead, next.overhead);
        next.side = drift(self.side, next.side);
        next
    }
}
static FRAME: Mutex<[Cue; 2]> = Mutex::new(
    [Cue {
        pressure: 0.,
        knock: 0.,
        watch: 0.,
        overhead: 0.,
        cover: 0.,
        danger: 0.,
        side: 0.,
        reduced: false,
    }; 2],
);
pub fn reset() {
    *FRAME.lock().unwrap() = Default::default();
}
fn impact(age: i64) -> f32 {
    let hit = |tick| match age - tick {
        0 => 1.,
        1 => 0.76,
        2 => 0.39,
        3 => 0.22,
        4 => 0.11,
        _ => 0.,
    };
    0.74 * hit(14) + hit(23)
}
fn deadline(left: i64) -> f32 {
    if left <= 0 {
        return 0.;
    }
    ((1200 - left) as f32 / 1200.).clamp(0., 1.)
}
fn read(host: &mut dyn ClientHost) -> Option<Cue> {
    let choice = host.setting_choice("dread").unwrap_or(0);
    if choice == 2 {
        return None;
    }
    let mut next = Cue {
        reduced: choice == 1,
        ..Default::default()
    };
    let p = host.local_player()?;
    let e = p.entity();
    if p.is_spectator(host) == Some(true) || e.is_alive(host) == Some(false) {
        return None;
    }
    let level = host.client_session().client_level()?;
    let now = level.game_time(host)?;
    let dimension = level.dimension().id(host)?;
    let [rider, when, _] = MOMENT
        .get_existing(host, Holder::Player(p.uuid()))
        .ok()
        .flatten()
        .unwrap_or_default();
    if realm::is_realm(&dimension) {
        if rider == 0 && when > 0 {
            next.danger = deadline(when - now);
        }
        return Some(next);
    }
    if dimension != "minecraft:overworld" {
        return None;
    }
    let eye = e.eye_position(host)?;
    let look = e.view_vector(host)?;
    let mut distance = 22.;
    let stage = super::stage();
    for (&id, actor) in &stage.looks {
        let Some(at) = host.entity(id).and_then(|entity| entity.position(host)) else {
            continue;
        };
        let [x, y, z] = [0, 1, 2].map(|i| at[i] - eye[i]);
        let d = x.hypot(z).hypot(y + 2.);
        let age = now - actor.since;
        let carrying = rider == i64::from(id) + 1 && (0..=80).contains(&(now - when));
        if carrying {
            let time = (now - when) as f32;
            next.cover = if actor.skin == "postman" {
                (time / 9.).min(1.)
            } else {
                -(0.53 + time * 0.47 / 19.).min(1.)
            };
        }
        let window = matches!(actor.clip.as_str(), "post_window" | "post_hang");
        // Only respond once the player looks straight at the window.
        if !carrying
            && !window
            && !(actor.skin == "sack" && actor.clip == "walk")
            && !matches!(
                actor.clip.as_str(),
                "chase"
                    | "sack_reach"
                    | "sack_rise"
                    | "sack_lift"
                    | "sack_lower"
                    | "sack_brace"
                    | "sack_tuck"
                    | "bridge"
                    | "attack"
                    | "post_glass"
                    | "post_wall"
                    | "post_pillar"
                    | "post_roof"
            )
        {
            continue;
        }
        if d >= distance {
            continue;
        }
        distance = d;
        let facing =
            ((look[0] * x + look[1] * (y + 2.) + look[2] * z) / d.max(0.01)).clamp(0., 1.) as f32;
        let near = (1. - (d as f32 - 2.) / 20.).clamp(0., 1.);
        next.side = ((x * look[2] - z * look[0]) / d.max(0.1)).clamp(-1., 1.) as f32;
        next.pressure = if window {
            0.
        } else {
            near * (0.6 + 0.4 * facing)
        };
        next.watch = 0.;
        next.overhead = 0.;
        next.knock = 0.;
        match actor.clip.as_str() {
            "post_glass" => next.knock = near * impact(age),
            "post_window" | "post_hang" if facing > 0.96 => {
                next.watch = near * facing * ((age as f32 - 11.) / 27.).clamp(0., 1.)
            }
            "post_wall" | "post_pillar" | "post_roof" => next.overhead = near,
            _ => {}
        }
    }
    Some(next)
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(next) = read(host) else {
        reset();
        return;
    };
    let mut frame = FRAME.lock().unwrap();
    *frame = [frame[1], frame[1].ease(next)];
}

pub fn shake(e: &mut CameraShakeEvent<'_>) {
    let [a, b] = *FRAME.lock().unwrap();
    if b.reduced {
        return;
    }
    let kick = a.knock + (b.knock - a.knock) * e.partial;
    e.shake.pitch += kick * 0.52;
    e.shake.roll -= kick * 0.23;
}

fn id() -> Identifier {
    Identifier::parse("heknockstwice:dread").unwrap()
}
pub fn register(e: &mut RegisterRenderPipelinesEvent<'_>) {
    e.pipelines.push(
        RenderPipeline::new(
            id(),
            id(),
            PipelineBlend::Translucent,
            WorldDepth::ThroughWalls,
        )
        .reads_buffer("dread", 48)
        .optional(),
    );
}

pub fn draw(host: &dyn ClientHost, e: &mut RenderLevelStageEvent<'_>) {
    if e.stage != RenderLevelStage::AfterLevel {
        return;
    }
    let [a, b] = *FRAME.lock().unwrap();
    let blink = if host.setting_choice("dread").unwrap_or(0) == 0 {
        crate::visions::eyelids()
    } else {
        0.
    };
    if blink == 0. && !a.visible() && !b.visible() {
        return;
    }
    let Ok(p) = host.render_assets().render_pipeline(&id()) else {
        return;
    };
    let blend = |x, y| x + (y - x) * e.view.partial_tick;
    let gain = if b.reduced { 0.33 } else { 1. };
    let time = (e.view.game_time.rem_euclid(12000) as f32 + e.view.partial_tick) / 20.;
    let values = [
        gain * blend(a.pressure, b.pressure),
        gain * blend(a.knock, b.knock),
        gain * blend(a.watch, b.watch),
        gain * blend(a.overhead, b.overhead),
        gain * blend(a.cover, b.cover),
        gain * blend(a.danger, b.danger),
        time,
        b.side,
        blink,
        0.,
        0.,
        0.,
    ];
    let bytes = values.map(f32::to_le_bytes);
    if e.draw
        .write_pipeline_buffer(p, 0, 0, bytes.as_flattened())
        .is_ok()
    {
        let _ = e.draw.pipeline_screen(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separated_knocks() {
        let peaks: Vec<_> = (0..45).filter(|&t| impact(t) > impact(t - 1)).collect();
        assert_eq!(peaks, [14, 23]);
        assert_eq!(impact(21), 0.);
    }
    #[test]
    fn only_the_last_minute() {
        assert_eq!(deadline(8400), 0.);
        assert_eq!(deadline(1200), 0.);
        assert_eq!(deadline(600), 0.5);
        assert!(deadline(1) > 0.99);
        assert_eq!(deadline(0), 0.);
    }
    #[test]
    fn a_departed_hunter_leaves_no_permanent_overlay() {
        let mut c = Cue {
            pressure: 1.,
            knock: 1.,
            watch: 1.,
            cover: 1.,
            ..Default::default()
        };
        for _ in 0..45 {
            c = c.ease(Cue::default());
        }
        assert!(!c.visible());
    }
}
