//! What a warm land does around the player of this client: wind that pushes, blown sand and leaves, whirls and sounds.
use crate::warm::{Moment, Sky, Warm, devils, front::Kind, smooth};
use mod_api::{
    ClientHost, Heightmap, LevelRef, ParticleKey, ParticleOptions, Registrar, SoundPlay, SoundRef, SoundSource, SoundState,
};
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::sync::OnceLock;

/// Blocks a tick that a full wind adds on the ground. Friction leaves a little more than twice as much.
const PUSH: f64 = 0.0085;
const SIDE_ROOM: f64 = 13.;
/// Grains keep this far from the line of the wind through the eye.
const CLEAR: f64 = 1.8;
/// Whirls farther away than this are not drawn.
const SIGHT: f64 = 120.;
const SAND: [u32; 2] = [0xa8_8450, 0xa4_5c30];
const LIT_SAND: [u32; 2] = [0x6e_4827, 0x5e_341f];
const LEAVES: [[f32; 4]; 3] = [[0.25, 0.55, 0.14, 1.], [0.34, 0.63, 0.19, 1.], [0.19, 0.44, 0.12, 1.]];
/// Turns the lift of a whirl into a hop of one and a half blocks.
const HOP: f64 = 3.1;
/// Ticks in which a sound follows the weather.
const GLIDE: u32 = 12;
const SOUNDS: [&str; 3] = ["weatherfront:weather.sand", "weatherfront:weather.downpour", "weatherfront:weather.gale"];

struct Keys {
    trail: ParticleKey,
    leaves: ParticleKey,
    steam: ParticleKey,
}
static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut key = |name: &str| r.particle_key(&format!("minecraft:{name}"));
    let _ = KEYS.set(Keys { trail: key("trail"), leaves: key("tinted_leaves"), steam: key("campfire_cosy_smoke") });
}

struct Playing {
    sound: SoundRef,
    volume: f32,
}

#[derive(Default)]
pub struct Outdoors {
    sky: Sky,
    known: bool,
    /// How much of the sand here is red.
    pub red: f32,
    playing: [Option<Playing>; 3],
    dice: u64,
    /// Under the open sky, eased, for the sounds.
    open: f32,
    /// Where each whirl stood a tick ago and where it stands now.
    stands: HashMap<u32, [devils::Stand; 2]>,
}

impl Outdoors {
    pub fn sky(&self) -> Sky {
        self.sky
    }

    /// How much open sky is over the player.
    pub fn open(&self) -> f32 {
        self.open
    }

    fn unit(&mut self) -> f64 {
        self.dice = self.dice.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        (self.dice >> 40) as f64 / (1u64 << 24) as f64
    }
    fn within(&mut self, reach: f64) -> f64 {
        (self.unit() * 2. - 1.) * reach
    }

    /// The land changes a little with every tick, although the host only tells of it once a second.
    pub fn hear(&mut self, told: Sky) {
        let mut lands = self.sky.lands;
        if self.known {
            lands.ease(told.lands, 0.008);
        } else {
            lands = told.lands;
            self.known = true;
        }
        self.sky = Sky { lands, ..told };
    }

    pub fn tick(&mut self, host: &mut dyn ClientHost, level: LevelRef, warm: Warm, now: Moment, rain: f32) -> Option<()> {
        let player = host.local_player()?;
        let body = player.entity();
        let at = body.position(host)?;
        let eye = body.eye_position(host)?;
        let column = [at[0], at[2]].map(|v| v.floor() as i32);
        let top = top(host, column)?;
        let open = f64::from(top) <= eye[1] + 0.5;
        self.open += (f32::from(open) - self.open) * 0.12;
        self.listen(host, warm);
        if warm.dry <= 0. && self.sky.lands.tropic <= 0. {
            return None;
        }
        if now.game as i64 % 20 == 0 {
            let ground = name(host, level, [column[0], top - 1, column[1]]);
            if let Some(red) = redness(&ground) {
                self.red += (red - self.red) * 0.4;
            }
        }
        let watches = player.is_spectator(host) != Some(false);
        if open && !watches && body.is_in_water(host) != Some(true) && !host.local_is_flying() {
            let force = if body.is_shift_key_down(host) == Some(true) { 0.4 } else { 1. };
            // In the air nothing holds the player back, so the wind would carry them off.
            let force = force * PUSH * if host.local_is_on_ground() { 1. } else { 0.22 };
            let wind = warm.wind.map(|v| f64::from(v) * force);
            if wind[0].hypot(wind[1]) > 0.0004
                && let Some([x, y, z]) = body.velocity(host)
            {
                host.set_local_player_velocity([x + wind[0], y, z + wind[1]]);
            }
        }
        // Rain holds the dust down, so a cyclone raises none.
        if warm.rain < 0.05 && (warm.sand > 0.05 || (warm.dry > 0. && warm.blows() > 0.1)) {
            self.sand(host, eye, warm);
        }
        if self.sky.front.is_some_and(|f| f.kind != Kind::Sand) && warm.blows() > 0.25 {
            self.leaves(host, eye, warm);
        }
        if warm.steam > 0.05 {
            self.steam(host, level, at, warm);
        }
        if warm.dry > 0. {
            self.settle(host, level, at, warm, now, rain);
            self.toss(host, at, warm, now, rain, !watches);
        } else {
            self.stands.clear();
        }
        Some(())
    }

    fn sand(&mut self, host: &mut dyn ClientHost, eye: [f64; 3], warm: Warm) {
        let Some(keys) = KEYS.get() else { return };
        let wind = warm.blows().max(0.01);
        let [x, z] = warm.wind.map(|v| f64::from(v / wind));
        // Skyreach drags its own sand through the air, so there the grains are only the coarse part.
        let most = if host.shader_pack_active() { 13. } else { 24. };
        let count = (2. + most * warm.sand.max(0.35 * wind)) as usize;
        for _ in 0..count {
            // Grains start upwind and fly past, most of them low over the ground.
            let (back, aside) = (4. + 10. * self.unit(), self.within(SIDE_ROOM));
            // One that passes right before the eye would cover half the screen.
            let aside = aside + CLEAR.copysign(aside);
            let start = [eye[0] - x * back - z * aside, eye[1] - 1.6 + 5. * self.unit().powi(2), eye[2] - z * back + x * aside];
            let Some(ground) = top(host, [start[0].floor() as i32, start[2].floor() as i32]) else { continue };
            let low = f64::from(ground) + 0.05 + 3.2 * self.unit().powi(3);
            let start = [start[0], start[1].max(low), start[2]];
            let ticks = 12. + 10. * self.unit();
            let way = ticks * (0.75 + 0.5 * self.unit()) * (0.6 + 0.4 * f64::from(wind));
            let end = [start[0] + x * way, start[1] + self.within(0.7), start[2] + z * way];
            // Nothing stops a grain on its way, so it only sets out where no wall, hill or roof stands in it.
            let free = |share: f64| {
                let at: [f64; 3] = std::array::from_fn(|i| start[i] + (end[i] - start[i]) * share);
                top(host, [at[0].floor() as i32, at[2].floor() as i32]).is_some_and(|t| f64::from(t) <= at[1] + 0.8)
            };
            if ![0.25, 0.5, 0.75, 1.].into_iter().all(free) {
                continue;
            }
            let tint = self.tint(host);
            host.add_particle(&ParticleOptions::trail(keys.trail, end, tint, ticks as i32), start, [0.; 3]);
        }
    }

    fn tint(&mut self, host: &dyn ClientHost) -> u32 {
        // Skyreach lights grains by itself. In the plain colour they look like snow there.
        let colors = if host.shader_pack_active() { LIT_SAND } else { SAND };
        let color = colors[usize::from(self.unit() < f64::from(self.red))];
        let shade = 0.82 + 0.3 * self.unit();
        let part = |shift: u32| (f64::from(color >> shift & 255) * shade).min(255.) as u32;
        part(16) << 16 | part(8) << 8 | part(0)
    }

    fn leaves(&mut self, host: &mut dyn ClientHost, eye: [f64; 3], warm: Warm) {
        let Some(keys) = KEYS.get() else { return };
        let wind = warm.blows();
        let count = f64::from(wind * 1.1) + self.unit();
        for _ in 0..count as usize {
            // Not right before the eye, and never high over the crowns that they come from.
            let (turn, away) = (self.unit() * TAU, 5. + 11. * self.unit());
            let at = [eye[0] + turn.cos() * away, eye[1] + 1. + 7. * self.unit(), eye[2] + turn.sin() * away];
            let crowns = top(host, [at[0].floor() as i32, at[2].floor() as i32]).map(f64::from);
            if crowns.is_none_or(|t| !(t..t + 9.).contains(&at[1])) {
                continue;
            }
            // Under the clouds of Skyreach the plain colours turn black.
            let lit = if host.shader_pack_active() { 1.7 } else { 1. };
            let color = LEAVES[(self.unit() * 3.) as usize % 3].map(|v| (v * lit).min(1.));
            let way = warm.wind.map(|v| f64::from(v) * (0.35 + 0.25 * self.unit()));
            host.add_particle(&ParticleOptions::colored(keys.leaves, color), at, [way[0], -0.05 + self.within(0.06), way[1]]);
        }
    }

    fn steam(&mut self, host: &mut dyn ClientHost, level: LevelRef, at: [f64; 3], warm: Warm) {
        // Skyreach draws it better.
        if host.shader_pack_active() || self.unit() > f64::from(warm.steam) * 0.9 {
            return;
        }
        let Some(keys) = KEYS.get() else { return };
        let place = [at[0] + self.within(22.), at[2] + self.within(22.)];
        let column = place.map(|v| v.floor() as i32);
        let Some(top) = top(host, column) else { return };
        let ground = name(host, level, [column[0], top - 1, column[1]]);
        if ground.contains("leaves") || ground.contains("grass") || ground.contains("mud") {
            host.add_particle(&ParticleOptions::simple(keys.steam), [place[0], f64::from(top) + 0.1, place[1]], [0., 0.018, 0.]);
        }
    }

    fn settle(&mut self, host: &dyn ClientHost, level: LevelRef, at: [f64; 3], warm: Warm, now: Moment, rain: f32) {
        let mut stands = HashMap::new();
        for devil in self.devils(at, now.game, warm, rain) {
            let [x, z] = devil.at.map(|v| v.floor() as i32);
            let Some(top) = top(host, [x, z]) else { continue };
            let on_sand = redness(&name(host, level, [x, top - 1, z])).is_some();
            let foot = f64::from(top);
            let was = self.stands.get(&devil.key).map_or(devils::Stand { foot, held: f32::from(on_sand) }, |s| s[1]);
            stands.insert(devil.key, [was, was.follow(foot, on_sand)]);
        }
        self.stands = stands;
    }

    fn devils(&self, at: [f64; 3], game: f64, warm: Warm, rain: f32) -> Vec<devils::Devil> {
        let busy = devils::busy(warm.sun, warm.blows(), rain.max(warm.rain));
        devils::near(self.sky.salt, [at[0], at[2]], game, busy, SIGHT)
    }

    /// The whirls around a place, each with its foot, at a part of a tick.
    pub fn whirls(&self, at: [f64; 3], game: f64, warm: Warm, rain: f32, part: f32) -> Vec<(devils::Devil, [f64; 3])> {
        let stands = |mut devil: devils::Devil| {
            let [was, now] = self.stands.get(&devil.key)?;
            let stand = was.between(*now, part);
            let away = (devil.at[0] - at[0]).hypot(devil.at[1] - at[2]) as f32;
            devil.force *= stand.held * smooth(SIGHT as f32, SIGHT as f32 - 25., away);
            (devil.force > 0.02).then_some((devil, [devil.at[0], stand.foot, devil.at[1]]))
        };
        self.devils(at, game, warm, rain).into_iter().filter_map(stands).collect()
    }

    fn toss(&mut self, host: &mut dyn ClientHost, at: [f64; 3], warm: Warm, now: Moment, rain: f32, touches: bool) {
        let Some(keys) = KEYS.get() else { return };
        for (devil, foot) in self.whirls(at, now.game, warm, rain, 1.) {
            let size = f64::from(devil.size);
            for _ in 0..(5. + 11. * devil.force) as usize {
                let up = self.unit().powf(0.8);
                let height = up * devil.height();
                let turn = self.unit() * TAU;
                // A narrow foot, a wide and ragged top.
                let wide = size * (0.35 + 1.7 * up) * (0.8 + 0.4 * self.unit());
                let step = 1.1 + 0.5 * self.unit();
                let on = |turn: f64, wide: f64, height: f64| {
                    [foot[0] + turn.cos() * wide, foot[1] + height, foot[2] + turn.sin() * wide]
                };
                let tint = self.tint(host);
                let end = on(turn + step, wide * 1.08, height + 1.1);
                host.add_particle(&ParticleOptions::trail(keys.trail, end, tint, 6), on(turn, wide, height + 0.1), [0.; 3]);
            }
            let inside = devils::swirl(&devil, std::array::from_fn(|i| at[i] - foot[i]));
            if let (true, Some([x, up, z])) = (touches && !host.local_is_flying(), inside)
                && let Some(v) = host.local_player().and_then(|p| p.entity().velocity(host))
            {
                // It tosses, it does not carry: a hop from the ground, and a softer fall.
                let y = if host.local_is_on_ground() { HOP * up } else { v[1] + up * 0.2 };
                host.set_local_player_velocity([v[0] * 0.8 + x * 0.5, y, v[2] * 0.8 + z * 0.5]);
            }
        }
    }

    fn listen(&mut self, host: &dyn ClientHost, warm: Warm) {
        let cyclone = self.sky.front.is_some_and(|f| f.kind == Kind::Cyclone);
        let near = 0.35 + 0.65 * self.open;
        let want = [
            // One hears the wall before it comes.
            warm.sand.max(0.35 * smooth(330., 20., warm.ahead) * warm.dry * f32::from(warm.blows() > 0. || warm.ahead > 0.)),
            warm.rain * if cyclone { 0.6 } else { 0.9 },
            if cyclone { warm.blows().min(1.) } else { 0. },
        ];
        for ((slot, want), id) in self.playing.iter_mut().zip(want).zip(SOUNDS) {
            let want = want * near;
            if slot.as_ref().is_some_and(|p| want < 0.02 || p.sound.state(host).is_none_or(|s| s == SoundState::Stopped))
                && let Some(old) = slot.take()
            {
                old.sound.fade(host, 0., 30);
            }
            if want < 0.02 {
                continue;
            }
            match slot {
                Some(p) if (p.volume - want).abs() > 0.03 => {
                    p.volume = want;
                    p.sound.fade(host, want, GLIDE);
                }
                Some(_) => {}
                None => {
                    let mut sound = SoundPlay::ui(id).with_volume(0.02).looping(0);
                    sound.source = SoundSource::Weather;
                    *slot = host.play_local_sound(&sound, 0).map(|sound| {
                        sound.fade(host, want, GLIDE);
                        Playing { sound, volume: want }
                    });
                }
            }
        }
    }

    pub fn hush(&mut self, host: &dyn ClientHost) {
        for p in self.playing.iter_mut().filter_map(Option::take) {
            p.sound.fade(host, 0., 20);
        }
    }
}

fn top(host: &dyn ClientHost, [x, z]: [i32; 2]) -> Option<i32> {
    host.client_surface_heights(&[(x, z)], Heightmap::MotionBlocking).ok()?.into_iter().next().flatten()
}

fn name(host: &dyn ClientHost, level: LevelRef, pos: [i32; 3]) -> String {
    level.block_state(host, pos).and_then(|b| host.block_state_string(b)).unwrap_or_default()
}

/// Whether the ground gives red or pale dust, or none at all.
fn redness(ground: &str) -> Option<f32> {
    if ground.contains("red_sand") || ground.contains("terracotta") {
        Some(1.)
    } else if ground.contains("sand") {
        Some(0.)
    } else {
        None
    }
}
