// Items and experience orbs are all that is small enough to race ahead of the water.
fn drift_in_rivers(game: &mut Game<'_>) {
    for item in game.dropped.iter_mut().filter(|item| item.was_touching_water) {
        let (at, speed) = (item.position, item.velocity);
        // The end of its last tick has pushed it already.
        if let Some([x, z]) = hydroflow::rivers::drift([at.x, at.y, at.z], [speed.x, speed.z], true) {
            (item.velocity.x, item.velocity.z) = (x, z);
        }
    }
    let speeds: Vec<_> = (game.orbs.iter())
        .map(|orb| {
            let (at, speed) = (orb.position, orb.velocity);
            let [x, y, z] = [at.x, at.y, at.z].map(|v| v.floor() as i32);
            let (height, _) = game.fluid_height(x, y, z)?;
            let wet = at.y < f64::from(y) + f64::from(height);
            wet.then(|| hydroflow::rivers::drift([at.x, at.y, at.z], [speed.x, speed.z], false))?
        })
        .collect();
    for (orb, speed) in game.orbs.iter_mut().zip(speeds) {
        if let Some([x, z]) = speed {
            (orb.velocity.x, orb.velocity.z) = (x, z);
        }
    }
}
