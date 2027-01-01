// Both native HEAD helpers run before Horizon's handle_dropped_sections.
// Exercise their actual code with independent queues and a shared client world.
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

include!("../../mods/skyreach/mod/src/native/bank_sections.rs");
include!("../../mods/weatherfront/mod/src/native/snow_sections.rs");

thread_local! {
    static REBUILD: Cell<bool> = const { Cell::new(false) };
    static BANKS: Cell<Vec<[i32; 3]>> = const { Cell::new(Vec::new()) };
    static COVER: Cell<Vec<[i32; 3]>> = const { Cell::new(Vec::new()) };
}

mod skyreach {
    pub fn take_bank_rebuild() -> bool {
        super::REBUILD.take()
    }

    pub fn take_bank_updates() -> Vec<[i32; 3]> {
        super::BANKS.take()
    }
}

mod weatherfront {
    pub fn changed_sections() -> Vec<[i32; 3]> {
        super::COVER.take()
    }
}

// Weatherfront passes its fronts on from the same hook. That part needs the whole game.
mod game {
    pub mod world_update {
        pub mod weatherfront_fronts {
            pub fn update(_: &crate::Game<'_>) {}
        }
    }
}

struct Game<'a> {
    renderer: Option<()>,
    world: &'a mut World,
}

#[derive(Default)]
struct World {
    chunks: HashMap<(i32, i32), Chunk>,
    dirty_sections: HashSet<(i32, i32, i32)>,
}

struct Chunk(i32);

impl Chunk {
    fn min_y(&self) -> i32 {
        self.0
    }
}

impl World {
    fn layout(&self) -> &Self {
        self
    }

    fn sections(&self) -> usize {
        24
    }
}

#[test]
fn toggling_smooth_snow_replaces_existing_meshes_once_the_renderer_is_ready() {
    let mut game = Game {
        renderer: None,
        world: &mut World::default(),
    };
    game.world.chunks.insert((-3, 5), Chunk(-64));
    game.world.chunks.insert((0, -2), Chunk(0));
    REBUILD.set(true);
    bank_sections(&mut game);
    assert!(game.world.dirty_sections.is_empty());
    game.renderer = Some(());
    bank_sections(&mut game);
    assert_eq!(game.world.dirty_sections.len(), 48);
    for (x, z) in [(-3, 5), (0, -2)] {
        for y in 0..24 {
            assert!(game.world.dirty_sections.contains(&(x, y, z)));
        }
    }
    game.world.dirty_sections.clear();
    bank_sections(&mut game);
    assert!(game.world.dirty_sections.is_empty());
}

#[test]
fn unloading_and_reloading_a_snowy_chunk_works_in_either_hook_order() {
    for hooks in [[bank_sections, snow_sections], [snow_sections, bank_sections]] {
        let run = |game: &mut Game<'_>| {
            for hook in hooks {
                hook(game);
            }
        };
        let mut game = Game { renderer: Some(()), world: &mut World::default() };
        game.world.chunks.insert((-3, 5), Chunk(-64));
        game.world.chunks.insert((-2, 5), Chunk(-64));

        // One chunk leaves between the edits and the render pass. Its loaded
        // neighbour still needs both changes and the game's own dirty section.
        BANKS.set(vec![[-3, 0, 5], [-2, -64, 5], [-2, -80, 5]]);
        COVER.set(vec![[-3, 16, 5], [-2, 304, 5], [-2, 320, 5]]);
        game.world.chunks.remove(&(-3, 5));
        game.world.dirty_sections.insert((-2, 8, 5));
        run(&mut game);
        assert_eq!(game.world.dirty_sections, HashSet::from([(-2, 0, 5), (-2, 8, 5), (-2, 23, 5)]));

        // A new chunk at the same coordinates must not inherit stale work.
        game.world.dirty_sections.clear();
        game.world.chunks.insert((-3, 5), Chunk(-64));
        run(&mut game);
        assert!(game.world.dirty_sections.is_empty());

        // New edits overlap in the middle section. Rebuild that section once.
        BANKS.set(vec![[-3, -16, 5], [-3, 0, 5]]);
        COVER.set(vec![[-3, 0, 5], [-3, 16, 5]]);
        run(&mut game);
        assert_eq!(game.world.dirty_sections, HashSet::from([(-3, 3, 5), (-3, 4, 5), (-3, 5, 5)]));
        game.world.dirty_sections.clear();
        run(&mut game);
        assert!(game.world.dirty_sections.is_empty());
    }
}

#[test]
fn a_game_without_a_renderer_leaves_both_queues_for_the_client() {
    let mut game = Game { renderer: None, world: &mut World::default() };
    game.world.chunks.insert((0, 0), Chunk(0));
    BANKS.set(vec![[0, 16, 0]]);
    COVER.set(vec![[0, 32, 0]]);
    bank_sections(&mut game);
    snow_sections(&mut game);
    assert!(game.world.dirty_sections.is_empty());

    game.renderer = Some(());
    bank_sections(&mut game);
    snow_sections(&mut game);
    assert_eq!(game.world.dirty_sections, HashSet::from([(0, 1, 0), (0, 2, 0)]));
}
