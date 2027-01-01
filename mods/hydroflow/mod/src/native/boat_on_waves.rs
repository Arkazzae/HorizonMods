// A boat floats on the waves and not on the blocks of water, which stand still.
fn boat_on_waves(status: Status, game: &Game<'_>, boat: &mut Boat) -> Status {
    let at = boat.position;
    // Its picture shows the tick before, and its weight makes it follow the water three ticks late.
    let level = |dx: f64, dz: f64| crate::game::world_update::hydroflow_sea::surface(game, [at.x + dx, at.z + dz], 5.);
    let corners = [(0., 0.), (0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)].map(|(dx, dz)| level(dx, dz));
    let Some(level) = corners[0] else { return status };
    let level = corners.iter().map(|corner| corner.unwrap_or(level)).sum::<f64>() / 5.;
    let top = at.y + f64::from(boat.height());
    // A crest may fall away faster than the boat. It stays on the water until the gap is wide.
    let held = if matches!(boat.old_status, Status::InWater) { 0.5 } else { 0. };
    if at.y >= level + held {
        return if matches!(status, Status::OnLand) { status } else { Status::InAir };
    }
    if top + 0.6 < level {
        boat.water_level = top;
        return Status::UnderWater;
    }
    boat.water_level = level.max(at.y);
    Status::InWater
}
