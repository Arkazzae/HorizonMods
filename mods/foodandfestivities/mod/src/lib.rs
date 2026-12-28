use mod_api::*;
use std::sync::OnceLock;

mod garden;
mod generated;
mod kitchen;
mod menu;

const ID: &str = "foodandfestivities";
static SMOKE: OnceLock<(ParticleKey, Vec<BlockKey>)> = OnceLock::new();

struct Recipe {
    station: &'static str,
    slots: [&'static [&'static str]; 9],
    output: &'static str,
    count: u32,
    returns: &'static [&'static str],
}

#[derive(Default)]
struct FoodAndFestivities;

#[mod_api::horizon_mod]
impl Hooks for FoodAndFestivities {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        garden::register(r);
        let mut heated = Vec::new();
        for &station in generated::STATIONS {
            let id = format!("{ID}:{station}");
            let key = r.block_key(&id);
            r.block_part(key, kitchen::Bench(station));
            r.menu_part(&id, menu::Panel(station));
            if kitchen::uses_heat(station) {
                heated.push(key);
            }
        }
        let _ = SMOKE.set((r.particle_key("minecraft:smoke"), heated));
    }
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        garden::drops(level, event);
        Flow::Continue
    }
    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        let Some((smoke, heated)) = SMOKE.get() else {
            return;
        };
        if !heated.contains(&event.state.block()) || event.random.next_float() > 0.48 {
            return;
        }
        let [x, y, z] = event.pos.map(f64::from);
        let at = [
            x + 0.35 + 0.3 * f64::from(event.random.next_float()),
            y + 1.04,
            z + 0.5,
        ];
        host.add_particle(&ParticleOptions::simple(*smoke), at, [0.0, 0.034, 0.0]);
    }
}
