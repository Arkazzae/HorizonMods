// Written by design/crystal-caves/geodes/scolopendra.mjs.
use super::*;
pub static SCOLOPENDRA_HEAD: Model = Model {
    id: "scolopendra_head",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 2], glow_atlas: Some([1, 1]),
    skins: &["violet","rose","honey"], quads: 119,
    options: &[],
    clips: &[
        Clip { name: "still", seconds: 1.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Shine { tile: 0, level: 7 } },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 9.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 12.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 9.0, 9.0, 6.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 9.0, 12.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 12.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 9.0, 6.0, 6.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 0.0, 3.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 1.0, 3.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 0.0, 3.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 6.0, 1.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 15.0, 5.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 7.0, 1.0, 1.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 6.0, 5.0, 7.0]) },
        Face { paint: 3, cut: Cut::Window([5.0, 6.0, 5.0, 7.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 7.0, 4.0]) },
        Face { paint: 3, cut: Cut::Window([10.0, 6.0, 5.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 6.0, 3.0, 7.0]) },
        Face { paint: 6, cut: Cut::Window([7.0, 0.0, 3.0, 7.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 13.0, 7.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 13.0, 3.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([12.0, 0.0, 2.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([14.0, 0.0, 2.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([10.0, 10.0, 6.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 7.0, 2.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([15.0, 0.0, 1.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([5.0, 15.0, 9.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 8.0, 1.0, 1.0]) },
        Face { paint: 6, cut: Cut::Window([10.0, 0.0, 1.0, 9.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 15.0, 9.0, 1.0]) },
        Face { paint: 6, cut: Cut::Window([11.0, 0.0, 1.0, 9.0]) },
        Face { paint: 3, cut: Cut::Window([7.0, 13.0, 9.0, 1.0]) },
        Face { paint: 6, cut: Cut::Window([12.0, 0.0, 3.0, 6.0]) },
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 2.0, 0.0], to: [6.0, 8.0, 9.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 4] },
        ] },
        Bone { name: "maw", parent: Some(0), pivot: [0.0, 5.0, 8.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 2.0, 9.0], to: [3.0, 8.0, 9.3], grow: 0.0, faces: [65535, 65535, 65535, 65535, 5, 65535] },
        ] },
        Bone { name: "gema", parent: Some(0), pivot: [0.0, 7.5, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 65.0, 0.0], cubes: &[
            Cube { from: [-8.0, 7.0, 2.98], to: [8.0, 23.0, 3.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 6, 7] },
        ] },
        Bone { name: "gemb", parent: Some(0), pivot: [0.0, 7.5, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -25.0, 0.0], cubes: &[
            Cube { from: [-8.0, 7.0, 2.98], to: [8.0, 23.0, 3.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 6, 7] },
        ] },
        Bone { name: "lip_l", parent: Some(0), pivot: [3.0, 5.0, 9.3], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 2.0, 9.3], to: [3.0, 8.0, 10.3], grow: 0.0, faces: [8, 8, 9, 9, 10, 11] },
        ] },
        Bone { name: "palp_l", parent: Some(0), pivot: [2.5, 2.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [20.0, 12.0, 0.0], cubes: &[
            Cube { from: [2.0, 1.0, 8.0], to: [3.0, 2.0, 13.0], grow: 0.0, faces: [12, 12, 13, 13, 14, 14] },
        ] },
        Bone { name: "hook_l", parent: Some(0), pivot: [5.0, 2.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 16.0, 0.0], cubes: &[
            Cube { from: [3.5, 0.0, -3.0], to: [8.5, 4.0, 4.0], grow: 0.0, faces: [15, 16, 17, 17, 18, 18] },
        ] },
        Bone { name: "fang_l", parent: Some(6), pivot: [6.5, 2.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -28.0, 0.0], cubes: &[
            Cube { from: [5.0, 0.5, 3.5], to: [8.0, 3.5, 10.0], grow: 0.0, faces: [19, 20, 21, 21, 22, 22] },
        ] },
        Bone { name: "tip_l", parent: Some(7), pivot: [6.5, 2.0, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -34.0, 0.0], cubes: &[
            Cube { from: [5.75, 1.25, 9.5], to: [7.25, 2.75, 15.0], grow: 0.0, faces: [23, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "feel_l0", parent: Some(0), pivot: [3.5, 7.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [-16.0, 24.0, 0.0], cubes: &[
            Cube { from: [3.0, 6.5, 8.0], to: [4.0, 7.5, 17.0], grow: 0.0, faces: [27, 27, 28, 28, 29, 29] },
        ] },
        Bone { name: "feel_l1", parent: Some(9), pivot: [3.5, 7.0, 17.0], shift: [0.0, 0.0, 0.0], turn: [5.0, 4.0, 0.0], cubes: &[
            Cube { from: [3.0, 6.5, 17.0], to: [4.0, 7.5, 26.0], grow: 0.0, faces: [30, 30, 31, 31, 14, 14] },
        ] },
        Bone { name: "feel_l2", parent: Some(10), pivot: [3.5, 7.0, 26.0], shift: [0.0, 0.0, 0.0], turn: [5.0, 4.0, 0.0], cubes: &[
            Cube { from: [3.0, 6.5, 26.0], to: [4.0, 7.5, 35.0], grow: 0.0, faces: [32, 32, 33, 33, 14, 14] },
        ] },
        Bone { name: "feel_l3", parent: Some(11), pivot: [3.5, 7.0, 35.0], shift: [0.0, 0.0, 0.0], turn: [5.0, 4.0, 0.0], cubes: &[
            Cube { from: [3.0, 6.5, 35.0], to: [4.0, 7.5, 44.0], grow: 0.0, faces: [27, 27, 28, 28, 29, 29] },
        ] },
        Bone { name: "lip_r", parent: Some(0), pivot: [-3.0, 5.0, 9.3], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 2.0, 9.3], to: [0.0, 8.0, 10.3], grow: 0.0, faces: [8, 8, 9, 9, 34, 11] },
        ] },
        Bone { name: "palp_r", parent: Some(0), pivot: [-2.5, 2.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [20.0, -12.0, 0.0], cubes: &[
            Cube { from: [-3.0, 1.0, 8.0], to: [-2.0, 2.0, 13.0], grow: 0.0, faces: [12, 12, 13, 13, 14, 14] },
        ] },
        Bone { name: "hook_r", parent: Some(0), pivot: [-5.0, 2.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -16.0, 0.0], cubes: &[
            Cube { from: [-8.5, 0.0, -3.0], to: [-3.5, 4.0, 4.0], grow: 0.0, faces: [15, 16, 17, 17, 18, 18] },
        ] },
        Bone { name: "fang_r", parent: Some(15), pivot: [-6.5, 2.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 28.0, 0.0], cubes: &[
            Cube { from: [-8.0, 0.5, 3.5], to: [-5.0, 3.5, 10.0], grow: 0.0, faces: [19, 20, 21, 21, 22, 22] },
        ] },
        Bone { name: "tip_r", parent: Some(16), pivot: [-6.5, 2.0, 10.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 34.0, 0.0], cubes: &[
            Cube { from: [-7.25, 1.25, 9.5], to: [-5.75, 2.75, 15.0], grow: 0.0, faces: [23, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "feel_r0", parent: Some(0), pivot: [-3.5, 7.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [-16.0, -24.0, 0.0], cubes: &[
            Cube { from: [-4.0, 6.5, 8.0], to: [-3.0, 7.5, 17.0], grow: 0.0, faces: [27, 27, 28, 28, 29, 29] },
        ] },
        Bone { name: "feel_r1", parent: Some(18), pivot: [-3.5, 7.0, 17.0], shift: [0.0, 0.0, 0.0], turn: [5.0, -4.0, 0.0], cubes: &[
            Cube { from: [-4.0, 6.5, 17.0], to: [-3.0, 7.5, 26.0], grow: 0.0, faces: [30, 30, 31, 31, 14, 14] },
        ] },
        Bone { name: "feel_r2", parent: Some(19), pivot: [-3.5, 7.0, 26.0], shift: [0.0, 0.0, 0.0], turn: [5.0, -4.0, 0.0], cubes: &[
            Cube { from: [-4.0, 6.5, 26.0], to: [-3.0, 7.5, 35.0], grow: 0.0, faces: [32, 32, 33, 33, 14, 14] },
        ] },
        Bone { name: "feel_r3", parent: Some(20), pivot: [-3.5, 7.0, 35.0], shift: [0.0, 0.0, 0.0], turn: [5.0, -4.0, 0.0], cubes: &[
            Cube { from: [-4.0, 6.5, 35.0], to: [-3.0, 7.5, 44.0], grow: 0.0, faces: [27, 27, 28, 28, 29, 29] },
        ] },
    ],
};
