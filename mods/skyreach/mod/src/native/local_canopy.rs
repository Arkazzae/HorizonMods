fn local_canopy(value: Option<FarSource>, dim: Dim) -> Option<FarSource> {
    if dim.id() != "minecraft:overworld" {
        return value;
    }
    value.map(crate::game::integrated::skyreach_samples::wrap)
}
