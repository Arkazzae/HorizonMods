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
    /// When the pack was last asked what it draws itself.
    asked: Option<Instant>,
    /// Whether the pack holds a map that has to go when the player leaves the world of the streams.
    shown: bool,
}

thread_local! {
    static SENT: RefCell<Sent> = RefCell::default();
}

/// A buffer that the shader pack keeps, unless an option of the pack has switched it off.
fn kept<'a>(game: &'a Game<'_>, name: &str) -> Option<&'a wgpu::Buffer> {
    let pipeline = game.renderer.as_ref()?.external.as_deref()?;
    let store = (pipeline as &dyn std::any::Any).downcast_ref::<NativePack>()?.post.kept.as_ref()?;
    let index = store.kept.resources.iter().position(|resource| resource.name == name)?;
    match store.held.get(index)? {
        Held::Buffer(buffer, _) => Some(buffer),
        _ => None,
    }
}

fn upload(game: &Game<'_>, words: &[u32]) {
    if let (Some(renderer), Some(buffer)) = (&game.renderer, kept(game, "river_flow"))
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
        if sent.asked.is_none_or(|at| at.elapsed() > AGAIN) {
            sent.asked = Some(Instant::now());
            hydroflow::drawn(kept(game, "river_flow").is_some());
            // This one is only there while the pack rounds running water, and nothing but its size says so.
            hydroflow::spray::rounded(kept(game, "rounded_water").is_some_and(|buffer| buffer.size() >= 16));
        }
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
            let words = {
                let side = hydroflow::sea::side(true);
                sent.map.words(|at| side.charts.coast(at))
            };
            upload(game, &words);
            (sent.changed, sent.shown, sent.at) = (false, true, Some(Instant::now()));
        }
    });
}
