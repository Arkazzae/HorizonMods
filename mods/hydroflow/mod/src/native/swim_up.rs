fn swim_up(game: &mut Game<'_>) {
    let Some(player) = game.player.as_mut() else { return };
    let at = player.position;
    if let Some((was, y)) = hydroflow::swim_up([at.x, at.y, at.z]) {
        player.old_position.y = was;
        player.position.y = y;
        game.previous_position.y = was;
    }
}
