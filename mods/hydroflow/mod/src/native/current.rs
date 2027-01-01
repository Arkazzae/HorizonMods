//! Hands the currents of the streams around the camera to the shader pack.
use super::{Dim, Game};
use horizon_client::gfx::{native_pack::NativePack, native_post::kept::Held};
use hydroflow::rivers::{Map, WORDS};
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// Chunks that are read in one frame.
const CHUNKS: usize = 6;
/// A whole map is a quarter of a megabyte. While it grows it goes out a few times per second.
const PAUSE: Duration = Duration::from_millis(150);
/// The pack empties its buffers when it is loaded again.
const AGAIN: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Sent {
    map: Map,
    changed: bool,
    at: Option<Instant>,
    /// Whether the pack holds a map that has to go when the player leaves the world of the streams.
    shown: bool,
}

thread_local! {
    static SENT: RefCell<Sent> = RefCell::default();
}

fn upload(game: &Game<'_>, words: &[u32]) {
    let Some(renderer) = &game.renderer else { return };
    let Some(pipeline) = renderer.external.as_deref() else { return };
    let Some(pack) = (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>() else { return };
    let Some(store) = &pack.post.kept else { return };
    let Some(index) = store.kept.resources.iter().position(|resource| resource.name == "river_flow") else { return };
    if let Some(Held::Buffer(buffer, _)) = store.held.get(index)
        && buffer.size() == (WORDS * 4) as u64
    {
        renderer.queue.write_buffer(buffer, 0, bytemuck::cast_slice(words));
    }
}

pub fn update(game: &Game<'_>) {
    // The server of a world that is played alone is a game without a picture.
    if game.renderer.is_none() {
        return;
    }
    SENT.with_borrow_mut(|sent| {
        if !matches!(game.dim, Dim::Overworld) {
            if std::mem::take(&mut sent.shown) {
                upload(game, &[0; 4]);
            }
            return;
        }
        let (x, z) = game.streaming.center;
        sent.changed |= sent.map.step([x, z], CHUNKS);
        let age = sent.at.map_or(Duration::MAX, |at| at.elapsed());
        if age > if sent.changed { PAUSE } else { AGAIN } {
            upload(game, &sent.map.words());
            (sent.changed, sent.shown, sent.at) = (false, true, Some(Instant::now()));
        }
    });
}
