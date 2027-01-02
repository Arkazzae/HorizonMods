// Written by design/crystal-caves/geodes/scolopendra.mjs.
use super::*;
pub static SCOLOPENDRA_RING: Model = Model {
    id: "scolopendra_ring",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 3], glow_atlas: None,
    skins: &["violet","rose","honey"], quads: 71,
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
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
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
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 6.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 6.0, 8.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 5.0, 2.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 8.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 8.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 10.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 10.0, 8.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 5.0, 4.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 6.0, 1.0, 1.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 12.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 12.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 14.0, 8.0, 2.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 14.0, 8.0, 2.0]) },
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 8.0, 2.0]) },
        Face { paint: 11, cut: Cut::Window([8.0, 0.0, 8.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 7.0, 4.0, 1.0]) },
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
        Bone { name: "gem_0a", parent: Some(0), pivot: [0.0, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 55.0, 0.0], cubes: &[
            Cube { from: [-8.0, 6.5, -0.02], to: [8.0, 22.5, 0.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 15, 16] },
        ] },
        Bone { name: "gem_0b", parent: Some(0), pivot: [0.0, 7.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -35.0, 0.0], cubes: &[
            Cube { from: [-8.0, 6.5, -0.02], to: [8.0, 22.5, 0.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 15, 16] },
        ] },
        Bone { name: "gem_1a", parent: Some(0), pivot: [-3.5, 7.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 75.0, 14.0], cubes: &[
            Cube { from: [-11.5, 6.5, 0.98], to: [4.5, 22.5, 1.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 17, 18] },
        ] },
        Bone { name: "gem_1b", parent: Some(0), pivot: [-3.5, 7.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -15.0, 14.0], cubes: &[
            Cube { from: [-11.5, 6.5, 0.98], to: [4.5, 22.5, 1.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 17, 18] },
        ] },
        Bone { name: "gem_2a", parent: Some(0), pivot: [3.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 105.0, -10.0], cubes: &[
            Cube { from: [-5.0, 6.5, -1.02], to: [11.0, 22.5, -0.98], grow: 0.0, faces: [65535, 65535, 65535, 65535, 19, 20] },
        ] },
        Bone { name: "gem_2b", parent: Some(0), pivot: [3.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 15.0, -10.0], cubes: &[
            Cube { from: [-5.0, 6.5, -1.02], to: [11.0, 22.5, -0.98], grow: 0.0, faces: [65535, 65535, 65535, 65535, 19, 20] },
        ] },
        Bone { name: "leg_l_1", parent: Some(0), pivot: [5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 30.0], cubes: &[
            Cube { from: [5.0, 3.5, -1.0], to: [13.0, 5.5, 1.0], grow: 0.0, faces: [21, 22, 23, 23, 24, 24] },
        ] },
        Bone { name: "leg_l_2", parent: Some(8), pivot: [13.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -70.0], cubes: &[
            Cube { from: [13.0, 3.7, -0.8], to: [21.0, 5.3, 0.8], grow: 0.0, faces: [25, 26, 23, 23, 27, 27] },
        ] },
        Bone { name: "leg_l_3", parent: Some(9), pivot: [21.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -20.0], cubes: &[
            Cube { from: [21.0, 4.0, -0.5], to: [25.0, 5.0, 0.5], grow: 0.0, faces: [28, 28, 29, 29, 28, 28] },
        ] },
        Bone { name: "leg_r_1", parent: Some(0), pivot: [-5.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -30.0], cubes: &[
            Cube { from: [-13.0, 3.5, -1.0], to: [-5.0, 5.5, 1.0], grow: 0.0, faces: [30, 31, 23, 23, 32, 32] },
        ] },
        Bone { name: "leg_r_2", parent: Some(11), pivot: [-13.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 70.0], cubes: &[
            Cube { from: [-21.0, 3.7, -0.8], to: [-13.0, 5.3, 0.8], grow: 0.0, faces: [33, 34, 23, 23, 35, 35] },
        ] },
        Bone { name: "leg_r_3", parent: Some(12), pivot: [-21.0, 4.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 20.0], cubes: &[
            Cube { from: [-25.0, 4.0, -0.5], to: [-21.0, 5.0, 0.5], grow: 0.0, faces: [36, 36, 29, 29, 36, 36] },
        ] },
    ],
};
