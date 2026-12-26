use super::*;

pub static REINDEER: Model = Model {
    id: "reindeer",
    scale: 1.0,
    lift: 0.0,
    pace: 1.83,
    atlas: [5, 4],
    glow_atlas: Some([2, 1]),
    skins: &["default"],
    quads: 1174,
    options: &[
        Choice { name: "harness", on: false, bones: &[28] },
        Choice { name: "reins", on: false, bones: &[38, 39, 40, 41, 42, 43, 44, 45] },
        Choice { name: "glowing_nose", on: false, bones: &[12] },
        Choice { name: "saddle_trapper", on: false, bones: &[29] },
        Choice { name: "saddle_festive", on: false, bones: &[30] },
        Choice { name: "saddle_pack", on: false, bones: &[31, 32] },
        Choice { name: "saddle_night", on: false, bones: &[33, 34, 35] },
        Choice { name: "saddle_bone", on: false, bones: &[36, 37] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 8.0, looped: true },
        Clip { name: "walk", seconds: 1.2, looped: true },
        Clip { name: "run", seconds: 0.6, looped: true },
        Clip { name: "graze", seconds: 4.0, looped: true },
        Clip { name: "jump", seconds: 1.8, looped: true },
        Clip { name: "alarm", seconds: 3.4, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: None, game: Some(("block/bone_block_side", 0xffffff)), glow: Glow::Never },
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
        Paint { tile: None, game: None, glow: Glow::Full(1) },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // siersc_renifera
        Face { paint: 1, cut: Cut::Tiled }, // siersc_jasna
        Face { paint: 2, cut: Cut::Tiled }, // kopyto
        Face { paint: 3, cut: Cut::Tiled }, // cien
        Face { paint: 4, cut: Cut::Tiled }, // zab
        Face { paint: 5, cut: Cut::Tiled }, // oko_krew
        Face { paint: 6, cut: Cut::Tiled }, // kosc
        Face { paint: 7, cut: Cut::Tiled }, // wstega
        Face { paint: 8, cut: Cut::Tiled }, // mosiadz
        Face { paint: 9, cut: Cut::Tiled }, // derka_wzor
        Face { paint: 10, cut: Cut::Tiled }, // rzemien
        Face { paint: 11, cut: Cut::Tiled }, // skora_siodla
        Face { paint: 12, cut: Cut::Tiled }, // koc_kratka
        Face { paint: 13, cut: Cut::Tiled }, // aksamit
        Face { paint: 14, cut: Cut::Tiled }, // aksamit_brzeg
        Face { paint: 15, cut: Cut::Tiled }, // puch
        Face { paint: 16, cut: Cut::Tiled }, // szmata
        Face { paint: 17, cut: Cut::Tiled }, // kufer_juczny
        Face { paint: 18, cut: Cut::Tiled }, // worek
        Face { paint: 19, cut: Cut::Tiled }, // koc_nocny
        Face { paint: 20, cut: Cut::Tiled }, // latarnia_blok
        Face { paint: 21, cut: Cut::Tiled }, // calun
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 14.0, -11.0], to: [5.0, 25.0, 8.98], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.4, 12.6, -3.0], to: [4.4, 15.0, 9.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.4, 15.0, -11.8], to: [4.4, 23.6, -10.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_left", parent: Some(0), pivot: [3.2, 16.0, 6.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.3, 7.5, 4.3], to: [5.1, 18.0, 8.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_front_left", parent: Some(1), pivot: [3.2, 8.0, 6.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.8, 1.6, 5.0], to: [4.6, 8.6, 7.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.4, 0.0, 4.6], to: [5.0, 2.2, 8.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "leg_front_right", parent: Some(0), pivot: [-3.2, 16.0, 6.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.1, 7.5, 4.3], to: [-1.3, 18.0, 8.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_front_right", parent: Some(3), pivot: [-3.2, 8.0, 6.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.6, 1.6, 5.0], to: [-1.8, 8.6, 7.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.0, 0.0, 4.6], to: [-1.4, 2.2, 8.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "leg_back_left", parent: Some(0), pivot: [3.2, 16.0, -8.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.3, 7.5, -10.3], to: [5.1, 18.0, -6.1], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_back_left", parent: Some(5), pivot: [3.2, 8.0, -8.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.83, 1.63, -9.57], to: [4.57, 8.57, -6.83], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.43, 0.03, -9.97], to: [4.97, 2.17, -5.93], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "leg_back_right", parent: Some(0), pivot: [-3.2, 16.0, -8.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.1, 7.5, -10.3], to: [-1.3, 18.0, -6.1], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_back_right", parent: Some(7), pivot: [-3.2, 8.0, -8.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.57, 1.63, -9.57], to: [-1.83, 8.57, -6.83], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.97, 0.03, -9.97], to: [-1.43, 2.17, -5.93], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 23.6, -11.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.6, 19.0, -13.4], to: [1.6, 24.0, -11.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "neck", parent: Some(0), pivot: [0.0, 21.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 19.0, 4.4], to: [3.0, 34.0, 10.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.7, 17.0, 7.4], to: [3.7, 30.0, 12.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "head", parent: Some(10), pivot: [0.0, 33.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [-26.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.1, 30.02, 4.6], to: [3.1, 36.0, 12.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.4, 30.0, 11.6], to: [2.4, 33.98, 18.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.4, 32.8, 9.0], to: [-2.6, 34.38, 10.8], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.5, 34.0, 9.2], to: [-3.1, 34.4, 9.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.6, 32.8, 9.0], to: [3.4, 34.38, 10.8], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.1, 34.0, 9.2], to: [3.5, 34.4, 9.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-1.5, 32.0, 17.6], to: [1.5, 34.0, 18.6], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "nose", parent: Some(11), pivot: [0.0, 33.0, 18.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.8, 31.7, 17.4], to: [1.8, 34.4, 19.4], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "jaw", parent: Some(11), pivot: [0.0, 30.6, 11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.9, 28.8, 10.6], to: [1.9, 30.4, 16.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "ear_left", parent: Some(11), pivot: [2.8, 34.6, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 20.0, 20.0], cubes: &[
            Cube { from: [2.8, 33.6, 5.0], to: [7.4, 35.6, 6.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "ear_right", parent: Some(11), pivot: [-2.8, 34.6, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -20.0, -20.0], cubes: &[
            Cube { from: [-7.4, 33.6, 5.0], to: [-2.8, 35.6, 6.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "antler_left", parent: Some(11), pivot: [1.8, 35.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, 0.0, -26.0], cubes: &[
            Cube { from: [1.0, 35.0, 6.2], to: [2.6, 46.0, 7.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "antler_right", parent: Some(11), pivot: [-1.8, 35.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, 0.0, 26.0], cubes: &[
            Cube { from: [-2.6, 35.0, 6.2], to: [-1.0, 46.0, 7.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "antler1_left", parent: Some(16), pivot: [1.8, 45.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [58.0, 0.0, 14.0], cubes: &[
            Cube { from: [1.1, 45.0, 6.3], to: [2.5, 55.0, 7.7], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "antler1_right", parent: Some(17), pivot: [-1.8, 45.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [58.0, 0.0, -14.0], cubes: &[
            Cube { from: [-2.5, 45.0, 6.3], to: [-1.1, 55.0, 7.7], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "antler2_left", parent: Some(18), pivot: [1.8, 54.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 20.0], cubes: &[
            Cube { from: [1.3, 54.0, 6.5], to: [2.3, 60.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "antler2_right", parent: Some(19), pivot: [-1.8, 54.6, 7.0], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, -20.0], cubes: &[
            Cube { from: [-2.3, 54.0, 6.5], to: [-1.3, 60.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine0_left", parent: Some(16), pivot: [1.8, 37.4, 7.4], shift: [0.0, 0.0, 0.0], turn: [78.0, 0.0, 6.0], cubes: &[
            Cube { from: [1.2, 37.0, 6.8], to: [2.4, 45.0, 8.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [0.6, 43.6, 6.9], to: [3.0, 45.6, 7.9], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine0_right", parent: Some(17), pivot: [-1.8, 37.4, 7.4], shift: [0.0, 0.0, 0.0], turn: [78.0, 0.0, -6.0], cubes: &[
            Cube { from: [-2.4, 37.0, 6.8], to: [-1.2, 45.0, 8.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.0, 43.6, 6.9], to: [-0.6, 45.6, 7.9], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine1_left", parent: Some(18), pivot: [1.8, 49.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [-62.0, 0.0, 10.0], cubes: &[
            Cube { from: [1.3, 48.6, 6.5], to: [2.3, 55.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine1_right", parent: Some(19), pivot: [-1.8, 49.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [-62.0, 0.0, -10.0], cubes: &[
            Cube { from: [-2.3, 48.6, 6.5], to: [-1.3, 55.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine2_left", parent: Some(18), pivot: [1.8, 53.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [-50.0, 0.0, -20.0], cubes: &[
            Cube { from: [1.4, 52.6, 6.6], to: [2.2, 58.0, 7.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tine2_right", parent: Some(19), pivot: [-1.8, 53.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [-50.0, 0.0, 20.0], cubes: &[
            Cube { from: [-2.2, 52.6, 6.6], to: [-1.4, 58.0, 7.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "harness", parent: Some(0), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.3, 13.8, 5.6], to: [5.3, 25.3, 7.2], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-6.4, 20.6, 5.7], to: [-5.0, 22.0, 7.1], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.4, 16.8, 5.7], to: [-5.0, 18.2, 7.1], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.0, 20.6, 5.7], to: [6.4, 22.0, 7.1], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.0, 16.8, 5.7], to: [6.4, 18.2, 7.1], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_trapper", parent: Some(0), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.66, 19.0, -6.4], to: [5.66, 25.84, 3.36], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-5.36, 13.64, -1.78], to: [5.36, 25.46, -0.22], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.76, 25.66, -4.98], to: [3.76, 26.92, 2.38], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.4, 26.84, -5.8], to: [3.4, 29.6, -4.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-1.34, 26.84, 1.62], to: [1.34, 29.8, 2.98], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-6.38, 17.4, -3.2], to: [-5.5, 26.0, 1.4], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [5.5, 17.4, -3.2], to: [6.38, 26.0, 1.4], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-6.12, 14.48, -1.3], to: [-5.48, 21.92, -0.46], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.42, 12.08, -2.14], to: [-5.18, 12.72, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.7, 12.88, -2.14], to: [-5.18, 14.52, 0.32], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.42, 12.88, -2.14], to: [-6.88, 14.52, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.48, 14.48, -1.3], to: [6.12, 21.92, -0.46], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.18, 12.08, -2.14], to: [7.42, 12.72, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.18, 12.88, -2.14], to: [5.7, 14.52, 0.32], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.88, 12.88, -2.14], to: [7.42, 14.52, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.2, 25.84, -10.0], to: [6.2, 29.38, -6.2], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.2, 25.62, -10.2], to: [-3.2, 29.6, -6.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [3.2, 25.62, -10.2], to: [4.2, 29.6, -6.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "saddle_festive", parent: Some(0), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.72, 13.4, -9.6], to: [5.72, 25.86, 4.4], grow: 0.0, faces: [13, 13, 14, 14, 14, 14] },
            Cube { from: [-4.2, 25.7, -5.4], to: [4.2, 27.18, 2.6], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-4.6, 26.82, -7.0], to: [4.6, 32.4, -5.2], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-5.0, 32.0, -7.4], to: [5.0, 33.38, -4.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-1.3, 33.2, -6.9], to: [1.3, 35.8, -5.3], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-1.6, 27.0, 1.82], to: [1.6, 30.0, 3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.4, 23.6, -9.8], to: [-5.62, 25.6, 4.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-7.0, 11.8, -8.4], to: [-5.6, 13.6, -6.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.0, 11.8, -5.0], to: [-5.6, 13.6, -3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.0, 11.8, -1.6], to: [-5.6, 13.6, 0.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.0, 11.8, 1.8], to: [-5.6, 13.6, 3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.62, 23.6, -9.8], to: [6.4, 25.6, 4.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [5.6, 11.8, -8.4], to: [7.0, 13.6, -6.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.6, 11.8, -5.0], to: [7.0, 13.6, -3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.6, 11.8, -1.6], to: [7.0, 13.6, 0.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.6, 11.8, 1.8], to: [7.0, 13.6, 3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.14, 14.46, -1.32], to: [-5.46, 21.94, -0.44], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.44, 12.06, -2.16], to: [-5.16, 12.74, 0.36], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.74, 12.86, -2.16], to: [-5.16, 14.54, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.44, 12.86, -2.16], to: [-6.86, 14.54, 0.36], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.46, 14.46, -1.32], to: [6.14, 21.94, -0.44], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.16, 12.06, -2.16], to: [7.44, 12.74, 0.36], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.16, 12.86, -2.16], to: [5.74, 14.54, 0.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.86, 12.86, -2.16], to: [7.44, 14.54, 0.36], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_pack", parent: Some(0), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.68, 20.0, -10.4], to: [5.68, 25.88, 3.2], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-5.38, 13.62, -0.4], to: [5.38, 25.48, 1.18], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-5.4, 13.6, -7.98], to: [5.4, 25.5, -6.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.8, 25.64, -3.6], to: [3.8, 26.94, 2.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-1.36, 26.82, 1.8], to: [1.36, 29.4, 3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-11.4, 14.6, -10.6], to: [-5.62, 23.4, -3.44], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
            Cube { from: [-11.8, 23.2, -10.8], to: [-5.4, 24.4, -3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [5.62, 14.6, -10.6], to: [11.4, 23.4, -3.44], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
            Cube { from: [5.4, 23.2, -10.8], to: [11.8, 24.4, -3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-5.4, 25.82, -11.0], to: [5.4, 31.0, -4.4], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-6.6, 30.6, -9.6], to: [6.6, 33.4, -6.6], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.4, 25.6, -11.2], to: [-3.4, 33.6, -4.2], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [3.4, 25.6, -11.2], to: [4.4, 33.6, -4.2], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-6.16, 14.44, -0.6], to: [-5.44, 21.96, 0.36], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.46, 12.04, -1.4], to: [-5.14, 12.76, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.76, 12.84, -1.38], to: [-5.14, 14.56, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.46, 12.84, -1.4], to: [-6.84, 14.56, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.44, 14.44, -0.6], to: [6.16, 21.96, 0.36], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.14, 12.04, -1.4], to: [7.46, 12.76, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.14, 12.84, -1.38], to: [5.76, 14.56, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.84, 12.84, -1.4], to: [7.46, 14.56, 1.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_pack_kettle", parent: Some(31), pivot: [11.8, 22.6, -7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.4, 22.0, -7.4], to: [12.4, 23.0, -6.6], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [10.6, 16.4, -8.8], to: [14.4, 20.2, -5.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [10.2, 20.0, -9.2], to: [14.8, 21.0, -4.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [11.6, 21.0, -7.3], to: [12.2, 22.4, -6.7], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "saddle_night", parent: Some(0), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.7, 16.6, -8.0], to: [5.7, 25.9, 3.58], grow: 0.0, faces: [19, 19, 19, 19, 19, 19] },
            Cube { from: [-5.4, 13.6, -1.8], to: [5.4, 25.5, -0.2], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.78, 25.62, -5.0], to: [3.78, 26.96, 2.4], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-1.38, 26.8, 1.6], to: [1.38, 29.6, 3.0], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.8, 26.8, -6.4], to: [3.8, 29.4, -4.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-6.18, 14.42, -1.34], to: [-5.42, 21.98, -0.42], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.48, 12.02, -2.18], to: [-5.12, 12.78, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.78, 12.82, -2.18], to: [-5.12, 14.58, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.48, 12.82, -2.18], to: [-6.82, 14.58, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.42, 14.42, -1.34], to: [6.18, 21.98, -0.42], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.12, 12.02, -2.18], to: [7.48, 12.78, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.12, 12.82, -2.18], to: [5.78, 14.58, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.82, 12.82, -2.18], to: [7.48, 14.58, 0.38], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.6, 24.6, 3.42], to: [-5.4, 29.98, 4.58], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-10.4, 28.8, 3.4], to: [-6.4, 30.0, 4.6], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.4, 24.6, 3.42], to: [6.6, 29.98, 4.58], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.4, 28.8, 3.4], to: [10.4, 30.0, 4.6], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_night_lamp_left", parent: Some(33), pivot: [9.4, 29.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [9.1, 27.6, 3.7], to: [9.7, 29.0, 4.3], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [7.4, 26.6, 2.0], to: [11.4, 27.8, 6.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [7.8, 22.0, 2.4], to: [11.0, 26.8, 5.6], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [7.4, 21.2, 2.0], to: [11.4, 22.2, 6.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_night_lamp_right", parent: Some(33), pivot: [-9.4, 29.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-9.7, 27.6, 3.7], to: [-9.1, 29.0, 4.3], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-11.4, 26.6, 2.0], to: [-7.4, 27.8, 6.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-11.0, 22.0, 2.4], to: [-7.8, 26.8, 5.6], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-11.4, 21.2, 2.0], to: [-7.4, 22.2, 6.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_bone", parent: Some(0), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.6, 18.0, -7.4], to: [5.6, 25.8, 3.6], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
            Cube { from: [-1.4, 25.6, -10.6], to: [1.4, 27.4, 5.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.98, 26.0, -4.6], to: [3.98, 27.2, 2.0], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
            Cube { from: [-6.4, 25.8, -8.2], to: [-1.0, 27.0, -6.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.8, 17.0, -8.18], to: [-5.6, 26.6, -6.82], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 15.8, -8.2], to: [-4.0, 17.2, -6.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 25.8, -8.2], to: [6.4, 27.0, -6.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [5.6, 17.0, -8.18], to: [6.8, 26.6, -6.82], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [4.0, 15.8, -8.2], to: [6.4, 17.2, -6.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 25.8, -4.8], to: [-1.0, 26.98, -3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.8, 18.0, -4.78], to: [-5.6, 26.6, -3.42], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 16.8, -4.8], to: [-4.0, 18.2, -3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 25.8, -4.8], to: [6.4, 26.98, -3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [5.6, 18.0, -4.78], to: [6.8, 26.6, -3.42], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [4.0, 16.8, -4.8], to: [6.4, 18.2, -3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 25.8, -1.4], to: [-1.0, 26.98, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.8, 17.0, -1.36], to: [-5.6, 26.6, -0.02], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 15.8, -1.38], to: [-4.0, 17.2, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 25.8, -1.4], to: [6.4, 26.98, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [5.6, 17.0, -1.36], to: [6.8, 26.6, -0.02], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [4.0, 15.8, -1.38], to: [6.4, 17.2, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 25.8, 2.0], to: [-1.0, 27.0, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.8, 18.0, 2.02], to: [-5.6, 26.6, 3.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.4, 16.8, 2.0], to: [-4.0, 18.2, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 25.8, 2.0], to: [6.4, 27.0, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [5.6, 18.0, 2.02], to: [6.8, 26.6, 3.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [4.0, 16.8, 2.0], to: [6.4, 18.2, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.6, 27.0, -7.6], to: [3.6, 28.4, -5.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.7, 28.0, -7.2], to: [-2.3, 32.6, -5.9], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-0.7, 28.0, -7.2], to: [0.7, 35.0, -5.9], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.3, 28.0, -7.2], to: [3.7, 32.6, -5.9], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-6.2, 14.4, -1.4], to: [-5.4, 22.0, -0.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.5, 12.0, -2.2], to: [-5.1, 12.8, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.8, 12.8, -2.2], to: [-5.1, 14.6, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.5, 12.8, -2.2], to: [-6.8, 14.6, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.4, 14.4, -1.4], to: [6.2, 22.0, -0.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.1, 12.0, -2.2], to: [7.5, 12.8, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.1, 12.8, -2.2], to: [5.8, 14.6, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.8, 12.8, -2.2], to: [7.5, 14.6, 0.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "saddle_bone_skull", parent: Some(36), pivot: [0.0, 27.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [-14.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.2, 27.0, 1.6], to: [2.2, 30.8, 5.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.5, 26.6, 4.8], to: [1.5, 28.8, 7.6], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.8, 28.8, 5.0], to: [-0.7, 30.0, 5.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.6, 30.2, 2.42], to: [-1.8, 33.98, 3.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-4.2, 33.0, 2.4], to: [-2.2, 34.0, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [0.7, 28.8, 5.0], to: [1.8, 30.0, 5.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.8, 30.2, 2.42], to: [2.6, 33.98, 3.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.2, 33.0, 2.4], to: [4.2, 34.0, 3.4], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "rider_rein_left_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.14, -0.14, 0.14], to: [0.14, 0.14, 0.86], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_left_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.16, -0.16, 0.12], to: [0.16, 0.16, 0.88], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_left_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.18, -0.18, 0.1], to: [0.18, 0.18, 0.9], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_left_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.2, -0.2, 0.08], to: [0.2, 0.2, 0.92], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_right_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.22, -0.22, 0.06], to: [0.22, 0.22, 0.94], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_right_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.24, -0.24, 0.04], to: [0.24, 0.24, 0.96], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_right_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.26, -0.26, 0.02], to: [0.26, 0.26, 0.98], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "rider_rein_right_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.28, -0.28, 0.0], to: [0.28, 0.28, 1.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
    ],
};
