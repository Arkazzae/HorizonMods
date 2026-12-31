// The game lists only bolts within its entity range, 64 to 160 blocks by
// render distance. The pack takes the nearest strike from any distance and
// leaves out what a mod hid. Simultaneous strikes keep their ordinary path.
fn strike(
    mut bolts: Vec<horizon_client::gfx::lightning::Bolt>,
    game: &Game<'_>,
    camera: glam::DVec3,
) -> Vec<horizon_client::gfx::lightning::Bolt> {
    if game.dim != super::Dim::Overworld
        || game.renderer.as_ref().and_then(|r| r.native_pack_name()) != Some("Skyreach")
    {
        return bolts;
    }
    let distance = |p: [f64; 3]| glam::DVec3::from_array(p).distance_squared(camera);
    if let Some(entity) = game
        .bolts
        .iter()
        .filter(|b| !game.render_canceled(b.id))
        .min_by(|a, b| distance(a.at).total_cmp(&distance(b.at)))
    {
        // The entity persists through the dark gaps between return strokes.
        // Each stroke changes its seed but follows the same conducting path.
        if entity.life >= 0 {
            skyreach::strike::record(entity.at, entity.id, entity.life);
        }
        if let Some(index) = bolts
            .iter()
            .position(|b| b.at == entity.at && b.seed == entity.seed)
        {
            bolts.remove(index);
        }
    }
    bolts
}
