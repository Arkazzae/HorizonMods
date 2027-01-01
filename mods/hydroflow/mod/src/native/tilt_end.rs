// A boat leans with the slope under it. The engine draws it upright, so its corners are turned once they are all there.
// Whatever drifts about is lifted to the wave in the same way.
fn tilt_end(game: &Game<'_>, entity: &mod_api::EntityRenderState, draw: &mut BlockEntityDraw) {
    let start = match hydroflow::tilt_end() {
        Some(hydroflow::Rides::Hull(start)) => start,
        Some(hydroflow::Rides::Adrift(start)) => {
            let Some(at) = game.native_draw_entity_transform(draw) else { return };
            let [x, y, z] = at.position_at(entity.partial);
            let surface = crate::game::world_update::hydroflow_sea::surface(game, [x, z], entity.partial.into());
            let Some(surface) = surface else { return };
            let up = hydroflow::sea::afloat::lift(y, surface - hydroflow::sea::REST) - y;
            for vertex in draw.__horizon_mixins_hydroflow_corners().iter_mut().skip(start) {
                vertex.pos[1] += up as f32;
            }
            return;
        }
        None => return,
    };
    let Some(boat) = game.boats.iter().find(|boat| boat.id == entity.id) else { return };
    let partial = f64::from(entity.partial);
    let [x, y, z] = [(boat.previous.x, boat.position.x), (boat.previous.y, boat.position.y), (boat.previous.z, boat.position.z)]
        .map(|(from, to)| from + (to - from) * partial);
    let level = |dx: f64, dz: f64| crate::game::world_update::hydroflow_sea::surface(game, [x + dx, z + dz], partial);
    let (Some(east), Some(west), Some(south), Some(north)) = (level(0.8, 0.), level(-0.8, 0.), level(0., 0.8), level(0., -0.8)) else {
        return;
    };
    // Falling or resting on something, it has nothing to lean on.
    if (y - (east + west + south + north) / 4.).abs() > 1. {
        return;
    }
    let up = glam::DVec3::new(west - east, 1.6, north - south).normalize().as_vec3();
    let turn = glam::Quat::from_rotation_arc(glam::Vec3::Y, up);
    let Some(pose) = draw.__horizon_mixins_hydroflow_poses().first() else { return };
    let pivot = pose.w_axis.truncate() + glam::Vec3::Y * 0.2;
    for vertex in draw.__horizon_mixins_hydroflow_corners().iter_mut().skip(start) {
        vertex.pos = (pivot + turn * (glam::Vec3::from(vertex.pos) - pivot)).into();
        let [x, y, z, sides] = vertex.normal;
        let facing = turn * glam::Vec3::new(f32::from(x), f32::from(y), f32::from(z));
        vertex.normal = [facing.x as i8, facing.y as i8, facing.z as i8, sides];
    }
}
