use super::*;

pub static SEAL: Model = Model {
    id: "seal",
    scale: 0.83,
    lift: 0.0,
    pace: 0.92,
    atlas: [4, 3],
    glow_atlas: None,
    skins: &["default", "snow", "ink"],
    quads: 144,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 1.0, looped: true },
        Clip { name: "run", seconds: 0.5, looped: true },
        Clip { name: "rest", seconds: 6.0, looped: true },
        Clip { name: "alarm", seconds: 3.4, looped: true },
        Clip { name: "swim", seconds: 1.2, looped: true },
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
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) }, // ff_art45
        Face { paint: 1, cut: Cut::Tiled }, // ff_down
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 11.0, 8.0]) }, // ff_art44
        Face { paint: 3, cut: Cut::Tiled }, // ff_seal0
        Face { paint: 4, cut: Cut::Tiled }, // ff_flipper0
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 9.0, 9.0]) }, // ff_art46
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art47
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 10.0, 8.0]) }, // ff_art48
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 6.0, 3.0]) }, // ff_art49
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 1.0, 1.0]) }, // ff_art50
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 0.0, -5.0], to: [6.0, 8.0, 7.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
            Cube { from: [-5.0, 8.0, -5.0], to: [5.0, 9.98, 6.0], grow: 0.0, faces: [0, 0, 3, 3, 3, 3] },
            Cube { from: [-5.0, 0.0, -11.0], to: [5.0, 7.0, -5.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
            Cube { from: [-4.0, 0.0, 7.0], to: [4.0, 4.0, 9.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "paw_left", parent: Some(0), pivot: [5.0, 1.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.0, 0.02, 0.0], to: [10.0, 1.5, 4.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [8.0, 0.0, -2.0], to: [12.0, 1.0, 2.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "paw_right", parent: Some(0), pivot: [-5.0, 1.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.0, 0.02, 0.0], to: [-5.0, 1.5, 4.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-12.0, 0.0, -2.0], to: [-8.0, 1.0, 2.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 3.0, -11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.97, 0.03, -15.97], to: [2.97, 4.97, -11.03], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
        ] },
        Bone { name: "fin_left", parent: Some(3), pivot: [1.0, 1.0, -16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.03, 1.03, -20.97], to: [3.97, 2.47, -16.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.03, 1.03, -22.97], to: [3.97, 1.97, -21.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "fin_right", parent: Some(3), pivot: [-1.0, 1.0, -16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 1.0, -21.0], to: [0.0, 2.5, -16.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.0, 1.0, -23.0], to: [-1.0, 2.0, -21.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "neck", parent: Some(0), pivot: [0.0, 6.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 1.0, 5.0], to: [4.5, 10.0, 11.0], grow: 0.0, faces: [3, 3, 3, 3, 5, 3] },
        ] },
        Bone { name: "head", parent: Some(6), pivot: [0.0, 9.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 5.0, 7.0], to: [5.0, 13.0, 15.0], grow: 0.0, faces: [3, 1, 6, 6, 7, 3] },
            Cube { from: [-3.0, 5.0, 15.0], to: [3.0, 8.0, 17.0], grow: 0.0, faces: [1, 1, 1, 1, 8, 1] },
        ] },
        Bone { name: "moustache_left", parent: Some(7), pivot: [2.85, 6.88, 16.92], shift: [0.0, 0.0, 0.0], turn: [0.0, 18.0, 6.0], cubes: &[
            Cube { from: [2.85, 6.73, 16.77], to: [5.31, 7.03, 17.07], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [5.31, 6.79, 16.83], to: [6.95, 6.97, 17.01], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "moustache_right", parent: Some(7), pivot: [-2.85, 6.88, 16.92], shift: [0.0, 0.0, 0.0], turn: [0.0, -18.0, -6.0], cubes: &[
            Cube { from: [-5.31, 6.73, 16.77], to: [-2.85, 7.03, 17.07], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-6.95, 6.79, 16.83], to: [-5.31, 6.97, 17.01], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "moustache_lower_left", parent: Some(7), pivot: [2.85, 6.18, 16.92], shift: [0.0, 0.0, 0.0], turn: [0.0, 9.0, -14.0], cubes: &[
            Cube { from: [2.85, 6.03, 16.77], to: [4.98, 6.33, 17.07], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [4.98, 6.09, 16.83], to: [6.4, 6.27, 17.01], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "moustache_lower_right", parent: Some(7), pivot: [-2.85, 6.18, 16.92], shift: [0.0, 0.0, 0.0], turn: [0.0, -9.0, 14.0], cubes: &[
            Cube { from: [-4.98, 6.03, 16.77], to: [-2.85, 6.33, 17.07], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-6.4, 6.09, 16.83], to: [-4.98, 6.27, 17.01], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
    ],
};
