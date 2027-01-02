// Written by design/crystal-caves/geodes/scolopendra.mjs.
use super::*;
pub static SCOLOPENDRA_TAIL: Model = Model {
    id: "scolopendra_tail",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 2], glow_atlas: None,
    skins: &["violet","rose","honey"], quads: 59,
    options: &[],
    clips: &[
        Clip { name: "still", seconds: 1.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 9.0, 9.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 12.0, 10.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 14.0, 10.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 10.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 10.0, 10.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 12.0, 14.0, 2.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 10.0, 9.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 9.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 0.0, 6.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 6.0, 9.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 9.0, 12.0, 6.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 12.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 3.0, 6.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 14.0, 12.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 6.0, 11.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 9.0, 11.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 5.0, 3.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 12.0, 11.0, 3.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 12.0, 2.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 2.0, 12.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 5.0, 2.0, 2.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 4.0, 12.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 15.0, 9.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 5.0, 1.0, 1.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 6.0, 11.0, 3.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 9.0, 11.0, 3.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 12.0, 11.0, 3.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 12.0, 2.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 2.0, 12.0, 2.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 4.0, 12.0, 2.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 15.0, 9.0, 1.0]) },
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 3.0, -4.5], to: [5.0, 6.0, 4.5], grow: 0.0, faces: [65535, 0, 1, 1, 2, 2] },
            Cube { from: [-7.0, 5.5, -5.5], to: [7.0, 7.5, 4.5], grow: 0.0, faces: [3, 4, 5, 5, 6, 6] },
        ] },
        Bone { name: "skin", parent: Some(0), pivot: [0.0, 5.25, 4.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 3.3, 1.5], to: [4.5, 6.0, 7.5], grow: 0.0, faces: [7, 8, 9, 9, 10, 10] },
            Cube { from: [-6.2, 5.7, 1.5], to: [6.2, 7.2, 7.5], grow: 0.0, faces: [11, 12, 13, 13, 14, 14] },
        ] },
        Bone { name: "leg_l_1", parent: Some(0), pivot: [5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 30.0], cubes: &[
            Cube { from: [5.0, 3.25, -1.25], to: [16.0, 5.75, 1.25], grow: 0.0, faces: [15, 16, 17, 17, 18, 18] },
        ] },
        Bone { name: "leg_l_2", parent: Some(2), pivot: [16.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -70.0], cubes: &[
            Cube { from: [16.0, 3.5, -1.0], to: [28.0, 5.5, 1.0], grow: 0.0, faces: [19, 20, 21, 21, 22, 22] },
        ] },
        Bone { name: "leg_l_3", parent: Some(3), pivot: [28.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -20.0], cubes: &[
            Cube { from: [28.0, 4.0, -0.5], to: [37.0, 5.0, 0.5], grow: 0.0, faces: [23, 23, 24, 24, 23, 23] },
        ] },
        Bone { name: "leg_r_1", parent: Some(0), pivot: [-5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -30.0], cubes: &[
            Cube { from: [-16.0, 3.25, -1.25], to: [-5.0, 5.75, 1.25], grow: 0.0, faces: [25, 26, 17, 17, 27, 27] },
        ] },
        Bone { name: "leg_r_2", parent: Some(5), pivot: [-16.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 70.0], cubes: &[
            Cube { from: [-28.0, 3.5, -1.0], to: [-16.0, 5.5, 1.0], grow: 0.0, faces: [28, 29, 21, 21, 30, 30] },
        ] },
        Bone { name: "leg_r_3", parent: Some(6), pivot: [-28.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 20.0], cubes: &[
            Cube { from: [-37.0, 4.0, -0.5], to: [-28.0, 5.0, 0.5], grow: 0.0, faces: [31, 31, 24, 24, 31, 31] },
        ] },
    ],
};
