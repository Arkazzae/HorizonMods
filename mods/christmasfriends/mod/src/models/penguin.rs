use super::*;

pub static PENGUIN: Model = Model {
    id: "penguin",
    scale: 0.88,
    lift: 0.0,
    pace: 1.22,
    atlas: [4, 3],
    glow_atlas: None,
    skins: &["default", "blue", "silver"],
    quads: 84,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 5.0, looped: true },
        Clip { name: "walk", seconds: 0.7, looped: true },
        Clip { name: "run", seconds: 1.6, looped: true },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_night
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 8.0, 11.0]) }, // ff_art42
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 8.0, 11.0]) }, // ff_art41
        Face { paint: 3, cut: Cut::Tiled }, // ff_down
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 7.0]) }, // ff_art43
        Face { paint: 5, cut: Cut::Tiled }, // ff_night
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 7.0, 7.0]) }, // ff_art37
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 8.0, 7.0]) }, // ff_art38
        Face { paint: 8, cut: Cut::Tiled }, // ff_gold
        Face { paint: 9, cut: Cut::Tiled }, // ff_ink
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art39
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art40
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 1.0, -4.0], to: [4.0, 12.0, 4.0], grow: 0.0, faces: [0, 0, 1, 1, 2, 0] },
            // Keep the head pivot inside the neck through the upward beak tilt.
            Cube { from: [-3.55, 11.0, -3.1], to: [3.55, 14.2, 3.78], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.0, 2.0, 4.0], to: [2.98, 9.0, 4.55], grow: 0.0, faces: [3, 3, 3, 3, 4, 3] },
            Cube { from: [-2.0, 1.0, -6.0], to: [2.0, 3.0, -4.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 13.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.98, 11.65, -3.0], to: [3.98, 19.0, 4.03], grow: 0.0, faces: [5, 5, 6, 6, 7, 5] },
            Cube { from: [-1.5, 13.0, 4.0], to: [1.5, 15.0, 7.0], grow: 0.0, faces: [8, 9, 10, 10, 11, 10] },
        ] },
        Bone { name: "wing_left", parent: Some(0), pivot: [4.2, 12.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 6.0], cubes: &[
            Cube { from: [4.0, 6.0, -2.5], to: [5.5, 12.0, 2.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.0, 4.0, -2.5], to: [5.5, 6.0, 1.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.0, 3.0, -2.0], to: [5.5, 4.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "wing_right", parent: Some(0), pivot: [-4.2, 12.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -6.0], cubes: &[
            Cube { from: [-5.5, 6.0, -2.5], to: [-4.0, 12.0, 2.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.5, 4.0, -2.5], to: [-4.0, 6.0, 1.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.5, 3.0, -2.0], to: [-4.0, 4.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "foot_left", parent: None, pivot: [2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.6, 0.0, -1.0], to: [3.6, 1.0, 5.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_right", parent: None, pivot: [-2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.6, 0.0, -1.0], to: [-0.6, 1.0, 5.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
    ],
};
