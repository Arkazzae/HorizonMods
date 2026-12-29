// Written by design/hidden-oasis/jerboa.mjs.
use super::*;
pub static JERBOA: Model = Model {
    id: "jerboa",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [3, 1], glow_atlas: None,
    skins: &["default","ash"], quads: 91,
    options: &[],
    clips: &[
        Clip { name: "idle", seconds: 4.0, looped: true },
        Clip { name: "walk", seconds: 0.6, looped: true },
        Clip { name: "dig", seconds: 1.2, looped: true },
        Clip { name: "sleep", seconds: 3.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 6.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([6.0, 0.0, 6.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 7.0, 7.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([7.0, 7.0, 6.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([6.0, 0.0, 6.0, 5.0]) },
        Face { paint: 1, cut: Cut::Window([6.0, 5.0, 6.0, 5.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 6.0, 5.0, 5.0]) },
        Face { paint: 1, cut: Cut::Window([5.0, 10.0, 6.0, 5.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 6.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 0.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 0.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 2.0, 2.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 0.0, 4.0, 8.0]) },
        Face { paint: 1, cut: Cut::Window([12.0, 8.0, 4.0, 8.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 13.0, 5.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 2.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 2.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 3.0, 1.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 5.0, 2.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 9.0, 2.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 11.0, 4.0, 4.0]) },
        Face { paint: 2, cut: Cut::Window([6.0, 0.0, 2.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 4.0, 2.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([5.0, 13.0, 2.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 3.0, 1.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([7.0, 13.0, 2.0, 3.0]) },
        Face { paint: 2, cut: Cut::Window([8.0, 0.0, 2.0, 7.0]) },
        Face { paint: 2, cut: Cut::Window([10.0, 0.0, 2.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 13.0, 7.0, 1.0]) },
        Face { paint: 2, cut: Cut::Window([12.0, 0.0, 4.0, 8.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 5.0, 4.0, 8.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 6.0, 1.0, 7.0]) },
        Face { paint: 2, cut: Cut::Window([6.0, 4.0, 1.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 14.0, 7.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 5.0, 1.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([11.0, 10.0, 1.0, 6.0]) },
        Face { paint: 2, cut: Cut::Window([7.0, 4.0, 1.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 15.0, 6.0, 1.0]) },
        Face { paint: 2, cut: Cut::Window([4.0, 5.0, 2.0, 4.0]) },
        Face { paint: 2, cut: Cut::Window([8.0, 7.0, 4.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([5.0, 14.0, 2.0, 2.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "body", parent: Some(0), pivot: [0.0, 6.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 3.0, -4.0], to: [3.0, 9.0, 3.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 4] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 8.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 6.0, 2.0], to: [3.0, 11.0, 7.0], grow: 0.0, faces: [5, 6, 7, 7, 8, 9] },
            Cube { from: [-1.0, 6.0, 7.0], to: [1.0, 8.0, 9.0], grow: 0.0, faces: [10, 11, 11, 11, 12, 65535] },
        ] },
        Bone { name: "ear_l", parent: Some(2), pivot: [2.0, 11.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-10.0, 14.0, -14.0], cubes: &[
            Cube { from: [1.0, 11.0, 3.98], to: [5.0, 19.0, 4.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 13, 14] },
        ] },
        Bone { name: "whisker_l", parent: Some(2), pivot: [1.0, 7.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 24.0, 0.0], cubes: &[
            Cube { from: [1.0, 6.0, 6.98], to: [6.0, 9.0, 7.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 15, 15] },
        ] },
        Bone { name: "paw_l", parent: Some(1), pivot: [1.5, 5.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 3.0, 3.0], to: [2.0, 5.0, 4.0], grow: 0.0, faces: [16, 17, 18, 18, 18, 18] },
        ] },
        Bone { name: "thigh_l", parent: Some(0), pivot: [3.0, 6.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 3.0, -4.0], to: [4.0, 7.0, 0.0], grow: 0.0, faces: [19, 20, 21, 21, 22, 22] },
        ] },
        Bone { name: "shin_l", parent: Some(6), pivot: [3.0, 3.5, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 1.0, -4.0], to: [4.0, 4.0, -3.0], grow: 0.0, faces: [23, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "foot_l", parent: Some(7), pivot: [3.0, 0.5, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 0.0, -4.0], to: [4.0, 1.0, 3.0], grow: 0.0, faces: [27, 28, 29, 29, 24, 24] },
        ] },
        Bone { name: "ear_r", parent: Some(2), pivot: [-2.0, 11.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-10.0, -14.0, 14.0], cubes: &[
            Cube { from: [-5.0, 11.0, 3.98], to: [-1.0, 19.0, 4.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 30, 31] },
        ] },
        Bone { name: "whisker_r", parent: Some(2), pivot: [-1.0, 7.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -24.0, 0.0], cubes: &[
            Cube { from: [-6.0, 6.0, 6.98], to: [-1.0, 9.0, 7.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 15, 15] },
        ] },
        Bone { name: "paw_r", parent: Some(1), pivot: [-1.5, 5.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, 3.0], to: [-1.0, 5.0, 4.0], grow: 0.0, faces: [16, 17, 18, 18, 18, 18] },
        ] },
        Bone { name: "thigh_r", parent: Some(0), pivot: [-3.0, 6.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 3.0, -4.0], to: [-2.0, 7.0, 0.0], grow: 0.0, faces: [19, 20, 21, 21, 22, 22] },
        ] },
        Bone { name: "shin_r", parent: Some(12), pivot: [-3.0, 3.5, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 1.0, -4.0], to: [-2.0, 4.0, -3.0], grow: 0.0, faces: [23, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "foot_r", parent: Some(13), pivot: [-3.0, 0.5, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 0.0, -4.0], to: [-2.0, 1.0, 3.0], grow: 0.0, faces: [27, 28, 29, 29, 24, 24] },
        ] },
        Bone { name: "tail_1", parent: Some(1), pivot: [0.0, 5.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 4.5, -11.0], to: [0.5, 5.5, -4.0], grow: 0.0, faces: [32, 33, 34, 34, 35, 35] },
        ] },
        Bone { name: "tail_2", parent: Some(15), pivot: [0.0, 5.0, -11.0], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 4.5, -17.0], to: [0.5, 5.5, -11.0], grow: 0.0, faces: [36, 37, 38, 38, 35, 35] },
        ] },
        Bone { name: "tuft", parent: Some(16), pivot: [0.0, 5.0, -17.0], shift: [0.0, 0.0, 0.0], turn: [18.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -21.0], to: [1.0, 6.0, -17.0], grow: 0.0, faces: [39, 39, 40, 40, 41, 11] },
        ] },
    ],
};
