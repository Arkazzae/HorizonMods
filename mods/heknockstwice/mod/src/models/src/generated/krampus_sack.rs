use crate::*;

pub static KRAMPUS_SACK: Model = Model {
    id: "krampus_sack",
    scale: 1.0,
    lift: 0.0,
    pace: 2.45,
    atlas: [5, 5],
    glow_atlas: Some([2, 1]),
    skins: &["default"],
    quads: 2038,
    options: &[
        Choice { name: "basket", on: true, bones: &[20] },
        Choice { name: "sack", on: false, bones: &[21, 22, 23, 24, 25, 26, 27] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 14.4, looped: true },
        Clip { name: "walk", seconds: 4.8, looped: true },
        Clip { name: "notice", seconds: 5.0, looped: false },
        Clip { name: "call", seconds: 5.8, looped: false },
        Clip { name: "chase", seconds: 3.6, looped: true },
        Clip { name: "attack", seconds: 3.0, looped: false },
        Clip { name: "door", seconds: 8.0, looped: true },
        Clip { name: "stare", seconds: 8.0, looped: false },
        Clip { name: "cringe", seconds: 4.0, looped: true },
        Clip { name: "listen", seconds: 4.0, looped: true },
        Clip { name: "fit", seconds: 2.0, looped: false },
        Clip { name: "hurt", seconds: 1.2, looped: false },
        Clip { name: "die", seconds: 10.4, looped: false },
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
        Paint { tile: Some(17), game: None, glow: Glow::Shine { tile: 0, level: 13 } },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
        Paint { tile: Some(19), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(1) },
        Paint { tile: Some(20), game: None, glow: Glow::Never },
        Paint { tile: Some(21), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // plaszcz_mik
        Face { paint: 1, cut: Cut::Tiled }, // kopyto
        Face { paint: 2, cut: Cut::Tiled }, // mosiadz
        Face { paint: 3, cut: Cut::Tiled }, // kw_kopyto
        Face { paint: 4, cut: Cut::Tiled }, // rdza
        Face { paint: 5, cut: Cut::Tiled }, // kp_horn
        Face { paint: 6, cut: Cut::Tiled }, // futro_krampusa
        Face { paint: 7, cut: Cut::Tiled }, // kw_runo
        Face { paint: 8, cut: Cut::Tiled }, // kp_leather
        Face { paint: 9, cut: Cut::Tiled }, // kw_falda
        Face { paint: 10, cut: Cut::Tiled }, // kw_juta
        Face { paint: 11, cut: Cut::Tiled }, // kp_coal
        Face { paint: 12, cut: Cut::Tiled }, // kp_thread
        Face { paint: 13, cut: Cut::Tiled }, // kw_brzeg
        Face { paint: 14, cut: Cut::Tiled }, // kw_czern
        Face { paint: 15, cut: Cut::Tiled }, // kw_kosc
        Face { paint: 16, cut: Cut::Tiled }, // kp_mask
        Face { paint: 17, cut: Cut::Window([0.0, 0.0, 10.0, 8.0]) }, // kw_zrenica
        Face { paint: 18, cut: Cut::Tiled }, // skora_mik
        Face { paint: 19, cut: Cut::Window([0.0, 0.0, 13.0, 12.0]) }, // twarz_mik
        Face { paint: 20, cut: Cut::Tiled }, // oko_zar
        Face { paint: 21, cut: Cut::Tiled }, // paszcza
        Face { paint: 22, cut: Cut::Tiled }, // futro_brudne
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 20.0, 0.0], shift: [0.0, -1.23, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.48, 17.0, -5.66], to: [8.48, 22.0, 5.68], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "torso", parent: Some(0), pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.5, 19.0, -5.68], to: [8.5, 32.0, 5.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.9, 20.4, -6.1], to: [8.9, 23.6, 6.1], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-2.4, 20.0, 6.1], to: [2.4, 24.0, 6.9], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.6, 20.8, 6.8], to: [1.6, 23.2, 7.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.3, 21.8, 7.01], to: [2.4, 22.26, 7.4], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "thigh_left", parent: Some(0), pivot: [5.3, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-23.0, 0.0, 9.0], cubes: &[
            Cube { from: [3.6, 10.02, -1.9], to: [7.1, 19.5, 2.1], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.3, 10.0, -2.1], to: [7.35, 12.5, 2.2], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_right", parent: Some(0), pivot: [-5.3, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-23.0, 0.0, -9.0], cubes: &[
            Cube { from: [-7.1, 10.02, -1.9], to: [-3.6, 19.5, 2.1], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.35, 10.0, -2.1], to: [-3.3, 12.5, 2.2], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin_left", parent: Some(2), pivot: [5.3, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [45.0, 0.0, -13.0], cubes: &[
            Cube { from: [4.1, 3.0, -1.35], to: [6.6, 11.8, 1.35], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.75, 3.8, -1.68], to: [6.9, 5.6, 1.65], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.4, 4.0, -2.0], to: [6.5, 5.2, -1.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "shin_right", parent: Some(3), pivot: [-5.3, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [45.0, 0.0, 13.0], cubes: &[
            Cube { from: [-6.6, 3.0, -1.35], to: [-4.1, 11.8, 1.35], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-6.9, 3.8, -1.68], to: [-3.75, 5.6, 1.65], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.5, 4.0, -2.0], to: [-4.4, 5.2, -1.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "foot_left", parent: Some(4), pivot: [5.3, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-22.0, 9.0, 4.0], cubes: &[
            Cube { from: [3.85, 1.1, -1.56], to: [6.78, 3.84, 1.85], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.4, 0.02, -1.2], to: [5.16, 2.66, 3.47], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [5.49, 0.02, -1.2], to: [7.23, 2.46, 3.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.64, 0.0, 2.84], to: [5.12, 1.24, 3.85], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.52, 0.0, 2.8], to: [7.04, 1.18, 3.52], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "foot_right", parent: Some(5), pivot: [-5.3, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-22.0, -9.0, -4.0], cubes: &[
            Cube { from: [-6.78, 1.1, -1.56], to: [-3.85, 3.84, 1.85], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.16, 0.02, -1.2], to: [-3.4, 2.66, 3.47], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.23, 0.02, -1.2], to: [-5.49, 2.46, 3.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-5.12, 0.0, 2.84], to: [-3.64, 1.24, 3.85], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.04, 0.0, 2.8], to: [-5.52, 1.18, 3.52], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "coat_tail_left", parent: Some(0), pivot: [6.5, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 12.0], cubes: &[
            Cube { from: [0.14, 14.4, -5.7], to: [9.0, 20.5, 6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.18, 13.2, -5.9], to: [9.3, 15.2, 6.3], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [4.1, 12.3, 5.44], to: [6.4, 14.6, 6.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [7.2, 12.8, -5.3], to: [9.6, 14.7, 0.3], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [2.4, 14.7, 5.94], to: [3.6, 20.2, 6.21], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "coat_tail_right", parent: Some(0), pivot: [-6.5, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -6.0], cubes: &[
            Cube { from: [-9.0, 14.4, -5.7], to: [-0.14, 20.5, 6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-9.3, 13.2, -5.9], to: [-0.18, 15.2, 6.3], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-6.4, 12.3, 5.44], to: [-4.1, 14.6, 6.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-9.6, 12.8, -5.3], to: [-7.2, 14.7, 0.3], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.6, 14.7, 5.94], to: [-2.4, 20.2, 6.21], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "arm_left", parent: Some(1), pivot: [11.6, 31.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, 12.0], cubes: &[
            Cube { from: [8.44, 24.0, -3.3], to: [14.3, 33.0, 3.3], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [9.1, 21.45, -2.9], to: [14.1, 27.8, 2.95], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_right", parent: Some(1), pivot: [-11.6, 31.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, -12.0], cubes: &[
            Cube { from: [-14.3, 24.0, -3.3], to: [-8.44, 33.0, 3.3], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-14.1, 21.45, -2.9], to: [-9.1, 27.8, 2.95], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_left", parent: Some(10), pivot: [11.6, 22.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-21.0, 0.0, -5.0], cubes: &[
            Cube { from: [9.3, 17.0, -2.55], to: [13.95, 22.6, 2.65], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [8.93, 15.1, -2.94], to: [14.4, 18.3, 3.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [9.42, 14.3, 1.58], to: [11.02, 16.0, 3.12], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [10.22, 10.6, -1.4], to: [13.1, 16.0, 1.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [10.5, 10.0, 1.2], to: [11.4, 14.45, 1.74], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "forearm_right", parent: Some(11), pivot: [-11.6, 22.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-21.0, 0.0, 5.0], cubes: &[
            Cube { from: [-13.95, 17.0, -2.55], to: [-9.3, 22.6, 2.65], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-14.4, 15.1, -2.94], to: [-8.93, 18.3, 3.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-11.02, 14.3, 1.58], to: [-9.42, 16.0, 3.12], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-13.1, 10.6, -1.4], to: [-10.22, 16.0, 1.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-11.4, 10.0, 1.2], to: [-10.5, 14.45, 1.74], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "hand_left", parent: Some(12), pivot: [11.6, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -21.0, 3.0], cubes: &[
            Cube { from: [10.34, 8.35, -1.38], to: [12.91, 11.6, 1.41], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [10.04, 7.95, -1.43], to: [13.34, 9.52, 1.61], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [9.3, 7.22, 1.1], to: [10.7, 9.73, 2.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [8.86, 5.92, 1.72], to: [10.0, 7.7, 2.78], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "hand_right", parent: Some(13), pivot: [-11.6, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 21.0, -3.0], cubes: &[
            Cube { from: [-12.91, 8.35, -1.38], to: [-10.34, 11.6, 1.41], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-13.34, 7.95, -1.43], to: [-10.04, 9.52, 1.61], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-10.7, 7.22, 1.1], to: [-9.3, 9.73, 2.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-10.0, 5.92, 1.72], to: [-8.86, 7.7, 2.78], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "fingers_left", parent: Some(14), pivot: [11.6, 8.8, 0.1], shift: [0.0, 0.0, 0.0], turn: [7.0, 0.0, 5.0], cubes: &[
            Cube { from: [10.0, 4.52, 0.72], to: [11.03, 8.84, 1.93], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [11.3, 3.07, -0.29], to: [12.41, 8.8, 0.93], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [12.73, 3.95, -1.62], to: [13.72, 8.78, -0.44], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "fingers_right", parent: Some(15), pivot: [-11.6, 8.8, 0.1], shift: [0.0, 0.0, 0.0], turn: [7.0, 0.0, -5.0], cubes: &[
            Cube { from: [-11.03, 4.52, 0.72], to: [-10.0, 8.84, 1.93], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-12.41, 3.07, -0.29], to: [-11.3, 8.8, 0.93], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-13.72, 3.95, -1.62], to: [-12.73, 8.78, -0.44], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "talon_left", parent: Some(16), pivot: [11.6, 4.0, 0.1], shift: [0.0, 0.0, 0.0], turn: [-17.0, 0.0, -29.0], cubes: &[
            Cube { from: [9.17, 2.89, 1.15], to: [10.4, 5.02, 2.14], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [10.53, 1.13, 0.14], to: [11.61, 3.65, 1.2], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [12.07, 1.7, -1.11], to: [13.1, 4.55, -0.17], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "talon_right", parent: Some(17), pivot: [-11.6, 4.0, 0.1], shift: [0.0, 0.0, 0.0], turn: [-17.0, 0.0, 29.0], cubes: &[
            Cube { from: [-10.4, 2.89, 1.15], to: [-9.17, 5.02, 2.14], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-11.61, 1.13, 0.14], to: [-10.53, 3.65, 1.2], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-13.1, 1.7, -1.11], to: [-12.07, 4.55, -0.17], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "basket", parent: Some(1), pivot: [0.0, 30.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [-4.0, 0.0, -8.0], cubes: &[
            Cube { from: [-6.4, 19.0, -9.6], to: [6.4, 34.0, -4.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-4.45, 17.4, -10.9], to: [4.45, 32.0, -8.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-0.44, 18.5, -11.15], to: [0.59, 31.7, -10.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-1.4, 19.0, -11.56], to: [1.35, 19.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 21.0, -11.56], to: [1.35, 21.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 23.0, -11.56], to: [1.35, 23.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 25.0, -11.56], to: [1.35, 25.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 27.0, -11.56], to: [1.35, 27.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 29.0, -11.56], to: [1.35, 29.63, -10.91], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "sack", parent: Some(1), pivot: [0.0, 32.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 7.0], cubes: &[
            Cube { from: [-8.7, 16.0, -20.0], to: [8.7, 34.0, -5.2], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-10.0, 19.0, -17.0], to: [10.0, 32.0, -8.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.4, 14.0, -17.5], to: [7.4, 23.0, -7.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-6.5, 18.02, -22.3], to: [6.5, 34.98, -12.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-4.9, 34.0, -18.0], to: [4.9, 37.0, -9.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-5.25, 36.0, -18.5], to: [5.25, 37.66, -8.7], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-6.3, 37.6, -19.2], to: [6.3, 40.5, -8.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-0.55, 18.0, -22.6], to: [0.38, 31.3, -22.0], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-1.4, 19.0, -22.95], to: [1.35, 19.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 21.0, -22.95], to: [1.35, 21.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 23.0, -22.95], to: [1.35, 23.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 25.0, -22.95], to: [1.35, 25.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 27.0, -22.95], to: [1.35, 27.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 29.02, -22.95], to: [1.35, 29.63, -22.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "sack_head", parent: Some(21), pivot: [0.0, 32.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 29.0, -23.0], to: [4.0, 35.0, -17.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "sack_foot_left", parent: Some(21), pivot: [4.0, 20.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.2, 16.9, -22.8], to: [6.1, 22.2, -17.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "sack_foot_right", parent: Some(21), pivot: [-4.0, 20.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.1, 16.9, -22.8], to: [-2.2, 22.2, -17.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "sack_side_left", parent: Some(21), pivot: [8.0, 26.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.0, 22.0, -18.0], to: [11.0, 28.0, -10.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "sack_side_right", parent: Some(21), pivot: [-8.0, 26.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.0, 22.0, -18.0], to: [-7.0, 28.0, -10.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "sack_hand", parent: Some(21), pivot: [6.8, 25.0, -20.0], shift: [0.0, 0.0, 0.0], turn: [-4.0, 0.0, -20.0], cubes: &[
            Cube { from: [4.6, 23.0, -22.96], to: [8.3, 26.8, -15.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [4.0, 24.0, -23.0], to: [5.6, 25.9, -16.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [4.83, 26.0, -23.12], to: [5.55, 29.3, -19.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [5.83, 26.0, -23.12], to: [6.55, 30.0, -19.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [6.83, 26.0, -23.12], to: [7.55, 29.3, -19.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [7.83, 26.0, -23.12], to: [8.55, 28.6, -19.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 36.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, -16.0], cubes: &[
            Cube { from: [-10.5, 27.0, -8.5], to: [10.5, 46.98, 5.3], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-8.0, 25.0, -9.0], to: [8.0, 48.6, 3.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-12.55, 30.0, -6.8], to: [12.55, 42.98, 4.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-6.55, 25.0, 5.0], to: [6.55, 47.0, 7.42], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
            Cube { from: [-6.4, 46.02, -4.5], to: [6.4, 50.0, 6.5], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.4, 48.0, -2.76], to: [3.8, 50.9, 5.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-4.6, 23.7, 3.1], to: [4.8, 26.8, 8.8], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-3.2, 46.0, 3.9], to: [3.9, 48.0, 9.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "side_left", parent: Some(28), pivot: [10.4, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, 15.0, 12.0], cubes: &[
            Cube { from: [9.7, 29.3, -5.4], to: [14.2, 42.4, 4.08], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [10.53, 33.0, -4.0], to: [14.8, 40.5, 3.1], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [9.3, 34.4, 2.8], to: [13.95, 41.1, 6.6], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [8.8, 30.4, 3.2], to: [12.8, 35.0, 6.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "side_right", parent: Some(28), pivot: [-10.4, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, -15.0, -12.0], cubes: &[
            Cube { from: [-14.2, 29.3, -5.4], to: [-9.7, 42.4, 4.08], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-14.8, 33.0, -4.0], to: [-10.53, 40.5, 3.1], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-13.95, 34.4, 2.8], to: [-9.3, 41.1, 6.6], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-12.8, 30.4, 3.2], to: [-8.8, 35.0, 6.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "hood_left", parent: Some(28), pivot: [7.0, 44.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-5.0, 0.0, -22.0], cubes: &[
            Cube { from: [2.22, 41.0, -7.2], to: [11.8, 47.0, 5.65], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [3.1, 46.6, -4.3], to: [9.4, 48.66, 5.34], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [1.3, 45.6, 3.4], to: [9.0, 48.1, 8.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "hood_right", parent: Some(28), pivot: [-7.0, 44.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-5.0, 0.0, 22.0], cubes: &[
            Cube { from: [-11.8, 41.0, -7.2], to: [-2.22, 47.0, 5.65], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-9.4, 46.6, -4.3], to: [-3.1, 48.66, 5.34], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-9.0, 45.6, 3.4], to: [-1.3, 48.1, 8.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "robe_left", parent: Some(28), pivot: [6.0, 29.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, 22.0], cubes: &[
            Cube { from: [1.7, 24.7, -5.4], to: [10.7, 31.0, 6.1], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [3.0, 23.4, 1.72], to: [8.0, 26.7, 6.31], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "robe_right", parent: Some(28), pivot: [-6.0, 29.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, -22.0], cubes: &[
            Cube { from: [-10.7, 24.7, -5.4], to: [-1.7, 31.0, 6.1], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-8.0, 23.4, 1.72], to: [-3.0, 26.7, 6.31], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "horn1_left", parent: Some(28), pivot: [6.2, 45.3, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.853, 0.0, -23.003], cubes: &[
            Cube { from: [3.87, 44.391, -2.33], to: [8.53, 51.843, 2.33], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.73, 45.48, -2.47], to: [8.67, 45.94, 2.47], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn1_right", parent: Some(28), pivot: [-6.2, 45.3, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.853, 0.0, 23.003], cubes: &[
            Cube { from: [-8.53, 44.391, -2.33], to: [-3.87, 51.843, 2.33], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-8.67, 45.48, -2.47], to: [-3.73, 45.94, 2.47], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn2_left", parent: Some(28), pivot: [8.45, 50.6, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 26.147], cubes: &[
            Cube { from: [6.61, 49.882, -2.84], to: [10.29, 54.215, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [6.5, 50.78, -2.95], to: [10.4, 51.24, 0.95], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn2_right", parent: Some(28), pivot: [-8.45, 50.6, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -26.147], cubes: &[
            Cube { from: [-10.29, 49.882, -2.84], to: [-6.61, 54.215, 0.84], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-10.4, 50.78, -2.95], to: [-6.5, 51.24, 0.95], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn3_left", parent: Some(28), pivot: [7.1, 53.35, -1.0], shift: [0.0, 0.0, 0.0], turn: [11.798, 0.0, -43.176], cubes: &[
            Cube { from: [5.65, 52.785, -2.45], to: [8.55, 59.458, 0.45], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [5.563, 53.53, -2.537], to: [8.637, 53.99, 0.537], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn3_right", parent: Some(28), pivot: [-7.1, 53.35, -1.0], shift: [0.0, 0.0, 0.0], turn: [11.798, 0.0, 43.176], cubes: &[
            Cube { from: [-8.55, 52.785, -2.45], to: [-5.65, 59.458, 0.45], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-8.637, 53.53, -2.537], to: [-5.563, 53.99, 0.537], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn4_left", parent: Some(28), pivot: [10.9, 57.4, 0.16], shift: [0.0, 0.0, 0.0], turn: [10.097, 0.0, -85.135], cubes: &[
            Cube { from: [9.77, 56.959, -0.97], to: [12.03, 62.53, 1.29], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [9.702, 57.58, -1.038], to: [12.098, 58.04, 1.358], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn4_right", parent: Some(28), pivot: [-10.9, 57.4, 0.16], shift: [0.0, 0.0, 0.0], turn: [10.097, 0.0, 85.135], cubes: &[
            Cube { from: [-12.03, 56.959, -0.97], to: [-9.77, 62.53, 1.29], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-12.098, 57.58, -1.038], to: [-9.702, 58.04, 1.358], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn5_left", parent: Some(28), pivot: [15.6, 57.8, 1.0], shift: [0.0, 0.0, 0.0], turn: [22.008, 0.0, -151.607], cubes: &[
            Cube { from: [14.85, 57.508, 0.25], to: [16.35, 62.562, 1.75], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [14.805, 57.98, 0.205], to: [16.395, 58.44, 1.795], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn5_right", parent: Some(28), pivot: [-15.6, 57.8, 1.0], shift: [0.0, 0.0, 0.0], turn: [22.008, 0.0, 151.607], cubes: &[
            Cube { from: [-16.35, 57.508, 0.25], to: [-14.85, 62.562, 1.75], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-16.395, 57.98, 0.205], to: [-14.805, 58.44, 1.795], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn6_left", parent: Some(28), pivot: [17.6, 54.1, 2.7], shift: [0.0, 0.0, 0.0], turn: [32.272, 0.0, -178.995], cubes: &[
            Cube { from: [17.11, 53.909, 2.21], to: [18.09, 57.618, 3.19], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [17.081, 54.28, 2.181], to: [18.119, 54.74, 3.219], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn6_right", parent: Some(28), pivot: [-17.6, 54.1, 2.7], shift: [0.0, 0.0, 0.0], turn: [32.272, 0.0, 178.995], cubes: &[
            Cube { from: [-18.09, 53.909, 2.21], to: [-17.11, 57.618, 3.19], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-18.119, 54.28, 2.181], to: [-17.081, 54.74, 3.219], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "lip_left", parent: Some(28), pivot: [2.0, 36.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.33, 28.53, 4.13], to: [10.97, 45.11, 8.37], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [8.18, 31.03, 3.03], to: [12.64, 42.97, 7.25], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [2.03, 43.63, 6.05], to: [7.97, 46.67, 9.34], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [0.73, 25.53, 5.63], to: [7.27, 28.97, 9.07], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [2.85, 29.03, 6.03], to: [7.47, 44.37, 9.29], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [2.75, 32.03, 8.63], to: [3.94, 42.89, 9.94], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [1.93, 28.63, 7.33], to: [3.97, 32.42, 9.52], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [1.07, 44.55, 6.43], to: [4.57, 46.27, 9.89], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [0.53, 26.33, 9.03], to: [2.39, 26.85, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [1.95, 25.97, 9.31], to: [2.44, 26.57, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [1.63, 29.53, 9.03], to: [3.49, 30.05, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.05, 29.17, 9.31], to: [3.54, 29.77, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [2.66, 33.03, 9.03], to: [4.52, 33.55, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [4.08, 32.67, 9.31], to: [4.57, 33.27, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [2.83, 37.13, 9.03], to: [4.69, 37.65, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [4.25, 36.77, 9.31], to: [4.74, 37.37, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [2.63, 41.03, 9.03], to: [4.49, 41.55, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [4.05, 40.67, 9.31], to: [4.54, 41.27, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [1.51, 44.53, 9.03], to: [3.37, 45.05, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [2.93, 44.17, 9.31], to: [3.42, 44.77, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [1.09, 30.66, 7.59], to: [2.7, 31.86, 8.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [1.09, 30.66, 8.62], to: [2.03, 31.003, 8.64], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.4, 34.95, 7.59], to: [3.45, 36.72, 8.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [1.4, 34.95, 8.62], to: [2.78, 35.476, 8.64], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [2.01, 39.27, 7.59], to: [3.45, 40.42, 8.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [2.01, 39.27, 8.62], to: [2.78, 39.597, 8.64], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "lip_right", parent: Some(28), pivot: [-2.0, 36.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.97, 28.53, 4.13], to: [-3.33, 45.11, 8.37], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-12.64, 31.03, 3.03], to: [-8.18, 42.97, 7.25], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.97, 43.63, 6.05], to: [-2.03, 46.67, 9.34], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.27, 25.53, 5.63], to: [-0.73, 28.97, 9.07], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.47, 29.03, 6.03], to: [-2.85, 44.37, 9.29], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.94, 32.03, 8.63], to: [-2.75, 42.89, 9.94], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-3.97, 28.63, 7.33], to: [-1.93, 32.42, 9.52], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-4.57, 44.53, 6.43], to: [-1.07, 46.27, 9.89], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.39, 25.66, 9.03], to: [-0.53, 26.18, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-2.44, 25.3, 9.31], to: [-1.95, 25.9, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-3.49, 30.07, 9.03], to: [-1.63, 30.59, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-3.54, 29.71, 9.31], to: [-3.05, 30.31, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.52, 32.36, 9.03], to: [-2.66, 32.88, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.57, 32.0, 9.31], to: [-4.08, 32.6, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.69, 37.67, 9.03], to: [-2.83, 38.19, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.74, 37.31, 9.31], to: [-4.25, 37.91, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.49, 40.36, 9.03], to: [-2.63, 40.88, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.54, 40.0, 9.31], to: [-4.05, 40.6, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-3.37, 45.07, 9.03], to: [-1.51, 45.59, 10.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-3.42, 44.71, 9.31], to: [-2.93, 45.31, 10.03], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-3.45, 32.65, 7.59], to: [-1.59, 33.71, 8.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-2.78, 32.65, 8.62], to: [-1.59, 32.948, 8.64], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.45, 37.25, 7.59], to: [-1.4, 38.8, 8.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-2.78, 37.25, 8.62], to: [-1.4, 37.705, 8.64], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "furrow_left", parent: Some(47), pivot: [3.0, 42.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 25.0], cubes: &[
            Cube { from: [1.86, 41.75, 8.82], to: [3.87, 46.93, 10.25], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [1.95, 45.3, 10.0], to: [4.0, 45.85, 10.67], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "furrow_right", parent: Some(48), pivot: [-3.0, 42.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -25.0], cubes: &[
            Cube { from: [-3.87, 41.75, 8.8], to: [-1.86, 46.93, 10.27], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-4.0, 45.3, 10.0], to: [-1.95, 45.85, 10.67], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "furrow2_left", parent: Some(47), pivot: [2.05, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -19.0], cubes: &[
            Cube { from: [1.35, 24.46, 8.17], to: [3.22, 32.55, 9.8], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [1.19, 27.1, 9.63], to: [2.91, 27.74, 10.14], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "furrow2_right", parent: Some(48), pivot: [-2.05, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 19.0], cubes: &[
            Cube { from: [-3.22, 24.46, 8.15], to: [-1.35, 32.55, 9.82], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-2.91, 27.1, 9.63], to: [-1.19, 27.74, 10.14], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "furrow3_left", parent: Some(47), pivot: [4.2, 38.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [1.0, 8.0, -14.0], cubes: &[
            Cube { from: [3.68, 29.52, 8.23], to: [5.3, 42.96, 9.82], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.06, 34.4, 8.56], to: [6.17, 44.75, 9.61], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "furrow3_right", parent: Some(48), pivot: [-4.2, 38.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [1.0, 7.0, 9.0], cubes: &[
            Cube { from: [-5.3, 29.52, 8.23], to: [-3.68, 42.96, 9.82], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-6.17, 34.4, 8.56], to: [-5.06, 44.75, 9.61], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "furrow4_left", parent: Some(47), pivot: [5.3, 31.8, 8.4], shift: [0.0, 0.0, 0.0], turn: [5.0, 9.0, -31.0], cubes: &[
            Cube { from: [4.1, 25.13, 6.63], to: [6.46, 38.33, 9.15], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [6.24, 27.78, 6.14], to: [8.57, 40.31, 8.76], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "furrow4_right", parent: Some(48), pivot: [-5.3, 31.8, 8.4], shift: [0.0, 0.0, 0.0], turn: [5.0, -9.0, 20.0], cubes: &[
            Cube { from: [-6.46, 25.13, 6.63], to: [-4.1, 38.33, 9.15], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-8.57, 27.78, 6.14], to: [-6.24, 40.31, 8.76], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "captive_hand_left", parent: Some(47), pivot: [1.6, 36.56, 8.3], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.42, 35.02, 6.12], to: [2.44, 38.13, 8.23], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [0.61, 35.24, 7.5], to: [2.63, 37.93, 8.76], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.13, 35.29, 8.17], to: [3.76, 35.98, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [3.3, 35.27, 8.62], to: [4.12, 35.96, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.13, 36.35, 8.17], to: [4.5, 37.04, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [4.04, 36.33, 8.62], to: [4.86, 37.02, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.13, 37.41, 8.17], to: [4.12, 38.1, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [3.66, 37.39, 8.62], to: [4.48, 38.08, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "captive_hand_right", parent: Some(48), pivot: [-1.6, 31.1, 8.3], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.44, 29.56, 6.12], to: [-0.42, 32.67, 8.23], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.63, 29.78, 7.5], to: [-0.61, 32.47, 8.76], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.76, 29.83, 8.17], to: [-1.13, 30.52, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-4.12, 29.81, 8.62], to: [-3.3, 30.5, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.5, 30.89, 8.17], to: [-1.13, 31.58, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-4.86, 30.87, 8.62], to: [-4.04, 31.56, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.12, 31.95, 8.17], to: [-1.13, 32.64, 9.33], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-4.48, 31.93, 8.62], to: [-3.66, 32.62, 10.48], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "eye", parent: Some(28), pivot: [0.0, 41.77, 8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.72, 40.25, 7.52], to: [1.72, 42.94, 8.4], grow: 0.0, faces: [11, 11, 11, 11, 17, 11] },
        ] },
        Bone { name: "patch", parent: Some(48), pivot: [-8.0, 36.0, 8.9], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -13.0], cubes: &[
            Cube { from: [-11.31, 32.4, 7.95], to: [-5.3, 39.0, 9.62], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-11.9, 32.9, 9.53], to: [-10.58, 33.43, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-6.1, 32.9, 9.53], to: [-4.78, 33.43, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-11.9, 35.6, 9.53], to: [-10.58, 36.13, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-6.1, 35.6, 9.53], to: [-4.78, 36.13, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-11.9, 38.2, 9.53], to: [-10.58, 38.73, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-6.1, 38.2, 9.53], to: [-4.78, 38.73, 10.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-8.6, 31.82, 9.32], to: [-8.0, 33.38, 10.01], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-8.75, 38.17, 9.32], to: [-8.0, 39.6, 10.01], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "patch2", parent: Some(30), pivot: [-12.6, 40.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -14.0, 9.0], cubes: &[
            Cube { from: [-14.14, 37.5, 3.7], to: [-11.0, 42.7, 6.88], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-13.55, 41.9, 6.48], to: [-12.97, 43.4, 7.0], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "knot", parent: Some(28), pivot: [11.5, 44.0, 8.5], shift: [0.0, 0.0, 0.0], turn: [4.0, 0.0, -12.0], cubes: &[
            Cube { from: [9.4, 41.0, 4.0], to: [13.4, 45.0, 9.21], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [11.4, 41.36, 6.53], to: [14.0, 44.22, 9.8], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [10.5, 41.68, 7.36], to: [12.0, 45.1, 9.65], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [13.17, 40.5, 3.8], to: [15.92, 44.6, 8.9], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [13.85, 43.62, 3.89], to: [16.75, 45.7, 7.82], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "rope", parent: Some(28), pivot: [13.4, 43.0, 9.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 17.0], cubes: &[
            Cube { from: [12.94, 38.52, 9.18], to: [13.82, 43.67, 10.06], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [12.68, 38.94, 8.92], to: [14.01, 40.12, 10.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "rope2", parent: Some(28), pivot: [11.8, 42.0, 9.3], shift: [0.0, 0.0, 0.0], turn: [-3.0, 0.0, 13.0], cubes: &[
            Cube { from: [11.42, 25.9, 8.97], to: [12.16, 42.57, 9.61], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [11.3, 25.4, 8.88], to: [12.22, 26.8, 9.74], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "doll_head", parent: Some(63), pivot: [13.4, 31.59, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 6.0], cubes: &[
            Cube { from: [10.865, 31.2, 8.05], to: [15.935, 35.88, 12.73], grow: 0.0, faces: [18, 18, 18, 18, 19, 18] },
            Cube { from: [12.659, 32.604, 12.574], to: [14.141, 33.93, 13.9], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [10.904, 34.71, 12.574], to: [12.854, 35.412, 13.276], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [10.202, 30.03, 7.816], to: [10.982, 35.47, 11.56], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [13.946, 34.71, 12.574], to: [15.896, 35.412, 13.276], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [15.818, 30.03, 7.816], to: [16.598, 35.47, 11.56], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [10.67, 29.64, 7.348], to: [16.13, 35.49, 8.206], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [11.06, 31.434, 12.652], to: [15.74, 32.526, 13.198], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [9.89, 31.044, 12.574], to: [11.216, 32.136, 13.12], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [15.584, 31.044, 12.574], to: [16.91, 32.136, 13.12], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [11.353, 30.888, 12.008], to: [11.86, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [11.479, 30.576, 12.135], to: [11.733, 30.888, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [11.95, 30.724, 12.008], to: [12.457, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.077, 30.303, 12.135], to: [12.331, 30.724, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.549, 30.56, 12.008], to: [13.056, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.675, 30.03, 12.135], to: [12.929, 30.56, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.146, 30.888, 12.008], to: [13.654, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.273, 30.576, 12.135], to: [13.527, 30.888, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.745, 30.724, 12.008], to: [14.252, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.871, 30.303, 12.135], to: [14.125, 30.724, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.343, 30.56, 12.008], to: [14.85, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.469, 30.03, 12.135], to: [14.723, 30.56, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.941, 30.888, 12.008], to: [15.447, 31.356, 12.515], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [15.067, 30.576, 12.135], to: [15.321, 30.888, 12.389], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "doll_eye", parent: Some(65), pivot: [12.074, 34.164, 12.73], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.567, 33.696, 12.652], to: [12.503, 34.632, 12.964], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
        ] },
        Bone { name: "doll_button", parent: Some(65), pivot: [14.765, 34.164, 12.73], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [14.18, 33.618, 12.652], to: [15.35, 34.71, 12.964], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [14.492, 33.93, 12.925], to: [14.648, 34.398, 13.081], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.882, 33.93, 12.925], to: [15.038, 34.398, 13.081], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.648, 32.916, 12.691], to: [14.804, 33.696, 12.847], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "doll_jaw", parent: Some(65), pivot: [13.4, 31.356, 8.83], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.06, 29.484, 8.596], to: [15.74, 31.161, 12.574], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [11.294, 31.005, 8.83], to: [15.506, 31.278, 12.106], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
            Cube { from: [11.508, 31.122, 11.931], to: [12.015, 31.637, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [11.635, 31.637, 12.057], to: [11.889, 31.98, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.164, 31.122, 11.931], to: [12.671, 31.824, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.29, 31.824, 12.057], to: [12.544, 32.292, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.819, 31.122, 11.931], to: [13.326, 31.637, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [12.946, 31.637, 12.057], to: [13.199, 31.98, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.474, 31.122, 11.931], to: [13.981, 31.824, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [13.601, 31.824, 12.057], to: [13.854, 32.292, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.129, 31.122, 11.931], to: [14.636, 31.637, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.256, 31.637, 12.057], to: [14.51, 31.98, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.785, 31.122, 11.931], to: [15.292, 31.824, 12.438], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [14.911, 31.824, 12.057], to: [15.165, 32.292, 12.311], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "doll_beard0_0", parent: Some(68), pivot: [11.177, 30.03, 11.599], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, -7.2], cubes: &[
            Cube { from: [10.69, 27.378, 11.209], to: [11.665, 30.225, 11.989], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard0_1", parent: Some(69), pivot: [11.177, 27.534, 11.599], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [10.752, 24.882, 11.259], to: [11.602, 27.729, 11.939], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard1_0", parent: Some(68), pivot: [11.918, 30.03, 11.794], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, -4.8], cubes: &[
            Cube { from: [11.431, 27.378, 11.404], to: [12.405, 30.225, 12.184], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard1_1", parent: Some(71), pivot: [11.918, 27.534, 11.794], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.493, 24.882, 11.454], to: [12.343, 27.729, 12.134], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard1_2", parent: Some(72), pivot: [11.918, 25.038, 11.794], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.555, 22.386, 11.504], to: [12.281, 25.233, 12.084], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard2_0", parent: Some(68), pivot: [12.659, 30.03, 11.989], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, -2.4], cubes: &[
            Cube { from: [12.171, 27.378, 11.599], to: [13.146, 30.225, 12.379], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard2_1", parent: Some(74), pivot: [12.659, 27.534, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [12.234, 24.882, 11.649], to: [13.084, 27.729, 12.329], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard2_2", parent: Some(75), pivot: [12.659, 25.038, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [12.296, 22.386, 11.699], to: [13.022, 25.233, 12.279], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard2_3", parent: Some(76), pivot: [12.659, 22.542, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [12.359, 19.89, 11.749], to: [12.959, 22.737, 12.229], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard3_0", parent: Some(68), pivot: [13.4, 30.03, 12.184], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 0.0], cubes: &[
            Cube { from: [12.912, 27.378, 11.794], to: [13.888, 30.225, 12.574], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard3_1", parent: Some(78), pivot: [13.4, 27.534, 12.184], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [12.975, 24.882, 11.844], to: [13.825, 27.729, 12.524], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard3_2", parent: Some(79), pivot: [13.4, 25.038, 12.184], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [13.037, 22.386, 11.894], to: [13.763, 25.233, 12.474], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard3_3", parent: Some(80), pivot: [13.4, 22.542, 12.184], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [13.1, 19.89, 11.944], to: [13.7, 22.737, 12.424], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard4_0", parent: Some(68), pivot: [14.141, 30.03, 11.989], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 2.4], cubes: &[
            Cube { from: [13.654, 27.378, 11.599], to: [14.629, 30.225, 12.379], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard4_1", parent: Some(82), pivot: [14.141, 27.534, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [13.716, 24.882, 11.649], to: [14.566, 27.729, 12.329], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard4_2", parent: Some(83), pivot: [14.141, 25.038, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [13.778, 22.386, 11.699], to: [14.504, 25.233, 12.279], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard4_3", parent: Some(84), pivot: [14.141, 22.542, 11.989], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [13.841, 19.89, 11.749], to: [14.441, 22.737, 12.229], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard5_0", parent: Some(68), pivot: [14.882, 30.03, 11.794], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 4.8], cubes: &[
            Cube { from: [14.395, 27.378, 11.404], to: [15.37, 30.225, 12.184], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard5_1", parent: Some(86), pivot: [14.882, 27.534, 11.794], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [14.457, 24.882, 11.454], to: [15.307, 27.729, 12.134], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard5_2", parent: Some(87), pivot: [14.882, 25.038, 11.794], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [14.519, 22.386, 11.504], to: [15.245, 25.233, 12.084], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard6_0", parent: Some(68), pivot: [15.623, 30.03, 11.599], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 7.2], cubes: &[
            Cube { from: [15.136, 27.378, 11.209], to: [16.111, 30.225, 11.989], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_beard6_1", parent: Some(89), pivot: [15.623, 27.534, 11.599], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [15.198, 24.882, 11.259], to: [16.048, 27.729, 11.939], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "doll_cap", parent: Some(65), pivot: [13.4, 35.49, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [10.436, 35.256, 7.426], to: [16.364, 36.582, 13.042], grow: 0.0, faces: [22, 22, 22, 22, 22, 22] },
            Cube { from: [10.982, 36.426, 7.894], to: [15.818, 38.61, 12.34], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "doll_cap1", parent: Some(91), pivot: [13.4, 38.376, 10.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, -30.0], cubes: &[
            Cube { from: [11.606, 38.22, 8.362], to: [15.194, 40.95, 11.794], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "doll_cap2", parent: Some(92), pivot: [13.4, 40.716, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -48.0], cubes: &[
            Cube { from: [12.23, 40.56, 8.908], to: [14.57, 43.68, 11.17], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "doll_cap3", parent: Some(93), pivot: [13.4, 43.446, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -44.0], cubes: &[
            Cube { from: [12.698, 43.29, 9.376], to: [14.102, 46.02, 10.78], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "doll_pompom", parent: Some(94), pivot: [13.4, 46.02, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -58.0], cubes: &[
            Cube { from: [11.84, 45.864, 8.596], to: [14.96, 48.984, 11.404], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [11.996, 48.906, 8.752], to: [14.804, 49.53, 11.248], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
    ],
};
