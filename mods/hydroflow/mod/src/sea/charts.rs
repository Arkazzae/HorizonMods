//! Keeps the charts of the chunks around and tells which of them have to be drawn again.
use super::{Chart, Coast, Depths};
use std::collections::HashMap;
use std::sync::Arc;

pub type At = [i32; 2];

/// Ticks until a depth read from the blocks is checked again.
const TRUSTED: i64 = 100;
/// Ticks without news from the neighbours before a chunk is drawn again. Land arrives chunk by chunk.
const SETTLED: i64 = 8;
/// A difference in openness that is worth a new mesh, out of `MOST`.
const SEEN: u8 = 2;

#[derive(Default)]
pub struct Charts {
    depths: HashMap<At, (Box<Depths>, i64)>,
    charts: HashMap<At, (Arc<Chart>, i64)>,
    shown: HashMap<At, Arc<Chart>>,
    news: HashMap<At, i64>,
}

fn around([x, z]: At) -> impl Iterator<Item = At> {
    (0..25).map(move |i| [x + i % 5 - 2, z + i / 5 - 2])
}

impl Charts {
    /// Takes the depths of a chunk whose blocks may have changed.
    pub fn sound(&mut self, at: At, depths: Depths, now: i64) {
        let old = self.depths.insert(at, (Box::new(depths), now));
        if old.is_some_and(|(old, _)| *old == depths) {
            return;
        }
        for near in around(at) {
            self.charts.remove(&near);
            if self.shown.contains_key(&near) {
                self.news.insert(near, now);
            }
        }
    }

    /// The chart of a chunk. `read` looks at the blocks, if the chunk is loaded.
    pub fn chart(&mut self, at: At, now: i64, read: &dyn Fn(At) -> Option<Depths>) -> Arc<Chart> {
        if let Some((chart, made)) = self.charts.get(&at)
            && (0..TRUSTED).contains(&(now - made))
        {
            return chart.clone();
        }
        for near in around(at) {
            let trusted = self.depths.get(&near).is_some_and(|(_, seen)| (0..TRUSTED).contains(&(now - seen)));
            if !trusted && let Some(depths) = read(near) {
                self.sound(near, depths, now);
            }
        }
        let depth = |x: usize, z: usize| {
            self.depths.get(&[at[0] + x as i32 - 2, at[1] + z as i32 - 2]).map(|(depths, _)| &**depths)
        };
        let chart = Arc::new(Chart::new(std::array::from_fn(|z| std::array::from_fn(|x| depth(x, z)))));
        self.charts.insert(at, (chart.clone(), now));
        chart
    }

    pub fn known(&self, at: At) -> Option<&Chart> {
        self.charts.get(&at).map(|(chart, _)| &**chart)
    }

    /// How waves reach the shore in a chunk that is drawn.
    pub fn coast(&self, at: At) -> Option<&Coast> {
        self.shown.get(&at)?.1.as_deref()
    }

    /// Remembers what the mesh of a chunk shows.
    pub fn show(&mut self, at: At, chart: Arc<Chart>) {
        self.news.remove(&at);
        self.shown.insert(at, chart);
    }

    /// At most `most` chunks whose mesh no longer shows their chart.
    pub fn outdated(&mut self, most: usize, now: i64, read: &dyn Fn(At) -> Option<Depths>) -> Vec<At> {
        let settled = |since: i64| !(0..SETTLED).contains(&(now - since));
        let due: Vec<At> = self.news.iter().filter(|(_, since)| settled(**since)).map(|(at, _)| *at).take(most).collect();
        due.into_iter()
            .filter(|&at| {
                self.news.remove(&at);
                let chart = self.chart(at, now, read);
                let Some(shown) = self.shown.get_mut(&at) else { return false };
                let pairs = shown.0.as_flattened().iter().zip(chart.0.as_flattened());
                let worn = pairs.into_iter().any(|(a, b)| a.abs_diff(*b) > SEEN);
                // No mesh holds the coast, so a new one counts at once.
                if !worn && shown.1 != chart.1 {
                    *shown = Arc::new(Chart(shown.0, chart.1.clone()));
                }
                worn
            })
            .collect()
    }

    /// Drops what lies in chunks that are gone.
    pub fn retain(&mut self, loaded: impl Fn(At) -> bool) {
        self.depths.retain(|&at, _| loaded(at));
        self.charts.retain(|&at, _| loaded(at));
        self.shown.retain(|&at, _| loaded(at));
        self.news.retain(|&at, _| loaded(at));
    }
}

#[cfg(test)]
mod tests {
    use super::super::MOST;
    use super::*;

    #[test]
    fn land_that_arrives_late_calms_the_sea_beside_it() {
        let mut charts = Charts::default();
        let sea = |[x, _]: At| (x >= 0).then_some([24; 256]);
        let open = charts.chart([0, 0], 0, &sea);
        assert!(open.0.as_flattened().iter().all(|&o| o == MOST));
        charts.show([0, 0], open);
        assert!(charts.outdated(9, 50, &sea).is_empty());

        // The coast appears in the chunk to the west.
        charts.sound([-1, 0], [0; 256], 50);
        assert!(charts.outdated(9, 51, &sea).is_empty(), "drawn again before the rest arrived");
        assert_eq!(charts.outdated(9, 60, &sea), [[0, 0]]);
        let calm = charts.chart([0, 0], 60, &sea);
        assert!(calm.0[8][0] < MOST / 4 && calm.0[8][16] > calm.0[8][0]);
        charts.show([0, 0], calm);
        assert!(charts.outdated(9, 90, &sea).is_empty());
    }

    #[test]
    fn distant_chunks_keep_their_mesh() {
        let mut charts = Charts::default();
        let sea = |_: At| Some([24; 256]);
        let chart = charts.chart([10, 10], 0, &sea);
        charts.show([10, 10], chart);
        charts.sound([0, 0], [0; 256], 10);
        assert!(charts.outdated(9, 40, &sea).is_empty());
        charts.retain(|_| false);
        assert!(charts.depths.is_empty() && charts.shown.is_empty());
    }
}
