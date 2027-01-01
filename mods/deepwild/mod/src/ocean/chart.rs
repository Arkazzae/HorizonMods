//! Where the underground seas of a world lie and how deep they are. Each large square of the map has room for one, which
//! looks for the highest land in it. Everything follows from the seed, so every chunk can be carved by itself.
use super::{
    climate::Climate,
    guests::{self, Guest},
    lair::{self, Lair},
    net::Net,
    noise::{chance, ease, mix, noise, patch, swirl},
};
use crate::Pos;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

/// The highest block of the water. It is that of the sea of the world, so wells and lakes of both fit together.
pub const WATER: i32 = 62;
/// Nothing is carved below this, there is only bedrock.
pub const BOTTOM: i32 = -60;
/// The highest block that can be open under a mountain.
pub const TOP: i32 = 124;
/// The width of a square with one sea, and how far from its middle the sea can lie.
const CELL: i32 = 1472;
const ASIDE: i32 = 190;
/// From the middle of a sea to its shore, on average, and by how much that changes.
const WIDE: f32 = 250.;
const BAYS: [(f32, f32); 3] = [(120., 120.), (34., 42.), (9., 14.)];
/// How far from the middle the water of a sea can be, and how far from the shore its caves go.
pub const REACH: i32 = 332;
pub const CAVES: i32 = 205;
/// A place for a sea is as good as the land around it is high. Worse ones than this stay empty.
const GOOD: f32 = 0.2;
/// The width of the squares with one column of rock.
const COLUMN: i32 = 74;

/// The seas of one world.
pub struct Chart {
    seed: i64,
    climate: OnceLock<Climate>,
    seas: Mutex<HashMap<[i32; 2], Option<Arc<Sea>>>>,
}
static OPEN: Mutex<Option<Arc<Chart>>> = Mutex::new(None);
impl Chart {
    pub fn of(seed: i64) -> Arc<Self> {
        let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        match &*open {
            Some(chart) if chart.seed == seed => chart.clone(),
            _ => open.insert(Arc::new(Self { seed, climate: OnceLock::new(), seas: Mutex::default() })).clone(),
        }
    }
    pub fn close() {
        *OPEN.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
    /// The sea whose water or caves can reach this column. There is never more than one.
    pub fn near(&self, x: i32, z: i32) -> Option<Arc<Sea>> {
        let cell = [x, z].map(|n| n.div_euclid(CELL));
        let around = (-1..=1).flat_map(|i| (-1..=1).map(move |k| [cell[0] + i, cell[1] + k]));
        around.filter_map(|cell| self.sea(cell)).find(|sea| sea.away(x, z) < (REACH + CAVES) as f32)
    }
    fn sea(&self, cell: [i32; 2]) -> Option<Arc<Sea>> {
        let mut seas = self.seas.lock().unwrap_or_else(PoisonError::into_inner);
        seas.entry(cell).or_insert_with(|| self.place(cell)).clone()
    }
    /// Looks for the middle of the mountains in a square.
    fn place(&self, cell: [i32; 2]) -> Option<Arc<Sea>> {
        const STEP: i32 = 95;
        let climate = self.climate.get_or_init(|| Climate::new(self.seed));
        let [x, z] = cell.map(|n| n * CELL + CELL / 2);
        let far = (ASIDE + WIDE as i32) / STEP;
        let land: HashMap<[i32; 2], [f32; 2]> =
            (-far..=far).flat_map(|i| (-far..=far).map(move |k| [i, k])).map(|at| (at, climate.height(x + at[0] * STEP, z + at[1] * STEP))).collect();
        let steps = ASIDE / STEP;
        let round = (WIDE as i32 * WIDE as i32) / (STEP * STEP);
        let score = |[a, b]: [i32; 2]| {
            let near = land.iter().filter(|([i, k], _)| (i - a).pow(2) + (k - b).pow(2) <= round);
            let (sum, count) = near.fold(([0.; 2], 0.), |(sum, count), (_, h)| ([sum[0] + h[0], sum[1] + h[1]], count + 1.));
            sum.map(|v| v / count)
        };
        let spots = (-steps..=steps).flat_map(|a| (-steps..=steps).map(move |b| [a, b]));
        let ([dry, high], [a, b]) = spots.map(|at| (score(at), at)).max_by(|(p, _), (q, _)| (p[0] * 0.3 + p[1]).total_cmp(&(q[0] * 0.3 + q[1])))?;
        (dry > 0.7 && high > GOOD).then(|| {
            let seed = (self.seed ^ self.seed >> 32) as u32 ^ 0x5ea;
            let middle = [x + a * STEP, z + b * STEP];
            let guests = guests::around(self.seed, climate, middle, REACH + CAVES + 120);
            Arc::new(Sea { seed, middle, guests, net: OnceLock::new(), asked: AtomicBool::new(false), lair: OnceLock::new(), sought: AtomicBool::new(false) })
        })
    }
}

pub struct Sea {
    pub seed: u32,
    pub middle: [i32; 2],
    /// What the game builds here. The water stays above.
    guests: Vec<Guest>,
    net: OnceLock<Net>,
    asked: AtomicBool,
    lair: OnceLock<Option<Lair>>,
    sought: AtomicBool,
}
/// What the sea is like in a column of blocks. There is water between `floor` and `roof` if it is `inside`, which tells
/// how many blocks it is to the shore.
#[derive(Clone, Default)]
pub struct Column {
    pub inside: f32,
    pub floor: f32,
    pub roof: f32,
    /// Nothing may be open below this.
    pub lid: f32,
    /// Columns of rock: how far their middle is and how thick they are.
    rocks: Vec<[f32; 2]>,
}
impl Sea {
    pub fn away(&self, x: i32, z: i32) -> f32 {
        ((x - self.middle[0]) as f32).hypot((z - self.middle[1]) as f32)
    }
    /// How far a column is from the shore. Below zero it is on land.
    pub fn inside(&self, x: i32, z: i32) -> f32 {
        let bays = BAYS.iter().zip(1..).map(|((by, size), salt)| (patch(self.seed ^ salt, x, z, *size) - 0.5) * by);
        WIDE - self.away(x, z) + bays.sum::<f32>()
    }
    /// The caves around the sea. The first who asks has to wait until they are drawn.
    pub fn net(&self) -> &Net {
        self.net.get_or_init(|| Net::new(self))
    }
    /// Whether the caves are drawn. If not, somebody starts to draw them on the side.
    pub fn is_drawn(self: &Arc<Self>) -> bool {
        if self.net.get().is_none() && !self.asked.swap(true, Relaxed) {
            let sea = self.clone();
            let drawing = std::thread::Builder::new().name("deepwild-sea".into()).spawn(move || {
                sea.net();
            });
            if drawing.is_err() {
                self.net();
            }
        }
        self.net.get().is_some()
    }
    /// Where something big sleeps, if it has a place. Somebody looks for it on the side, until then there is none.
    pub fn lair(self: &Arc<Self>) -> Option<Lair> {
        if self.lair.get().is_none() && !self.sought.swap(true, Relaxed) {
            let sea = self.clone();
            let _ = std::thread::Builder::new().name("deepwild-lair".into()).spawn(move || sea.lair.get_or_init(|| lair::find(&sea)).is_some());
        }
        self.lair.get().copied().flatten()
    }
    /// How high the ground is on the map alone: a shelf along the shore and around the sunken mountains, then a step down
    /// into the dark, and the deep.
    fn floor(&self, x: i32, z: i32, inside: f32) -> f32 {
        let patch = |salt: u32, size: f32| patch(self.seed ^ salt, x, z, size);
        let shelf = 27. + (patch(11, 46.) - 0.5) * 26. + (patch(12, 11.) - 0.5) * 7.;
        let middle = -12. + (patch(13, 38.) - 0.5) * 24. + (patch(14, 9.) - 0.5) * 6.;
        let trench = swirl(self.seed ^ 15, [x as f32 / 120., 0.5, z as f32 / 120.]).abs();
        let deep = -47. + (patch(16, 30.) - 0.5) * 15. + (patch(17, 8.) - 0.5) * 4. - 14. * ease(1. - trench / 0.11);
        // Sunken mountains reach up into the light of the buds.
        let hill = ease((patch(18, 74.) - 0.66) / 0.1);
        let far = inside + (patch(19, 52.) - 0.5) * 90. + (patch(20, 15.) - 0.5) * 16. - hill * 190.;
        let low = mix(middle, deep, ease((far - 120.) / 26.));
        let low = mix(shelf, low, ease((far - 58.) / 26.));
        let low = mix(42., low, ease(inside / 20.)).max(BOTTOM as f32 + 1.);
        // The ground rises softly to what is built under it.
        self.guests.iter().fold(low, |low, guest| {
            let rough = (patch(26, 24.) - 0.5) * 9. + (patch(27, 7.) - 0.5) * 3.;
            mix(low, low.max(guest.top + 5. + rough), ease((guest.wide + 52. - guest.away(x, z)) / 52.))
        })
    }
    /// Nothing may be open below this height, for there can be something of the game.
    pub fn lid(&self, x: i32, z: i32) -> f32 {
        self.guests.iter().filter(|guest| guest.away(x, z) < guest.wide + 4.).map(|guest| guest.top).fold(f32::MIN, f32::max)
    }
    fn roof(&self, x: i32, z: i32, inside: f32) -> f32 {
        let patch = |salt: u32, size: f32| patch(self.seed ^ salt, x, z, size);
        let dome = 70. + patch(21, 70.) * 42. + (patch(22, 24.) - 0.5) * 16. + (patch(23, 7.) - 0.5) * 7.;
        let teeth = (patch(24, 6.) - 0.68).max(0.) * 60.;
        mix(44., dome, ease(inside / 44.)) - teeth
    }
    /// `ground` is the lowest land above and right around the column.
    pub fn column(&self, x: i32, z: i32, ground: i32) -> Column {
        let inside = self.inside(x, z);
        if inside <= 0. {
            return Column { inside, lid: self.lid(x, z), ..Column::default() };
        }
        let cover = 9. + patch(self.seed ^ 25, x, z, 13.) * 7.;
        let roof = self.roof(x, z, inside).min(ground as f32 - cover).min(TOP as f32);
        let lid = self.lid(x, z);
        Column { inside, floor: self.floor(x, z, inside).max(lid + ROUGH), roof, lid, rocks: self.rocks(x, z) }
    }
    /// Whether a place lies under the roof of the sea if the land above, or the bed of a lake there, is this high.
    pub fn is_roofed(&self, [x, y, z]: Pos, ground: i32) -> bool {
        (y as f32) < self.column(x, z, ground).roof
    }
    fn rocks(&self, x: i32, z: i32) -> Vec<[f32; 2]> {
        let cell = [x, z].map(|n| n.div_euclid(COLUMN));
        let around = (-1..=1).flat_map(|i| (-1..=1).map(move |k| [cell[0] + i, cell[1] + k]));
        let rocks = around.filter_map(|[i, k]| {
            let roll = |n: i32| chance(self.seed ^ 31, [i, n, k]);
            let at = [i as f32 + 0.18 + 0.64 * roll(0), k as f32 + 0.18 + 0.64 * roll(1)].map(|v| v * COLUMN as f32);
            let off = (x as f32 - at[0]).hypot(z as f32 - at[1]);
            let stands = off < 34. && roll(2) < 0.62 && self.inside(at[0] as i32, at[1] as i32) > 24.;
            stands.then(|| [off, 4.5 + 6.5 * roll(3) * roll(4)])
        });
        rocks.collect()
    }
    /// Bridges between walls and columns: lines where two noises are both near zero.
    pub fn bridge(&self, [x, y, z]: Pos) -> [f32; 2] {
        let at = [x as f32 / 84., y as f32 / 58., z as f32 / 84.];
        [swirl(self.seed ^ 41, at), swirl(self.seed ^ 42, at)]
    }
}
/// How near to zero both noises of a bridge have to be.
const BRIDGE: f32 = 0.034;
/// The roughness of the rock moves its surface by no more than this.
const ROUGH: f32 = 2.;
impl Column {
    /// Whether a block is open. `bridge` are the noises of the bridges there.
    pub fn open(&self, seed: u32, at: Pos, bridge: [f32; 2]) -> bool {
        let y = at[1] as f32;
        if self.inside <= 0. || y <= self.floor - ROUGH || y >= self.roof {
            return false;
        }
        let [a, b] = bridge;
        let mut free = (y - self.floor).min((a.hypot(b) - BRIDGE) * 100.);
        for [off, wide] in &self.rocks {
            let foot = (18. - (y - self.floor)).max(0.) * 0.34;
            let head = (16. - (self.roof - y)).max(0.) * 0.42;
            free = free.min(off - wide - foot - head);
        }
        if free.abs() >= ROUGH {
            return free > 0.;
        }
        free + (noise(seed ^ 43, at.map(|v| v as f32 / 5.)) - 0.5) * 2. * ROUGH > 0.
    }
}
