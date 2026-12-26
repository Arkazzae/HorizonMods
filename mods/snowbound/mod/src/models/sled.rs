use super::*;

pub static SLED: Model = Model {
    id: "sled",
    scale: 1.0,
    lift: 0.0,
    pace: 2.0,
    atlas: [4, 4],
    glow_atlas: Some([1, 1]),
    skins: &["default"],
    quads: 682,
    options: &[
        Choice { name: "cargo", on: false, bones: &[17] },
        Choice { name: "reins", on: false, bones: &[26, 27, 28, 29, 30, 31, 32, 33] },
        Choice { name: "red", on: true, bones: &[11] },
        Choice { name: "green", on: false, bones: &[12] },
        Choice { name: "navy", on: false, bones: &[13] },
        Choice { name: "cream", on: false, bones: &[14] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "ride", seconds: 3.8, looped: true },
        Clip { name: "turn", seconds: 4.0, looped: true },
        Clip { name: "jump", seconds: 3.4, looped: true },
        Clip { name: "brake", seconds: 3.0, looped: true },
    ],
    paints: &[
        Paint { tile: None, game: Some(("block/spruce_planks", 0xffffff)), glow: Glow::Never },
        Paint { tile: None, game: Some(("block/spruce_log", 0xffffff)), glow: Glow::Never },
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
        Paint { tile: Some(14), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // cedr
        Face { paint: 1, cut: Cut::Tiled }, // swierk_pien
        Face { paint: 2, cut: Cut::Tiled }, // zelazo
        Face { paint: 3, cut: Cut::Tiled }, // mosiadz
        Face { paint: 4, cut: Cut::Tiled }, // koc_kratka
        Face { paint: 5, cut: Cut::Tiled }, // farba_czerwona
        Face { paint: 6, cut: Cut::Tiled }, // farba_zielona
        Face { paint: 7, cut: Cut::Tiled }, // farba_granatowa
        Face { paint: 8, cut: Cut::Tiled }, // farba_kremowa
        Face { paint: 9, cut: Cut::Tiled }, // latarnia_blok
        Face { paint: 10, cut: Cut::Tiled }, // prezent_gora
        Face { paint: 11, cut: Cut::Tiled }, // prezent
        Face { paint: 12, cut: Cut::Tiled }, // prezent_zielony_gora
        Face { paint: 13, cut: Cut::Tiled }, // prezent_zielony
        Face { paint: 14, cut: Cut::Tiled }, // prezent_niebieski_gora
        Face { paint: 15, cut: Cut::Tiled }, // prezent_niebieski
        Face { paint: 16, cut: Cut::Tiled }, // puch
        Face { paint: 17, cut: Cut::Tiled }, // rzemien
    ],
    bones: &[
        Bone { name: "frame", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.72, 6.4, -17.0], to: [-5.0, 7.6, 11.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.6, 6.4, -17.0], to: [-1.8, 7.6, 11.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-1.4, 6.4, -17.0], to: [1.4, 7.6, 11.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.8, 6.4, -17.0], to: [4.6, 7.6, 11.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [5.0, 6.4, -17.0], to: [7.72, 7.6, 11.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-7.38, 5.0, -13.98], to: [7.38, 6.5, -12.22], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.38, 5.0, -2.98], to: [7.38, 6.5, -1.22], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.38, 5.0, 8.02], to: [7.38, 6.5, 9.78], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.4, 0.0, -18.0], to: [-6.0, 1.0, 12.2], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.58, 1.0, -18.0], to: [-5.8, 2.8, 12.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-7.4, 2.6, -14.0], to: [-6.0, 6.4, -12.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.4, 2.6, -3.0], to: [-6.0, 6.4, -1.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.4, 2.6, 8.0], to: [-6.0, 6.4, 9.8], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [6.0, 0.0, -18.0], to: [7.4, 1.0, 12.2], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.8, 1.0, -18.0], to: [7.58, 2.8, 12.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.0, 2.6, -14.0], to: [7.4, 6.4, -12.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [6.0, 2.6, -3.0], to: [7.4, 6.4, -1.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [6.0, 2.6, 8.0], to: [7.4, 6.4, 9.8], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "runner0_left", parent: Some(0), pivot: [6.7, 1.4, 12.0], shift: [0.0, 0.0, 0.0], turn: [-24.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.02, 0.0, 11.6], to: [7.38, 1.0, 17.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.88, 1.0, 11.6], to: [7.6, 2.6, 17.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner0_right", parent: Some(0), pivot: [-6.7, 1.4, 12.0], shift: [0.0, 0.0, 0.0], turn: [-24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.38, 0.0, 11.6], to: [-6.02, 1.0, 17.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.6, 1.0, 11.6], to: [-5.88, 2.6, 17.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner1_left", parent: Some(1), pivot: [6.7, 1.2, 17.0], shift: [0.0, 0.0, 0.0], turn: [-42.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.0, 0.0, 16.6], to: [7.4, 1.0, 21.8], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.82, 1.0, 16.6], to: [7.58, 2.5, 21.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner1_right", parent: Some(2), pivot: [-6.7, 1.2, 17.0], shift: [0.0, 0.0, 0.0], turn: [-42.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.4, 0.0, 16.6], to: [-6.0, 1.0, 21.8], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.58, 1.0, 16.6], to: [-5.82, 2.5, 21.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner2_left", parent: Some(3), pivot: [6.7, 1.2, 21.4], shift: [0.0, 0.0, 0.0], turn: [-62.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.02, 0.0, 21.0], to: [7.38, 1.0, 25.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.8, 1.0, 21.0], to: [7.6, 2.4, 25.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner2_right", parent: Some(4), pivot: [-6.7, 1.2, 21.4], shift: [0.0, 0.0, 0.0], turn: [-62.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.38, 0.0, 21.0], to: [-6.02, 1.0, 25.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.6, 1.0, 21.0], to: [-5.8, 2.4, 25.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "runner3_left", parent: Some(5), pivot: [6.7, 1.2, 24.6], shift: [0.0, 0.0, 0.0], turn: [-70.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.0, 0.2, 24.2], to: [7.4, 2.2, 27.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "runner3_right", parent: Some(6), pivot: [-6.7, 1.2, 24.6], shift: [0.0, 0.0, 0.0], turn: [-70.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.4, 0.2, 24.2], to: [-6.0, 2.2, 27.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shaft", parent: Some(0), pivot: [0.0, 8.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.4, 7.2, 16.6], to: [7.4, 8.8, 18.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 6.4, 17.4], to: [1.0, 8.2, 19.2], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "seat", parent: Some(0), pivot: [0.0, 7.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.2, 7.5, -15.4], to: [7.2, 8.9, 3.4], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-7.9, 4.6, -12.0], to: [-7.0, 8.7, -1.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [7.0, 4.6, -12.0], to: [7.9, 8.7, -1.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "backrest_red", parent: Some(0), pivot: [0.0, 7.6, -17.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.74, 7.54, -18.14], to: [7.74, 16.94, -16.66], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-5.14, 17.06, -18.14], to: [5.14, 18.94, -16.66], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-2.14, 19.06, -18.14], to: [2.14, 20.34, -16.66], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-8.54, 7.52, -18.44], to: [-7.46, 18.34, -16.36], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-8.84, 18.26, -18.74], to: [-7.16, 19.94, -16.06], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-8.64, 8.46, -16.54], to: [-7.96, 11.54, -4.46], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [7.46, 7.52, -18.44], to: [8.54, 18.34, -16.36], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [7.16, 18.26, -18.74], to: [8.84, 19.94, -16.06], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [7.96, 8.46, -16.54], to: [8.64, 11.54, -4.46], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-1.14, 11.06, -16.56], to: [1.14, 14.54, -16.34], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.74, 12.06, -16.58], to: [2.74, 13.54, -16.32], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "backrest_green", parent: Some(0), pivot: [0.0, 7.6, -17.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.76, 7.5, -18.16], to: [7.76, 16.96, -16.64], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-5.16, 17.04, -18.16], to: [5.16, 18.96, -16.64], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-2.16, 19.04, -18.16], to: [2.16, 20.36, -16.64], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-8.56, 7.48, -18.46], to: [-7.44, 18.36, -16.34], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-8.86, 18.24, -18.76], to: [-7.14, 19.96, -16.04], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-8.66, 8.44, -16.56], to: [-7.94, 11.56, -4.44], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [7.44, 7.48, -18.46], to: [8.56, 18.36, -16.34], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [7.14, 18.24, -18.76], to: [8.86, 19.96, -16.04], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [7.94, 8.44, -16.56], to: [8.66, 11.56, -4.44], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.16, 11.04, -16.6], to: [1.16, 14.56, -16.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.76, 12.04, -16.62], to: [2.76, 13.56, -16.28], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "backrest_navy", parent: Some(0), pivot: [0.0, 7.6, -17.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.78, 7.46, -18.18], to: [7.78, 16.98, -16.62], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-5.18, 17.02, -18.18], to: [5.18, 18.98, -16.62], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.18, 19.02, -18.18], to: [2.18, 20.38, -16.62], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-8.58, 7.44, -18.48], to: [-7.42, 18.38, -16.32], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-8.88, 18.22, -18.78], to: [-7.12, 19.98, -16.02], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-8.68, 8.42, -16.58], to: [-7.92, 11.58, -4.42], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [7.42, 7.44, -18.48], to: [8.58, 18.38, -16.32], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [7.12, 18.22, -18.78], to: [8.88, 19.98, -16.02], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [7.92, 8.42, -16.58], to: [8.68, 11.58, -4.42], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.18, 11.02, -16.64], to: [1.18, 14.58, -16.26], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.78, 12.02, -16.66], to: [2.78, 13.58, -16.24], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "backrest_cream", parent: Some(0), pivot: [0.0, 7.6, -17.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.8, 7.42, -18.2], to: [7.8, 17.0, -16.6], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.2, 17.0, -18.2], to: [5.2, 19.0, -16.6], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-2.2, 19.0, -18.2], to: [2.2, 20.4, -16.6], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-8.6, 7.4, -18.5], to: [-7.4, 18.4, -16.3], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-8.9, 18.2, -18.8], to: [-7.1, 20.0, -16.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-8.7, 8.4, -16.6], to: [-7.9, 11.6, -4.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [7.4, 7.4, -18.5], to: [8.6, 18.4, -16.3], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [7.1, 18.2, -18.8], to: [8.9, 20.0, -16.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [7.9, 8.4, -16.6], to: [8.7, 11.6, -4.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-1.2, 11.0, -16.68], to: [1.2, 14.6, -16.22], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.8, 12.0, -16.7], to: [2.8, 13.6, -16.2], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "post", parent: Some(0), pivot: [-8.4, 7.0, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.98, 5.6, 9.42], to: [-7.82, 21.38, 10.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.0, 20.2, 9.4], to: [-7.8, 21.4, 15.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "lantern", parent: Some(15), pivot: [-8.4, 20.2, 14.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.7, 18.6, 14.3], to: [-8.1, 20.4, 14.9], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-10.4, 17.4, 12.6], to: [-6.4, 18.6, 16.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-10.0, 13.0, 13.0], to: [-6.8, 17.6, 16.2], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-10.4, 12.2, 12.6], to: [-6.4, 13.2, 16.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "cargo", parent: Some(0), pivot: [0.0, 8.8, -12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.6, 8.8, -15.6], to: [1.4, 16.2, -8.0], grow: 0.0, faces: [10, 10, 11, 11, 11, 11] },
            Cube { from: [1.8, 8.8, -15.2], to: [7.0, 13.6, -9.0], grow: 0.0, faces: [12, 12, 13, 13, 13, 13] },
            Cube { from: [-5.0, 16.2, -14.6], to: [1.0, 20.6, -9.4], grow: 0.0, faces: [14, 14, 15, 15, 15, 15] },
            Cube { from: [2.2, 13.6, -14.38], to: [6.2, 17.0, -10.42], grow: 0.0, faces: [10, 10, 11, 11, 11, 11] },
        ] },
        Bone { name: "spray0", parent: None, pivot: [-7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.14, 0.26, 15.06], to: [-5.86, 2.34, 17.14], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray1", parent: None, pivot: [7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.86, 0.26, 15.06], to: [8.14, 2.34, 17.14], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray2", parent: None, pivot: [-7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.16, 0.24, 15.04], to: [-5.84, 2.36, 17.16], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray3", parent: None, pivot: [7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.84, 0.24, 15.04], to: [8.16, 2.36, 17.16], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray4", parent: None, pivot: [-7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.18, 0.22, 15.02], to: [-5.82, 2.38, 17.18], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray5", parent: None, pivot: [7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.82, 0.22, 15.02], to: [8.18, 2.38, 17.18], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray6", parent: None, pivot: [-7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.2, 0.2, 15.0], to: [-5.8, 2.4, 17.2], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "spray7", parent: None, pivot: [7.0, 1.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.8, 0.2, 15.0], to: [8.2, 2.4, 17.2], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "driver_rein_left_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.18, -0.18, 0.14], to: [0.18, 0.18, 0.86], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_left_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.2, -0.2, 0.12], to: [0.2, 0.2, 0.88], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_left_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.22, -0.22, 0.1], to: [0.22, 0.22, 0.9], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_left_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.24, -0.24, 0.08], to: [0.24, 0.24, 0.92], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_right_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.26, -0.26, 0.06], to: [0.26, 0.26, 0.94], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_right_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.28, -0.28, 0.04], to: [0.28, 0.28, 0.96], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_right_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.3, -0.3, 0.02], to: [0.3, 0.3, 0.98], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
        Bone { name: "driver_rein_right_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.32, -0.32, 0.0], to: [0.32, 0.32, 1.0], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
        ] },
    ],
};
