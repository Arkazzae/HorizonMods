use super::*;

pub static SULFUR_SALAMANDER: Model = Model {
    id: "sulfur_salamander",
    scale: 0.62,
    lift: 0.0,
    pace: 1.63,
    atlas: [6, 5],
    glow_atlas: Some([2, 2]),
    skins: &["default", "cherry", "blue"],
    quads: 224,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 1.1, looped: true },
        Clip { name: "throw", seconds: 1.5, looped: false },
        Clip { name: "attack", seconds: 1.0, looped: false },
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
        Paint { tile: Some(17), game: None, glow: Glow::Never },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
        Paint { tile: Some(19), game: None, glow: Glow::Never },
        Paint { tile: Some(20), game: None, glow: Glow::Never },
        Paint { tile: Some(21), game: None, glow: Glow::Never },
        Paint { tile: Some(22), game: None, glow: Glow::Never },
        Paint { tile: Some(23), game: None, glow: Glow::Never },
        Paint { tile: Some(24), game: None, glow: Glow::Never },
        Paint { tile: Some(25), game: None, glow: Glow::Never },
        Paint { tile: Some(26), game: None, glow: Glow::Never },
        Paint { tile: Some(27), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: None, game: None, glow: Glow::Full(1) },
        Paint { tile: None, game: None, glow: Glow::Full(2) },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 12.0]) }, // ff_art136
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 6.0, 2.0]) }, // ff_art135
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 12.0, 7.0]) }, // ff_art137
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 6.0, 4.0]) }, // ff_art134
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 9.0, 7.0]) }, // ff_art138
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 14.0, 10.0]) }, // ff_art141
        Face { paint: 6, cut: Cut::Tiled }, // paszcza
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 10.0, 5.0]) }, // ff_art139
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 14.0, 5.0]) }, // ff_art140
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art144
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art143
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art142
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 14.0, 2.0]) }, // ff_art145
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 7.0, 2.0]) }, // ff_art146
        Face { paint: 14, cut: Cut::Tiled }, // jezyk
        Face { paint: 15, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art160
        Face { paint: 16, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art151
        Face { paint: 17, cut: Cut::Window([0.0, 0.0, 5.0, 4.0]) }, // ff_art152
        Face { paint: 18, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art153
        Face { paint: 19, cut: Cut::Window([0.0, 0.0, 5.0, 4.0]) }, // ff_art154
        Face { paint: 20, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art155
        Face { paint: 21, cut: Cut::Window([0.0, 0.0, 5.0, 4.0]) }, // ff_art156
        Face { paint: 22, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art157
        Face { paint: 23, cut: Cut::Window([0.0, 0.0, 5.0, 4.0]) }, // ff_art158
        Face { paint: 24, cut: Cut::Window([0.0, 0.0, 3.0, 4.0]) }, // ff_art150
        Face { paint: 25, cut: Cut::Window([0.0, 0.0, 5.0, 3.0]) }, // ff_art148
        Face { paint: 26, cut: Cut::Window([0.0, 0.0, 4.0, 2.0]) }, // ff_art147
        Face { paint: 27, cut: Cut::Window([0.0, 0.0, 5.0, 3.0]) }, // ff_art149
        Face { paint: 28, cut: Cut::Window([0.0, 0.0, 6.0, 8.0]) }, // ff_art161
        Face { paint: 29, cut: Cut::Window([0.0, 0.0, 6.0, 8.0]) }, // ff_art162
        Face { paint: 30, cut: Cut::Window([0.0, 0.0, 6.0, 8.0]) }, // ff_art163
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 6.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 2.02, -6.5], to: [6.0, 8.98, 6.5], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
        ] },
        Bone { name: "front", parent: Some(0), pivot: [0.0, 6.0, 5.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.5, 2.0, 5.0], to: [5.5, 9.0, 14.0], grow: 0.0, faces: [0, 1, 4, 4, 3, 3] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 6.0, 13.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 4.75, 13.0], to: [7.0, 10.0, 23.0], grow: 0.0, faces: [5, 6, 7, 7, 8, 3] },
        ] },
        Bone { name: "eye_left", parent: Some(2), pivot: [4.6, 9.0, 17.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 9.0, 16.0], to: [7.1, 13.0, 20.0], grow: 0.0, faces: [9, 3, 10, 10, 11, 3] },
        ] },
        Bone { name: "eye_right", parent: Some(2), pivot: [-4.6, 9.0, 17.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.1, 9.0, 16.0], to: [-3.0, 13.0, 20.0], grow: 0.0, faces: [9, 3, 10, 10, 11, 3] },
        ] },
        Bone { name: "jaw", parent: Some(2), pivot: [0.0, 4.6, 13.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.75, 3.0, 13.5], to: [6.75, 4.8, 22.9], grow: 0.0, faces: [6, 1, 1, 1, 12, 1] },
        ] },
        Bone { name: "sack", parent: Some(5), pivot: [0.0, 3.4, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 1.9, 14.0], to: [3.5, 3.25, 20.0], grow: 0.0, faces: [1, 1, 1, 1, 13, 1] },
        ] },
        Bone { name: "tongue0", parent: Some(2), pivot: [2.0, 5.2, 22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 4.9, 21.22], to: [4.0, 5.5, 22.78], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
        ] },
        Bone { name: "tongue1", parent: Some(2), pivot: [4.0, 5.2, 22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.67, 5.18, 21.2], to: [4.33, 5.68, 22.8], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
        ] },
        Bone { name: "tip_of_tongue", parent: Some(2), pivot: [4.0, 5.2, 22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.65, 5.16, 21.1], to: [4.35, 5.7, 22.9], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
        ] },
        Bone { name: "spit", parent: Some(2), pivot: [0.0, 6.0, 18.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 4.5, 16.5], to: [1.5, 7.5, 19.5], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "crest", parent: Some(1), pivot: [0.0, 9.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 8.75, 7.0], to: [1.0, 9.25, 11.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "crest2", parent: Some(0), pivot: [0.0, 9.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 8.75, -3.0], to: [1.0, 9.25, 2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "tail0", parent: Some(0), pivot: [0.0, 5.5, -6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 2.0, -11.45], to: [5.0, 9.0, -5.55], grow: 0.0, faces: [16, 3, 17, 17, 3, 3] },
        ] },
        Bone { name: "tail1", parent: Some(13), pivot: [0.0, 5.5, -11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 2.55, -16.45], to: [4.0, 8.45, -10.55], grow: 0.0, faces: [18, 3, 19, 19, 3, 3] },
        ] },
        Bone { name: "tail2", parent: Some(14), pivot: [0.0, 5.5, -16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 3.1, -21.45], to: [3.0, 7.9, -15.55], grow: 0.0, faces: [20, 3, 21, 21, 3, 3] },
        ] },
        Bone { name: "tail3", parent: Some(15), pivot: [0.0, 5.5, -21.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.65, -26.45], to: [2.0, 7.35, -20.55], grow: 0.0, faces: [22, 3, 23, 23, 3, 3] },
        ] },
        Bone { name: "tail4", parent: Some(16), pivot: [0.0, 5.5, -26.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.2, -31.45], to: [1.0, 6.8, -25.55], grow: 0.0, faces: [24, 24, 24, 24, 24, 24] },
        ] },
        Bone { name: "thigh_right_left", parent: Some(1), pivot: [5.0, 4.5, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -16.0, 0.0], cubes: &[
            Cube { from: [4.0, 3.0, 8.52], to: [9.0, 6.0, 11.48], grow: 0.0, faces: [25, 25, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_right_right", parent: Some(1), pivot: [-5.0, 4.5, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 16.0, 0.0], cubes: &[
            Cube { from: [-9.0, 3.0, 8.52], to: [-4.0, 6.0, 11.48], grow: 0.0, faces: [25, 25, 3, 3, 3, 3] },
        ] },
        Bone { name: "lower_right_left", parent: Some(18), pivot: [8.5, 4.0, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.0, 0.02, 8.5], to: [10.0, 4.5, 11.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [9.0, 0.0, 8.0], to: [11.0, 1.0, 12.0], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
            Cube { from: [11.0, 0.0, 9.0], to: [12.0, 1.0, 11.0], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
        ] },
        Bone { name: "lower_right_right", parent: Some(19), pivot: [-8.5, 4.0, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.0, 0.02, 8.5], to: [-7.0, 4.5, 11.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-11.0, 0.0, 8.0], to: [-9.0, 1.0, 12.0], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
            Cube { from: [-12.0, 0.0, 9.0], to: [-11.0, 1.0, 11.0], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
        ] },
        Bone { name: "thigh_back_left", parent: Some(0), pivot: [5.0, 4.5, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 16.0, 0.0], cubes: &[
            Cube { from: [4.0, 3.0, -5.08], to: [9.0, 6.0, -2.12], grow: 0.0, faces: [27, 27, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_back_right", parent: Some(0), pivot: [-5.0, 4.5, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, -16.0, 0.0], cubes: &[
            Cube { from: [-9.0, 3.0, -5.08], to: [-4.0, 6.0, -2.12], grow: 0.0, faces: [27, 27, 3, 3, 3, 3] },
        ] },
        Bone { name: "lower_back_left", parent: Some(22), pivot: [8.5, 4.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.0, 0.02, -5.1], to: [10.0, 4.5, -2.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [9.0, 0.0, -5.6], to: [11.0, 1.0, -1.6], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
            Cube { from: [11.0, 0.0, -4.6], to: [12.0, 1.0, -2.6], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
        ] },
        Bone { name: "lower_back_right", parent: Some(23), pivot: [-8.5, 4.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.0, 0.02, -5.1], to: [-7.0, 4.5, -2.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-11.0, 0.0, -5.6], to: [-9.0, 1.0, -1.6], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
            Cube { from: [-12.0, 0.0, -4.6], to: [-11.0, 1.0, -2.6], grow: 0.0, faces: [26, 26, 26, 26, 26, 26] },
        ] },
        Bone { name: "fire0", parent: Some(1), pivot: [0.0, 9.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-3.0, 9.0, 8.985], to: [3.0, 17.0, 9.015], grow: 0.0, faces: [65535, 65535, 65535, 65535, 28, 28] },
            Cube { from: [-0.015, 9.0, 6.0], to: [0.015, 17.0, 12.0], grow: 0.0, faces: [65535, 65535, 28, 28, 65535, 65535] },
        ] },
        Bone { name: "fire1", parent: Some(0), pivot: [0.0, 9.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-3.9, 9.0, 3.985], to: [3.9, 19.4, 4.015], grow: 0.0, faces: [65535, 65535, 65535, 65535, 29, 29] },
            Cube { from: [-0.015, 9.0, 0.1], to: [0.015, 19.4, 7.9], grow: 0.0, faces: [65535, 65535, 29, 29, 65535, 65535] },
        ] },
        Bone { name: "fire2", parent: Some(0), pivot: [0.0, 9.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-3.3, 9.0, -2.015], to: [3.3, 17.8, -1.985], grow: 0.0, faces: [65535, 65535, 65535, 65535, 30, 30] },
            Cube { from: [-0.015, 9.0, -5.3], to: [0.015, 17.8, 1.3], grow: 0.0, faces: [65535, 65535, 30, 30, 65535, 65535] },
        ] },
        Bone { name: "fire3", parent: Some(13), pivot: [0.0, 9.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-2.55, 9.0, -8.015], to: [2.55, 15.8, -7.985], grow: 0.0, faces: [65535, 65535, 65535, 65535, 28, 28] },
            Cube { from: [-0.015, 9.0, -10.55], to: [0.015, 15.8, -5.45], grow: 0.0, faces: [65535, 65535, 28, 28, 65535, 65535] },
        ] },
        Bone { name: "fire4", parent: Some(14), pivot: [0.0, 8.45, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 45.0, 0.0], cubes: &[
            Cube { from: [-1.8, 8.45, -13.015], to: [1.8, 13.25, -12.985], grow: 0.0, faces: [65535, 65535, 65535, 65535, 29, 29] },
            Cube { from: [-0.015, 8.45, -14.8], to: [0.015, 13.25, -11.2], grow: 0.0, faces: [65535, 65535, 29, 29, 65535, 65535] },
        ] },
    ],
};
