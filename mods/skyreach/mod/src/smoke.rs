//! A lava pop emits smoke at the spark's position, carrying its velocity.
//! Keep the spark itself and let its puffs grow and fade independently.
use mod_api::{
    ClientHost, ClientParticleAddedEvent, Flow, ModParticle, ParticleKey, ParticleOptions,
    ParticleProvider, ParticleProviders, Registrar,
};
use std::sync::{Arc, Mutex, OnceLock};

const PUFF: &str = "skyreach:lava_smoke";
static KEYS: OnceLock<[ParticleKey; 3]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(["minecraft:lava", "minecraft:smoke", PUFF].map(|id| r.particle_key(id)));
}

pub fn providers(providers: &mut dyn ParticleProviders) {
    providers.register(PUFF.into(), Arc::new(Puff));
}

type Point = [f64; 3];
struct Spark {
    start: Point,
    age: u8,
}

impl Spark {
    fn emitted(&self, pos: Point, v: Point) -> bool {
        // Gravity only acts vertically. Horizontal displacement follows
        // the spark's velocity, with 0.999 drag per tick. Allow one tick
        // either way because spawns can precede or follow the tick hook.
        let speed2 = v[0] * v[0] + v[2] * v[2];
        if !(1e-12..0.0225).contains(&speed2) || (pos[1] - self.start[1]).abs() > 4.0 {
            return false;
        }
        let x = pos[0] - self.start[0];
        let z = pos[2] - self.start[2];
        let time = (x * v[0] + z * v[2]) / speed2;
        let age = f64::from(self.age);
        time >= 1.0
            && time >= age - 1.0
            && time <= (age + 1.0) * 1.05
            && (x * v[2] - z * v[0]).abs() < 1e-8
    }
}

#[derive(Default)]
struct Trails {
    sparks: Vec<Spark>,
    pending: Vec<(Point, Point)>,
}

static TRAILS: Mutex<Trails> = Mutex::new(Trails {
    sparks: Vec::new(),
    pending: Vec::new(),
});

pub fn trail(event: &ClientParticleAddedEvent<'_>) -> Flow {
    let Some(&[spark, smoke, _]) = KEYS.get() else {
        return Flow::Continue;
    };
    if event.options.ty == spark {
        let mut trails = TRAILS.lock().unwrap();
        if trails.sparks.len() < 128 {
            trails.sparks.push(Spark {
                start: event.position,
                age: 0,
            });
        }
    } else if event.options.ty == smoke {
        let mut trails = TRAILS.lock().unwrap();
        if trails
            .sparks
            .iter()
            .any(|spark| spark.emitted(event.position, event.velocity))
        {
            trails.pending.push((event.position, event.velocity));
            return Flow::Cancel;
        }
    }
    Flow::Continue
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(&[_, _, puff]) = KEYS.get() else {
        return;
    };
    let pending = {
        let mut trails = TRAILS.lock().unwrap();
        trails.sparks.retain_mut(|spark| {
            spark.age += 1;
            spark.age <= 80
        });
        std::mem::take(&mut trails.pending)
    };
    for (pos, v) in pending {
        host.add_particle(
            &ParticleOptions::simple(puff),
            pos,
            v.map(|speed| speed * 0.22),
        );
    }
}

pub fn forget() {
    *TRAILS.lock().unwrap() = Trails::default();
}

struct Puff;

impl ParticleProvider for Puff {
    fn tick(&self, p: &mut ModParticle) {
        let t = (p.age as f32 / p.lifetime.max(1) as f32).clamp(0., 1.);
        p.velocity[1] = p.velocity[1].max(0.018);
        for axis in 0..3 {
            p.position[axis] += p.velocity[axis];
            p.velocity[axis] *= 0.93;
        }
        p.size = 0.08 + 0.17 * t;
        // Keep the random sprite. A shape change mid-flight would flash
        // along its whole outline when seen against a hot surface.
        p.rgba = [
            0.43,
            0.41,
            0.40,
            0.30 * (std::f32::consts::PI * t).sin().max(0.),
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_smoke_following_the_spark_is_replaced() {
        let start = [4.1, 13., -3.2];
        let mut pos = start;
        let mut v = [-0.08, 0.35, 0.032];
        for age in 1..=24 {
            let spark = Spark { start, age };
            v[1] -= 0.03;
            for axis in 0..3 {
                pos[axis] += v[axis];
                v[axis] *= f64::from(0.999_f32);
            }
            assert!(spark.emitted(pos, v));
            assert!(!spark.emitted(pos, [0.; 3]));
            assert!(!spark.emitted(pos, [v[2], v[1], v[0]]));
            assert!(!spark.emitted([pos[0] + 0.01, pos[1], pos[2]], v));
        }
    }

    #[test]
    fn smoke_rises_and_fades_without_a_terminal_flash() {
        let mut p = ModParticle {
            position: [0.; 3],
            previous: [0.; 3],
            velocity: [0., -0.07, 0.],
            age: 0,
            lifetime: 26,
            size: 0.08,
            rgba: [0.; 4],
            frame: 0,
            removed: false,
            state: [0.; 4],
        };
        for age in 1..=p.lifetime {
            let (y, opacity) = (p.position[1], p.rgba[3]);
            p.age = age;
            Puff.tick(&mut p);
            assert!(p.position[1] > y && (p.rgba[3] - opacity).abs() < 0.04);
            if age == p.lifetime / 2 {
                assert!(p.rgba[3] > 0.25);
            }
        }
        assert!(p.rgba[3] < 0.001);
    }
}
