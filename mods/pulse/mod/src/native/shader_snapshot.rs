// The loader has already checked the manifest. Keep refusals, reloads,
// cancellation and pipeline installation under Horizon's control.
fn shader_snapshot(
    value: std::result::Result<Pack, (String, bool)>,
) -> std::result::Result<Pack, (String, bool)> {
    let mut pack = value?;
    let manifest = &pack.manifest;
    let changes = pulse::shaders::prepare(&manifest.id, &manifest.version, &mut pack.files);
    if changes > 0 {
        eprintln!(
            "[Pulse] {}: specialized {changes} WGSL files in memory",
            manifest.id
        );
    }
    Ok(pack)
}
