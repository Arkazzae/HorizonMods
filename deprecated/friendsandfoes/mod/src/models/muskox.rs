use super::*;

pub static MUSKOX: Model = Model {
    id: "muskox",
    scale: 1.06,
    lift: 0.0,
    pace: 1.43,
    atlas: [4, 4],
    glow_atlas: None,
    skins: &["default", "silver", "ink"],
    quads: 258,
    options: &[
        Choice { name: "pack", on: false, bones: &[12] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 1.4, looped: true },
        Clip { name: "run", seconds: 0.7, looped: true },
        Clip { name: "graze", seconds: 4.0, looped: true },
        Clip { name: "threaten", seconds: 3.4, looped: true },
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
        Paint { tile: None, game: Some(("block/brown_terracotta", 0xffffff)), glow: Glow::Never },
        Paint { tile: None, game: Some(("block/dark_oak_planks", 0xffffff)), glow: Glow::Never },
        Paint { tile: None, game: Some(("block/cut_copper", 0xffffff)), glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // pizmo_siersc
        Face { paint: 1, cut: Cut::Tiled }, // ff_nut
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) }, // ff_art110
        Face { paint: 3, cut: Cut::Tiled }, // pizmo_welna
        Face { paint: 4, cut: Cut::Tiled }, // pizmo_siodlo
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 11.0, 5.0]) }, // pizmo_fredzle
        Face { paint: 5, cut: Cut::Window([5.0, 0.0, 11.0, 5.0]) }, // pizmo_fredzle
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 14.0, 5.0]) }, // pizmo_fredzle
        Face { paint: 5, cut: Cut::Window([2.0, 0.0, 14.0, 5.0]) }, // pizmo_fredzle
        Face { paint: 6, cut: Cut::Tiled }, // kopyto
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 8.0, 9.0]) }, // pizmo_bok
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 8.0, 9.0]) }, // ff_art111
        Face { paint: 9, cut: Cut::Tiled }, // pizmo_pysk
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 6.0, 5.0]) }, // pizmo_nos
        Face { paint: 11, cut: Cut::Tiled }, // pizmo_rog
        Face { paint: 12, cut: Cut::Tiled }, // ff_milk
        Face { paint: 13, cut: Cut::Tiled }, // ff_tip
        Face { paint: 14, cut: Cut::Tiled },
        Face { paint: 15, cut: Cut::Tiled },
        Face { paint: 16, cut: Cut::Tiled },
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 14.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 8.0, -11.0], to: [5.0, 21.0, 9.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.0, 21.0, -1.0], to: [4.0, 24.0, 8.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "wool", parent: Some(0), pivot: [0.0, 21.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 6.02, -12.0], to: [7.0, 22.0, 9.98], grow: 0.0, faces: [1, 1, 2, 2, 2, 2] },
            Cube { from: [-5.0, 22.0, -2.0], to: [5.0, 25.0, 9.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.0, 22.0, -10.0], to: [4.0, 23.0, -2.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-7.0, 1.0, -12.0], to: [-7.0, 6.0, -1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.0, 1.0, -1.0], to: [-7.0, 6.0, 10.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [7.0, 1.0, -12.0], to: [7.0, 6.0, -1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [7.0, 1.0, -1.0], to: [7.0, 6.0, 10.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-7.0, 1.0, 10.0], to: [7.0, 6.0, 10.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-7.0, 1.0, -12.0], to: [7.0, 6.0, -12.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "leg_front_left", parent: None, pivot: [4.0, 9.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 6.0, 3.0], to: [6.0, 10.0, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [2.0, 2.0, 3.0], to: [6.0, 6.0, 7.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.0, 0.0, 3.0], to: [6.0, 2.0, 7.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "leg_front_right", parent: None, pivot: [-4.0, 9.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 6.0, 3.0], to: [-2.0, 10.0, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-6.0, 2.0, 3.0], to: [-2.0, 6.0, 7.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-6.0, 0.0, 3.0], to: [-2.0, 2.0, 7.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "leg_back_left", parent: None, pivot: [4.0, 9.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 6.0, -10.0], to: [6.0, 10.0, -6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [2.0, 2.0, -10.0], to: [6.0, 6.0, -6.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.0, 0.0, -10.0], to: [6.0, 2.0, -6.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "leg_back_right", parent: None, pivot: [-4.0, 9.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 6.0, -10.0], to: [-2.0, 10.0, -6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-6.0, 2.0, -10.0], to: [-2.0, 6.0, -6.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-6.0, 0.0, -10.0], to: [-2.0, 2.0, -6.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 18.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 11.0, 8.0], to: [4.0, 20.0, 16.0], grow: 0.0, faces: [0, 0, 10, 10, 11, 0] },
            Cube { from: [-3.0, 11.0, 16.0], to: [3.0, 16.0, 20.0], grow: 0.0, faces: [12, 12, 12, 12, 13, 12] },
            Cube { from: [-4.0, 20.0, 9.0], to: [4.0, 21.98, 15.0], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
        ] },
        Bone { name: "jaw", parent: Some(6), pivot: [0.0, 11.0, 13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 9.0, 12.0], to: [2.0, 11.0, 19.0], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "ear_left", parent: Some(6), pivot: [4.0, 16.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.0, 15.0, 8.0], to: [8.0, 17.0, 10.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "ear_right", parent: Some(6), pivot: [-4.0, 16.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 15.0, 8.0], to: [-4.0, 17.0, 10.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "horn_left", parent: Some(6), pivot: [4.0, 21.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 18.0, 11.0], to: [6.0, 22.0, 14.98], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [5.0, 14.0, 12.0], to: [7.0, 19.0, 15.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [5.0, 14.0, 15.0], to: [7.0, 16.0, 18.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [5.0, 16.0, 17.0], to: [7.0, 18.0, 19.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "horn_right", parent: Some(6), pivot: [-4.0, 21.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 18.0, 11.0], to: [-3.0, 22.0, 14.98], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-7.0, 14.0, 12.0], to: [-5.0, 19.0, 15.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-7.0, 14.0, 15.0], to: [-5.0, 16.0, 18.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-7.0, 16.0, 17.0], to: [-5.0, 18.0, 19.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "pack", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.6, 21.9, -9.0], to: [7.6, 23.4, -7.2], grow: 0.0, faces: [18; 6] },
            Cube { from: [-7.6, 21.9, -4.3], to: [7.6, 23.4, -2.5], grow: 0.0, faces: [18; 6] },
            Cube { from: [6.98, 12.0, -10.8], to: [11.3, 20.7, -1.8], grow: 0.0, faces: [17; 6] },
            Cube { from: [-11.3, 12.0, -10.8], to: [-6.98, 20.7, -1.8], grow: 0.0, faces: [17; 6] },
            Cube { from: [6.9, 19.1, -11.1], to: [11.7, 22.1, -1.5], grow: 0.0, faces: [18; 6] },
            Cube { from: [-11.7, 19.1, -11.1], to: [-6.9, 22.1, -1.5], grow: 0.0, faces: [18; 6] },
            Cube { from: [11.3, 16.5, -7.4], to: [11.65, 19.1, -5.2], grow: 0.0, faces: [18; 6] },
            Cube { from: [-11.65, 16.5, -7.4], to: [-11.3, 19.1, -5.2], grow: 0.0, faces: [18; 6] },
            Cube { from: [11.65, 17.1, -7.3], to: [11.97, 19.6, -5.3], grow: 0.0, faces: [19; 6] },
            Cube { from: [-11.97, 17.1, -7.3], to: [-11.65, 19.6, -5.3], grow: 0.0, faces: [19; 6] },
        ] },
    ],
};
