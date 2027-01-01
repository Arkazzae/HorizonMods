// Written by design/gravity-caves/tardigrade.mjs.
use super::*;
pub static TARDIGRADE: Model = Model {
    id: "tardigrade",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 3], glow_atlas: None,
    skins: &["default"], quads: 108,
    options: &[],
    clips: &[
        Clip { name: "swim", seconds: 2.4, looped: true },
        Clip { name: "idle", seconds: 4.8, looped: true },
        Clip { name: "curl", seconds: 0.5, looped: false },
        Clip { name: "uncurl", seconds: 1.2, looped: false },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 5.0, 10.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 0.0, 5.0, 9.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 5.0, 9.0]) },
        Face { paint: 1, cut: Cut::Window([5.0, 0.0, 10.0, 9.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 10.0, 12.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 9.0, 12.0, 6.0]) },
        Face { paint: 2, cut: Cut::Window([10.0, 0.0, 6.0, 10.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 6.0, 10.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 12.0, 10.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 12.0, 10.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 10.0, 11.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 10.0, 11.0, 6.0]) },
        Face { paint: 3, cut: Cut::Window([6.0, 0.0, 6.0, 9.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 6.0, 9.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 11.0, 9.0]) },
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 11.0, 9.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 10.0, 8.0, 4.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 10.0, 8.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 9.0, 4.0, 7.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 9.0, 4.0, 7.0]) },
        Face { paint: 6, cut: Cut::Window([6.0, 0.0, 8.0, 7.0]) },
        Face { paint: 2, cut: Cut::Window([11.0, 10.0, 4.0, 2.0]) },
        Face { paint: 2, cut: Cut::Window([11.0, 12.0, 4.0, 2.0]) },
        Face { paint: 3, cut: Cut::Window([12.0, 0.0, 2.0, 4.0]) },
        Face { paint: 3, cut: Cut::Window([12.0, 4.0, 4.0, 4.0]) },
        Face { paint: 3, cut: Cut::Window([12.0, 8.0, 3.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([11.0, 11.0, 3.0, 5.0]) },
        Face { paint: 2, cut: Cut::Window([11.0, 14.0, 2.0, 2.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "chest", parent: Some(0), pivot: [0.0, 7.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 2.5, 2.0], to: [5.0, 11.5, 7.0], grow: 0.0, faces: [0, 1, 2, 3, 4, 5] },
        ] },
        Bone { name: "waist", parent: Some(0), pivot: [0.0, 7.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 2.0, -4.0], to: [6.0, 12.0, 2.0], grow: 0.0, faces: [6, 7, 8, 9, 10, 11] },
        ] },
        Bone { name: "rump", parent: Some(2), pivot: [0.0, 7.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.5, 2.5, -10.0], to: [5.5, 11.5, -4.0], grow: 0.0, faces: [12, 13, 14, 15, 16, 17] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 7.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.5, 7.0], to: [4.0, 10.5, 11.0], grow: 0.0, faces: [18, 19, 20, 21, 22, 65535] },
        ] },
        Bone { name: "snout", parent: Some(4), pivot: [0.0, 6.0, 11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 4.0, 11.0], to: [2.0, 8.0, 13.0], grow: 0.0, faces: [23, 24, 25, 25, 26, 65535] },
        ] },
        Bone { name: "leg_l0", parent: Some(1), pivot: [4.0, 4.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 16.0], cubes: &[
            Cube { from: [2.5, -0.5, 3.5], to: [5.5, 4.0, 6.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [3.0, -2.0, 4.0], to: [5.0, -0.5, 6.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_r0", parent: Some(1), pivot: [-4.0, 4.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -16.0], cubes: &[
            Cube { from: [-5.5, -0.5, 3.5], to: [-2.5, 4.0, 6.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [-5.0, -2.0, 4.0], to: [-3.0, -0.5, 6.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_l1", parent: Some(2), pivot: [5.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 16.0], cubes: &[
            Cube { from: [3.5, -0.5, -1.5], to: [6.5, 4.0, 1.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [4.0, -2.0, -1.0], to: [6.0, -0.5, 1.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_r1", parent: Some(2), pivot: [-5.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -16.0], cubes: &[
            Cube { from: [-6.5, -0.5, -1.5], to: [-3.5, 4.0, 1.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [-6.0, -2.0, -1.0], to: [-4.0, -0.5, 1.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_l2", parent: Some(2), pivot: [5.0, 4.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 16.0], cubes: &[
            Cube { from: [3.5, -0.5, -4.5], to: [6.5, 4.0, -1.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [4.0, -2.0, -4.0], to: [6.0, -0.5, -2.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_r2", parent: Some(2), pivot: [-5.0, 4.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -16.0], cubes: &[
            Cube { from: [-6.5, -0.5, -4.5], to: [-3.5, 4.0, -1.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [-6.0, -2.0, -4.0], to: [-4.0, -0.5, -2.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_l3", parent: Some(3), pivot: [4.5, 4.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 16.0], cubes: &[
            Cube { from: [3.0, -0.5, -9.5], to: [6.0, 4.0, -6.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [3.5, -2.0, -9.0], to: [5.5, -0.5, -7.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
        Bone { name: "leg_r3", parent: Some(3), pivot: [-4.5, 4.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -16.0], cubes: &[
            Cube { from: [-6.0, -0.5, -9.5], to: [-3.0, 4.0, -6.5], grow: 0.0, faces: [65535, 27, 28, 28, 28, 28] },
            Cube { from: [-5.5, -2.0, -9.0], to: [-3.5, -0.5, -7.0], grow: 0.0, faces: [65535, 29, 29, 29, 29, 29] },
        ] },
    ],
};
