//! Optional interaction with the two native shader packs and Horizon's LOD stream.
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

pub static SHADER_RUNS: AtomicBool = AtomicBool::new(true);
pub static SHADER_LOD: AtomicBool = AtomicBool::new(true);
pub static GPU_TIMES: AtomicBool = AtomicBool::new(false);
pub static HUD: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pack {
    Skyreach,
    Christmas,
}
impl Pack {
    // Renderer::native_pack_name reports the live manifest name, even for
    // the ray-tracing variant. A folder being installed is not sufficient.
    pub fn active(name: Option<&str>) -> Option<Self> {
        match name {
            Some("Skyreach") => Some(Self::Skyreach),
            Some("Scarry Christmas") => Some(Self::Christmas),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Skyreach => "Skyreach",
            Self::Christmas => "Scarry Christmas",
        }
    }
}

// Give a pending far-tile upload some room on an expensive frame. This
// is only for the automatic queue. Keep arrivals and a growing queue at
// full throughput. Never touch the shader, detail, coverage or distance.
pub fn near_budget(
    normal: Duration,
    pack: Option<Pack>,
    far_uploads: bool,
    arriving: bool,
    queued: usize,
    encode: Duration,
) -> Duration {
    if SHADER_LOD.load(Relaxed)
        && pack.is_some()
        && far_uploads
        && !arriving
        && (1..128).contains(&queued)
        && encode >= Duration::from_millis(8)
    {
        normal.min(Duration::from_micros(1500))
    } else {
        normal
    }
}

// Multiple edits in a column produce the same LOD summary. The engine's
// destination set still handles any duplicates across non-adjacent runs.
pub fn columns(input: impl Iterator<Item = (i32, i32)>) -> impl Iterator<Item = (i32, i32)> {
    let mut previous = None;
    input
        .map(|(x, z)| (x >> 4, z >> 4))
        .filter(move |&key| previous.replace(key) != Some(key))
}

#[derive(Default)]
pub struct Reading {
    pub pack: Option<Pack>,
    pub weatherfront: bool,
    pub lod: Option<(usize, usize)>,
    pub island: bool,
    pub refined: bool,
    pub waiting: usize,
    pub uploading: bool,
    pub pass: Option<(String, f32)>,
}
impl Reading {
    pub fn lines(&self, out: &mut Vec<(String, u32)>) {
        if let Some(pack) = self.pack {
            let weather = if pack == Pack::Skyreach && self.weatherfront {
                " + Weatherfront"
            } else {
                ""
            };
            out.push((format!("{}{weather}", pack.label()), 0xffa7ceff));
            if let Some((name, ms)) = &self.pass {
                out.push((format!("GPU   {name}   {ms:.2} ms"), 0xffa7ceff));
            }
        }
        if self.refined {
            out.push(("Pulse Hi-Z".to_owned(), 0xffb5ebd8));
        }
        if let Some((active, ready)) = self.lod {
            let prefix = if self.island { "MCC " } else { "" };
            let transfer = if self.uploading { " ↑" } else { "" };
            out.push((
                format!(
                    "{prefix}LOD   {active}   cache {ready}{transfer}   Q {}",
                    self.waiting
                ),
                0xffb5ebd8,
            ));
        }
    }
}

pub fn slowest(passes: Vec<(String, f32)>) -> Option<(String, f32)> {
    let (name, ms) = passes
        .into_iter()
        .filter(|(name, ms)| !name.trim().is_empty() && ms.is_finite() && *ms > 0.)
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    let label = name.chars().filter(|c| !c.is_control()).take(28).collect();
    Some((label, ms))
}

static LAST: Mutex<Option<(Instant, Reading)>> = Mutex::new(None);
thread_local! {
    static SAMPLE: Cell<Option<(Instant,Option<Pack>)>> = const { Cell::new(None) };
}

pub fn due(pack: Option<Pack>) -> bool {
    if !HUD.load(Relaxed) {
        return false;
    }
    if SAMPLE
        .get()
        .is_some_and(|(t, old)| old == pack && t.elapsed() < Duration::from_secs(1))
    {
        return false;
    }
    SAMPLE.set(Some((Instant::now(), pack)));
    true
}

pub fn record(reading: Reading) {
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), reading));
}

pub fn append(out: &mut Vec<(String, u32)>) {
    if let Some((at, reading)) = &*LAST.lock().unwrap_or_else(|e| e.into_inner())
        && at.elapsed() < Duration::from_secs(3)
    {
        reading.lines(out);
    }
}

pub fn reset() {
    SAMPLE.set(None);
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_running_first_party_packs_share_automatic_upload_time() {
        let normal = Duration::from_millis(2);
        for name in ["Skyreach", "Scarry Christmas"] {
            let pack = Pack::active(Some(name));
            let budget = |base, far, arrive, n, ms| {
                near_budget(base, pack, far, arrive, n, Duration::from_millis(ms))
            };
            assert_eq!(
                budget(normal, true, false, 63, 9),
                Duration::from_micros(1500)
            );
            for (far, arrive, n, ms) in [
                (false, false, 20, 12),
                (true, true, 64, 15),
                (true, false, 128, 20),
                (true, false, 7, 5),
            ] {
                assert_eq!(budget(normal, far, arrive, n, ms), normal);
            }
            assert_eq!(budget(normal / 2, true, false, 70, 30), normal / 2);
        }
        for name in [
            None,
            Some("skyreach"),
            Some("Skyreach beta"),
            Some("Another pack"),
        ] {
            assert_eq!(
                near_budget(
                    normal,
                    Pack::active(name),
                    true,
                    false,
                    1,
                    Duration::from_millis(20)
                ),
                normal
            );
        }
    }
    #[test]
    fn deduplicated_light_runs_cover_all_columns_at_negative_coordinates() {
        let mut edits = vec![(-1, 15); 4096];
        edits.extend([(-16, 0), (-17, 0), (-16, 16), (-1, 15)]);
        assert_eq!(
            columns(edits.into_iter()).collect::<Vec<_>>(),
            [(-1, 0), (-2, 0), (-1, 1), (-1, 0)]
        );
        assert_eq!(columns(std::iter::empty()).count(), 0);
    }
    #[test]
    fn gpu_results_and_weather_are_scoped_to_the_current_pack() {
        let passes = vec![
            ("A".into(), 0.2),
            ("Clouds".into(), 1.1),
            ("bad".into(), f32::NAN),
            ("".into(), 5.),
        ];
        let mut r = Reading {
            pack: Some(Pack::Skyreach),
            weatherfront: true,
            pass: slowest(passes),
            lod: Some((13, 32)),
            island: true,
            ..Reading::default()
        };
        let mut lines = vec![];
        r.lines(&mut lines);
        assert!(lines[0].0.contains("Weatherfront"));
        assert!(lines[1].0.contains("Clouds") && lines[1].0.contains("1.10 ms"));
        assert!(lines[2].0.contains("13") && lines[2].0.contains("32"));
        assert!(lines[2].0.starts_with("MCC LOD"));
        r.pack = Some(Pack::Christmas);
        r.pass = slowest(vec![]);
        r.lod = None;
        lines.clear();
        r.lines(&mut lines);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].0, "Scarry Christmas");
    }
}
