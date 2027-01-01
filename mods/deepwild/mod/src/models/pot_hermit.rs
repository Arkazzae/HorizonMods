// Written by design/storm-caves/hermit.mjs.
use super::*;
pub static POT_HERMIT: Model = Model {
    id: "pot_hermit",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 2], glow_atlas: None,
    skins: &["default"], quads: 112,
    options: &[Choice { name: "storm", on: true, bones: &[2] }, Choice { name: "sun", on: true, bones: &[3] }],
    clips: &[
        Clip { name: "hide", seconds: 2.0, looped: true },
        Clip { name: "peek", seconds: 5.0, looped: true },
        Clip { name: "stand", seconds: 0.7, looped: false },
        Clip { name: "idle", seconds: 4.0, looped: true },
        Clip { name: "walk", seconds: 0.5, looped: true },
        Clip { name: "pinch", seconds: 0.6, looped: false },
        Clip { name: "duck", seconds: 1.6, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 14.0, 14.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 14.0, 6.0, 1.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) },
        Face { paint: 3, cut: Cut::Window([8.0, 0.0, 8.0, 8.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 8.0, 8.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 14.0, 16.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 0.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 1.0, 1.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 1.0, 1.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 10.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 12.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([6.0, 14.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([8.0, 14.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 14.0, 2.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 14.0, 2.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([14.0, 0.0, 1.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([14.0, 3.0, 2.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([14.0, 6.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 14.0, 2.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([14.0, 9.0, 2.0, 2.0]) },
        Face { paint: 2, cut: Cut::Window([14.0, 0.0, 2.0, 6.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "pot", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 0.0, -7.0], to: [7.0, 16.0, 7.0], grow: 0.0, faces: [0, 0, 1, 2, 65535, 65535] },
            Cube { from: [-3.0, 16.0, -3.0], to: [3.0, 17.0, 3.0], grow: 0.0, faces: [65535, 65535, 3, 3, 3, 3] },
            Cube { from: [-4.0, 17.0, -4.0], to: [4.0, 20.0, 4.0], grow: 0.0, faces: [4, 5, 6, 6, 6, 6] },
        ] },
        Bone { name: "storm", parent: Some(1), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 0.0, -7.0], to: [7.0, 16.0, 7.0], grow: 0.0, faces: [65535, 65535, 65535, 65535, 7, 7] },
        ] },
        Bone { name: "sun", parent: Some(1), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 0.0, -7.0], to: [7.0, 16.0, 7.0], grow: 0.0, faces: [65535, 65535, 65535, 65535, 8, 8] },
        ] },
        Bone { name: "stalk_l", parent: Some(1), pivot: [1.25, 18.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -9.0], cubes: &[
            Cube { from: [0.75, 14.0, -0.5], to: [1.75, 23.0, 0.5], grow: 0.0, faces: [9, 10, 11, 11, 11, 12] },
            Cube { from: [0.25, 22.0, -1.0], to: [2.25, 24.0, 1.0], grow: 0.0, faces: [13, 14, 14, 14, 15, 14] },
        ] },
        Bone { name: "lid_l", parent: Some(4), pivot: [1.25, 24.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.25, 22.6, -1.1], to: [2.25, 24.1, 1.12], grow: 0.0, faces: [13, 65535, 16, 16, 16, 16] },
        ] },
        Bone { name: "claw_l", parent: Some(1), pivot: [3.0, 20.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 18.0, 3.6], to: [4.0, 21.0, 5.1], grow: 0.0, faces: [17, 18, 19, 19, 20, 21] },
            Cube { from: [2.0, 20.0, 1.6], to: [4.0, 21.0, 3.6], grow: 0.0, faces: [13, 16, 18, 18, 22, 18] },
        ] },
        Bone { name: "leg_l0", parent: Some(0), pivot: [5.0, 5.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [4.0, 0.0, 3.5], to: [6.0, 6.0, 5.5], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
        Bone { name: "leg_l1", parent: Some(0), pivot: [5.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [4.0, 0.0, -1.0], to: [6.0, 6.0, 1.0], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
        Bone { name: "leg_l2", parent: Some(0), pivot: [5.0, 5.0, -4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [4.0, 0.0, -5.5], to: [6.0, 6.0, -3.5], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
        Bone { name: "stalk_r", parent: Some(1), pivot: [-1.25, 18.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 9.0], cubes: &[
            Cube { from: [-1.75, 14.0, -0.5], to: [-0.75, 23.0, 0.5], grow: 0.0, faces: [9, 10, 11, 11, 11, 12] },
            Cube { from: [-2.25, 22.0, -1.0], to: [-0.25, 24.0, 1.0], grow: 0.0, faces: [13, 14, 14, 14, 15, 14] },
        ] },
        Bone { name: "lid_r", parent: Some(10), pivot: [-1.25, 24.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.25, 22.6, -1.1], to: [-0.25, 24.1, 1.12], grow: 0.0, faces: [13, 65535, 16, 16, 16, 16] },
        ] },
        Bone { name: "claw_r", parent: Some(1), pivot: [-3.0, 20.0, 3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 18.0, 3.6], to: [-2.0, 21.0, 5.1], grow: 0.0, faces: [17, 18, 19, 19, 20, 21] },
            Cube { from: [-4.0, 20.0, 1.6], to: [-2.0, 21.0, 3.6], grow: 0.0, faces: [13, 16, 18, 18, 22, 18] },
        ] },
        Bone { name: "leg_r0", parent: Some(0), pivot: [-5.0, 5.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [-6.0, 0.0, 3.5], to: [-4.0, 6.0, 5.5], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
        Bone { name: "leg_r1", parent: Some(0), pivot: [-5.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [-6.0, 0.0, -1.0], to: [-4.0, 6.0, 1.0], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
        Bone { name: "leg_r2", parent: Some(0), pivot: [-5.0, 5.0, -4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [-6.0, 0.0, -5.5], to: [-4.0, 6.0, -3.5], grow: 0.0, faces: [16, 23, 24, 24, 24, 24] },
        ] },
    ],
};
