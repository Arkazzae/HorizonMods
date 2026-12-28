use super::*;

pub static ICICLE_LURKER: Model = Model {
    id: "icicle_lurker",
    scale: 0.82,
    lift: 0.0,
    pace: 2.0,
    atlas: [4, 3],
    glow_atlas: None,
    skins: &["packed", "blue", "echo"],
    quads: 295,
    options: &[
        Choice { name: "eyes", on: true, bones: &[15] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 1.2, looped: true },
        Clip { name: "hide", seconds: 6.0, looped: true },
        Clip { name: "reveal", seconds: 0.55, looped: false },
        Clip { name: "walk", seconds: 1.2, looped: true },
        Clip { name: "attack", seconds: 1.1, looped: false },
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
        Paint { tile: None, game: Some(("deepwild:entity/icicle_lurker_eyes", 0xffffffff)), glow: Glow::Game },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 6.0]) }, // ff_art118
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art122
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 12.0]) }, // ff_art115
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 16.0, 12.0]) }, // ff_art116
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 16.0, 3.0]) }, // ff_art117
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 4.0, 9.0]) }, // ff_art120
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 6.0]) }, // ff_art121
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 6.0, 5.0]) }, // ff_art123
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 12.0, 3.0]) }, // ff_art124
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 5.0, 8.0]) }, // ff_art119
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 4.0, 8.0]) }, // ff_art125
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 16.0, 7.0]) },
    ],
    bones: &[
        Bone { name: "core", parent: None, pivot: [0.0, 14.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 8.0, -7.0], to: [8.0, 20.0, 7.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 2] },
            Cube { from: [-8.5, 19.0, -7.5], to: [8.5, 21.0, 7.5], grow: 0.0, faces: [0, 1, 4, 4, 4, 4] },
            Cube { from: [-6.0, 7.0, -5.0], to: [6.0, 7.98, 5.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            // Broken rime over the brow, two side plates and short hanging chips.
            Cube { from: [3.0, 18.0, 7.0], to: [8.0, 19.0, 8.0], grow: 0.0, faces: [4; 6] },
            Cube { from: [-8.0, 18.0, 7.0], to: [-3.0, 19.0, 8.0], grow: 0.0, faces: [4; 6] },
            Cube { from: [7.0, 14.0, -4.0], to: [9.0, 19.0, 4.0], grow: 0.0, faces: [5; 6] },
            Cube { from: [-9.0, 14.0, -4.0], to: [-7.0, 19.0, 4.0], grow: 0.0, faces: [5; 6] },
            Cube { from: [7.5, 11.0, 0.0], to: [8.5, 14.0, 2.0], grow: 0.0, faces: [6; 6] },
            Cube { from: [-8.5, 11.0, 0.0], to: [-7.5, 14.0, 2.0], grow: 0.0, faces: [6; 6] },
        ] },
        Bone { name: "back", parent: Some(0), pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 20.0, -3.0], to: [-3.0, 24.0, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-6.0, 24.0, -2.0], to: [-4.0, 26.0, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-2.0, 20.0, -5.0], to: [2.0, 26.4, -1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-1.0, 26.4, -4.0], to: [1.0, 30.0, -2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [3.0, 20.0, -3.0], to: [7.0, 23.4, 1.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [4.0, 23.4, -2.0], to: [6.0, 25.0, 0.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [4.0, 20.0, 3.0], to: [6.0, 24.0, 5.0], grow: 0.0, faces: [5; 6] },
            Cube { from: [-6.0, 20.0, 3.0], to: [-4.0, 24.0, 5.0], grow: 0.0, faces: [5; 6] },
            Cube { from: [4.5, 24.0, 3.5], to: [5.5, 26.0, 4.5], grow: 0.0, faces: [6; 6] },
            Cube { from: [-5.5, 24.0, 3.5], to: [-4.5, 26.0, 4.5], grow: 0.0, faces: [6; 6] },
        ] },
        Bone { name: "beard", parent: Some(0), pivot: [0.0, 9.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 5.0, 4.0], to: [1.5, 8.0, 7.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-6.0, 5.0, 5.0], to: [-3.0, 9.0, 8.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-5.25, 2.0, 6.0], to: [-3.75, 5.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [3.0, 5.0, 5.0], to: [6.0, 9.0, 8.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.75, 2.0, 6.0], to: [5.25, 5.0, 7.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.0, 3.0, 5.0], to: [1.0, 5.0, 7.0], grow: 0.0, faces: [6; 6] },
        ] },
        Bone { name: "hip0_left", parent: Some(0), pivot: [7.0, 14.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 55.0, 0.0], cubes: &[
        ] },
        Bone { name: "hip0_right", parent: Some(0), pivot: [-7.0, 14.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -55.0, 0.0], cubes: &[
        ] },
        Bone { name: "thigh0_left", parent: Some(3), pivot: [7.0, 14.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-33.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.5, 12.5, 3.02], to: [8.5, 15.5, 16.0], grow: 0.0, faces: [7, 1, 8, 8, 8, 8] },
            Cube { from: [5.0, 12.0, 3.0], to: [9.0, 16.0, 6.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "thigh0_right", parent: Some(4), pivot: [-7.0, 14.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-33.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.5, 12.5, 3.02], to: [-5.5, 15.5, 16.0], grow: 0.0, faces: [7, 1, 8, 8, 8, 8] },
            Cube { from: [-9.0, 12.0, 3.0], to: [-5.0, 16.0, 6.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "spike0_left", parent: Some(5), pivot: [7.0, 14.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [30.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.5, 11.5, 13.5], to: [9.5, 16.5, 18.5], grow: 0.0, faces: [9, 9, 7, 7, 7, 7] },
            Cube { from: [5.0, 4.0, 14.0], to: [9.0, 11.5, 18.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.75, -2.0, 14.75], to: [8.25, 4.0, 17.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [6.5, -7.0, 15.5], to: [7.5, -2.0, 16.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "spike0_right", parent: Some(6), pivot: [-7.0, 14.0, 16.0], shift: [0.0, 0.0, 0.0], turn: [30.0, 0.0, 0.0], cubes: &[
            Cube { from: [-9.5, 11.5, 13.5], to: [-4.5, 16.5, 18.5], grow: 0.0, faces: [9, 9, 7, 7, 7, 7] },
            Cube { from: [-9.0, 4.0, 14.0], to: [-5.0, 11.5, 18.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-8.25, -2.0, 14.75], to: [-5.75, 4.0, 17.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.5, -7.0, 15.5], to: [-6.5, -2.0, 16.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "hip1_left", parent: Some(0), pivot: [7.0, 14.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 120.0, 0.0], cubes: &[
        ] },
        Bone { name: "hip1_right", parent: Some(0), pivot: [-7.0, 14.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -120.0, 0.0], cubes: &[
        ] },
        Bone { name: "thigh1_left", parent: Some(9), pivot: [7.0, 14.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [-33.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.5, 12.5, -4.98], to: [8.5, 15.5, 8.0], grow: 0.0, faces: [7, 1, 8, 8, 8, 8] },
            Cube { from: [5.0, 12.0, -5.0], to: [9.0, 16.0, -2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "thigh1_right", parent: Some(10), pivot: [-7.0, 14.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [-33.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.5, 12.5, -4.98], to: [-5.5, 15.5, 8.0], grow: 0.0, faces: [7, 1, 8, 8, 8, 8] },
            Cube { from: [-9.0, 12.0, -5.0], to: [-5.0, 16.0, -2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "spike1_left", parent: Some(11), pivot: [7.0, 14.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [30.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.5, 11.5, 5.5], to: [9.5, 16.5, 10.5], grow: 0.0, faces: [9, 9, 7, 7, 7, 7] },
            Cube { from: [5.0, 4.0, 6.0], to: [9.0, 11.5, 10.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [5.75, -2.0, 6.75], to: [8.25, 4.0, 9.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [6.5, -7.0, 7.5], to: [7.5, -2.0, 8.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "spike1_right", parent: Some(12), pivot: [-7.0, 14.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [30.0, 0.0, 0.0], cubes: &[
            Cube { from: [-9.5, 11.5, 5.5], to: [-4.5, 16.5, 10.5], grow: 0.0, faces: [9, 9, 7, 7, 7, 7] },
            Cube { from: [-9.0, 4.0, 6.0], to: [-5.0, 11.5, 10.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-8.25, -2.0, 6.75], to: [-5.75, 4.0, 9.25], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.5, -7.0, 7.5], to: [-6.5, -2.0, 8.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "eyes", parent: Some(0), pivot: [0.0, 14.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 10.0, 7.05], to: [8.0, 17.0, 7.05], grow: 0.0, faces: [UNSEEN, UNSEEN, UNSEEN, UNSEEN, 11, UNSEEN] },
        ] },
    ],
};
