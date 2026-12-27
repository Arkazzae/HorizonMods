fn bank_sections(game: &mut Game<'_>) {
    if game.renderer.is_none() {
        return;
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
