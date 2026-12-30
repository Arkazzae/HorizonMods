// The two finest LOD levels cover one and four chunks respectively.
// A new tile can contain both a previous flight's cached decoration and
// terrain that hasn't been generated yet.
use std::sync::Arc;
type Key = (i32, i32);

pub struct Footprint {
    keys: [Key; 4],
    stride: usize,
}

impl Footprint {
    pub fn new(x: i32, z: i32, stride: i32, side: usize) -> Option<Self> {
        if side != 16 || !matches!(stride, 1 | 2) || x.rem_euclid(16) != 0 || z.rem_euclid(16) != 0
        {
            return None;
        }
        let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
        Some(Self {
            keys: [(cx, cz), (cx + 1, cz), (cx, cz + 1), (cx + 1, cz + 1)],
            stride: stride as usize,
        })
    }

    pub fn keys(&self) -> &[Key] {
        &self.keys[..self.stride * self.stride]
    }

    pub fn resolve<C: Clone>(
        &self,
        found: &[(Key, Arc<[C; 256]>)],
        reduce: impl Fn(&[C; 256], usize, usize, usize) -> C,
        preview: impl FnOnce() -> Vec<C>,
    ) -> Vec<C> {
        if found.is_empty() {
            return preview();
        }
        let lookup = |key| {
            found
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, data)| data.as_ref())
        };
        if self.stride == 1 {
            return lookup(self.keys[0]).map_or_else(preview, |columns| columns.to_vec());
        }
        let chunks = self.keys.map(lookup);
        let mut tile = if chunks.iter().all(Option::is_some) {
            Vec::with_capacity(256)
        } else {
            let grid = preview();
            // An empty grid asks the planner for a retry.
            if grid.len() != 256 {
                return grid;
            }
            grid
        };
        let complete = tile.is_empty();
        for index in 0..256 {
            let (x, z) = (index % 16, index / 16);
            if let Some(chunk) = chunks[(z / 8) * 2 + x / 8] {
                let cell = reduce(chunk, (x % 8) * 2, (z % 8) * 2, 2);
                if complete {
                    tile.push(cell);
                } else {
                    tile[index] = cell;
                }
            }
        }
        tile
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(chunk: &[u16; 256], x: usize, z: usize, stride: usize) -> u16 {
        assert_eq!(stride, 2);
        chunk[z * 16 + x]
    }
    fn chunk(base: u16) -> Arc<[u16; 256]> {
        Arc::new(std::array::from_fn(|i| base + i as u16))
    }

    #[test]
    fn only_aligned_fine_tiles_are_probed() {
        for args in [(-15, 0, 1, 16), (0, 15, 2, 16), (0, 0, 4, 16), (0, 0, 2, 8)] {
            assert!(Footprint::new(args.0, args.1, args.2, args.3).is_none());
        }
        let fine = Footprint::new(416, -1392, 1, 16).unwrap();
        assert_eq!(fine.keys(), &[(26, -87)]);
        let tile = fine.resolve(&[((26, -87), chunk(100))], sample, || panic!());
        assert_eq!(tile[255], 355);
        assert!(fine.resolve(&[], sample, Vec::new).is_empty());
    }
    #[test]
    fn returning_from_a_flight_uses_the_same_canopy_in_all_four_quadrants() {
        let grid = Footprint::new(-32, -1312, 2, 16).unwrap();
        let data = [
            ((-1, -81), chunk(4000)),
            ((-2, -81), chunk(3000)),
            ((-1, -82), chunk(2000)),
            ((-2, -82), chunk(1000)),
        ];
        let tile = grid.resolve(&data, sample, || panic!());
        assert_eq!(
            (tile[0], tile[8], tile[128], tile[136], tile[255]),
            (1000, 2000, 3000, 4000, 4238)
        );
        let partial = grid.resolve(&data[..2], sample, || vec![42; 256]);
        assert_eq!((partial[8], partial[128], partial[255]), (42, 3000, 4238));
        assert!(grid.resolve(&data[..2], sample, Vec::new).is_empty());
    }
}
