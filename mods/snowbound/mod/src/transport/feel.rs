//! What rides look and sound like on this client: snow from under the runners, tracks, sounds, and the driver's
//! camera. `crate::physics` decides what there is to see and hear, here it becomes the game's.

use std::{
    collections::HashMap,
    f64::consts::PI,
    sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError},
};

use crate::physics::{
    Feel, Foot, Fx, Hum, Kind, Look, Puff, RUNNER, Saddle, Scene, Smooth, Surface, Tracks, Vehicle,
};
use crate::rng::hash_pos;
use mod_api::{
    BlockState, CameraShakeEvent, ClientHost, ComputeFovModifierEvent, LevelRef, ParticleKey,
    ParticleOptions, Registrar, SoundAttenuation, SoundEffects, SoundPlay, SoundRef, SoundSource,
    SoundState, SubmitCustomGeometryEvent, WorldDepth, WorldQuad,
};

use super::{
    client::{Client, client},
    ground::Ground,
};

/// The blue of a shadow in snow.
const SHADE: u32 = 0x27314d;
/// Ticks a sound takes to reach a new loudness, and to go away.
const GLIDE: u32 = 3;
const FADE: u32 = 8;
/// In a blizzard the bells are heard this many times farther, so that a team finds itself.
const BELLS_IN_STORM: f64 = 8.0;

struct Particles {
    block: ParticleKey,
    cloud: ParticleKey,
    flake: ParticleKey,
    lump: ParticleKey,
    splash: ParticleKey,
    breath: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();

pub(super) fn register(registrar: &mut dyn Registrar) {
    let mut key = |name: &str| registrar.particle_key(&format!("minecraft:{name}"));
    let _ = PARTICLES.set(Particles {
        block: key("block"),
        cloud: key("poof"),
        flake: key("snowflake"),
        lump: key("item_snowball"),
        splash: key("splash"),
        breath: key("white_smoke"),
    });
}

/// A sound that goes on.
struct Playing {
    sound: SoundRef,
    volume: f64,
    pitch: f64,
    /// The ground it was started on: snow, ice and stone sound different.
    ground: Surface,
}

/// One ride in sight.
struct Seen {
    fx: Fx,
    smooth: Smooth,
    /// How far over its feet it is drawn, in the last tick and now.
    lift: [f64; 2],
    playing: [Option<Playing>; Hum::ALL.len()],
    last: Option<[f64; 3]>,
    /// Still there in this tick.
    fresh: bool,
}

#[derive(Default)]
struct Stage {
    level: Option<LevelRef>,
    rides: HashMap<u32, Seen>,
    tracks: Tracks,
    /// The driver's own camera, in the last tick and now.
    feel: Option<[Feel; 2]>,
    quads: Vec<WorldQuad>,
    crumbs: HashMap<BlockState, Option<(String, i32)>>,
}

static STAGE: LazyLock<Mutex<Stage>> = LazyLock::new(Mutex::default);

/// The level this client shows. Apart from the stage: the server's thread asks for it too.
static HERE: Mutex<Option<LevelRef>> = Mutex::new(None);

pub(super) fn is_here(level: LevelRef) -> bool {
    *HERE.lock().unwrap_or_else(PoisonError::into_inner) == Some(level)
}

fn stage() -> MutexGuard<'static, Stage> {
    STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How far above its feet a driver and their ride are drawn, in blocks.
pub(super) fn lift(body: u32, partial: f32) -> f64 {
    stage().rides.get(&body).map_or(0.0, |ride| {
        ride.lift[0] + (ride.lift[1] - ride.lift[0]) * f64::from(partial)
    })
}

/// Everything ridden in sight: whose body, and how it looks.
fn looks(client: &Client, host: &dyn ClientHost) -> Vec<(u32, Look)> {
    let mut looks = Vec::new();
    let driven = client.drivers.iter().filter_map(|(&body, driving)| {
        let bells = driving.vehicle() == Vehicle::Reindeer && driving.saddle() == Saddle::Festive;
        Some((body, client.seen.get(&body)?.now, driving.vehicle(), bells))
    });
    let loose = client
        .loose
        .iter()
        .map(|(&mount, (told, vehicle, _))| (mount, *told, *vehicle, false));
    for (body, told, vehicle, bells) in driven.chain(loose) {
        let Some(at) = host.entity(body).and_then(|e| e.position(host)) else {
            continue;
        };
        looks.push((
            body,
            Look {
                craft: vehicle,
                bells,
                surface: told.ground(),
                at,
                heading: told.heading.into(),
                speed: told.speed.into(),
                steer: told.steer.into(),
                airborne: told.flies(),
                brake: told.brake.into(),
                pulls: told.pulls(),
                landed: told.landed.into(),
                bumped: told.bumped.into(),
                jumped: told.jumped(),
            },
        ));
    }
    looks
}

/// Belongs to `client_tick_post`, after the rides themselves.
pub(super) fn tick(host: &mut dyn ClientHost) {
    let local = host.local_player().map(|p| p.entity());
    let level = local.and_then(|me| me.level(host));
    *HERE.lock().unwrap_or_else(PoisonError::into_inner) = level;
    let mut stage = stage();
    if stage.level != level {
        // another dimension: nothing there has to do with what was here
        for ride in stage.rides.values_mut() {
            ride.hush(host, 0);
        }
        *stage = Stage {
            level,
            ..Stage::default()
        };
    }
    let (Some(level), Some(me)) = (level, local) else {
        return;
    };
    let Some(eye) = me.position(host) else { return };
    let looks = looks(&client(), host);
    let storm = level.weather(host).map_or(0.0, |(rain, _)| f64::from(rain));

    let stage = &mut *stage;
    for ride in stage.rides.values_mut() {
        ride.fresh = false;
    }
    let mut feel = stage
        .feel
        .take()
        .map_or_else(|| [Feel::new(); 2], |[_, now]| [now, now]);
    let mut own = false;
    for (body, mut look) in looks {
        let feet = look.at;
        let ride = stage.rides.entry(body).or_insert_with(|| Seen {
            fx: Fx::new(hash_pos(24, body as i32, 0, 0)),
            smooth: Smooth::new(feet[1]),
            lift: [0.0; 2],
            playing: Default::default(),
            last: None,
            fresh: true,
        });
        ride.fresh = true;
        let moved = ride
            .last
            .replace(feet)
            .map_or([0.0; 3], |last| [0, 1, 2].map(|i| feet[i] - last[i]));
        let lift = ride.smooth.step(feet[1], look.airborne);
        ride.lift = [ride.lift[1], lift];
        look.at[1] += lift;

        let mine = me.id() == body;
        let scene = ride.fx.step(&look);
        ride.listen(host, &scene, &look, mine, storm);
        let ground = Ground::new(&*host, level, feet);
        marks(&mut stage.tracks, body, &look, feet, moved, &ground);
        let crumbs = ground.crumbs(feet);
        drop(ground);
        if (feet[0] - eye[0]).hypot(feet[2] - eye[2]) < 64.0 {
            puffs(host, &scene.puffs, crumbs, &mut stage.crumbs);
        }
        if mine {
            own = true;
            feel[1].step(look.speed.abs(), look.steer, look.landed, look.bumped);
        }
    }
    if !own {
        feel[1].step(0.0, 0.0, 0.0, 0.0);
    }
    stage.feel = Some(feel);
    stage.rides.retain(|&body, ride| {
        if !ride.fresh {
            ride.hush(host, FADE);
            stage.tracks.lift(body);
        }
        ride.fresh
    });

    if stage.tracks.is_empty() {
        stage.quads.clear();
        return;
    }
    let ground = Ground::new(&*host, level, eye);
    stage.tracks.age(storm, |x, y, z| {
        ground
            .snow(x, y, z)
            .is_some_and(|snow| (snow - y).abs() < 0.05)
    });
    let quads = stage.tracks.seen(eye);
    stage.quads = quads
        .map(|(corners, dark)| {
            WorldQuad::new(
                corners,
                ((dark * 255.0) as u32).min(255) << 24 | SHADE,
                WorldDepth::Tested,
            )
        })
        .collect();
}

/// Grooves behind a sled, prints behind the animals.
fn marks(
    tracks: &mut Tracks,
    body: u32,
    look: &Look,
    feet: [f64; 3],
    moved: [f64; 3],
    ground: &Ground<'_>,
) {
    let vehicle = look.craft;
    if look.airborne || look.surface == Surface::Water {
        tracks.lift(body);
        return;
    }
    let snow = |x: f64, z: f64| ground.snow(x, feet[1], z);
    let place = |left: f64, front: f64| {
        let [x, _, z] = look.place([left, 0.0, front]);
        [x, z]
    };
    if !vehicle.astride() {
        let deep = look.surface == Surface::Powder;
        for (runner, side) in [RUNNER, -RUNNER].into_iter().enumerate() {
            tracks.groove(body, runner, place(side, -0.7), deep, snow);
        }
    }
    let way = moved[0].hypot(moved[2]);
    if way > 2.0 || !vehicle.alive() {
        return;
    }
    let (foot, front) = match vehicle {
        Vehicle::Reindeer => (Foot::Hoof, 0.0),
        Vehicle::DogSled => (Foot::Paw, 2.6),
        _ => (Foot::Hoof, 3.25),
    };
    let apart = if foot == Foot::Paw { 0.44 } else { 0.2 };
    tracks.feet(
        body,
        way,
        foot,
        look.heading,
        |right| place(if right { -apart } else { apart }, front),
        snow,
    );
}

fn puffs(
    host: &mut dyn ClientHost,
    puffs: &[Puff],
    under: Option<(BlockState, [i32; 3])>,
    known: &mut HashMap<BlockState, Option<(String, i32)>>,
) {
    let Some(particles) = PARTICLES.get() else {
        return;
    };
    let crumb = under.and_then(|(state, pos)| {
        let look = known.entry(state).or_insert_with(|| {
            let sprites = host.block_sprites(&[state]).pop().flatten()?;
            let face = sprites.sides.into_iter().flatten().next()?;
            Some((face.texture, face.tint_index))
        });
        let (sprite, tint) = look.clone()?;
        let tint = if tint < 0 {
            None
        } else {
            host.block_tint_color(state, tint, pos)
        };
        Some((sprite, tint.unwrap_or(0xff_ffff)))
    });
    for puff in puffs {
        let options = match (puff.kind, &crumb) {
            (Kind::Chip, Some((sprite, tint))) => {
                ParticleOptions::block(particles.block, sprite.clone(), *tint)
            }
            (Kind::Chip, None) => continue,
            (Kind::Cloud, _) => ParticleOptions::simple(particles.cloud),
            (Kind::Flake, _) => ParticleOptions::simple(particles.flake),
            (Kind::Lump, _) => ParticleOptions::simple(particles.lump),
            (Kind::Splash, _) => ParticleOptions::simple(particles.splash),
            (Kind::Breath, _) => ParticleOptions::simple(particles.breath),
        };
        host.add_particle(&options, puff.at, puff.vel);
    }
}

fn tone(hum: Hum) -> SoundEffects {
    match hum {
        Hum::Wind => SoundEffects {
            lowpass: 5000.0,
            ..SoundEffects::NONE
        },
        _ => SoundEffects::NONE,
    }
}

impl Seen {
    /// Starts, turns and ends the sounds of a ride. The driver's own play at their ears: from a place in the world they
    /// would jump from side to side with every tick.
    fn listen(
        &mut self,
        host: &dyn ClientHost,
        scene: &Scene,
        look: &Look,
        mine: bool,
        storm: f64,
    ) {
        let from = [look.at[0], look.at[1] + 0.5, look.at[2]];
        let play = |event: &str, volume: f64, pitch: f64| {
            let source = if mine {
                SoundSource::Players
            } else {
                SoundSource::Neutral
            };
            let mut sound = SoundPlay::at(event, source, from)
                .with_volume(volume as f32)
                .with_pitch(pitch as f32);
            if mine {
                (sound.relative, sound.attenuation, sound.position) =
                    (true, SoundAttenuation::None, [0.0; 3]);
            }
            sound
        };
        for cue in &scene.cues {
            let _ = host.play_local_sound(&play(cue.event, cue.volume, cue.pitch), 0);
        }
        for ((hum, level), playing) in Hum::ALL.into_iter().zip(scene.hums).zip(&mut self.playing) {
            let far = if hum == Hum::Bells && !mine && storm > 0.5 {
                BELLS_IN_STORM
            } else {
                1.0
            };
            let volume = if hum.own() && !mine {
                0.0
            } else {
                level.volume * far
            };
            let over = |p: &Playing| {
                p.sound
                    .state(host)
                    .is_none_or(|state| state == SoundState::Stopped)
            };
            if playing.as_ref().is_some_and(|p| {
                volume < 0.02 || over(p) || hum.event(p.ground) != hum.event(look.surface)
            }) && let Some(old) = playing.take()
            {
                old.sound.fade(host, 0.0, FADE);
            }
            if volume < 0.02 {
                continue;
            }
            match playing {
                Some(p) => {
                    if (p.volume - volume).abs() > 0.03 {
                        p.volume = volume;
                        p.sound.fade(host, volume as f32, GLIDE);
                    }
                    if (p.pitch - level.pitch).abs() > 0.01 {
                        p.pitch = level.pitch;
                        p.sound.set_pitch(host, level.pitch as f32);
                    }
                    if !mine {
                        p.sound.set_position(host, from);
                    }
                }
                None => {
                    let sound = play(hum.event(look.surface), 0.02, level.pitch)
                        .looping(0)
                        .with_effects(tone(hum));
                    *playing = host.play_local_sound(&sound, 0).map(|sound| {
                        sound.fade(host, volume as f32, GLIDE);
                        Playing {
                            sound,
                            volume,
                            pitch: level.pitch,
                            ground: look.surface,
                        }
                    });
                }
            }
        }
    }

    fn hush(&mut self, host: &dyn ClientHost, ticks: u32) {
        for playing in self.playing.iter_mut().filter_map(Option::take) {
            if ticks == 0 {
                playing.sound.stop(host);
            } else {
                playing.sound.fade(host, 0.0, ticks);
            }
        }
    }
}

/// The tracks. Belongs to `submit_custom_geometry`.
pub(super) fn draw(event: &mut SubmitCustomGeometryEvent<'_>) {
    let stage = stage();
    if !stage.quads.is_empty() {
        let _ = event.draw.quads(&stage.quads);
    }
}

/// Belongs to `camera_shake`: the game turns it down for whoever asked it to.
pub fn shake(event: &mut CameraShakeEvent<'_>) {
    let Some([before, now]) = stage().feel else {
        return;
    };
    let mix = |a: f64, b: f64| (a + (b - a) * f64::from(event.partial)) as f32;
    // the engine turns the world, not the camera
    event.shake.roll -= mix(before.lean, now.lean);
    event.shake.pitch += mix(before.nod, now.nod);
}

/// Belongs to `compute_fov_modifier`.
pub fn widen(event: &mut ComputeFovModifierEvent<'_>) {
    if let Some([_, now]) = stage().feel {
        event.modifier *= now.wide as f32;
    }
}

/// How far a heading has turned, the short way, in degrees of the game's yaw.
pub(super) fn turned(from: f64, to: f64) -> f64 {
    -((to - from + PI).rem_euclid(2.0 * PI) - PI).to_degrees()
}
