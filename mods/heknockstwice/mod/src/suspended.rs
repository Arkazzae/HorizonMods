//! Silent figures anchored above the valley. They have no AI, shadows or hitboxes.
pub(crate) mod fold;
mod sky;
use crate::realm::VALLEY;
use mod_api::{
    ClientHost, SoundPlay, SoundSource, SubmitCustomGeometryEvent, WorldDepth, WorldQuad,
};
use std::sync::Mutex;

// East, height above the road, south, size and bearing. Leave the centre
// of the eclipse empty from the path into the valley.
const LOST: [[f64; 5]; 9] = [
    [-44., 30., 0., 1.65, 0.5],
    [-24., 22., -7., 1.6, 0.3],
    [-17., 35., -3., 1.85, -0.45],
    [-14., 26., 9., 1.75, 0.32],
    [12., 32., -4., 1.42, -0.21],
    [24., 38., -19., 2.05, 0.8],
    [34., 26., -22., 1.24, 0.25],
    [-10., 32., -44., 1.7, -0.1],
    [-36., 27., -35., 1.16, 0.7],
];

type Point = [f64; 3];
fn figure(out: &mut Vec<WorldQuad>, [x, h, z, scale, yaw]: [f64; 5], i: usize) {
    let (s, c) = yaw.sin_cos();
    let unit = scale / 16.;
    let mut part = |base: Point, size: Point, lean: f64, bow: f64| {
        let (a, b) = lean.sin_cos();
        let (u, v) = bow.sin_cos();
        let p: [Point; 8] = std::array::from_fn(|mask| {
            let [w, y, d] = [0, 1, 2].map(|j| {
                if mask & (1 << j) == 0 {
                    -size[j] * 0.5
                } else {
                    size[j] * 0.5
                }
            });
            let dx = base[0] + b * w - a * y;
            let dy = base[1] + a * w + b * y * v - u * d;
            let dz = base[2] + u * y + v * d;
            [
                VALLEY[0] as f64 + x + unit * (dx * c + dz * s),
                VALLEY[1] as f64 + h + unit * dy,
                VALLEY[2] as f64 + z + unit * (dz * c - dx * s),
            ]
        });
        for (f, side) in [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
        ]
        .into_iter()
        .enumerate()
        {
            let color = match f {
                1 => 0xff070407,
                2 => 0xff16090a,
                _ => 0xff030204,
            };
            out.push(WorldQuad::new(
                side.map(|j| p[j]),
                color,
                WorldDepth::Tested,
            ));
        }
    };
    let sign = if i % 2 == 0 { 1. } else { -1. };
    part([0., 5., 0.], [7., 12., 4.], 0., 0.08);
    part([0.6 * sign, 13.2, 2.1], [6.4, 6.6, 6.4], 0.13 * sign, 0.52);
    for side in [-1., 1.] {
        let spread = if side == sign { 0.26 } else { 0.12 };
        part(
            [side * (5. + spread * 5.), 4.6, 1.],
            [2.5, 12.5, 2.8],
            side * spread,
            -0.14,
        );
        part(
            [side * 2.15, -6.8, -0.45],
            [3., 12., 3.55],
            side * 0.065,
            0.13 * side * sign,
        );
    }
}
pub fn draw(host: &dyn ClientHost, e: &mut SubmitCustomGeometryEvent<'_>) {
    let Some(camera) = host.camera() else {
        return;
    };
    if !crate::realm::is_realm(&camera.dimension)
        || [0, 2]
            .iter()
            .any(|&i| (camera.position[i] - VALLEY[i] as f64).abs() > 160.)
    {
        return;
    }
    static MESH: std::sync::OnceLock<Vec<WorldQuad>> = std::sync::OnceLock::new();
    let mesh = MESH.get_or_init(|| {
        let mut out = Vec::new();
        // Hide the tiled light source behind one unbroken opening.
        let [x, y, z] = VALLEY.map(f64::from);
        let z = z - 69.98;
        out.push(WorldQuad::new(
            [
                [x - 1., y, z],
                [x + 2., y, z],
                [x + 2., y + 4., z],
                [x - 1., y + 4., z],
            ],
            0xffe6f4f3,
            WorldDepth::Tested,
        ));
        out
    });
    let _ = e.draw.quads(mesh);
    let mut trail = TRAIL.lock().unwrap();
    let _ = e.draw.quads(&trail.sky.mesh);
    if let Some(player) = trail.player {
        let active = trail.sky.left <= crate::descent::FIVE;
        trail.fold.draw(player, &camera, active, e);
    }
    if !trail.mesh.is_empty() {
        let _ = e.draw.quads(&trail.mesh);
    }
}

// Each threshold fills only after the player has walked past and looked away.
// Keep the witnesses fixed even if the player doubles back through them.
const STOPS: [(f64, f64, usize); 4] = [(0., 56., 1), (5., 32., 2), (0., 18., 3), (-7., -34., 5)];
struct Trail {
    player: Option<Point>,
    fold: fold::Fold,
    sky: sky::Sky,
    seen: [bool; STOPS.len()],
    mesh: Vec<WorldQuad>,
    echo: Option<(Point, u8)>,
}
static TRAIL: Mutex<Trail> = Mutex::new(Trail::new());
impl Trail {
    const fn new() -> Self {
        Self {
            player: None,
            fold: fold::Fold::new(),
            sky: sky::Sky::new(),
            seen: [false; STOPS.len()],
            mesh: Vec::new(),
            echo: None,
        }
    }
    fn advance(&mut self, pos: Point, view: Point) -> Option<(Point, f32)> {
        self.player = Some(pos);
        let [x, _, z] = pos;
        for (i, (cx, cz, count)) in STOPS.into_iter().enumerate() {
            let dx = cx - x;
            let dz = cz - z;
            if self.seen[i]
                || !(8.0..=17.).contains(&dz)
                || dx.abs() > 7.
                || dx * view[0] + dz * view[2] > -0.55 * dz
            {
                continue;
            }
            self.seen[i] = true;
            for k in 0..count {
                let offset = (k as f64 - (count - 1) as f64 / 2.) * 1.35;
                let scale = 1. + (i + k) as f64 * 0.055;
                figure(
                    &mut self.mesh,
                    [
                        cx + 0.5 + offset,
                        0.84 * scale + [0.06, 0.43, 0.15, 0.82, 0.23][k],
                        cz + 0.5 + [0., 0.85, -0.5, 1.4, -0.2][k],
                        scale,
                        std::f64::consts::PI + offset * 0.11,
                    ],
                    k,
                );
            }
            self.echo = Some(([cx + 0.5, 0.2, cz + 0.5], 0));
        }
        let (source, age) = self.echo?;
        self.echo = (age < 17).then_some((source, age + 1));
        match age {
            5 => Some((source, 0.72)),
            17 => Some((source, 0.54)),
            _ => None,
        }
    }
}

pub(crate) fn sky_uniforms(camera: &mod_api::Camera) -> [f32; 4] {
    TRAIL.lock().unwrap().sky.uniforms(camera)
}
pub fn reset() {
    let mut trail = TRAIL.lock().unwrap();
    if trail.player.is_some() || !trail.sky.mesh.is_empty() {
        *trail = Trail::new();
    }
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(player) = host.local_player() else {
        return;
    };
    let entity = player.entity();
    let Some(at) = entity.position(host) else {
        return;
    };
    let pos = [0, 1, 2].map(|i| at[i] - VALLEY[i] as f64);
    if pos[0].abs() > 100.
        || pos[2].abs() > 100.
        || pos[1].abs() > 90.
        || !host
            .client_session()
            .client_level()
            .and_then(|l| l.dimension().id(host))
            .as_deref()
            .is_some_and(crate::realm::is_realm)
        || player.is_spectator(host) != Some(false)
    {
        reset();
        return;
    }
    let Some(view) = entity.view_vector(host) else {
        return;
    };
    let Some((end, preview)) = crate::dread::clock(host, player) else {
        return;
    };
    let Some(now) = host
        .client_session()
        .client_level()
        .and_then(|l| l.game_time(host))
    else {
        return;
    };
    let (step, knock, breaking) = {
        let mut trail = TRAIL.lock().unwrap();
        let prev = trail.sky.left;
        trail.sky.tick(player.uuid(), end, preview, now);
        let left = trail.sky.left;
        if pos[1].abs() > 3. {
            return;
        }
        // Even a player who passed the witnesses in silence hears the change.
        if prev > crate::descent::FIVE && left <= crate::descent::FIVE && trail.echo.is_none() {
            trail.echo = Some(([pos[0] - 5. * view[0], 0.2, pos[2] - 5. * view[2]], 0));
        }
        let step = trail.advance(pos, view);
        if left > crate::descent::FIVE {
            return;
        }
        let crack = if left <= crate::descent::ONE && prev / 150 != left / 150 {
            Some(([0.5, 5., 0.5], 0.57))
        } else {
            None
        };
        (step, trail.fold.knock(), crack)
    };
    for (name, cue) in [
        ("minecraft:block.deepslate.step", step),
        ("minecraft:block.wood.hit", knock),
        ("minecraft:block.basalt.break", breaking),
    ] {
        let Some((source, pitch)) = cue else { continue };
        let at = [0, 1, 2].map(|i| source[i] + VALLEY[i] as f64);
        let mut s = SoundPlay::at(name, SoundSource::Hostile, at);
        s.volume = 0.82;
        s.pitch = pitch;
        host.play_local_sound(&s, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_behind_you_and_only_once() {
        let mut trail = Trail::new();
        let at = [0., 0., 46.];
        trail.advance(at, [0., 0., 1.]);
        assert!(trail.mesh.is_empty());
        let cues = (0..60)
            .filter_map(|_| trail.advance(at, [0., 0., -1.]))
            .count();
        assert_eq!(cues, 2);
        assert_eq!(trail.mesh.len(), 36);
        trail.advance([5., 0., 24.], [0., 0., -1.]);
        assert_eq!(trail.mesh.len(), 108);
    }
}
