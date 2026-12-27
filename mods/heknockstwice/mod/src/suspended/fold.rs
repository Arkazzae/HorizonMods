//! Per-view architecture. Render vanilla models into the scene without changing
//! chunk data, light propagation, pathfinding or another player's sight lines.
use super::{Point, VALLEY};
use mod_api::*;
use std::sync::Mutex;

macro_rules! blocks {
    ($($kind:ident => $name:literal),*) => {
        #[derive(Clone, Copy)]
        enum Material { $($kind),* }
        const MODELS: &[&str] = &[$(concat!("minecraft:block/", $name)),*];
    }
}
blocks!(
    Wall => "polished_basalt",
    Tile => "deepslate_tiles",
    Ash => "polished_tuff",
    Rust => "red_nether_bricks",
    Wood => "stripped_dark_oak_log",
    Mat => "red_wool",
    Door => "dark_oak_door_bottom_left",
    Top => "dark_oak_door_top_left",
    Stone => "black_concrete",
    Edge => "obsidian",
    Crack => "magma_block"
);
use Material::*;

static MODELS_READY: Mutex<Vec<Option<ModelRef>>> = Mutex::new(Vec::new());
pub(crate) fn declare(event: &mut StandaloneModelsEvent<'_>) {
    event
        .models
        .extend(MODELS.iter().map(|name| name.to_string()));
}
pub(crate) fn load(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let models = MODELS
        .iter()
        .map(|name| {
            assets
                .model(&Identifier::parse(name).ok()?)
                .map_err(|why| eprintln!("{name}: {why:?}"))
                .ok()
        })
        .collect();
    *MODELS_READY.lock().unwrap() = models;
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Doors {
    #[default]
    Absent,
    Far,
    Noticed,
    Close(i32),
}

pub(super) struct Fold {
    doors: Doors,
    low: bool,
    long: bool,
    knocks: Option<(Point, u8)>,
    batches: Vec<Vec<ModelInstance>>,
}

struct Eye {
    at: Point,
    forward: Point,
}
impl Eye {
    // All eight corners must have passed behind the camera plane, even
    // with a wide FOV or a third-person camera looking back at the player.
    fn behind(&self, lo: Point, hi: Point) -> bool {
        (0..3)
            .map(|i| {
                let p = if self.forward[i] > 0. { hi[i] } else { lo[i] };
                (p - self.at[i]) * self.forward[i]
            })
            .sum::<f64>()
            < -1.
    }
    fn looking_at(&self, point: Point) -> bool {
        let d = [0, 1, 2].map(|i| point[i] - self.at[i]);
        (0..3).map(|i| d[i] * self.forward[i]).sum::<f64>() > 0.88 * d[0].hypot(d[1]).hypot(d[2])
    }
}
impl Fold {
    pub(super) const fn new() -> Self {
        Self {
            doors: Doors::Absent,
            low: false,
            long: false,
            knocks: None,
            batches: Vec::new(),
        }
    }
    fn advance(&mut self, [x, _, z]: Point, eye: Eye) {
        let mut changed = false;
        if x.abs() < 12. && (30.0..=49.).contains(&z) {
            match self.doors {
                Doors::Absent if eye.behind([-8., -1., 54.], [10., 4., 58.]) => {
                    self.doors = Doors::Far;
                    changed = true;
                }
                Doors::Far if eye.looking_at([0.5, 1.5, 56.5]) => self.doors = Doors::Noticed,
                Doors::Noticed if eye.behind([-8., -1., z + 3.], [15., 4., 58.]) => {
                    changed = true;
                    let near = (z.floor() as i32 + 6).clamp(39, 52);
                    self.knocks = Some((
                        [
                            f64::from(crate::realm::road(near)) + 5.5,
                            1.,
                            f64::from(near) + 0.5,
                        ],
                        0,
                    ));
                    self.doors = Doors::Close(near);
                }
                _ => {}
            }
        }
        if !self.low && z <= -6. && eye.behind([-6., 2., -5.], [7., 17., 6.]) {
            self.low = true;
            changed = true;
        }
        if !self.long && z <= -29. && eye.behind([-14., 0., -22.], [7., 8., -5.]) {
            self.long = true;
            changed = true;
        }
        if changed {
            self.rebuild();
        }
    }

    pub(super) fn knock(&mut self) -> Option<(Point, f32)> {
        let (at, age) = self.knocks?;
        self.knocks = (age < 16).then_some((at, age + 1));
        match age {
            6 => Some((at, 0.64)),
            16 => Some((at, 0.53)),
            _ => None,
        }
    }
    fn put(&mut self, block: Material, [x, y, z]: [i32; 3], light: u8) {
        let origin = [0, 1, 2].map(|i| f64::from(VALLEY[i] + [x, y, z][i]));
        let transform = if matches!(block, Door | Top) {
            // Pivot both halves around the same hinge, into the road's past.
            let ajar = matches!(self.doors, Doors::Close(_)) && x > crate::realm::road(z);
            let (s, c) = if ajar { 0.64_f32.sin_cos() } else { (0., 1.) };
            [-s, 0., -c, 1., 0., 1., 0., 0., c, 0., -s, 0.43]
        } else {
            IDENTITY_TRANSFORM
        };
        self.batches[block as usize].push(ModelInstance::new(
            origin,
            transform,
            0xffffffff,
            LightCoords::new(light, 0).unwrap(),
            Overlay::NONE,
        ));
    }

    fn doors_at(&mut self, z: i32) {
        let center = crate::realm::road(z);
        let gap = if matches!(self.doors, Doors::Close(_)) {
            5
        } else {
            6
        };
        for x in [center - gap, center + gap] {
            for dx in -1..=1 {
                self.put(Tile, [x + dx, -1, z], 5);
                self.put(Ash, [x + dx, 2, z], 8);
            }
            for y in 0..=1 {
                for side in [-1, 1] {
                    self.put(Wood, [x + side, y, z], 8);
                }
                self.put(if y == 0 { Door } else { Top }, [x, y, z], 12);
            }
            self.put(Mat, [x, -1, z - 1], 9);
        }
    }
    fn rebuild(&mut self) {
        self.batches.resize_with(MODELS.len(), Vec::new);
        self.batches.iter_mut().for_each(Vec::clear);
        match self.doors {
            Doors::Absent => {}
            Doors::Close(z) => self.doors_at(z),
            _ => self.doors_at(56),
        }
        if self.low {
            // Continue the taper three blocks lower. Match the old outline
            // above the split, leaving an open gap under the point.
            for y in 4..=15 {
                let r: i32 = (y - 3) * 8 / 20;
                for x in -r..=r {
                    for z in -r..=r {
                        if x.abs() + z.abs() > r + r * 2 / 3 {
                            continue;
                        }
                        if y >= 7 {
                            let old = (y - 6) * 8 / 20;
                            if x.abs() <= old
                                && z.abs() <= old
                                && x.abs() + z.abs() <= old + old * 2 / 3
                            {
                                continue;
                            }
                        }
                        let (block, light) = if x == 0 && z.abs() == r && y >= 7 {
                            (Crack, 10)
                        } else if x.abs() == 1 {
                            (Edge, 5)
                        } else {
                            (Stone, 3)
                        };
                        self.put(block, [x, y, z], light);
                    }
                }
            }
        }
        if self.long {
            // The original tunnel occupies z=-39..=-23. A second span
            // follows the bend to the plaza in the opposite direction.
            for z in -22..=-6 {
                let x = crate::realm::road(z);
                let rib = (z + 22) % 4 == 0;
                for dx in -6i32..=6 {
                    self.put(
                        if rib && dx.abs() < 5 { Rust } else { Tile },
                        [x + dx, 5, z],
                        if rib { 8 } else { 4 },
                    );
                }
                for side in [-1, 1] {
                    if !rib && (z + side * 2).rem_euclid(7) == 1 {
                        continue;
                    }
                    for y in 0..5 {
                        self.put(
                            if y == 1 { Tile } else { Wall },
                            [x + side * 5, y, z],
                            if rib { 9 } else { 5 },
                        );
                    }
                }
            }
        }
    }
    pub(super) fn draw(
        &mut self,
        player: Point,
        camera: &Camera,
        active: bool,
        e: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        let (sy, cy) = f64::from(camera.yaw).to_radians().sin_cos();
        let (sp, cp) = f64::from(camera.pitch).to_radians().sin_cos();
        let eye = Eye {
            at: [0, 1, 2].map(|i| camera.position[i] - VALLEY[i] as f64),
            forward: [-sy * cp, -sp, cy * cp],
        };
        if active {
            self.advance(player, eye);
        } else if !self.batches.is_empty() {
            *self = Self::new();
        }
        if self.batches.is_empty() {
            return;
        }
        let models = MODELS_READY.lock().unwrap();
        for (model, batch) in models.iter().zip(&mut self.batches) {
            if let Some(model) = model
                && !batch.is_empty()
            {
                // Crossing a false wall should feel like passing through a shadow.
                // Keep the eye clear, especially when coming in from the lake.
                for copy in &mut *batch {
                    let dist2: f64 = (0..3)
                        .map(|i| (camera.position[i] - copy.origin[i] - 0.5).powi(2))
                        .sum();
                    let alpha = ((dist2 - 0.8) * 160.).clamp(0., 255.) as u32;
                    copy.color = (alpha << 24) | 0xffffff;
                }
                let _ = e.draw.draw_model_instances(*model, batch);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn look(fold: &mut Fold, z: f64, forward: Point) {
        fold.advance(
            [2., 0., z],
            Eye {
                at: [2., 1.62, z],
                forward,
            },
        );
    }
    const AHEAD: Point = [0., 0., -1.];
    const BACK: Point = [0., 0., 1.];

    #[test]
    fn double_take_requires_both_glances_and_only_knocks_once() {
        let mut f = Fold::new();
        look(&mut f, 45., BACK);
        assert!(f.batches.is_empty());
        look(&mut f, 45., AHEAD);
        look(&mut f, 44., AHEAD);
        assert!(matches!(f.doors, Doors::Far));
        look(&mut f, 44., BACK);
        look(&mut f, 44., [0.8, 0., -0.6]);
        assert!(matches!(f.doors, Doors::Noticed));
        look(&mut f, 44., AHEAD);
        assert!(matches!(f.doors, Doors::Close(50)));
        assert_eq!((0..40).filter_map(|_| f.knock()).count(), 2);
        look(&mut f, 42., BACK);
        look(&mut f, 42., AHEAD);
        assert!(f.knocks.is_none());
        assert_eq!(f.batches[Door as usize].len(), 2);
        assert_ne!(
            f.batches[Door as usize][0].transform,
            f.batches[Door as usize][1].transform
        );
    }
    #[test]
    fn tunnel_and_point_never_change_in_view_or_enter_the_lane() {
        let mut f = Fold::new();
        look(&mut f, -12., BACK);
        assert!(!f.low);
        look(&mut f, -12., AHEAD);
        assert!(f.low && !f.long);
        look(&mut f, -33., BACK);
        assert!(!f.long);
        look(&mut f, -33., AHEAD);
        assert!(f.long);
        assert_eq!(
            f.batches[Wall as usize]
                .iter()
                .map(|m| m.origin[2] as i32)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            17
        );
        for m in f.batches.iter().flatten() {
            let [x, y, z] = [0, 1, 2].map(|i| m.origin[i] as i32 - VALLEY[i]);
            assert!(y >= 4 || (x - crate::realm::road(z)).abs() > 3);
        }
        let count = f.batches.iter().flatten().count();
        assert!(count < 1000);
        look(&mut f, 8., BACK);
        assert_eq!(f.batches.iter().flatten().count(), count);
    }
}
