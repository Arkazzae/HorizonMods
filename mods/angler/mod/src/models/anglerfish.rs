use super::*;

pub static ANGLERFISH: Model = Model {
    id: "anglerfish",
    scale: 0.63,
    lift: 0.08,
    pace: 2.0,
    atlas: [3, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "cherry", "blue"],
    quads: 112,
    options: &[Choice { name: "lure", on: true, bones: &[4] }],
    clips: &[
        Clip { name: "idle", seconds: 3.0, looped: true },
        Clip { name: "hide", seconds: 4.0, looped: true },
        Clip { name: "notice", seconds: 1.5, looped: true },
        Clip { name: "reveal", seconds: 0.6, looped: false },
        Clip { name: "run", seconds: 0.6, looped: true },
        Clip { name: "attack", seconds: 0.8, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_plum
        Face { paint: 1, cut: Cut::Tiled }, // zabnica_gardlo
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 5.0, 6.0]) }, // ff_art104
        Face { paint: 3, cut: Cut::Tiled }, // ff_pearl
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 3.0]) }, // zabnica_pletwa
        Face { paint: 5, cut: Cut::Tiled }, // zabnica_wedka
        Face { paint: 6, cut: Cut::Tiled }, // ff_teal
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art105
        Face { paint: 8, cut: Cut::Tiled }, // ff_night
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 4.0, 5.0]) }, // zabnica_pletwa
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 11.0]) }, // zabnica_pletwa
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 8.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 3.0, -6.0], to: [6.0, 14.0, 3.0], grow: 0.0, faces: [0, 0, 0, 0, 1, 0] },
            Cube { from: [-6.0, 8.0, 3.0], to: [6.0, 14.0, 8.0], grow: 0.0, faces: [0, 1, 2, 2, 0, 0] },
            Cube { from: [-6.0, 5.0, 7.0], to: [-5.0, 8.0, 8.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.0, 5.0, 7.0], to: [-2.0, 8.0, 8.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [2.0, 5.0, 7.0], to: [3.0, 8.0, 8.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.0, 5.0, 7.0], to: [6.0, 8.0, 8.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.0, 14.0, -5.0], to: [0.0, 17.0, 1.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "jaw", parent: Some(0), pivot: [0.0, 3.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 0.0, -2.0], to: [6.0, 3.0, 10.0], grow: 0.0, faces: [1, 0, 0, 0, 0, 0] },
            Cube { from: [-5.0, 3.0, 9.0], to: [-4.0, 8.0, 10.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.0, 3.0, 9.0], to: [-1.0, 8.0, 10.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.0, 3.0, 9.0], to: [2.0, 8.0, 10.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.0, 3.0, 9.0], to: [5.0, 8.0, 10.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.0, 3.0, 4.0], to: [-5.0, 6.0, 5.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.0, 3.0, 4.0], to: [6.0, 6.0, 5.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "rod", parent: Some(0), pivot: [0.0, 14.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 14.0, 3.0], to: [1.0, 20.0, 4.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "rod1", parent: Some(2), pivot: [0.0, 20.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 19.0, 4.0], to: [1.0, 20.0, 12.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "lure", parent: Some(3), pivot: [0.0, 19.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 15.0, 11.0], to: [2.0, 18.0, 14.0], grow: 0.0, faces: [6, 6, 6, 6, 7, 6] },
            Cube { from: [0.0, 18.0, 12.0], to: [1.0, 19.0, 13.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "fin_left", parent: Some(0), pivot: [6.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -20.0], cubes: &[
            Cube { from: [6.0, 7.0, -4.0], to: [10.0, 7.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "fin_right", parent: Some(0), pivot: [-6.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 20.0], cubes: &[
            Cube { from: [-10.0, 7.0, -4.0], to: [-6.0, 7.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 8.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 5.0, -10.0], to: [3.0, 12.0, -6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail1", parent: Some(7), pivot: [0.0, 8.0, -10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 3.0, -16.0], to: [0.0, 14.0, -10.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
    ],
};
