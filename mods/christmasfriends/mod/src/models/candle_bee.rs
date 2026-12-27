use super::*;

pub static CANDLE_BEE: Model = Model {
    id: "candle_bee",
    scale: 0.89,
    lift: -0.09,
    pace: 1.63,
    atlas: [3, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "rose", "snow"],
    quads: 112,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 1.2, looped: true },
        Clip { name: "walk", seconds: 1.2, looped: true },
        Clip { name: "rest", seconds: 4.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 8.0, 11.0]) }, // ff_art54
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art55
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 11.0, 8.0]) }, // ff_art52
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art51
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art53
        Face { paint: 5, cut: Cut::Tiled }, // ff_coffee
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art57
        Face { paint: 7, cut: Cut::Tiled }, // ff_ink
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 9.0, 6.0]) }, // ff_art56
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 5.0, 6.0]) }, // ff_art58
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.0, -5.0], to: [4.0, 11.0, 6.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 4] },
            Cube { from: [-2.5, 1.5, -3.0], to: [-1.5, 3.0, -2.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [1.5, 1.5, -3.0], to: [2.5, 3.0, -2.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-2.5, 1.5, 0.0], to: [-1.5, 3.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [1.5, 1.5, 0.0], to: [2.5, 3.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-2.5, 1.5, 3.0], to: [-1.5, 3.0, 4.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [1.5, 1.5, 3.0], to: [2.5, 3.0, 4.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-3.0, 4.0, -5.5], to: [-2.0, 6.0, -5.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 3.0, -5.5], to: [2.0, 6.0, -5.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 7.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "abdomen", parent: Some(0), pivot: [0.0, 7.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 6.0, -6.5], to: [1.5, 9.0, -4.75], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-0.375, 7.75, -9.6], to: [0.375, 8.5, -6.5], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-0.375, 8.5, -9.6], to: [0.375, 9.5, -8.85], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "flame", parent: Some(2), pivot: [0.0, 9.5, -9.225], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "wing_left", parent: Some(0), pivot: [1.0, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 11.0, -4.0], to: [10.0, 11.04, 2.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "wing_right", parent: Some(0), pivot: [-1.0, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.0, 11.0, -4.0], to: [-1.0, 11.04, 2.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "antenna_left", parent: Some(1), pivot: [2.0, 11.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -12.0], cubes: &[
            Cube { from: [1.5, 11.0, 4.0], to: [2.5, 13.0, 5.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [1.5, 12.0, 5.0], to: [2.5, 13.0, 6.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "antenna_right", parent: Some(1), pivot: [-2.0, 11.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 12.0], cubes: &[
            Cube { from: [-2.5, 11.0, 4.0], to: [-1.5, 13.0, 5.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-2.5, 12.0, 5.0], to: [-1.5, 13.0, 6.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "fire0", parent: Some(3), pivot: [0.0, 9.5, -9.225], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-1.1, 9.5, -9.24], to: [1.1, 12.14, -9.21], grow: 0.0, faces: [65535, 65535, 65535, 65535, 9, 9] },
            Cube { from: [-0.015, 9.5, -10.325], to: [0.015, 12.14, -8.125], grow: 0.0, faces: [65535, 65535, 9, 9, 65535, 65535] },
        ] },
    ],
};
