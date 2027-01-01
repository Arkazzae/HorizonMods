//! Hands the fronts to the shader pack. Another pack has no buffer of this name and gets nothing.
use super::{Dim, Game};
use horizon_client::gfx::{native_pack::NativePack, native_post::kept::Held};
use weatherfront::{ROWS, rows};

pub fn update(game: &Game<'_>) {
    let Some(renderer) = &game.renderer else { return };
    let Some(pipeline) = renderer.external.as_deref() else { return };
    let Some(pack) = (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>() else { return };
    let Some(store) = &pack.post.kept else { return };
    let Some(index) = store.kept.resources.iter().position(|resource| resource.name == "fronts") else { return };
    if let Some(Held::Buffer(buffer, _)) = store.held.get(index)
        && buffer.size() == (ROWS * 16) as u64
    {
        let rows = if matches!(game.dim, Dim::Overworld) { rows() } else { [[0.; 4]; ROWS] };
        renderer.queue.write_buffer(buffer, 0, bytemuck::cast_slice(&rows));
    }
}
