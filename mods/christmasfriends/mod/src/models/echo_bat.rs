use super::*;

pub static ECHO_BAT: Model = Model {
    id: "echo_bat",
    scale: 0.53,
    lift: 0.07,
    pace: 2.75,
    atlas: [4, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "walnut", "ink"],
    quads: 261,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 0.5, looped: true },
        Clip { name: "rest", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 0.5, looped: true },
        Clip { name: "call", seconds: 0.8, looped: false },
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
        Paint { tile: None, game: None, glow: Glow::Full(0) },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // futro_nietoperza
        Face { paint: 1, cut: Cut::Tiled }, // skora_nietoperza
        Face { paint: 2, cut: Cut::Tiled }, // ff_plum
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 7.0, 6.0]) }, // ff_art131
        Face { paint: 4, cut: Cut::Tiled }, // ff_berry
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art132
        Face { paint: 6, cut: Cut::Tiled }, // ff_milk
        Face { paint: 7, cut: Cut::Tiled }, // zab
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 4.0, 7.0]) }, // ff_art133
        Face { paint: 9, cut: Cut::Whole }, // blona
        Face { paint: 10, cut: Cut::Whole }, // blona_dloni
        Face { paint: 11, cut: Cut::Whole }, // blona_konca
        Face { paint: 9, cut: Cut::Window([16.0, 0.0, -16.0, 16.0]) }, // blona
        Face { paint: 10, cut: Cut::Window([16.0, 0.0, -16.0, 16.0]) }, // blona_dloni
        Face { paint: 11, cut: Cut::Window([16.0, 0.0, -16.0, 16.0]) }, // blona_konca
        Face { paint: 12, cut: Cut::Whole }, // echo
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 9.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 5.0, -2.6], to: [3.0, 12.38, 2.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.6, 9.0, -3.0], to: [3.6, 13.0, 2.98], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-1.6, 5.6, 2.4], to: [1.6, 9.4, 3.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 12.4, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 12.0, -2.0], to: [3.5, 18.0, 4.0], grow: 0.0, faces: [2, 2, 2, 2, 3, 2] },
            Cube { from: [-1.5, 13.0, 4.0], to: [1.5, 15.0, 5.0], grow: 0.0, faces: [4, 4, 4, 4, 5, 4] },
            Cube { from: [-1.98, 12.0, 4.0], to: [-1.0, 13.0, 5.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.0, 12.0, 4.0], to: [1.98, 13.0, 5.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "jaw", parent: Some(1), pivot: [0.0, 12.2, 0.6], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.3, 10.8, 0.6], to: [2.3, 12.0, 4.58], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.0, 11.9, 4.0], to: [-1.4, 12.62, 4.6], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.85, 12.62, 4.15], to: [-1.55, 13.1, 4.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.867, 11.9, 4.0], to: [-0.267, 12.62, 4.6], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.717, 12.62, 4.15], to: [-0.417, 13.1, 4.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [0.267, 11.9, 4.0], to: [0.867, 12.62, 4.6], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [0.417, 12.62, 4.15], to: [0.717, 13.1, 4.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.4, 11.9, 4.0], to: [2.0, 12.62, 4.6], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.55, 12.62, 4.15], to: [1.85, 13.1, 4.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "ear_left", parent: Some(1), pivot: [1.8, 16.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, 12.0, -16.0], cubes: &[
            Cube { from: [1.0, 17.0, 0.0], to: [5.0, 24.0, 1.0], grow: 0.0, faces: [2, 2, 2, 2, 8, 2] },
            Cube { from: [2.0, 24.0, 0.0], to: [4.0, 25.0, 1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "ear_right", parent: Some(1), pivot: [-1.8, 16.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, -12.0, 16.0], cubes: &[
            Cube { from: [-5.0, 17.0, 0.0], to: [-1.0, 24.0, 1.0], grow: 0.0, faces: [2, 2, 2, 2, 8, 2] },
            Cube { from: [-4.0, 24.0, 0.0], to: [-2.0, 25.0, 1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "inner_ear_left", parent: Some(1), pivot: [2.8, 14.6, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 40.0, -40.0], cubes: &[
            Cube { from: [2.6, 14.0, 2.6], to: [6.0, 15.6, 3.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "inner_ear_right", parent: Some(1), pivot: [-2.8, 14.6, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -40.0, 40.0], cubes: &[
            Cube { from: [-6.0, 14.0, 2.6], to: [-2.6, 15.6, 3.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "wing_left", parent: Some(0), pivot: [3.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.6, 11.0, -0.65], to: [7.0, 12.4, 0.65], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.8, 11.2, -0.45], to: [12.0, 12.1, 0.45], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [3.0, 1.8, 0.0], to: [12.0, 11.6, 0.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "hand_left", parent: Some(7), pivot: [12.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [11.3, 10.8, -0.7], to: [12.8, 12.4, 0.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [12.0, 11.2, -0.4], to: [22.0, 12.0, 0.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [11.7, 12.0, -0.32], to: [12.5, 13.4, 0.32], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [11.2, 13.0, -0.25], to: [12.0, 13.6, 0.25], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [12.0, 1.0, 0.04], to: [22.0, 11.6, 0.04], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "end_left", parent: Some(8), pivot: [22.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [21.7, 11.3, -0.3], to: [27.0, 11.9, 0.3], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [22.0, 1.0, 0.08], to: [30.0, 11.6, 0.08], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
        ] },
        Bone { name: "wing_right", parent: Some(0), pivot: [-3.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 11.0, -0.65], to: [-2.6, 12.4, 0.65], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.0, 11.2, -0.45], to: [-6.8, 12.1, 0.45], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-12.0, 1.8, 0.0], to: [-3.0, 11.6, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "hand_right", parent: Some(10), pivot: [-12.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-12.8, 10.8, -0.7], to: [-11.3, 12.4, 0.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-22.0, 11.2, -0.4], to: [-12.0, 12.0, 0.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-12.5, 12.0, -0.32], to: [-11.7, 13.4, 0.32], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-12.0, 13.0, -0.25], to: [-11.2, 13.6, 0.25], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-22.0, 1.0, 0.04], to: [-12.0, 11.6, 0.04], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "end_right", parent: Some(11), pivot: [-22.0, 11.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-27.0, 11.3, -0.3], to: [-21.7, 11.9, 0.3], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-30.0, 1.0, 0.08], to: [-22.0, 11.6, 0.08], grow: 0.0, faces: [14, 14, 14, 14, 14, 14] },
        ] },
        Bone { name: "foot_left", parent: Some(0), pivot: [1.6, 5.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 2.0, -0.4], to: [2.2, 5.6, 0.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.8, 0.8, -0.3], to: [1.3, 2.2, 1.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.8, 0.8, -0.3], to: [2.3, 2.2, 1.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_right", parent: Some(0), pivot: [-1.6, 5.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.2, 2.0, -0.4], to: [-1.0, 5.6, 0.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.3, 0.8, -0.3], to: [-0.8, 2.2, 1.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.3, 0.8, -0.3], to: [-1.8, 2.2, 1.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "wave0", parent: Some(1), pivot: [0.0, 13.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 9.0, 6.0], to: [4.0, 17.0, 6.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "wave1", parent: Some(1), pivot: [0.0, 13.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 9.0, 6.0], to: [4.0, 17.0, 6.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "wave2", parent: Some(1), pivot: [0.0, 13.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 9.0, 6.0], to: [4.0, 17.0, 6.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
    ],
};
