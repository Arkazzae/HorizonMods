fn swim_down(game: &mut Game<'_>, riding: bool, dead: bool) {
    hydroflow::swim_clock(game.world.game_time);
    let still = riding || dead || game.sleeping.is_some() || game.replay.playing();
    let Some(player) = game.player.as_mut() else { return };
    let at = player.position;
    player.position.y = hydroflow::swim_down([at.x, at.y, at.z], !still && !player.flying && !player.spectator);
}
