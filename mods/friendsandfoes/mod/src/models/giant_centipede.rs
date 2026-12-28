use super::*;

pub static GIANT_CENTIPEDE: Model = Model {
    id: "giant_centipede",
    scale: 0.9,
    lift: 0.0,
    pace: 3.0,
    atlas: [4, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "ink", "honey"],
    quads: 1020,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 3.6, looped: true },
        Clip { name: "walk", seconds: 2.0, looped: true },
        Clip { name: "dig", seconds: 1.0, looped: true },
        Clip { name: "attack", seconds: 1.5, looped: false },
        Clip { name: "bite", seconds: 0.5, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Full(0) },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 6.0]) }, // ff_art5
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 4.0, 3.0]) }, // ff_art0
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 6.0, 5.0]) }, // ff_art3
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 12.0, 8.0]) }, // ff_art4
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 3.0, 4.0]) }, // ff_art8
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art6
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art7
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 10.0, 5.0]) }, // ff_art1
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 8.0, 4.0]) }, // ff_art2
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 8.0, 4.0]) }, // ff_art9
    ],
    bones: &[
        Bone { name: "head", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.98, -3.98, -4.0], to: [5.98, 3.98, 4.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 2] },
            Cube { from: [-5.0, 4.0, -3.0], to: [5.0, 5.0, 3.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.0, -4.75, 0.0], to: [4.0, -3.75, 3.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.0, -3.5, 4.0], to: [-2.0, -1.5, 5.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.0, -3.5, 4.0], to: [3.0, -1.5, 5.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "jaw_right", parent: Some(0), pivot: [-4.0, -2.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, -4.0, 2.0], to: [-3.0, -1.0, 7.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-5.0, -4.0, 7.0], to: [-3.0, -2.0, 11.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-3.0, -4.0, 10.0], to: [-1.0, -2.0, 12.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "sensor_right", parent: Some(0), pivot: [-4.0, 3.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.76, 2.0, 2.0], to: [-3.0, 4.0, 6.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-4.48, 2.52, 6.0], to: [-3.52, 3.48, 11.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "end_right", parent: Some(2), pivot: [-4.0, 3.0, 11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 2.5, 10.5], to: [-3.5, 3.5, 16.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-4.75, 2.25, 16.0], to: [-3.25, 3.75, 18.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "jaw_left", parent: Some(0), pivot: [4.0, -2.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, -4.0, 2.0], to: [6.0, -1.0, 7.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.0, -4.0, 7.0], to: [5.0, -2.0, 11.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.0, -4.0, 10.0], to: [3.0, -2.0, 12.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "sensor_left", parent: Some(0), pivot: [4.0, 3.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 2.0, 2.0], to: [4.76, 4.0, 6.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.52, 2.52, 6.0], to: [4.48, 3.48, 11.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "end_left", parent: Some(5), pivot: [4.0, 3.0, 11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.5, 2.5, 10.5], to: [4.5, 3.5, 16.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.25, 2.25, 16.0], to: [4.75, 3.75, 18.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, -1.78, -3.08], to: [3.5, 1.52, 3.08], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.78, -2.28, -2.08], to: [4.78, 2.28, 2.08], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.78, 2.72, -1.52], to: [3.78, 3.28, 1.78], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg1_right", parent: Some(7), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.78, -1.78, -0.78], to: [-4.22, -0.22, 0.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.28, -4.54, -0.78], to: [-8.22, -2.22, 0.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.78, -4.56, -1.78], to: [-8.72, -4.22, -0.22], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg1_left", parent: Some(7), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.22, -1.78, -0.78], to: [8.78, -0.22, 0.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.22, -4.54, -0.78], to: [9.28, -2.22, 0.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.72, -4.56, -1.78], to: [9.78, -4.22, -0.22], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.52, -1.8, -3.1], to: [3.52, 1.54, 3.1], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.8, -2.3, -2.1], to: [4.8, 2.3, 2.1], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.8, 2.7, -1.54], to: [3.8, 3.3, 1.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg2_right", parent: Some(10), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.8, -1.8, -0.8], to: [-4.2, -0.2, 0.8], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.3, -4.58, -0.8], to: [-8.2, -2.2, 0.8], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.8, -4.6, -1.8], to: [-8.7, -4.2, -0.2], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg2_left", parent: Some(10), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.2, -1.8, -0.8], to: [8.8, -0.2, 0.8], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.2, -4.58, -0.8], to: [9.3, -2.2, 0.8], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.7, -4.6, -1.8], to: [9.8, -4.2, -0.2], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.54, -1.82, -3.12], to: [3.54, 1.56, 3.12], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.82, -2.32, -2.12], to: [4.82, 2.32, 2.12], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.82, 2.68, -1.56], to: [3.82, 3.32, 1.82], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg3_right", parent: Some(13), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.82, -1.82, -0.82], to: [-4.18, -0.18, 0.82], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.32, -4.62, -0.82], to: [-8.18, -2.18, 0.82], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.82, -4.64, -1.82], to: [-8.68, -4.18, -0.18], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg3_left", parent: Some(13), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.18, -1.82, -0.82], to: [8.82, -0.18, 0.82], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.18, -4.62, -0.82], to: [9.32, -2.18, 0.82], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.68, -4.64, -1.82], to: [9.82, -4.18, -0.18], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.56, -1.84, -3.14], to: [3.56, 1.58, 3.14], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.84, -2.34, -2.14], to: [4.84, 2.34, 2.14], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.84, 2.66, -1.58], to: [3.84, 3.34, 1.84], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg4_right", parent: Some(16), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.84, -1.84, -0.84], to: [-4.16, -0.16, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.34, -4.66, -0.84], to: [-8.16, -2.16, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.84, -4.68, -1.84], to: [-8.66, -4.16, -0.16], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg4_left", parent: Some(16), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.16, -1.84, -0.84], to: [8.84, -0.16, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.16, -4.66, -0.84], to: [9.34, -2.16, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.66, -4.68, -1.84], to: [9.84, -4.16, -0.16], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.58, -1.86, -3.16], to: [3.58, 1.6, 3.16], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.86, -2.36, -2.16], to: [4.86, 2.36, 2.16], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.86, 2.64, -1.6], to: [3.86, 3.36, 1.86], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg5_right", parent: Some(19), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.86, -1.86, -0.86], to: [-4.14, -0.14, 0.86], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.36, -4.7, -0.86], to: [-8.14, -2.14, 0.86], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.86, -4.72, -1.86], to: [-8.64, -4.14, -0.14], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg5_left", parent: Some(19), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.14, -1.86, -0.86], to: [8.86, -0.14, 0.86], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.14, -4.7, -0.86], to: [9.36, -2.14, 0.86], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.64, -4.72, -1.86], to: [9.86, -4.14, -0.14], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.6, -1.88, -3.18], to: [3.6, 1.62, 3.18], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.88, -2.38, -2.18], to: [4.88, 2.38, 2.18], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.88, 2.62, -1.62], to: [3.88, 3.38, 1.88], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg6_right", parent: Some(22), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.88, -1.88, -0.88], to: [-4.12, -0.12, 0.88], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.38, -4.74, -0.88], to: [-8.12, -2.12, 0.88], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.88, -4.76, -1.88], to: [-8.62, -4.12, -0.12], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg6_left", parent: Some(22), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.12, -1.88, -0.88], to: [8.88, -0.12, 0.88], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.12, -4.74, -0.88], to: [9.38, -2.12, 0.88], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.62, -4.76, -1.88], to: [9.88, -4.12, -0.12], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.62, -1.9, -3.2], to: [3.62, 1.64, 3.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.9, -2.4, -2.2], to: [4.9, 2.4, 2.2], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.9, 2.6, -1.64], to: [3.9, 3.4, 1.9], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg7_right", parent: Some(25), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.9, -1.9, -0.9], to: [-4.1, -0.1, 0.9], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.4, -4.78, -0.9], to: [-8.1, -2.1, 0.9], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.9, -4.8, -1.9], to: [-8.6, -4.1, -0.1], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg7_left", parent: Some(25), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.1, -1.9, -0.9], to: [8.9, -0.1, 0.9], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.1, -4.78, -0.9], to: [9.4, -2.1, 0.9], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.6, -4.8, -1.9], to: [9.9, -4.1, -0.1], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.64, -1.92, -3.22], to: [3.64, 1.66, 3.22], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.92, -2.42, -2.22], to: [4.92, 2.42, 2.22], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.92, 2.58, -1.66], to: [3.92, 3.42, 1.92], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg8_right", parent: Some(28), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.92, -1.92, -0.92], to: [-4.08, -0.08, 0.92], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.42, -4.82, -0.92], to: [-8.08, -2.08, 0.92], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.92, -4.84, -1.92], to: [-8.58, -4.08, -0.08], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg8_left", parent: Some(28), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.08, -1.92, -0.92], to: [8.92, -0.08, 0.92], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.08, -4.82, -0.92], to: [9.42, -2.08, 0.92], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.58, -4.84, -1.92], to: [9.92, -4.08, -0.08], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate9", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.66, -1.94, -3.24], to: [3.66, 1.68, 3.24], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.94, -2.44, -2.24], to: [4.94, 2.44, 2.24], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.94, 2.56, -1.68], to: [3.94, 3.44, 1.94], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg9_right", parent: Some(31), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.94, -1.94, -0.94], to: [-4.06, -0.06, 0.94], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.44, -4.86, -0.94], to: [-8.06, -2.06, 0.94], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.94, -4.88, -1.94], to: [-8.56, -4.06, -0.06], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg9_left", parent: Some(31), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.06, -1.94, -0.94], to: [8.94, -0.06, 0.94], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.06, -4.86, -0.94], to: [9.44, -2.06, 0.94], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.56, -4.88, -1.94], to: [9.94, -4.06, -0.06], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate10", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.68, -1.96, -3.26], to: [3.68, 1.7, 3.26], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.96, -2.46, -2.26], to: [4.96, 2.46, 2.26], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.96, 2.54, -1.7], to: [3.96, 3.46, 1.96], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg10_right", parent: Some(34), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.96, -1.96, -0.96], to: [-4.04, -0.04, 0.96], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.46, -4.9, -0.96], to: [-8.04, -2.04, 0.96], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.96, -4.92, -1.96], to: [-8.54, -4.04, -0.04], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg10_left", parent: Some(34), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.04, -1.96, -0.96], to: [8.96, -0.04, 0.96], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.04, -4.9, -0.96], to: [9.46, -2.04, 0.96], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.54, -4.92, -1.96], to: [9.96, -4.04, -0.04], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate11", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.7, -1.98, -3.28], to: [3.7, 1.72, 3.28], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.98, -2.48, -2.28], to: [4.98, 2.48, 2.28], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-3.98, 2.52, -1.72], to: [3.98, 3.48, 1.98], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg11_right", parent: Some(37), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.98, -1.98, -0.98], to: [-4.02, -0.02, 0.98], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.48, -4.94, -0.98], to: [-8.02, -2.02, 0.98], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.98, -4.96, -1.98], to: [-8.52, -4.02, -0.02], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg11_left", parent: Some(37), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.02, -1.98, -0.98], to: [8.98, -0.02, 0.98], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.02, -4.94, -0.98], to: [9.48, -2.02, 0.98], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.52, -4.96, -1.98], to: [9.98, -4.02, -0.02], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "plate12", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.72, -2.0, -3.3], to: [3.72, 1.74, 3.3], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-5.0, -2.5, -2.3], to: [5.0, 2.5, 2.3], grow: 0.0, faces: [7, 1, 2, 2, 1, 1] },
            Cube { from: [-4.0, 2.5, -1.74], to: [4.0, 3.5, 2.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg12_right", parent: Some(40), pivot: [-4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-9.0, -2.0, -1.0], to: [-4.0, 0.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-9.5, -4.98, -1.0], to: [-8.0, -2.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-10.0, -5.0, -2.0], to: [-8.5, -4.0, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg12_left", parent: Some(40), pivot: [4.0, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.0, -2.0, -1.0], to: [9.0, 0.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.0, -4.98, -1.0], to: [9.5, -2.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [8.5, -5.0, -2.0], to: [10.0, -4.0, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tail_right", parent: Some(40), pivot: [-3.0, 0.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.74, -1.0, -8.0], to: [-2.0, 1.0, -1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-3.5, -0.5, -12.0], to: [-2.5, 0.5, -8.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tail_left", parent: Some(40), pivot: [3.0, 0.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, -1.0, -8.0], to: [3.74, 1.0, -1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [2.5, -0.5, -12.0], to: [3.5, 0.5, -8.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "dirt0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.76, -2.76, -2.76], to: [3.76, 1.76, 2.76], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.76, 2.24, -1.76], to: [1.76, 2.76, 0.76], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.76, -0.76, -0.76], to: [0.76, 0.76, 0.76], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.78, -2.78, -2.78], to: [3.78, 1.78, 2.78], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.78, 2.22, -1.78], to: [1.78, 2.78, 0.78], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.78, -0.78, -0.78], to: [0.78, 0.78, 0.78], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.8, -2.8, -2.8], to: [3.8, 1.8, 2.8], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.8, 2.2, -1.8], to: [1.8, 2.8, 0.8], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, -0.8, -0.8], to: [0.8, 0.8, 0.8], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.82, -2.82, -2.82], to: [3.82, 1.82, 2.82], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.82, 2.18, -1.82], to: [1.82, 2.82, 0.82], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.82, -0.82, -0.82], to: [0.82, 0.82, 0.82], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.84, -2.84, -2.84], to: [3.84, 1.84, 2.84], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.84, 2.16, -1.84], to: [1.84, 2.84, 0.84], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.84, -0.84, -0.84], to: [0.84, 0.84, 0.84], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.86, -2.86, -2.86], to: [3.86, 1.86, 2.86], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.86, 2.14, -1.86], to: [1.86, 2.86, 0.86], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.86, -0.86, -0.86], to: [0.86, 0.86, 0.86], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.88, -2.88, -2.88], to: [3.88, 1.88, 2.88], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.88, 2.12, -1.88], to: [1.88, 2.88, 0.88], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.88, -0.88, -0.88], to: [0.88, 0.88, 0.88], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.9, -2.9, -2.9], to: [3.9, 1.9, 2.9], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.9, 2.1, -1.9], to: [1.9, 2.9, 0.9], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, -0.9, -0.9], to: [0.9, 0.9, 0.9], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.92, -2.92, -2.92], to: [3.92, 1.92, 2.92], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.92, 2.08, -1.92], to: [1.92, 2.92, 0.92], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.92, -0.92, -0.92], to: [0.92, 0.92, 0.92], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt9", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.94, -2.94, -2.94], to: [3.94, 1.94, 2.94], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.94, 2.06, -1.94], to: [1.94, 2.94, 0.94], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip9", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.94, -0.94, -0.94], to: [0.94, 0.94, 0.94], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt10", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.96, -2.96, -2.96], to: [3.96, 1.96, 2.96], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.96, 2.04, -1.96], to: [1.96, 2.96, 0.96], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip10", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.96, -0.96, -0.96], to: [0.96, 0.96, 0.96], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt11", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.98, -2.98, -2.98], to: [3.98, 1.98, 2.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.98, 2.02, -1.98], to: [1.98, 2.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip11", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.98, -0.98, -0.98], to: [0.98, 0.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "dirt12", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, -3.0, -3.0], to: [4.0, 2.0, 3.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.0, 2.0, -2.0], to: [2.0, 3.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "chip12", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -1.0], to: [1.0, 1.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
    ],
};
