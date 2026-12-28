use super::*;

pub static CAPYBARA: Model = Model {
    id: "capybara",
    scale: 0.72,
    lift: 0.0,
    pace: 1.22,
    atlas: [5, 4],
    glow_atlas: None,
    skins: &["default", "smoke", "sand"],
    quads: 114,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "graze", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 1.0, looped: true },
        Clip { name: "rest", seconds: 8.0, looped: true },
        Clip { name: "bathe", seconds: 8.0, looped: true },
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
        Paint { tile: Some(14), game: None, glow: Glow::Never },
        Paint { tile: Some(15), game: None, glow: Glow::Never },
        Paint { tile: Some(16), game: None, glow: Glow::Never },
        Paint { tile: Some(17), game: None, glow: Glow::Never },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 16.0]) }, // ff_art19
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 4.0, 3.0]) }, // ff_art17
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 16.0, 11.0]) }, // ff_art18
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) }, // ff_art20
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 3.0, 5.0]) }, // ff_art31
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 2.0, 2.0]) }, // ff_art32
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 1.0]) }, // ff_art33
        Face { paint: 7, cut: Cut::Tiled }, // ff_capy_caramel
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 10.0, 8.0]) }, // ff_art21
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // ff_art22
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 9.0, 8.0]) }, // ff_art25
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 7.0, 5.0]) }, // ff_art26
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 5.0, 6.0]) }, // ff_art23
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 7.0, 6.0]) }, // ff_art24
        Face { paint: 14, cut: Cut::Window([0.0, 0.0, 7.0, 1.0]) }, // ff_art27
        Face { paint: 15, cut: Cut::Tiled }, // ff_ink
        Face { paint: 16, cut: Cut::Window([0.0, 0.0, 3.0, 1.0]) }, // ff_art30
        Face { paint: 17, cut: Cut::Window([0.0, 0.0, 2.0, 3.0]) }, // ff_art29
        Face { paint: 18, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // ff_art28
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 6.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 3.0, -11.0], to: [6.0, 14.0, 6.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
        ] },
        Bone { name: "leg_left", parent: Some(0), pivot: [3.5, 5.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.03, 1.03, 2.03], to: [4.97, 5.97, 4.97], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.03, 0.03, 2.03], to: [4.97, 0.97, 5.97], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "leg_right", parent: Some(0), pivot: [-3.5, 5.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.97, 1.03, 2.03], to: [-2.03, 5.97, 4.97], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.97, 0.03, 2.03], to: [-2.03, 0.97, 5.97], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "thigh_left", parent: Some(0), pivot: [3.5, 5.0, -7.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.03, 1.03, -8.97], to: [4.97, 5.97, -6.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.03, 0.03, -8.97], to: [4.97, 0.97, -4.03], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "thigh_right", parent: Some(0), pivot: [-3.5, 5.0, -7.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.97, 1.03, -8.97], to: [-2.03, 5.97, -6.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.97, 0.03, -8.97], to: [-2.03, 0.97, -4.03], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "neck", parent: Some(0), pivot: [0.0, 11.0, 4.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 6.0, 4.0], to: [4.5, 13.0, 7.5], grow: 0.0, faces: [7, 1, 7, 7, 8, 7] },
        ] },
        Bone { name: "head", parent: Some(5), pivot: [0.0, 13.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 9.02, 6.0], to: [5.0, 17.0, 14.0], grow: 0.0, faces: [7, 1, 9, 9, 10, 7] },
            Cube { from: [-3.48, 10.0, 13.97], to: [3.48, 16.0, 18.5], grow: 0.0, faces: [11, 1, 12, 12, 13, 12] },
        ] },
        Bone { name: "jaw", parent: Some(6), pivot: [0.0, 10.0, 13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 9.0, 13.0], to: [3.5, 10.05, 18.32], grow: 0.0, faces: [1, 1, 1, 1, 14, 1] },
        ] },
        Bone { name: "eye_left", parent: Some(6), pivot: [3.6, 16.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.88, 14.03, 11.83], to: [5.05, 15.05, 14.05], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "eye_right", parent: Some(6), pivot: [-3.6, 16.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.05, 14.03, 11.83], to: [-3.88, 15.05, 14.05], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "eyelid_left", parent: Some(6), pivot: [3.6, 16.8, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.82, 15.0, 11.78], to: [5.14, 16.05, 14.14], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "eyelid_right", parent: Some(6), pivot: [-3.6, 16.8, 12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.14, 15.0, 11.78], to: [-3.82, 16.05, 14.14], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "ear_left", parent: Some(6), pivot: [3.5, 16.5, 7.75], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -12.0], cubes: &[
            Cube { from: [2.5, 16.0, 7.0], to: [5.5, 18.5, 9.0], grow: 0.0, faces: [17, 17, 17, 17, 18, 17] },
        ] },
        Bone { name: "ear_right", parent: Some(6), pivot: [-3.5, 16.5, 7.75], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 12.0], cubes: &[
            Cube { from: [-5.5, 16.0, 7.0], to: [-2.5, 18.5, 9.0], grow: 0.0, faces: [17, 17, 17, 17, 18, 17] },
        ] },
    ],
};
