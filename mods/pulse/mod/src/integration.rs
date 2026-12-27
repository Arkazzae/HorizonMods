//! Optional interaction with the two native shader packs and Horizon's LOD stream.
use std::cell::RefCell;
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

// Consecutive runs need just the last key. Use a larger filter only
// when the batch starts by alternating between nearby columns.
pub fn observe_columns(
    edits: impl ExactSizeIterator<Item = (i32, i32)> + Clone,
    observe: impl FnMut((i32, i32)),
) {
    let columns = edits.map(|(x, z)| (x >> 4, z >> 4));
    let local = columns.len() >= 64 && {
        let mut sample = columns.clone();
        let first = sample.next().unwrap();
        sample.clone().next() != Some(first)
            && sample
                .take(15)
                .all(|(x, z)| first.0.abs_diff(x) < 8 && first.1.abs_diff(z) < 8)
    };
    if local {
        // Each entry includes both full coordinates. A collision can only
        // cause an extra lookup in Horizon's set. The sentinel is outside
        // the range of a block coordinate shifted by four.
        let mut recent = [(i32::MIN, 0); 64];
        columns
            .filter(move |&key| {
                let slot = (key.0 as usize & 7) | ((key.1 as usize & 7) << 3);
                std::mem::replace(&mut recent[slot], key) != key
            })
            .for_each(observe);
    } else {
        let mut previous = None;
        columns
            .filter(move |&key| previous.replace(key) != Some(key))
            .for_each(observe);
    }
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
    pub submit_p95: Option<f32>,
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
            if let Some(ms) = self.submit_p95 {
                out.push((format!("Submit p95   {ms:.2} ms"), 0xffa7ceff));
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

#[derive(Default)]
struct Window {
    start: Option<Instant>,
    pack: Option<Pack>,
    waits: Vec<u64>,
}

impl Window {
    fn sample(
        &mut self,
        now: Instant,
        pack: Option<Pack>,
        wait: Option<Duration>,
    ) -> Option<Reading> {
        if pack != self.pack || wait.is_none() {
            self.waits.clear();
        }
        if let Some(wait) = wait
            && self.waits.len() < 2048
        {
            self.waits.push(wait.as_nanos() as u64);
        }
        if self.pack == pack
            && self
                .start
                .is_some_and(|start| now.duration_since(start) < Duration::from_secs(1))
        {
            return None;
        }
        let submit_p95 = (self.pack == pack && self.start.is_some() && !self.waits.is_empty())
            .then(|| crate::metrics::p95_ms(&mut self.waits));
        self.waits.clear();
        self.start = Some(now);
        self.pack = pack;
        Some(Reading {
            pack,
            submit_p95,
            ..Reading::default()
        })
    }
}

thread_local! {
    static SAMPLE: RefCell<Window> = RefCell::default();
}

pub fn sample(pack: Option<Pack>, wait: Option<Duration>) -> Option<Reading> {
    if !HUD.load(Relaxed) {
        return None;
    }
    SAMPLE.with_borrow_mut(|w| w.sample(Instant::now(), pack, wait))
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
    SAMPLE.replace(Window::default());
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
        let mut got = vec![];
        observe_columns(edits.into_iter(), |key| got.push(key));
        assert_eq!(got, [(-1, 0), (-2, 0), (-1, 1), (-1, 0)]);
        observe_columns(std::iter::empty(), |_| panic!("empty input"));
    }
    #[test]
    fn interleaved_floors_and_cache_collisions_keep_all_columns() {
        let mut edits: Vec<_> = (0..215)
            .flat_map(|_| (0..64).map(|i| (16 * (i % 8 - 4), 16 * (i / 8 - 4))))
            .collect();
        let collisions = [
            (128, 128),
            (0, 0),
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
        ];
        edits.extend(collisions);
        let mut got = vec![];
        observe_columns(edits.into_iter(), |key| got.push(key));
        assert_eq!(got.len(), 64 + collisions.len());
        assert_eq!(&got[64..], &collisions.map(|(x, z)| (x >> 4, z >> 4)));
    }
    #[test]
    fn clustered_filter_keeps_first_visits_across_the_batch_threshold() {
        for len in [0, 1, 63, 64, 65, 4096] {
            let inputs: Vec<_> = (0..len)
                .map(|i| {
                    if i < 16 {
                        (i % 3 * 16, -16)
                    } else {
                        (i % 29 * 128 - 256, i % 23 * -16)
                    }
                })
                .collect();
            let first_visits = |keys: Vec<(i32, i32)>| {
                let mut seen = std::collections::BTreeSet::new();
                keys.into_iter()
                    .filter(|&key| seen.insert(key))
                    .collect::<Vec<_>>()
            };
            let expected = inputs.iter().map(|&(x, z)| (x >> 4, z >> 4)).collect();
            let mut observed = vec![];
            observe_columns(inputs.into_iter(), |key| observed.push(key));
            assert_eq!(first_visits(observed), first_visits(expected));
        }
    }

    #[test]
    fn submit_percentile_counts_zero_waits_and_resets_with_the_pack() {
        let start = Instant::now();
        let mut window = Window::default();
        let sky = Some(Pack::Skyreach);
        let other = Some(Pack::Christmas);
        let stall = Some(Duration::from_millis(6));
        let idle = Some(Duration::ZERO);
        let at = |i| start + Duration::from_millis(i);
        assert!(
            window
                .sample(start, sky, stall)
                .unwrap()
                .submit_p95
                .is_none()
        );
        for i in 1..20 {
            assert!(window.sample(at(i * 50), sky, idle).is_none());
        }
        let quiet = window.sample(at(1000), sky, stall).unwrap();
        assert_eq!(quiet.submit_p95, Some(0.0));
        window.sample(at(1100), sky, stall);
        let busy = window.sample(at(2000), sky, stall).unwrap();
        assert_eq!(busy.submit_p95, Some(6.0));
        let mut lines = vec![];
        busy.lines(&mut lines);
        assert_eq!(lines[1].0, "Submit p95   6.00 ms");
        window.sample(at(2100), sky, stall);
        assert!(
            window
                .sample(at(2200), other, idle)
                .unwrap()
                .submit_p95
                .is_none()
        );
        assert_eq!(
            window.sample(at(3200), other, idle).unwrap().submit_p95,
            Some(0.0)
        );
        window.sample(at(3300), other, stall);
        assert!(
            window
                .sample(at(4200), other, None)
                .unwrap()
                .submit_p95
                .is_none()
        );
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
