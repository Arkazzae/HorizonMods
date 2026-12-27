use super::*;

pub static WOLFFISH: Model = Model {
    id: "wolffish",
    scale: 0.66,
    lift: 0.04,
    pace: 1.83,
    atlas: [4, 3],
    glow_atlas: None,
    skins: &["default", "walnut", "mint"],
    quads: 48,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 1.0, looped: true },
        Clip { name: "walk", seconds: 1.0, looped: true },
        Clip { name: "notice", seconds: 0.8, looped: true },
        Clip { name: "attack", seconds: 0.6, looped: false },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // zebacz_grzbiet
        Face { paint: 1, cut: Cut::Tiled }, // zebacz_brzuch
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 8.0, 6.0]) }, // ff_art101
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 2.0]) }, // zebacz_pletwa
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) }, // ff_art100
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) }, // ff_art99
        Face { paint: 6, cut: Cut::Tiled }, // rekin_paszcza
        Face { paint: 7, cut: Cut::Tiled }, // zab
        Face { paint: 3, cut: Cut::Window([0.0, 1.0, 5.0, 5.0]) }, // zebacz_pletwa
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 8.0, 6.0]) }, // ff_art102
        Face { paint: 3, cut: Cut::Window([2.0, 0.0, 6.0, 2.0]) }, // zebacz_pletwa
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 8.0, 6.0]) }, // ff_art103
        Face { paint: 3, cut: Cut::Window([4.0, 0.0, 7.0, 2.0]) }, // zebacz_pletwa
        Face { paint: 3, cut: Cut::Window([0.0, 1.0, 4.0, 5.0]) }, // zebacz_pletwa
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 1.0, -3.0], to: [2.0, 7.0, 5.0], grow: 0.0, faces: [0, 1, 2, 2, 0, 0] },
            Cube { from: [0.0, 7.0, -3.0], to: [0.0, 9.0, 5.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 4.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 2.0, 5.0], to: [3.0, 8.0, 11.0], grow: 0.0, faces: [0, 1, 4, 4, 5, 0] },
        ] },
        Bone { name: "jaw", parent: Some(1), pivot: [0.0, 2.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 0.0, 6.0], to: [3.0, 2.0, 12.0], grow: 0.0, faces: [6, 1, 0, 0, 0, 0] },
            Cube { from: [-2.0, 2.0, 11.0], to: [-1.0, 4.0, 12.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.0, 2.0, 11.0], to: [2.0, 4.0, 12.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "fin_left", parent: Some(0), pivot: [2.0, 3.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -24.0], cubes: &[
            Cube { from: [2.0, 3.0, -2.0], to: [7.0, 3.0, 3.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "fin_right", parent: Some(0), pivot: [-2.0, 3.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 24.0], cubes: &[
            Cube { from: [-7.0, 3.0, -2.0], to: [-2.0, 3.0, 3.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 4.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.97, 1.03, -8.97], to: [1.97, 5.97, -3.03], grow: 0.0, faces: [0, 1, 9, 9, 0, 0] },
            Cube { from: [0.0, 6.03, -8.97], to: [0.0, 7.97, -3.03], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "tail1", parent: Some(5), pivot: [0.0, 4.0, -9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 2.0, -16.0], to: [1.0, 5.0, -9.0], grow: 0.0, faces: [0, 1, 11, 11, 0, 0] },
            Cube { from: [0.0, 5.0, -16.0], to: [0.0, 7.0, -9.0], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [0.0, 1.0, -20.0], to: [0.0, 6.0, -16.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
    ],
};
