use super::*;

pub static JELLYFISH: Model = Model {
    id: "jellyfish",
    scale: 0.66,
    lift: 0.36,
    pace: 1.76,
    atlas: [3, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "rose", "lilac"],
    quads: 167,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 3.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 12.0]) }, // ff_art76
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art77
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 16.0, 8.0]) }, // ff_art74
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 12.0, 3.0]) }, // ff_art75
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art79
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 8.0, 6.0]) }, // ff_art78
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 2.0, 6.0]) }, // ff_art80
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 2.0, 6.0]) }, // ff_art81
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 2.0, 6.0]) }, // ff_art82
    ],
    bones: &[
        Bone { name: "umbrella", parent: None, pivot: [0.0, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 7.0, -8.0], to: [8.0, 14.0, 8.0], grow: 0.0, faces: [0, 1, 2, 2, 2, 2] },
            Cube { from: [-6.0, 14.0, -6.0], to: [6.0, 17.0, 6.0], grow: 0.0, faces: [0, 65535, 3, 3, 3, 3] },
            Cube { from: [-4.0, 8.0, -4.0], to: [4.0, 13.0, 4.0], grow: 0.0, faces: [4, 4, 5, 5, 5, 5] },
            Cube { from: [-2.5, 5.0, -2.5], to: [2.5, 8.0, 2.5], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "tentacle00", parent: Some(0), pivot: [5.7, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.02, 1.4, -0.68], to: [6.38, 7.1, 0.68], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle01", parent: Some(1), pivot: [5.7, 1.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.12, -4.2, -0.58], to: [6.28, 1.5, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle02", parent: Some(2), pivot: [5.7, -4.2, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.22, -9.8, -0.48], to: [6.18, -4.1, 0.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle10", parent: Some(0), pivot: [2.475, 7.0, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.635, 3.2, 1.635], to: [3.315, 7.1, 3.315], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle11", parent: Some(4), pivot: [2.475, 3.2, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.735, -0.6, 1.735], to: [3.215, 3.3, 3.215], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle12", parent: Some(5), pivot: [2.475, -0.6, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.835, -4.4, 1.835], to: [3.115, -0.5, 3.115], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle20", parent: Some(0), pivot: [0.0, 7.0, 5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.68, 1.4, 5.02], to: [0.68, 7.1, 6.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle21", parent: Some(7), pivot: [0.0, 1.4, 5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.58, -4.2, 5.12], to: [0.58, 1.5, 6.28], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle22", parent: Some(8), pivot: [0.0, -4.2, 5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.48, -9.8, 5.22], to: [0.48, -4.1, 6.18], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle30", parent: Some(0), pivot: [-2.475, 7.0, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.315, 3.2, 1.635], to: [-1.635, 7.1, 3.315], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle31", parent: Some(10), pivot: [-2.475, 3.2, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.215, -0.6, 1.735], to: [-1.735, 3.3, 3.215], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle32", parent: Some(11), pivot: [-2.475, -0.6, 2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.115, -4.4, 1.835], to: [-1.835, -0.5, 3.115], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle40", parent: Some(0), pivot: [-5.7, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.38, 1.4, -0.68], to: [-5.02, 7.1, 0.68], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle41", parent: Some(13), pivot: [-5.7, 1.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.28, -4.2, -0.58], to: [-5.12, 1.5, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle42", parent: Some(14), pivot: [-5.7, -4.2, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.18, -9.8, -0.48], to: [-5.22, -4.1, 0.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle50", parent: Some(0), pivot: [-2.475, 7.0, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.315, 3.2, -3.315], to: [-1.635, 7.1, -1.635], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle51", parent: Some(16), pivot: [-2.475, 3.2, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.215, -0.6, -3.215], to: [-1.735, 3.3, -1.735], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle52", parent: Some(17), pivot: [-2.475, -0.6, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.115, -4.4, -3.115], to: [-1.835, -0.5, -1.835], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle60", parent: Some(0), pivot: [0.0, 7.0, -5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.68, 1.4, -6.38], to: [0.68, 7.1, -5.02], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle61", parent: Some(19), pivot: [0.0, 1.4, -5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.58, -4.2, -6.28], to: [0.58, 1.5, -5.12], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle62", parent: Some(20), pivot: [0.0, -4.2, -5.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.48, -9.8, -6.18], to: [0.48, -4.1, -5.22], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tentacle70", parent: Some(0), pivot: [2.475, 7.0, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.635, 3.2, -3.315], to: [3.315, 7.1, -1.635], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tentacle71", parent: Some(22), pivot: [2.475, 3.2, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.735, -0.6, -3.215], to: [3.215, 3.3, -1.735], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "tentacle72", parent: Some(23), pivot: [2.475, -0.6, -2.475], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.835, -4.4, -3.115], to: [3.115, -0.5, -1.835], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
    ],
};
