// The section geometry API has no invalidation hook for changes without block updates.
fn snow_sections(game: &mut Game<'_>) {
    if game.renderer.is_none() {
        return;
    }
    crate::game::world_update::weatherfront_fronts::update(game);
    for [cx, y, cz] in weatherfront::changed_sections() {
        if let Some(chunk) = game.world.chunks.get(&(cx, cz)) {
            let section = (y - chunk.min_y()) >> 4;
            if (0..game.world.layout().sections() as i32).contains(&section) {
                game.world.dirty_sections.insert((cx, section, cz));
            }
        }
    }
}
