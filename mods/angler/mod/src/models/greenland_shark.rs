use super::*;

pub static GREENLAND_SHARK: Model = Model {
    id: "greenland_shark",
    scale: 0.76,
    lift: 0.04,
    pace: 1.83,
    atlas: [5, 4],
    glow_atlas: None,
    skins: &["default", "ink", "silver"],
    quads: 144,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 3.8, looped: true },
        Clip { name: "walk", seconds: 3.8, looped: true },
        Clip { name: "notice", seconds: 1.5, looped: true },
        Clip { name: "attack", seconds: 0.9, looped: false },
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
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
        Paint { tile: Some(14), game: None, glow: Glow::Never },
        Paint { tile: Some(15), game: None, glow: Glow::Never },
        Paint { tile: Some(16), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art83
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 8.0, 4.0]) }, // ff_art84
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 16.0, 12.0]) }, // ff_art85
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) }, // ff_art86
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) }, // ff_art87
        Face { paint: 5, cut: Cut::Tiled }, // rekin_paszcza
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 10.0, 8.0]) }, // ff_art88
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 4.0, 6.0]) }, // ff_art92
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 10.0, 6.0]) }, // ff_art89
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 6.0, 2.0]) }, // ff_art90
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 10.0, 1.0]) }, // ff_art91
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 6.0, 1.0]) }, // ff_art94
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 6.0, 1.0]) }, // ff_art96
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 10.0, 1.0]) }, // ff_art93
        Face { paint: 14, cut: Cut::Window([0.0, 0.0, 6.0, 1.0]) }, // ff_art95
        Face { paint: 15, cut: Cut::Window([0.0, 0.0, 6.0, 1.0]) }, // ff_art97
        Face { paint: 16, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) }, // ff_art98
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 8.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 2.02, -7.0], to: [7.0, 14.0, 9.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
            Cube { from: [-6.0, 14.02, -5.98], to: [6.0, 15.0, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.0, 1.0, -6.0], to: [5.0, 2.0, 7.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 14.0, -6.0], to: [1.0, 16.0, 3.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-0.75, 16.0, -6.0], to: [0.75, 18.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-0.5, 18.0, -6.0], to: [0.5, 20.0, -3.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 8.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.5, 5.02, 8.0], to: [6.5, 13.0, 18.0], grow: 0.0, faces: [0, 5, 6, 6, 3, 3] },
            Cube { from: [-5.0, 6.0, 18.0], to: [5.0, 12.0, 22.0], grow: 0.0, faces: [0, 1, 7, 7, 8, 3] },
            Cube { from: [-5.0, 5.0, 17.0], to: [5.0, 6.0, 20.0], grow: 0.0, faces: [9, 5, 9, 9, 9, 9] },
            Cube { from: [-5.0, 4.25, 18.86], to: [5.0, 5.0, 18.91], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-4.95, 4.25, 13.0], to: [-4.95, 5.0, 18.9], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [4.95, 4.25, 13.0], to: [4.95, 5.0, 18.9], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "jaw", parent: Some(1), pivot: [0.0, 5.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.5, 2.0, 8.5], to: [5.5, 4.93, 19.4], grow: 0.0, faces: [5, 1, 9, 9, 9, 9] },
            Cube { from: [-4.6, 4.9, 18.45], to: [4.6, 5.55, 18.5], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-4.95, 4.9, 13.0], to: [-4.95, 5.55, 18.5], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
            Cube { from: [4.95, 4.9, 13.0], to: [4.95, 5.55, 18.5], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "fin_left", parent: Some(0), pivot: [6.0, 5.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 32.0, -18.0], cubes: &[
            Cube { from: [5.0, 4.0, -1.0], to: [12.0, 5.5, 6.0], grow: 0.0, faces: [4, 1, 0, 0, 0, 0] },
            Cube { from: [12.0, 4.0, -1.0], to: [16.0, 5.5, 4.0], grow: 0.0, faces: [4, 1, 0, 0, 0, 0] },
        ] },
        Bone { name: "fin_right", parent: Some(0), pivot: [-6.0, 5.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -32.0, 18.0], cubes: &[
            Cube { from: [-12.0, 4.0, -1.0], to: [-5.0, 5.5, 6.0], grow: 0.0, faces: [4, 1, 0, 0, 0, 0] },
            Cube { from: [-16.0, 4.0, -1.0], to: [-12.0, 5.5, 4.0], grow: 0.0, faces: [4, 1, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 8.0, -6.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.5, 3.02, -17.0], to: [5.5, 13.0, -6.0], grow: 0.0, faces: [0, 1, 3, 3, 3, 3] },
            Cube { from: [-0.5, 13.0, -16.0], to: [0.5, 14.0, -11.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-0.5, 14.0, -16.0], to: [0.5, 15.0, -13.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.0, 3.0, -16.0], to: [-4.0, 4.0, -12.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [4.0, 3.0, -16.0], to: [8.0, 4.0, -12.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "tail1", parent: Some(5), pivot: [0.0, 8.0, -16.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 5.0, -24.0], to: [3.5, 11.0, -16.0], grow: 0.0, faces: [0, 1, 3, 3, 3, 3] },
        ] },
        Bone { name: "tail2", parent: Some(6), pivot: [0.0, 8.0, -23.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 5.5, -27.0], to: [2.0, 10.5, -23.0], grow: 0.0, faces: [0, 1, 3, 3, 3, 3] },
            Cube { from: [-0.5, 0.0, -38.0], to: [0.5, 20.0, -24.0], grow: 0.0, faces: [65535, 65535, 16, 16, 65535, 65535] },
        ] },
    ],
};
