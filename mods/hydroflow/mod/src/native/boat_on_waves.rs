// A boat floats on the waves and not on the blocks of water, which stand still. On a stream it also rides down the steps,
// where vanilla takes the higher water beside it for water above it and lets it sink.
fn boat_on_waves(status: Status, game: &Game<'_>, boat: &mut Boat) -> Status {
    let at = boat.position;
    // Its picture shows the tick before, and its weight makes it follow the water three ticks late.
    let level = |dx: f64, dz: f64| crate::game::world_update::hydroflow_sea::surface(game, [at.x + dx, at.z + dz], 5.);
    let corners = [(0., 0.), (0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)].map(|(dx, dz)| level(dx, dz));
    let Some(level) = corners[0] else {
        let (x, y, z) = (at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32);
        let stream = matches!(status, Status::UnderWater | Status::UnderFlowingWater) && (-1..=1).any(|dy| hydroflow::rivers::flow(x, y + dy, z).is_some());
        // Where water still stands two blocks higher it is a fall, and that does push a boat down.
        let top = |dx: f64, dz: f64| {
            let (x, z) = ((at.x + dx).floor() as i32, (at.z + dz).floor() as i32);
            let row = (y - 1..=y + 2).rev().find(|&y| game.fluid_height(x, y, z).is_some())?;
            let (height, _) = game.fluid_height(x, row, z)?;
            (row < y + 2).then_some(f64::from(row as f32 + height))
        };
        let tops = [(0., 0.), (0.7, 0.), (-0.7, 0.), (0., 0.7), (0., -0.7)].map(|(dx, dz)| top(dx, dz));
        let count = tops.iter().flatten().count();
        if !stream || tops[0].is_none() {
            return status;
        }
        let level = tops.iter().flatten().sum::<f64>() / count as f64;
        boat.water_level = level.clamp(at.y, at.y + 0.9);
        return Status::InWater;
    };
    let level = corners.iter().map(|corner| corner.unwrap_or(level)).sum::<f64>() / 5.;
    let top = at.y + f64::from(boat.height());
    // A crest may fall away faster than the boat. It stays on the water until the gap is wide.
    let held = if matches!(boat.old_status, Status::InWater) { 0.5 } else { 0. };
    if at.y >= level + held {
        return if matches!(status, Status::OnLand) { status } else { Status::InAir };
    }
    // The sea may open up all at once, as when a roof over it goes. What floated before comes up with it and does not sink.
    if top + 0.6 < level && !matches!(boat.old_status, Status::InWater) {
        boat.water_level = top;
        return Status::UnderWater;
    }
    boat.water_level = level.clamp(at.y, top + 0.6);
    Status::InWater
}
