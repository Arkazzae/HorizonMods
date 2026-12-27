// Feed the SDK and the actual mixin the same CPU and GPU posed vertex ranges.
use super::{black_box, measure};
use std::cell::RefCell;

struct Renderer(&'static str, bool);
impl Renderer {
    fn native_pack_name(&self) -> Option<&str> {
        Some(self.0)
    }
    fn names_entity_runs(&self) -> bool {
        self.1
    }
}
#[derive(Default, Debug, PartialEq)]
struct Tables {
    entity_runs: RefCell<EntityRuns>,
    posed_runs: RefCell<EntityRuns>,
}
#[derive(Default)]
struct Skin {
    vertices: u32,
}
#[derive(Default)]
struct Game {
    renderer: Option<Renderer>,
    skin_frame: RefCell<Skin>,
    native_shaders: Tables,
}
include!("runs.rs");

fn batch(game: &mut Game, fast: bool, n: usize, cuts: bool) {
    game.native_shaders.entity_runs.get_mut().clear();
    game.native_shaders.posed_runs.get_mut().clear();
    let mut end = 0usize;
    let mut gpu = 0u32;
    for i in 0..n {
        use EntityKind::*;
        let kind = [Entity, Entity, BlockEntity, Item, Hand, Particle][i % 6];
        let mut start = end;
        if cuts && i % 11 == 0 {
            start = end.saturating_sub(i % 93);
            gpu = gpu.saturating_sub((i % 60) as u32);
        }
        let posed = gpu;
        gpu += if i % 3 == 0 { 0 } else { 16 };
        game.skin_frame.get_mut().vertices = gpu;
        end = start + if i % 5 == 0 { 0 } else { 32 };
        if i % 4 != 0 {
            let at = if cuts && i % 7 == 0 {
                start.saturating_sub(3)
            } else {
                start
            };
            game.native_shaders.entity_runs.get_mut().mark(at, i as u32);
            game.native_shaders
                .posed_runs
                .get_mut()
                .mark(posed as usize, 0);
        }
        if cuts && i % 13 == 0 {
            game.native_shaders
                .entity_runs
                .get_mut()
                .mark(start + 4, 17);
        }
        if fast {
            shader_runs(game, start..end, posed, kind);
        } else {
            game.lit_run(start..end, posed, kind);
        }
    }
    black_box(&game.native_shaders);
}

pub(super) fn check() {
    let mut cases = 0;
    for (name, stage) in [
        ("Skyreach", true),
        ("Scarry Christmas", true),
        ("Other", true),
        ("Skyreach", false),
    ] {
        let game = || Game {
            renderer: Some(Renderer(name, stage)),
            ..Default::default()
        };
        let (mut original, mut pulse) = (game(), game());
        for cuts in [false, true] {
            for n in (0..128).chain([511, 4096]) {
                batch(&mut original, false, n, cuts);
                batch(&mut pulse, true, n, cuts);
                assert_eq!(original.native_shaders, pulse.native_shaders);
                cases += 1;
            }
        }
        if stage && name != "Other" {
            measure(&format!("{name} 512 runs"), 128, |fast| {
                batch(black_box(&mut pulse), fast, 512, false);
            });
        }
    }
    println!("Verified {cases} pairs of CPU and posed shader run tables");
}
