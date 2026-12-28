//! Optional files exported by the editor. Only render_frame_pre needs a
//! mutable host. One texture for the background and one per enabled overlay.
use crate::layout::Layout;
use mod_api::*;
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

const SPRITE: &str = "frostui:menu/background";
const OVERLAYS: [&str; 4] = [
    "frostui:menu/image0",
    "frostui:menu/image1",
    "frostui:menu/image2",
    "frostui:menu/image3",
];
const SIDE: u32 = 256;
const IMAGE: usize = SIDE as usize * SIDE as usize * 4;
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
const FRAME: usize = WIDTH as usize * HEIGHT as usize * 4;
const RATE: u32 = 24_000;
// 18 raw RGBA frames fit in a 4 MiB config file.
const CHUNK: usize = 18;

#[derive(Default)]
struct Media {
    // Consumed once in frame(), including empty slots that clear old textures.
    images: Option<[Vec<u8>; 4]>,
    chunks: Vec<Vec<u8>>,
    count: usize,
    click: Vec<i16>,
    hover: Vec<i16>,
    gain: f32,
}

fn pcm(bytes: &[u8]) -> Result<Vec<i16>, String> {
    if bytes.is_empty() || !bytes.len().is_multiple_of(2) || bytes.len() > RATE as usize * 5 * 2 {
        return Err("expected up to 5 seconds of mono PCM16LE at 24000 Hz".into());
    }
    Ok(bytes
        .chunks_exact(2)
        .map(|p| i16::from_le_bytes([p[0], p[1]]))
        .collect())
}

impl Media {
    fn read(
        cfg: &Layout,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<Self, String> {
        if cfg.video > 72 || cfg.images > 15 || cfg.volume > 100 {
            return Err("invalid frame count, image mask or volume".into());
        }
        let mut images: [Vec<u8>; 4] = Default::default();
        for (i, slot) in images.iter_mut().enumerate() {
            if cfg.images & (1 << i) != 0 {
                let name = format!("image{i}.bin");
                *slot = read(&name)?;
                if slot.len() != IMAGE {
                    return Err(format!(
                        "{name}: expected {IMAGE} RGBA bytes, found {}",
                        slot.len()
                    ));
                }
            }
        }
        let count = usize::from(cfg.video);
        let mut chunks = Vec::new();
        for i in 0..count.div_ceil(CHUNK) {
            let name = format!("frame{i}.bin");
            let bytes = read(&name)?;
            let expected = FRAME * (count - i * CHUNK).min(CHUNK);
            if bytes.len() != expected {
                return Err(format!(
                    "{name}: expected {expected} RGBA bytes, found {}",
                    bytes.len()
                ));
            }
            chunks.push(bytes);
        }
        let mut clip = |enabled, name| {
            if enabled {
                pcm(&read(name)?).map_err(|why| format!("{name}: {why}"))
            } else {
                Ok(Vec::new())
            }
        };
        Ok(Self {
            images: Some(images),
            chunks,
            count,
            click: clip(cfg.click, "click.pcm")?,
            hover: clip(cfg.hover, "hover.pcm")?,
            gain: f32::from(cfg.volume) / 100.,
        })
    }

    fn image(&self, elapsed: Duration) -> (usize, &[u8]) {
        let i = ((elapsed.as_nanos() * 12 / 1_000_000_000) % self.count as u128) as usize;
        let offset = i % CHUNK * FRAME;
        (i, &self.chunks[i / CHUNK][offset..offset + FRAME])
    }
}

#[derive(Default)]
struct Player {
    media: Media,
    started: Option<Instant>,
    uploaded: Option<usize>,
    texture: bool,
    overlays: [bool; 4],
    playing: [Option<SoundRef>; 2],
}

thread_local! {
    static PLAYER: RefCell<Player> = RefCell::default();
}

pub fn load(host: &dyn ClientHost, cfg: &Layout) -> Result<(), String> {
    // Read every referenced file before touching live playback. A partial
    // export must not replace the old movie or either sound.
    let files = host.config_files();
    let media = Media::read(cfg, |file| {
        let path = ConfigPath::new(&format!("frostui/{file}")).unwrap();
        files
            .read(&path)
            .map_err(|error| format!("{file}: {error}"))
    })?;
    PLAYER.with_borrow_mut(|p| {
        for handle in p.playing.iter_mut().filter_map(Option::take) {
            handle.stop(host);
        }
        p.media = media;
        p.started = None;
        p.uploaded = None;
    });
    Ok(())
}

// An empty slot releases the texture previously owned by that slot.
fn upload(
    host: &mut dyn ClientHost,
    name: &str,
    [w, h]: [u32; 2],
    pixels: &[u8],
    live: bool,
) -> bool {
    let id = Identifier::parse(name).unwrap();
    if !pixels.is_empty() {
        let result = if live {
            host.update_dynamic_texture(&id, w, h, pixels)
        } else {
            let sampler = DynamicTextureSampler::new(
                DynamicTextureFilter::Linear,
                DynamicTextureAddress::ClampToEdge,
            );
            host.create_dynamic_texture_with(&id, w, h, pixels, sampler)
        };
        match result {
            Ok(()) => return true,
            Err(error) => eprintln!("Frost UI: {name} unavailable: {error:?}"),
        }
    }
    if live {
        let _ = host.free_dynamic_texture(&id);
    }
    false
}

pub fn frame(host: &mut dyn ClientHost) {
    PLAYER.with_borrow_mut(|p| {
        if let Some(images) = p.media.images.take() {
            for (i, pixels) in images.iter().enumerate() {
                p.overlays[i] = upload(host, OVERLAYS[i], [SIDE; 2], pixels, p.overlays[i]);
            }
            if p.media.count == 0 && p.texture {
                p.texture = upload(host, SPRITE, [WIDTH, HEIGHT], &[], true);
            }
        }
        if p.media.count == 0 {
            return;
        }
        if p.media.count == 1 && p.uploaded.is_some() {
            return;
        }
        if host.current_screen().is_none_or(|s| s.id != "title") {
            p.started = None;
            return;
        }
        let elapsed = p.started.get_or_insert_with(Instant::now).elapsed();
        let (index, pixels) = p.media.image(elapsed);
        if p.uploaded == Some(index) {
            return;
        }
        p.texture = upload(host, SPRITE, [WIDTH, HEIGHT], pixels, p.texture);
        p.uploaded = p.texture.then_some(index);
        if !p.texture {
            // Keep the built-in landscape until the next media reload.
            p.media.count = 0;
            p.media.chunks.clear();
        }
    })
}

pub fn image(draw: &mut dyn DrawContext, slot: usize, rect: [f32; 4]) -> bool {
    OVERLAYS.get(slot).is_some_and(|&name| {
        PLAYER.with_borrow(|p| p.overlays[slot])
            && draw.sprite(name, [0., 0., SIDE as f32, SIDE as f32], rect, None)
    })
}

// Centre-crop like CSS object-fit: cover, with the original aspect ratio.
fn cover([w, h]: [f32; 2]) -> [f32; 4] {
    let (width, height) = (WIDTH as f32, HEIGHT as f32);
    let scale = (w / width).max(h / height);
    let (sw, sh) = (w / scale, h / scale);
    [(width - sw) / 2., (height - sh) / 2., sw, sh]
}

pub fn draw(draw: &mut dyn DrawContext) -> bool {
    let [w, h] = draw.size();
    w > 0.
        && h > 0.
        && PLAYER.with_borrow(|p| p.uploaded.is_some())
        && draw.sprite(SPRITE, cover([w, h]), [0., 0., w, h], None)
}

pub fn sound(host: &dyn ClientHost, hover: bool) {
    PLAYER.with_borrow_mut(|p| {
        let samples = if hover {
            &p.media.hover
        } else {
            &p.media.click
        };
        if p.media.gain == 0. || (hover && samples.is_empty()) {
            return;
        }
        // Sweeping across the whole menu should never stack long clips.
        let slot = &mut p.playing[usize::from(hover)];
        if let Some(previous) = slot.take() {
            previous.stop(host);
        }
        *slot = if samples.is_empty() {
            let mut sound = SoundPlay::ui("minecraft:ui.button.click");
            sound.volume = 0.25 * p.media.gain;
            host.play_local_sound(&sound, 0)
        } else {
            let mut sound = SoundPlay::ui(if hover {
                "frostui:hover"
            } else {
                "frostui:click"
            });
            sound.volume = p.media.gain;
            host.play_local_pcm(&sound, samples, RATE, 1, 0, 0)
        };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(video: u16, images: u8, hover: bool, volume: u8) -> Layout {
        let mut cfg: Layout = serde_json::from_slice(crate::defaults::DEFAULTS).unwrap();
        cfg.video = video;
        cfg.images = images;
        cfg.click = false;
        cfg.hover = hover;
        cfg.volume = volume;
        cfg
    }

    #[test]
    fn only_enabled_overlays_are_read_and_their_slot_numbers_stay_stable() {
        let data = Media::read(&config(0, 0b1010, false, 50), |name| match name {
            "image1.bin" => Ok(vec![10; IMAGE]),
            "image3.bin" => Ok(vec![30; IMAGE]),
            _ => panic!("unexpected {name}"),
        })
        .unwrap();
        let [zero, one, two, three] = data.images.unwrap();
        assert!(zero.is_empty() && two.is_empty());
        assert_eq!((one[0], three[0]), (10, 30));
        for length in [IMAGE - 1, IMAGE + 1] {
            assert!(Media::read(&config(0, 1, false, 50), |_| Ok(vec![0; length])).is_err());
        }
        assert!(Media::read(&config(0, 16, false, 50), |_| panic!()).is_err());
    }

    #[test]
    fn disabled_media_never_reads_old_files() {
        let data = Media::read(&config(0, 0, false, 75), |_| panic!()).unwrap();
        assert_eq!(data.gain, 0.75);
        assert!(data.chunks.is_empty() && data.hover.is_empty() && data.click.is_empty());
    }

    #[test]
    fn partial_exports_and_out_of_range_values_are_rejected() {
        assert!(Media::read(&config(73, 0, false, 50), |_| panic!()).is_err());
        assert!(Media::read(&config(0, 0, false, 101), |_| panic!()).is_err());
        assert!(Media::read(&config(1, 0, false, 10), |_| Ok(vec![0; FRAME - 1])).is_err());
        assert!(
            Media::read(&config(1, 0, true, 10), |file| match file {
                "frame0.bin" => Ok(vec![0; FRAME]),
                "hover.pcm" => Err("missing".into()),
                _ => panic!(),
            })
            .is_err()
        );
    }

    #[test]
    fn frame_schedule_skips_stale_frames_across_chunks_then_loops() {
        let data = Media::read(&config(19, 0, false, 10), |file| match file {
            "frame0.bin" => Ok(vec![1; FRAME * CHUNK]),
            "frame1.bin" => Ok(vec![2; FRAME]),
            _ => panic!(),
        })
        .unwrap();
        for (millis, expected, byte) in [(0, 0, 1), (1499, 17, 1), (1500, 18, 2), (1584, 0, 1)] {
            let (index, pixels) = data.image(Duration::from_millis(millis));
            assert_eq!(index, expected);
            assert_eq!(pixels.len(), FRAME);
            assert_eq!(pixels[0], byte);
        }
    }

    #[test]
    fn signed_mono_clips_are_whole_samples_up_to_five_seconds() {
        assert_eq!(pcm(&[0x01, 0x02, 0, 0x80]).unwrap(), [513, i16::MIN]);
        assert!(pcm(&[]).is_err());
        assert!(pcm(&[1, 2, 3]).is_err());
        assert!(pcm(&vec![0; 240_000]).is_ok());
        assert!(pcm(&vec![0; 240_002]).is_err());
    }

    #[test]
    fn crop_is_centred_on_wide_and_narrow_screens() {
        assert_eq!(cover([640., 360.]), [0., 0., 320., 180.]);
        assert_eq!(cover([640., 200.]), [0., 40., 320., 100.]);
        assert_eq!(cover([180., 180.]), [70., 0., 180., 180.]);
    }
}
