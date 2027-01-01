// Written by design/crystal-caves/geodes/scolopendra.mjs.
use super::*;
pub static SCOLOPENDRA_TAIL: Model = Model {
    id: "scolopendra_tail",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 2], glow_atlas: None,
    skins: &["violet","rose","honey"], quads: 47,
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 9.0, 9.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 12.0, 10.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 14.0, 10.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 10.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 10.0, 10.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 12.0, 14.0, 2.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 10.0, 11.0, 3.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 13.0, 11.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 0.0, 3.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 11.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 14.0, 12.0, 2.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 3.0, 12.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 0.0, 2.0, 2.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 5.0, 12.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 15.0, 9.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 1.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 7.0, 11.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 10.0, 11.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 13.0, 11.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 12.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 2.0, 12.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 4.0, 12.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 6.0, 9.0, 1.0]) },
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 3.0, -4.5], to: [5.0, 6.0, 4.5], grow: 0.0, faces: [65535, 0, 1, 1, 2, 2] },
            Cube { from: [-7.0, 5.5, -5.5], to: [7.0, 7.5, 4.5], grow: 0.0, faces: [3, 4, 5, 5, 6, 6] },
        ] },
        Bone { name: "leg_l_1", parent: Some(0), pivot: [5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 30.0], cubes: &[
            Cube { from: [5.0, 3.25, -1.25], to: [16.0, 5.75, 1.25], grow: 0.0, faces: [7, 8, 9, 9, 10, 10] },
        ] },
        Bone { name: "leg_l_2", parent: Some(1), pivot: [16.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -70.0], cubes: &[
            Cube { from: [16.0, 3.5, -1.0], to: [28.0, 5.5, 1.0], grow: 0.0, faces: [11, 12, 13, 13, 14, 14] },
        ] },
        Bone { name: "leg_l_3", parent: Some(2), pivot: [28.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -20.0], cubes: &[
            Cube { from: [28.0, 4.0, -0.5], to: [37.0, 5.0, 0.5], grow: 0.0, faces: [15, 15, 16, 16, 15, 15] },
        ] },
        Bone { name: "leg_r_1", parent: Some(0), pivot: [-5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -30.0], cubes: &[
            Cube { from: [-16.0, 3.25, -1.25], to: [-5.0, 5.75, 1.25], grow: 0.0, faces: [17, 18, 9, 9, 19, 19] },
        ] },
        Bone { name: "leg_r_2", parent: Some(4), pivot: [-16.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 70.0], cubes: &[
            Cube { from: [-28.0, 3.5, -1.0], to: [-16.0, 5.5, 1.0], grow: 0.0, faces: [20, 21, 13, 13, 22, 22] },
        ] },
        Bone { name: "leg_r_3", parent: Some(5), pivot: [-28.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 20.0], cubes: &[
            Cube { from: [-37.0, 4.0, -0.5], to: [-28.0, 5.0, 0.5], grow: 0.0, faces: [23, 23, 16, 16, 23, 23] },
        ] },
    ],
};
