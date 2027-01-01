use super::*;

pub static PTARMIGAN: Model = Model {
    id: "ptarmigan",
    scale: 0.89,
    lift: 0.0,
    pace: 1.22,
    atlas: [3, 3],
    glow_atlas: None,
    skins: &["default", "autumn", "smoke"],
    quads: 84,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 5.0, looped: true },
        Clip { name: "walk", seconds: 0.6, looped: true },
        Clip { name: "run", seconds: 0.4, looped: true },
        Clip { name: "graze", seconds: 2.4, looped: true },
        Clip { name: "rest", seconds: 6.0, looped: true },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_down
        Face { paint: 1, cut: Cut::Tiled }, // ff_down
        Face { paint: 2, cut: Cut::Tiled }, // ff_night
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art15
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // ff_art16
        Face { paint: 5, cut: Cut::Tiled }, // ff_ink
        Face { paint: 6, cut: Cut::Tiled }, // ff_grey
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 8.0, 5.0]) }, // ff_art14
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 2.0, -4.0], to: [3.0, 8.0, 4.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.0, 8.0, -3.0], to: [2.0, 9.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.0, 3.0, 4.0], to: [2.0, 7.0, 5.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 6.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 4.0, -8.0], to: [2.5, 6.0, -4.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-2.0, 6.0, -7.0], to: [2.0, 7.0, -4.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 7.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 6.0, 1.0], to: [2.5, 11.0, 6.0], grow: 0.0, faces: [0, 0, 3, 3, 4, 0] },
            Cube { from: [-1.0, 8.0, 6.0], to: [1.0, 9.0, 7.5], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-0.5, 7.5, 7.0], to: [0.5, 8.0, 7.5], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "wing_left", parent: Some(0), pivot: [3.0, 6.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 3.0, -5.0], to: [4.0, 8.0, 3.0], grow: 0.0, faces: [0, 6, 7, 7, 0, 6] },
        ] },
        Bone { name: "wing_right", parent: Some(0), pivot: [-3.0, 6.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.0, -5.0], to: [-3.0, 8.0, 3.0], grow: 0.0, faces: [0, 6, 7, 7, 0, 6] },
        ] },
        Bone { name: "leg_left", parent: None, pivot: [2.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.5, 0.0, -1.0], to: [2.5, 3.0, 1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.5, 0.0, 1.0], to: [2.5, 1.0, 2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg_right", parent: None, pivot: [-2.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 0.0, -1.0], to: [-0.5, 3.0, 1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.5, 0.0, 1.0], to: [-0.5, 1.0, 2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
    ],
};
