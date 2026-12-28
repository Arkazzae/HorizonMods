use super::*;

pub static QUIET_ONE: Model = Model {
    id: "quiet_one",
    scale: 0.71,
    lift: 0.09,
    pace: 1.22,
    atlas: [3, 3],
    glow_atlas: Some([2, 2]),
    skins: &["default", "mint", "silver"],
    quads: 264,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 8.0, looped: true },
        Clip { name: "walk", seconds: 4.0, looped: true },
        Clip { name: "notice", seconds: 6.0, looped: true },
        Clip { name: "attack", seconds: 1.5, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Shine { tile: 0, level: 8 } },
        Paint { tile: Some(2), game: None, glow: Glow::Shine { tile: 1, level: 8 } },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Full(2) },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_mantle_deep
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 8.0, 15.0]) }, // ff_art130
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 16.0, 7.0]) }, // ff_art129
        Face { paint: 3, cut: Cut::Tiled }, // ff_ivory_deep
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 8.0, 11.0]) }, // ff_art128
        Face { paint: 5, cut: Cut::Window([4.0, 0.0, 4.0, 11.0]) }, // ff_art127
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 4.0, 11.0]) }, // ff_art127
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) }, // ff_art126
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 28.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.6, 14.0, -2.6], to: [4.6, 30.0, 2.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "torso", parent: Some(0), pivot: [0.0, 28.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 27.0, -2.4], to: [4.0, 42.0, 2.4], grow: 0.0, faces: [0, 0, 0, 0, 1, 0] },
            Cube { from: [-7.4, 40.0, -3.2], to: [7.4, 46.5, 3.2], grow: 0.0, faces: [0, 0, 0, 0, 2, 0] },
            Cube { from: [-5.0, 45.0, -3.6], to: [5.0, 48.5, 3.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "neck", parent: Some(1), pivot: [0.0, 47.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.3, 46.0, -1.3], to: [1.3, 53.0, 1.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "head", parent: Some(2), pivot: [0.0, 52.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.7, 52.0, -3.4], to: [3.7, 63.0, 2.2], grow: 0.0, faces: [0, 0, 0, 0, 4, 0] },
            Cube { from: [-4.76, 62.4, -4.38], to: [4.76, 65.0, 3.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.78, 50.0, -4.4], to: [-3.8, 62.98, 3.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [3.8, 50.0, -4.4], to: [4.78, 62.98, 3.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.8, 48.0, -4.6], to: [4.8, 63.0, -3.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hood", parent: Some(3), pivot: [0.0, 64.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [-24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.2, 60.0, -9.0], to: [3.2, 64.6, -3.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-1.8, 58.0, -13.0], to: [1.8, 62.5, -8.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "mask_left", parent: Some(3), pivot: [4.0, 57.0, 2.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 52.0, 2.4], to: [4.0, 63.0, 3.2], grow: 0.0, faces: [3, 3, 3, 3, 5, 3] },
        ] },
        Bone { name: "mask_right", parent: Some(3), pivot: [-4.0, 57.0, 2.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 52.0, 2.4], to: [0.0, 63.0, 3.2], grow: 0.0, faces: [3, 3, 3, 3, 6, 3] },
        ] },
        Bone { name: "arm_left", parent: Some(1), pivot: [6.6, 45.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 5.0], cubes: &[
            Cube { from: [5.4, 25.0, -1.7], to: [8.6, 46.0, 1.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_right", parent: Some(1), pivot: [-6.6, 45.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -5.0], cubes: &[
            Cube { from: [-8.6, 25.0, -1.7], to: [-5.4, 46.0, 1.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_left", parent: Some(7), pivot: [7.0, 26.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-10.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.3, 8.0, -0.8], to: [7.7, 26.0, 0.8], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.0, 16.0, -2.0], to: [9.0, 27.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [5.2, 10.0, 1.8], to: [8.8, 18.0, 1.8], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [5.2, 9.0, -1.8], to: [8.8, 18.0, -1.8], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "forearm_right", parent: Some(8), pivot: [-7.0, 26.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-10.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.7, 8.0, -0.8], to: [-6.3, 26.0, 0.8], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-9.0, 16.0, -2.0], to: [-5.0, 27.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.8, 10.0, 1.8], to: [-5.2, 18.0, 1.8], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-8.8, 9.0, -1.8], to: [-5.2, 18.0, -1.8], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "hand_left", parent: Some(9), pivot: [7.0, 8.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.62, 6.0, -1.2], to: [8.38, 9.0, 1.2], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "hand_right", parent: Some(10), pivot: [-7.0, 8.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.38, 6.0, -1.2], to: [-5.62, 9.0, 1.2], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger0_left", parent: Some(11), pivot: [6.0, 7.0, 0.9], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.6, -2.0, 0.5], to: [6.4, 7.0, 1.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger0_right", parent: Some(12), pivot: [-6.0, 7.0, 0.9], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.4, -2.0, 0.5], to: [-5.6, 7.0, 1.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger1_left", parent: Some(11), pivot: [7.0, 7.0, 1.1], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.6, -4.0, 0.7], to: [7.4, 7.0, 1.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger1_right", parent: Some(12), pivot: [-7.0, 7.0, 1.1], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.4, -4.0, 0.7], to: [-6.6, 7.0, 1.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger2_left", parent: Some(11), pivot: [8.0, 7.0, 0.9], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.6, -3.0, 0.5], to: [8.4, 7.0, 1.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger2_right", parent: Some(12), pivot: [-8.0, 7.0, 0.9], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.4, -3.0, 0.5], to: [-7.6, 7.0, 1.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger3_left", parent: Some(11), pivot: [6.2, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.8, 0.0, -1.4], to: [6.6, 7.0, -0.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "finger3_right", parent: Some(12), pivot: [-6.2, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.6, 0.0, -1.4], to: [-5.8, 7.0, -0.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "strip0", parent: Some(0), pivot: [-4.4, 27.0, 3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.7, 13.0, 2.9], to: [-2.1, 28.0, 3.68], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem0", parent: Some(21), pivot: [-4.4, 13.0, 3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, -2.0, 3.2], to: [-1.8, 14.0, 3.2], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-5.8, 1.0, 3.7], to: [-1.5, 13.5, 3.7], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip1", parent: Some(0), pivot: [0.0, 27.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.3, 13.02, 3.22], to: [2.3, 27.98, 3.98], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem1", parent: Some(23), pivot: [0.0, 13.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.6, -2.0, 3.5], to: [2.6, 14.0, 3.5], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.4, 1.0, 4.0], to: [2.9, 13.5, 4.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip2", parent: Some(0), pivot: [4.4, 27.0, 3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.1, 13.0, 2.9], to: [6.7, 28.0, 3.68], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem2", parent: Some(25), pivot: [4.4, 13.0, 3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.8, -2.0, 3.2], to: [7.0, 14.0, 3.2], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.0, 1.0, 3.7], to: [7.3, 13.5, 3.7], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip3", parent: Some(0), pivot: [5.6, 27.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, 0.0], cubes: &[
            Cube { from: [3.3, 13.0, -0.3], to: [7.9, 28.0, 0.48], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem3", parent: Some(27), pivot: [5.6, 13.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, -2.0, 0.0], to: [8.2, 14.0, 0.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [4.2, 1.0, 0.5], to: [8.5, 13.5, 0.5], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip4", parent: Some(0), pivot: [4.4, 27.0, -3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 180.0, 0.0], cubes: &[
            Cube { from: [2.1, 13.0, -3.5], to: [6.7, 28.0, -2.72], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem4", parent: Some(29), pivot: [4.4, 13.0, -3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.8, -2.0, -3.2], to: [7.0, 14.0, -3.2], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.0, 1.0, -2.7], to: [7.3, 13.5, -2.7], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip5", parent: Some(0), pivot: [0.0, 27.0, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 180.0, 0.0], cubes: &[
            Cube { from: [-2.3, 13.02, -3.78], to: [2.3, 27.98, -3.02], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem5", parent: Some(31), pivot: [0.0, 13.0, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.6, -2.0, -3.5], to: [2.6, 14.0, -3.5], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.4, 1.0, -3.0], to: [2.9, 13.5, -3.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip6", parent: Some(0), pivot: [-4.4, 27.0, -3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 180.0, 0.0], cubes: &[
            Cube { from: [-6.7, 13.0, -3.5], to: [-2.1, 28.0, -2.72], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem6", parent: Some(33), pivot: [-4.4, 13.0, -3.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, -2.0, -3.2], to: [-1.8, 14.0, -3.2], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-5.8, 1.0, -2.7], to: [-1.5, 13.5, -2.7], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "strip7", parent: Some(0), pivot: [-5.6, 27.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -90.0, 0.0], cubes: &[
            Cube { from: [-7.9, 13.0, -0.3], to: [-3.3, 28.0, 0.48], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hem7", parent: Some(35), pivot: [-5.6, 13.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.2, -2.0, 0.0], to: [-3.0, 14.0, 0.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-7.0, 1.0, 0.5], to: [-2.7, 13.5, 0.5], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
    ],
};
