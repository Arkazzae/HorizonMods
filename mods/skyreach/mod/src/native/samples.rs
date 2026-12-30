// The integrated sampler normally paints a preview first, then reads
// generated detail from disk. On a revisit that can put a different tree
// in the same spot for a few frames. Use the same saved-first lookup on
// the independent sampling workers before installing a fine tile.
use horizon_client::{
    lod::{Column, Surface},
    streaming::{LodDetail, LodSampler, LodSource},
};
use std::sync::Arc;

struct LocalSource(Arc<dyn LodSource>);

pub fn wrap(source: Arc<dyn LodSource>) -> Arc<dyn LodSource> {
    Arc::new(LocalSource(source))
}

impl LodSource for LocalSource {
    fn sampler(self: Arc<Self>) -> Box<dyn LodSampler> {
        Box::new(Sampler {
            inner: self.0.clone().sampler(),
            worker: false,
            reduced: false,
        })
    }

    fn keeps_observed(&self) -> bool {
        self.0.keeps_observed()
    }
    fn invalidated(&self) -> bool {
        self.0.invalidated()
    }
    fn validation_accepted(&self) -> bool {
        self.0.validation_accepted()
    }
    fn waiting_samplers(&self) -> Option<usize> {
        self.0.waiting_samplers()
    }
}

struct Sampler {
    inner: Box<dyn LodSampler>,
    worker: bool,
    reduced: bool,
}

impl LodSampler for Sampler {
    fn fork(&self) -> Option<Box<dyn LodSampler>> {
        Some(Box::new(Self {
            inner: self.inner.fork()?,
            worker: true,
            reduced: self.reduced,
        }))
    }

    fn request_detail(&mut self, keys: &[(i32, i32)], center: [i32; 2]) {
        self.inner.request_detail(keys, center);
    }

    fn drain_details(&mut self) -> Vec<LodDetail> {
        self.inner.drain_details()
    }

    fn observed(&mut self, key: (i32, i32), columns: &Arc<[Column; 256]>) {
        self.inner.observed(key, columns);
    }

    fn set_approximate(&mut self, reduced: bool) {
        self.reduced = reduced;
        self.inner.set_approximate(reduced);
    }

    fn set_max_saved_stride(&mut self, stride: i32) {
        self.inner.set_max_saved_stride(stride);
    }
    fn sample(&mut self, x: i32, z: i32) -> Option<Surface> {
        self.inner.sample(x, z)
    }
    fn column(&mut self, x: i32, z: i32) -> Column {
        self.inner.column(x, z)
    }
    fn reduced_column(&mut self, x: i32, z: i32, width: i32) -> Column {
        self.inner.reduced_column(x, z, width)
    }

    fn grid(&mut self, x: i32, z: i32, stride: i32, side: usize) -> Vec<Column> {
        // Only the owner has a decoration builder and queued results.
        // On a fork, a miss is immediate and cannot displace its requests.
        if self.worker
            && !self.reduced
            && let Some(tile) = skyreach::canopy::Footprint::new(x, z, stride, side)
        {
            self.inner
                .request_detail(tile.keys(), [x + 8 * stride, z + 8 * stride]);
            let found = self.inner.drain_details();
            return tile.resolve(&found, Column::reduced, || {
                self.inner.grid(x, z, stride, side)
            });
        }
        self.inner.grid(x, z, stride, side)
    }
}
