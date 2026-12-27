use crate::{LAST, lock, metrics};
use mod_api::*;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering::Relaxed},
};
use std::time::Instant;

pub const LAYER: &str = "pulse:metrics";
pub fn settings() -> Vec<SettingSpec> {
    vec![
        SettingSpec::toggle("hud", "setting.pulse.hud", true),
        SettingSpec::toggle("shader_lod", "setting.pulse.shader_lod", true),
        SettingSpec::toggle("shader_runs", "setting.pulse.shader_runs", true),
        SettingSpec::toggle("shader_gpu", "setting.pulse.shader_gpu", true),
        SettingSpec::toggle("shader_profile", "setting.pulse.shader_profile", false),
        SettingSpec::toggle("hiz", "setting.pulse.hiz", false),
        SettingSpec::toggle("worker_priority", "setting.pulse.worker_priority", false),
        SettingSpec::toggle("visibility", "setting.pulse.visibility", false),
        SettingSpec::toggle("gpu_probe", "setting.pulse.gpu_probe", true),
        SettingSpec::toggle("incremental", "setting.pulse.incremental", true),
        SettingSpec::toggle("vertical", "setting.pulse.vertical", true),
    ]
}

#[derive(Default)]
pub struct Client {
    enabled: AtomicBool,
    frames: Mutex<Frames>,
}

#[derive(Default)]
struct Frames {
    sampled: Option<Instant>,
    last_frame: Option<u64>,
    samples: Vec<u64>,
    lines: Vec<(String, u32)>,
    width: Option<f32>,
}

impl Client {
    pub fn register(&self, r: &mut dyn Registrar) {
        for setting in settings() {
            let _ = r.register_setting(setting);
        }
    }

    pub fn configure(&self, host: &dyn ClientHost) {
        for (setting, flag) in [
            ("shader_lod", &crate::integration::SHADER_LOD),
            ("shader_gpu", &crate::shaders::ENABLED),
            ("shader_runs", &crate::integration::SHADER_RUNS),
            ("gpu_probe", &crate::rendering::GPU),
            ("incremental", &crate::rendering::INCREMENTAL),
            ("vertical", &crate::rendering::VERTICAL),
        ] {
            flag.store(host.setting_bool(setting).unwrap_or(true), Relaxed);
        }
        for (setting, flag) in [
            ("hiz", &crate::terrain::HIZ),
            ("worker_priority", &crate::terrain::JOBS),
            ("visibility", &crate::terrain::VISIBILITY),
        ] {
            flag.store(host.setting_bool(setting).unwrap_or(false), Relaxed);
        }
        // Stop collecting HUD-only data while F1 or the debug overlay hides it.
        let hud = host.setting_bool("hud").unwrap_or(true)
            && host.hud_mode() == HudMode::AllVisible
            && !host.debug_overlay_visible();
        if hud != self.enabled.load(Relaxed) {
            self.clear();
            self.enabled.store(hud, Relaxed);
        }
        crate::integration::HUD.store(hud, Relaxed);
        crate::integration::GPU_TIMES.store(
            hud && host.setting_bool("shader_profile").unwrap_or(false),
            Relaxed,
        );
    }

    pub fn clear(&self) {
        crate::integration::HUD.store(false, Relaxed);
        crate::integration::GPU_TIMES.store(false, Relaxed);
        crate::integration::reset();
        self.enabled.store(false, Relaxed);
        *lock(&self.frames) = Frames::default();
    }

    pub fn frame(&self, host: &dyn ClientHost) {
        if !self.enabled.load(Relaxed) {
            return;
        }
        let Some(stats) = host.client_session().client_frame_stats() else {
            return;
        };
        let mut f = lock(&self.frames);
        if f.last_frame.replace(stats.rendered_frames) == Some(stats.rendered_frames) {
            return;
        }
        if let Some(nanos) = stats.frame_time_ns
            && nanos > 0
            && f.samples.len() < 2048
        {
            f.samples.push(nanos);
        }
        let now = Instant::now();
        if now
            .duration_since(*f.sampled.get_or_insert(now))
            .as_secs_f32()
            < 1.
        {
            return;
        }
        f.sampled = Some(now);
        let fps = stats.fps;
        f.lines.clear();
        f.width = None;
        let p95 = metrics::p95_ms(&mut f.samples);
        f.samples.clear();
        f.lines.push((
            format!("Pulse   {fps:.0} FPS   p95 {p95:.1} ms"),
            0xff64e4cd,
        ));
        f.lines.push((
            format!("RSS  {}   FX  {}", metrics::rss(), host.particle_count()),
            0xffd0dbe7,
        ));
        crate::integration::append(&mut f.lines);
        if let Some((at, s)) = *lock(&LAST)
            && at.elapsed().as_secs() < 4
        {
            f.lines.push((
                format!(
                    "{:.1} TPS   {:.1} MSPT   p95 {:.1} ms",
                    s.tps, s.mspt, s.p95
                ),
                0xfff4f7fa,
            ));
            if s.total > 0 {
                let state = if s.paused {
                    "II".into()
                } else {
                    format!("{:.1} ch/s", s.cps)
                };
                f.lines.push((
                    format!("GEN   {}/{}   {state}", s.done, s.total),
                    0xffffce7b,
                ));
            }
        }
    }

    pub fn draw(&self, draw: &mut dyn DrawContext) {
        if !self.enabled.load(Relaxed) {
            return;
        }
        let mut f = lock(&self.frames);
        if f.lines.is_empty() {
            return;
        }
        // The text changes once per sample. Measuring it every frame adds up at high FPS.
        let width = if let Some(width) = f.width {
            width
        } else {
            let measured = f
                .lines
                .iter()
                .map(|(s, _)| draw.text_width(s))
                .fold(0., f32::max);
            f.width = Some(measured);
            measured
        };
        let [w, h] = draw.size();
        let scale = ((w - 20.) / width.max(1.)).min(1.);
        let height = 8. + f.lines.len() as f32 * 11. * scale;
        if scale < 0.5 || height + 5. > h {
            return;
        }
        draw.fill([5., 5., width * scale + 12., height], 0xc3101824);
        draw.fill([5., 5., 1., height], 0xff48cbb1);
        for (i, (line, color)) in f.lines.iter().enumerate() {
            draw.text_scaled(
                line,
                [11., 10. + i as f32 * 11. * scale],
                *color,
                false,
                scale,
            );
        }
    }
}
