fn bank_sections(game: &mut Game<'_>) {
    if game.renderer.is_none() {
        return;
    }
    // Bank faces are baked into section meshes. A toggle must also
    // replace meshes already visible without waiting for a block edit.
    if skyreach::take_bank_rebuild() {
        let sections = game.world.layout().sections() as i32;
        for &(cx, cz) in game.world.chunks.keys() {
            for section in 0..sections {
                game.world.dirty_sections.insert((cx, section, cz));
            }
        }
    }
    for [cx, y, cz] in skyreach::take_bank_updates() {
        if let Some(chunk) = game.world.chunks.get(&(cx, cz)) {
            let section = (y - chunk.min_y()) >> 4;
            if (0..game.world.layout().sections() as i32).contains(&section) {
                game.world.dirty_sections.insert((cx, section, cz));
            }
        }
    }
}
