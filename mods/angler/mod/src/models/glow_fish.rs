use super::*;

pub static GLOW_FISH: Model = Model {
    id: "glow_fish",
    scale: 0.69,
    lift: -0.1,
    pace: 2.04,
    atlas: [3, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "honey", "rose"],
    quads: 33,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 0.6, looped: true },
        Clip { name: "walk", seconds: 0.6, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Full(0) },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_reef
        Face { paint: 1, cut: Cut::Tiled }, // ff_teal
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 8.0, 5.0]) }, // ff_art62
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 5.0, 2.0]) }, // ff_art64
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art65
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art66
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 2.0]) }, // ff_art67
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 4.0, 7.0]) }, // ff_art63
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 6.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 3.5, -3.0], to: [1.5, 8.5, 5.0], grow: 0.0, faces: [0, 1, 2, 2, 1, 1] },
            Cube { from: [-1.0, 4.0, 5.0], to: [1.0, 6.0, 6.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.0, 8.5, -3.0], to: [0.0, 10.5, 2.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.0, 2.0, -3.0], to: [0.0, 3.5, 0.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-2.0, 4.0, -1.0], to: [-1.48, 6.0, 2.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [1.48, 4.0, -1.0], to: [2.0, 6.0, 2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 6.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 5.0, -5.0], to: [1.0, 7.0, -3.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.0, 2.5, -9.0], to: [0.0, 9.5, -5.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
    ],
};
