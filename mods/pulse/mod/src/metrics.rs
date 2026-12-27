use mod_api::{PayloadCodec, ServerHost};

// No names, coordinates or per-mod data cross the connection.
#[derive(Clone, Copy, Default, PayloadCodec)]
pub struct Sample {
    pub tps: f32,
    pub mspt: f32,
    pub p95: f32,
    pub done: i32,
    pub total: i32,
    pub cps: f32,
    pub paused: bool,
}

pub fn p95_ms(values: &mut [u64]) -> f32 {
    if values.is_empty() {
        return 0.;
    }
    let i = (values.len() * 95).div_ceil(100) - 1;
    *values.select_nth_unstable(i).1 as f32 / 1e6
}

pub fn server_p95(host: &dyn ServerHost) -> f32 {
    let mut ticks = host.tick_times();
    ticks.retain(|n| *n > 0);
    p95_ms(&mut ticks)
}

pub fn rss() -> String {
    let prefix = if cfg!(any(target_os = "linux", target_os = "android")) {
        "~"
    } else {
        ""
    };
    memory_stats::memory_stats()
        .map(|m| format!("{prefix}{} MiB", m.physical_mem / 1_048_576))
        .unwrap_or_else(|| "—".into())
}

pub fn load(rate: f32, mspt: f64) -> f64 {
    if rate > 0. && mspt >= 0. {
        f64::from(rate) * mspt / 1000.
    } else {
        1.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentile_handles_short_windows_and_outliers() {
        assert_eq!(p95_ms(&mut []), 0.);
        let mut v = [3_000_000; 20];
        v[0] = 50_000_000;
        assert_eq!(p95_ms(&mut v), 3.);
        assert_eq!(p95_ms(&mut [3_000_000, 20_000_000]), 20.);
    }

    #[test]
    fn respects_nonstandard_tick_rates() {
        assert_eq!(load(20., 40.), 0.8);
        assert_eq!(load(10., 40.), 0.4);
        assert_eq!(load(40., 40.), 1.6);
        assert_eq!(load(0., 0.), 1.);
    }

    #[test]
    fn sample_round_trip() {
        let s = Sample {
            tps: 19.8,
            done: 70000,
            paused: true,
            ..Default::default()
        };
        let bytes = mod_api::encode_payload(&s, 64).unwrap();
        let other: Sample = mod_api::decode_payload(&bytes).unwrap();
        assert_eq!((other.tps, other.done, other.paused), (19.8, 70000, true));
    }
}
