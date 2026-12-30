// The first eleven chunk rings still have individual plants. One more
// ring is needed for connected models, corner light and biome blending.
pub const OUTER: i32 = 11;
use std::time::{Duration, Instant};
type Key = (i32, i32);

pub fn distance((x, z): Key, (cx, cz): Key) -> i32 {
    (x - cx).abs().max((z - cz).abs())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    Surface,
    Full,
}

impl Depth {
    // Use stored skylight, independent of the hour and of local light
    // sources. A shaft can light the eye even deep inside a cave. Check
    // for a roof one section up on three sides before treating it as sky.
    pub fn at(light: impl Fn(i32, i32, i32) -> u8) -> Self {
        let covered = |x, y, z| light(x, y, z) >> 4 <= 4;
        if covered(0, 0, 0)
            || [(16, 0), (-16, 0), (0, 16), (0, -16)]
                .into_iter()
                .filter(|&(x, z)| covered(x, 16, z))
                .count()
                >= 3
        {
            Self::Full
        } else {
            Self::Surface
        }
    }

    pub fn first_section(self, lowest_sky: impl FnOnce() -> Option<usize>) -> usize {
        match self {
            // Include shaded cliff faces just below the first skylit layer.
            Self::Surface => lowest_sky().unwrap_or(0).saturating_sub(1),
            Self::Full => 0,
        }
    }

    // Upgrade in place on descent. A deep mesh already contains the
    // surface, so crossing a skylight shaft need not rebuild it.
    pub fn covers(self, requested: Self) -> bool {
        self == Self::Full || requested == Self::Surface
    }
}

// A newly lit column has a real canopy even before all neighbours
// needed to mesh it arrive. The boundary gets first use of the shared
// observation queue. The client already handles the inner columns.
pub fn observation_order(d: i32) -> i32 {
    (d - OUTER).abs()
}

// At a reversal reuse the old mesh for two extra rows. If the summary
// was delayed, allow one more row before returning ownership anyway.
// A teleport must not pin a previous view.
pub fn retain_surface(d: i32, near: i32, summarized: bool) -> bool {
    (near - 1..=OUTER + if summarized { 2 } else { 3 }).contains(&d)
}

// The first surface ring draws on neighbours back into the near area.
fn radius((x, z): Key, near: i32, ready: impl Fn(Key) -> bool) -> i32 {
    if near >= OUTER {
        return near;
    }
    for r in near..=OUTER + 1 {
        if (-r..=r).any(|i| {
            !ready((x + i, z - r))
                || !ready((x + i, z + r))
                || !ready((x - r, z + i))
                || !ready((x + r, z + i))
        }) {
            return (r - 2).max(near);
        }
    }
    OUTER
}

// When crossing a chunk boundary the server can be one row short
// until its light jobs finish. Avoid pulsing the entire field of grass.
#[derive(Default)]
pub struct Extent {
    pub chunks: i32,
    missing_since: Option<Instant>,
}

impl Extent {
    pub fn update(&mut self, now: Instant, center: Key, near: i32, ready: impl Fn(Key) -> bool) {
        let wanted = radius(center, near, ready);
        if wanted < self.chunks {
            let since = self.missing_since.get_or_insert(now);
            if now.saturating_duration_since(*since) < Duration::from_secs(2) {
                return;
            }
        }
        self.chunks = wanted;
        self.missing_since = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cave_depth_uses_stored_sky_even_beside_lava_or_under_a_shaft() {
        assert_eq!(Depth::at(|_, _, _| 0xf0), Depth::Surface);
        assert_eq!(Depth::at(|_, _, _| 0x0f), Depth::Full);
        let shaft = Depth::at(|x, y, z| {
            if y == 0 || (x == 16 && z == 0) {
                0xf0
            } else {
                0
            }
        });
        assert_eq!(shaft, Depth::Full);
        let cliff = Depth::at(|x, _, z| if x > 0 || z > 0 { 0 } else { 0xf0 });
        assert_eq!(cliff, Depth::Surface);
    }

    #[test]
    fn descending_in_the_same_column_extends_the_mesh_to_the_world_floor() {
        // With a floor of -64, the old first section was at Y=32.
        // The chamber at Y=-36 needs section 1 and the lava below it.
        let daylight = || Some(7);
        assert_eq!(Depth::Surface.first_section(daylight), 6);
        assert!(!Depth::Surface.covers(Depth::Full));
        assert_eq!(Depth::Full.first_section(daylight), 0);
        assert!(Depth::Full.covers(Depth::Surface));
        assert!(Depth::Full.covers(Depth::Full));
        assert_eq!(Depth::Surface.first_section(|| None), 0);
        assert_eq!(Depth::Surface.first_section(|| Some(0)), 0);
    }

    #[test]
    fn canopy_survives_a_turn_and_a_delayed_summary_but_not_a_teleport() {
        assert!(retain_surface(1, 2, true));
        assert!(retain_surface(OUTER + 1, 2, true));
        assert!(retain_surface(OUTER + 2, 2, true));
        assert!(retain_surface(OUTER + 3, 2, false));
        assert!(!retain_surface(OUTER + 3, 2, true));
        assert!(!retain_surface(OUTER + 4, 2, false));
        assert!(!retain_surface(50, 2, false));
        assert!(observation_order(OUTER) < observation_order(OUTER + 1));
        assert!(observation_order(OUTER + 1) < observation_order(OUTER - 2));
    }

    #[test]
    fn surface_reach_in_negative_chunks_is_bounded_by_lit_neighbours() {
        let c = (-20, -29);
        assert_eq!(radius(c, 2, |p| distance(p, c) <= 6), 5);
        assert_eq!(radius(c, 2, |p| distance(p, c) <= 10), 9);
        assert_eq!(radius(c, 8, |p| distance(p, c) <= 10), 9);
        assert_eq!(distance((-15, -34), c), 5);
        assert_eq!(radius(c, 2, |p| p != (-14, -35)), 4);
        assert_eq!(radius(c, 2, |p| p != (-24, -29)), 2);
        assert_eq!(radius(c, 2, |p| p != (-23, -29)), 2);
    }
    #[test]
    fn extended_meadow_requires_the_outer_neighbours_even_at_rd_two() {
        let c = (2, -85);
        for near in [2, 8, 9, 10] {
            assert_eq!(radius(c, near, |p| distance(p, c) <= 11), 10);
            assert_eq!(radius(c, near, |p| distance(p, c) <= 12), 11);
        }
        assert_eq!(radius(c, 11, |_| panic!()), 11);
    }

    #[test]
    fn no_extra_range_without_neighbours_or_at_normal_distances() {
        assert_eq!(radius((0, 0), 2, |_| false), 2);
        assert_eq!(radius((0, 0), 12, |_| panic!()), 12);
    }

    #[test]
    fn a_late_row_does_not_change_the_grass_or_shadow_range() {
        let mut extent = Extent::default();
        let t = Instant::now();
        for (ms, row_ready, expected) in [
            (0, true, 5),
            (100, false, 5),
            (400, true, 5),
            (1800, false, 5),
            (2200, false, 5),
            (3810, false, 4),
            (4000, true, 5),
        ] {
            extent.update(t + Duration::from_millis(ms), (1, 0), 2, |(x, _)| {
                x <= 7 && (row_ready || x != 7)
            });
            assert_eq!(extent.chunks, expected);
        }
    }
}
