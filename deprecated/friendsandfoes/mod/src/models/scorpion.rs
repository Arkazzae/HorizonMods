use super::*;

pub static SCORPION: Model = Model {
    id: "scorpion",
    scale: 0.68,
    lift: 0.0,
    pace: 1.43,
    atlas: [4, 3],
    glow_atlas: None,
    skins: &["default", "sand", "walnut"],
    quads: 516,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 5.0, looped: true },
        Clip { name: "walk", seconds: 0.7, looped: true },
        Clip { name: "run", seconds: 0.7, looped: true },
        Clip { name: "hide", seconds: 6.0, looped: true },
        Clip { name: "notice", seconds: 6.0, looped: true },
        Clip { name: "reveal", seconds: 2.8, looped: false },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 8.0, 12.0]) }, // ff_art173
        Face { paint: 1, cut: Cut::Tiled }, // ff_joint
        Face { paint: 2, cut: Cut::Tiled }, // ff_shell
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 5.0]) }, // ff_art174
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 8.0, 4.0]) }, // ff_art175
        Face { paint: 5, cut: Cut::Tiled }, // ff_copper
        Face { paint: 6, cut: Cut::Tiled }, // ff_ink
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art177
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) }, // ff_art176
        Face { paint: 9, cut: Cut::Tiled }, // piach
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.0, -7.0], to: [4.0, 8.0, 4.0], grow: 0.0, faces: [0, 1, 2, 2, 2, 2] },
            Cube { from: [-4.0, 3.02, 4.0], to: [4.0, 7.0, 9.0], grow: 0.0, faces: [3, 3, 2, 2, 4, 2] },
        ] },
        Bone { name: "fang_left", parent: Some(0), pivot: [1.0, 4.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 3.0, 9.0], to: [2.0, 5.0, 11.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.0, 3.0, 11.0], to: [1.0, 4.0, 12.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "fang_right", parent: Some(0), pivot: [-1.0, 4.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, 9.0], to: [0.0, 5.0, 11.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 3.0, 11.0], to: [0.0, 4.0, 12.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "thigh0_left", parent: Some(0), pivot: [4.0, 4.0, 6.5], shift: [0.0, 0.0, 0.0], turn: [0.0, -38.0, 26.0], cubes: &[
            Cube { from: [3.03, 3.05, 6.05], to: [8.95, 4.95, 6.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.03, 3.03, 5.78], to: [8.97, 4.97, 7.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "thigh0_right", parent: Some(0), pivot: [-4.0, 4.0, 6.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 38.0, -26.0], cubes: &[
            Cube { from: [-8.95, 3.05, 6.05], to: [-3.03, 4.95, 6.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.97, 3.03, 5.78], to: [-7.03, 4.97, 7.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "calf0_left", parent: Some(3), pivot: [9.0, 4.0, 6.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [8.0, -1.0, 6.0], to: [9.5, 4.0, 7.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [8.0, -2.0, 6.0], to: [9.0, -1.0, 7.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "calf0_right", parent: Some(4), pivot: [-9.0, 4.0, 6.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [-9.5, -1.0, 6.0], to: [-8.0, 4.0, 7.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.0, -2.0, 6.0], to: [-8.0, -1.0, 7.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "thigh1_left", parent: Some(0), pivot: [4.0, 4.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, -12.0, 26.0], cubes: &[
            Cube { from: [3.03, 3.05, 3.05], to: [8.95, 4.95, 3.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.03, 3.03, 2.78], to: [8.97, 4.97, 4.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "thigh1_right", parent: Some(0), pivot: [-4.0, 4.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 12.0, -26.0], cubes: &[
            Cube { from: [-8.95, 3.05, 3.05], to: [-3.03, 4.95, 3.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.97, 3.03, 2.78], to: [-7.03, 4.97, 4.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "calf1_left", parent: Some(7), pivot: [9.0, 4.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [8.0, -1.0, 3.0], to: [9.5, 4.0, 4.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [8.0, -2.0, 3.0], to: [9.0, -1.0, 4.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "calf1_right", parent: Some(8), pivot: [-9.0, 4.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [-9.5, -1.0, 3.0], to: [-8.0, 4.0, 4.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.0, -2.0, 3.0], to: [-8.0, -1.0, 4.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "thigh2_left", parent: Some(0), pivot: [4.0, 4.0, 0.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 16.0, 26.0], cubes: &[
            Cube { from: [3.03, 3.05, 0.05], to: [8.95, 4.95, 0.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.03, 3.03, -0.22], to: [8.97, 4.97, 1.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "thigh2_right", parent: Some(0), pivot: [-4.0, 4.0, 0.5], shift: [0.0, 0.0, 0.0], turn: [0.0, -16.0, -26.0], cubes: &[
            Cube { from: [-8.95, 3.05, 0.05], to: [-3.03, 4.95, 0.95], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.97, 3.03, -0.22], to: [-7.03, 4.97, 1.22], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "calf2_left", parent: Some(11), pivot: [9.0, 4.0, 0.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [8.0, -1.0, 0.0], to: [9.5, 4.0, 1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [8.0, -2.0, 0.0], to: [9.0, -1.0, 1.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "calf2_right", parent: Some(12), pivot: [-9.0, 4.0, 0.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [-9.5, -1.0, 0.0], to: [-8.0, 4.0, 1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.0, -2.0, 0.0], to: [-8.0, -1.0, 1.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "thigh3_left", parent: Some(0), pivot: [4.0, 4.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 42.0, 26.0], cubes: &[
            Cube { from: [3.03, 3.05, -2.95], to: [8.95, 4.95, -2.05], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.03, 3.03, -3.22], to: [8.97, 4.97, -1.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "thigh3_right", parent: Some(0), pivot: [-4.0, 4.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, -42.0, -26.0], cubes: &[
            Cube { from: [-8.95, 3.05, -2.95], to: [-3.03, 4.95, -2.05], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.97, 3.03, -3.22], to: [-7.03, 4.97, -1.78], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "calf3_left", parent: Some(15), pivot: [9.0, 4.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [8.0, -1.0, -3.0], to: [9.5, 4.0, -2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [8.0, -2.0, -3.0], to: [9.0, -1.0, -2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "calf3_right", parent: Some(16), pivot: [-9.0, 4.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [-9.5, -1.0, -3.0], to: [-8.0, 4.0, -2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.0, -2.0, -3.0], to: [-8.0, -1.0, -2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tail0", parent: Some(0), pivot: [0.0, 5.0, -7.0], shift: [0.0, 0.0, 0.0], turn: [34.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.48, 3.0, -10.0], to: [2.48, 7.0, -7.0], grow: 0.0, faces: [2, 2, 2, 2, 1, 2] },
            Cube { from: [-1.5, 3.5, -11.5], to: [1.5, 6.5, -10.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 7.0, -9.0], to: [1.0, 7.3, -7.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail1", parent: Some(19), pivot: [0.0, 5.0, -11.0], shift: [0.0, 0.0, 0.0], turn: [34.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 3.0, -14.0], to: [2.5, 7.0, -11.0], grow: 0.0, faces: [2, 2, 2, 2, 1, 2] },
            Cube { from: [-1.5, 3.5, -15.5], to: [1.5, 6.5, -14.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 7.0, -13.0], to: [1.0, 7.3, -11.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail2", parent: Some(20), pivot: [0.0, 5.0, -15.0], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.98, 3.0, -18.0], to: [1.98, 7.0, -15.0], grow: 0.0, faces: [2, 2, 2, 2, 1, 2] },
            Cube { from: [-1.5, 3.5, -19.5], to: [1.5, 6.5, -18.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 7.0, -17.0], to: [1.0, 7.3, -15.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail3", parent: Some(21), pivot: [0.0, 5.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, -22.0], to: [2.0, 7.0, -19.0], grow: 0.0, faces: [2, 2, 2, 2, 1, 2] },
            Cube { from: [-1.5, 3.5, -23.5], to: [1.5, 6.5, -22.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 7.0, -21.0], to: [1.0, 7.3, -19.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail4", parent: Some(22), pivot: [0.0, 5.0, -23.0], shift: [0.0, 0.0, 0.0], turn: [34.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.98, 3.0, -26.0], to: [1.98, 7.0, -23.0], grow: 0.0, faces: [2, 2, 2, 2, 1, 2] },
            Cube { from: [-1.5, 3.5, -27.5], to: [1.5, 6.5, -26.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 7.0, -25.0], to: [1.0, 7.3, -23.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "stinger", parent: Some(23), pivot: [0.0, 5.0, -27.0], shift: [0.0, 0.0, 0.0], turn: [34.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, -31.0], to: [2.0, 7.0, -27.0], grow: 0.0, faces: [2, 2, 7, 7, 7, 7] },
            Cube { from: [-0.98, 4.0, -33.0], to: [0.98, 6.0, -31.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 5.0, -34.0], to: [1.0, 7.0, -32.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-0.5, 7.0, -34.0], to: [0.5, 9.0, -33.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "arm_left", parent: Some(0), pivot: [3.0, 4.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 58.0, 0.0], cubes: &[
            Cube { from: [2.0, 3.0, 7.0], to: [4.0, 5.0, 13.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "arm_right", parent: Some(0), pivot: [-3.0, 4.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -58.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.0, 7.0], to: [-2.0, 5.0, 13.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "forearm_left", parent: Some(25), pivot: [3.0, 4.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, -58.0, 0.0], cubes: &[
            Cube { from: [2.0, 2.5, 12.0], to: [5.0, 5.5, 17.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.0, 2.5, 15.0], to: [5.0, 5.5, 16.0], grow: 0.03, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "forearm_right", parent: Some(26), pivot: [-3.0, 4.0, 12.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, 58.0, 0.0], cubes: &[
            Cube { from: [-5.0, 2.5, 12.0], to: [-2.0, 5.5, 17.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.0, 2.5, 15.0], to: [-2.0, 5.5, 16.0], grow: 0.03, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "hand_left", parent: Some(27), pivot: [3.0, 4.0, 17.0], shift: [0.0, 0.0, 0.0], turn: [6.0, -14.0, 0.0], cubes: &[
            Cube { from: [0.5, 1.5, 16.0], to: [6.5, 6.5, 22.0], grow: 0.0, faces: [8, 8, 2, 2, 2, 2] },
            Cube { from: [4.0, 2.0, 22.0], to: [6.0, 6.0, 25.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.5, 3.0, 25.0], to: [5.5, 5.0, 27.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [3.0, 3.0, 27.0], to: [5.0, 5.0, 28.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "hand_right", parent: Some(28), pivot: [-3.0, 4.0, 17.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 14.0, 0.0], cubes: &[
            Cube { from: [-6.47, 1.53, 16.03], to: [-0.53, 6.47, 21.97], grow: 0.0, faces: [8, 8, 2, 2, 2, 2] },
            Cube { from: [-5.97, 2.03, 22.03], to: [-4.03, 5.97, 24.97], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.47, 3.03, 25.03], to: [-3.53, 4.97, 26.97], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-4.97, 3.03, 27.03], to: [-3.03, 4.97, 27.97], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "finger_left", parent: Some(29), pivot: [2.0, 4.0, 22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -14.0, 0.0], cubes: &[
            Cube { from: [1.0, 2.5, 22.0], to: [3.0, 5.5, 25.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [1.0, 3.0, 25.0], to: [3.0, 5.0, 26.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "finger_right", parent: Some(30), pivot: [-2.0, 4.0, 22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 14.0, 0.0], cubes: &[
            Cube { from: [-2.97, 2.53, 22.03], to: [-1.03, 5.47, 24.97], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-2.97, 3.03, 25.03], to: [-1.03, 4.97, 25.97], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "mound", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.98, 0.04, -2.0], to: [2.98, 1.0, 5.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.98, 1.0, -0.96], to: [2.98, 1.96, 4.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [3.0, 0.02, 0.0], to: [5.0, 1.0, 3.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod0", parent: None, pivot: [-4.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 0.02, -0.98], to: [-3.0, 1.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod1", parent: None, pivot: [-3.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 0.0, -1.0], to: [-2.0, 2.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod2", parent: None, pivot: [-2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 0.02, -0.98], to: [-1.0, 1.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod3", parent: None, pivot: [-1.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.0, -1.0], to: [0.0, 2.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod4", parent: None, pivot: [0.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 0.02, -0.98], to: [1.0, 1.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod5", parent: None, pivot: [1.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 0.0, -1.0], to: [2.0, 2.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod6", parent: None, pivot: [2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 0.02, -0.98], to: [3.0, 1.98, 0.98], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod7", parent: None, pivot: [3.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 0.0, -1.0], to: [4.0, 2.0, 1.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
    ],
};
