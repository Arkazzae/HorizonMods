// The game already filtered out hidden bolts. Only replace the nearest
// visible one. Simultaneous strikes keep their ordinary render path.
fn strike(
    mut bolts: Vec<horizon_client::gfx::lightning::Bolt>,
    game: &Game<'_>,
    camera: glam::DVec3,
) -> Vec<horizon_client::gfx::lightning::Bolt> {
    if bolts.is_empty()
        || game.dim != super::Dim::Overworld
        || game.renderer.as_ref().and_then(|r| r.native_pack_name()) != Some("Skyreach")
    {
        return bolts;
    }
    let distance = |p: [f64; 3]| glam::DVec3::from_array(p).distance_squared(camera);
    if let Some((index, bolt)) = bolts
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| distance(a.at).total_cmp(&distance(b.at)))
        && let Some(entity) = game
            .bolts
            .iter()
            .find(|b| b.at == bolt.at && b.seed == bolt.seed)
    {
        // The entity persists through the dark gaps between return strokes.
        // Each stroke changes its seed but follows the same conducting path.
        if entity.life >= 0 {
            skyreach::strike::record(bolt.at, entity.id, entity.life);
        }
        bolts.remove(index);
    }
    bolts
}
