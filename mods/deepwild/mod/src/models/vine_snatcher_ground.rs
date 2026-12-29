// Written by design/fern-gardens/snatcher.mjs.
use super::*;
pub static VINE_SNATCHER_GROUND: Model = Model {
    id: "vine_snatcher_ground",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 7], glow_atlas: Some([3, 1]),
    skins: &["default","honey","rose"], quads: 395,
    options: &[],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "hide", seconds: 6.0, looped: true },
        Clip { name: "reveal", seconds: 3.0, looped: false },
        Clip { name: "grab", seconds: 1.4, looped: false },
        Clip { name: "reel", seconds: 1.2, looped: true },
        Clip { name: "chew", seconds: 0.7, looped: true },
        Clip { name: "spit", seconds: 2.0, looped: false },
        Clip { name: "grow", seconds: 3.25, looped: false },
        Clip { name: "die", seconds: 1.0, looped: false },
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
        Paint { tile: Some(9), game: None, glow: Glow::Shine { tile: 0, level: 9 } },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Shine { tile: 1, level: 9 } },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
        Paint { tile: Some(14), game: None, glow: Glow::Never },
        Paint { tile: Some(15), game: None, glow: Glow::Never },
        Paint { tile: Some(16), game: None, glow: Glow::Never },
        Paint { tile: Some(17), game: None, glow: Glow::Never },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
        Paint { tile: Some(19), game: None, glow: Glow::Never },
        Paint { tile: Some(20), game: None, glow: Glow::Never },
        Paint { tile: Some(21), game: None, glow: Glow::Never },
        Paint { tile: Some(22), game: None, glow: Glow::Never },
        Paint { tile: Some(23), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Full(2) },
        Paint { tile: Some(24), game: None, glow: Glow::Never },
        Paint { tile: Some(25), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 12.0, 12.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 12.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 6.0, 8.0, 8.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 12.0, 8.0, 3.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 14.0, 12.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 0.0, 4.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([8.0, 12.0, 6.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 6.0, 4.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 14.0, 12.0]) },
        Face { paint: 1, cut: Cut::Window([8.0, 6.0, 6.0, 6.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 6.0, 6.0]) },
        Face { paint: 4, cut: Cut::Window([6.0, 0.0, 6.0, 6.0]) },
        Face { paint: 4, cut: Cut::Window([12.0, 0.0, 4.0, 13.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 4.0, 13.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 12.0, 13.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 14.0, 11.0, 2.0]) },
        Face { paint: 5, cut: Cut::Window([4.0, 0.0, 4.0, 13.0]) },
        Face { paint: 5, cut: Cut::Window([8.0, 0.0, 4.0, 13.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 12.0, 13.0, 4.0]) },
        Face { paint: 5, cut: Cut::Window([12.0, 0.0, 4.0, 13.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 4.0, 13.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 13.0, 4.0]) },
        Face { paint: 6, cut: Cut::Window([4.0, 0.0, 4.0, 13.0]) },
        Face { paint: 6, cut: Cut::Window([8.0, 0.0, 4.0, 13.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 4.0, 13.0, 4.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 6.0, 8.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 9.0, 8.0, 3.0]) },
        Face { paint: 4, cut: Cut::Window([8.0, 6.0, 3.0, 8.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 8.0, 8.0, 8.0]) },
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 14.0, 14.0]) },
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 14.0, 14.0]) },
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 14.0, 5.0]) },
        Face { paint: 10, cut: Cut::Window([0.0, 5.0, 14.0, 5.0]) },
        Face { paint: 10, cut: Cut::Window([0.0, 10.0, 14.0, 5.0]) },
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 10.0, 10.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 14.0, 10.0, 2.0]) },
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 14.0, 14.0]) },
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 14.0, 14.0]) },
        Face { paint: 11, cut: Cut::Window([0.0, 10.0, 14.0, 4.0]) },
        Face { paint: 14, cut: Cut::Window([0.0, 0.0, 14.0, 4.0]) },
        Face { paint: 14, cut: Cut::Window([0.0, 4.0, 14.0, 4.0]) },
        Face { paint: 15, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 13.0, 9.0, 2.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 13.0, 10.0, 2.0]) },
        Face { paint: 14, cut: Cut::Window([0.0, 8.0, 14.0, 7.0]) },
        Face { paint: 15, cut: Cut::Window([0.0, 9.0, 14.0, 7.0]) },
        Face { paint: 16, cut: Cut::Window([0.0, 0.0, 12.0, 7.0]) },
        Face { paint: 16, cut: Cut::Window([0.0, 7.0, 14.0, 7.0]) },
        Face { paint: 17, cut: Cut::Window([0.0, 0.0, 14.0, 7.0]) },
        Face { paint: 17, cut: Cut::Window([0.0, 7.0, 12.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 15.0, 16.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([14.0, 0.0, 1.0, 16.0]) },
        Face { paint: 18, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 19, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 20, cut: Cut::Window([0.0, 0.0, 16.0, 8.0]) },
        Face { paint: 20, cut: Cut::Window([0.0, 8.0, 16.0, 8.0]) },
        Face { paint: 21, cut: Cut::Window([0.0, 0.0, 14.0, 8.0]) },
        Face { paint: 21, cut: Cut::Window([0.0, 8.0, 14.0, 8.0]) },
        Face { paint: 7, cut: Cut::Window([8.0, 8.0, 8.0, 8.0]) },
        Face { paint: 22, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) },
        Face { paint: 22, cut: Cut::Window([0.0, 8.0, 14.0, 8.0]) },
        Face { paint: 23, cut: Cut::Window([0.0, 0.0, 14.0, 8.0]) },
        Face { paint: 22, cut: Cut::Window([8.0, 0.0, 8.0, 8.0]) },
        Face { paint: 23, cut: Cut::Window([0.0, 8.0, 8.0, 8.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 9.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 9.0, 1.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([15.0, 0.0, 1.0, 8.0]) },
        Face { paint: 2, cut: Cut::Window([14.0, 0.0, 1.0, 13.0]) },
        Face { paint: 2, cut: Cut::Window([15.0, 0.0, 1.0, 13.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 15.0, 13.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 9.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 9.0, 1.0, 4.0]) },
        Face { paint: 6, cut: Cut::Window([12.0, 0.0, 4.0, 4.0]) },
        Face { paint: 24, cut: Cut::Window([12.0, 4.0, 4.0, 4.0]) },
        Face { paint: 23, cut: Cut::Window([8.0, 8.0, 8.0, 8.0]) },
        Face { paint: 11, cut: Cut::Window([10.0, 0.0, 3.0, 9.0]) },
        Face { paint: 11, cut: Cut::Window([13.0, 0.0, 3.0, 9.0]) },
        Face { paint: 25, cut: Cut::Window([0.0, 0.0, 9.0, 3.0]) },
        Face { paint: 15, cut: Cut::Window([10.0, 0.0, 3.0, 9.0]) },
        Face { paint: 15, cut: Cut::Window([13.0, 0.0, 3.0, 9.0]) },
        Face { paint: 25, cut: Cut::Window([0.0, 3.0, 9.0, 3.0]) },
        Face { paint: 17, cut: Cut::Window([12.0, 7.0, 3.0, 9.0]) },
        Face { paint: 25, cut: Cut::Window([9.0, 0.0, 3.0, 9.0]) },
        Face { paint: 25, cut: Cut::Window([0.0, 6.0, 9.0, 3.0]) },
        Face { paint: 26, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) },
        Face { paint: 3, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 8, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 8, cut: Cut::Window([0.0, 14.0, 9.0, 2.0]) },
        Face { paint: 27, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 10, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 27, cut: Cut::Window([0.0, 14.0, 9.0, 2.0]) },
        Face { paint: 28, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 13, cut: Cut::Window([14.0, 0.0, 2.0, 9.0]) },
        Face { paint: 11, cut: Cut::Window([0.0, 14.0, 9.0, 2.0]) },
        Face { paint: 26, cut: Cut::Window([8.0, 0.0, 8.0, 8.0]) },
        Face { paint: 26, cut: Cut::Window([0.0, 8.0, 8.0, 8.0]) },
    ],
    bones: &[
        Bone { name: "base", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 0.0, -6.0], to: [6.0, 6.0, 6.0], grow: 0.0, faces: [0, 65535, 1, 1, 1, 1] },
            Cube { from: [-4.0, 6.0, -4.0], to: [4.0, 9.0, 4.0], grow: 0.0, faces: [2, 65535, 3, 3, 3, 3] },
        ] },
        Bone { name: "pad0", parent: Some(0), pivot: [0.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 45.0, 0.0], cubes: &[
            Cube { from: [-7.0, 1.98, 6.0], to: [7.0, 2.02, 18.0], grow: 0.0, faces: [4, 4, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "root0", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.0, 6.0], to: [2.0, 3.0, 12.0], grow: 0.0, faces: [5, 65535, 6, 6, 7, 65535] },
        ] },
        Bone { name: "pad1", parent: Some(0), pivot: [0.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-16.0, 135.0, 0.0], cubes: &[
            Cube { from: [-7.0, 1.98, 6.0], to: [7.0, 2.02, 18.0], grow: 0.0, faces: [8, 8, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "root1", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.0, 6.0], to: [2.0, 3.0, 12.0], grow: 0.0, faces: [5, 65535, 6, 6, 7, 65535] },
        ] },
        Bone { name: "pad2", parent: Some(0), pivot: [0.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-7.0, 225.0, 0.0], cubes: &[
            Cube { from: [-7.0, 1.98, 6.0], to: [7.0, 2.02, 18.0], grow: 0.0, faces: [4, 4, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "root2", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 180.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.0, 6.0], to: [2.0, 3.0, 12.0], grow: 0.0, faces: [5, 65535, 6, 6, 7, 65535] },
        ] },
        Bone { name: "pad3", parent: Some(0), pivot: [0.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-13.0, 315.0, 0.0], cubes: &[
            Cube { from: [-7.0, 1.98, 6.0], to: [7.0, 2.02, 18.0], grow: 0.0, faces: [8, 8, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "root3", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 270.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.0, 6.0], to: [2.0, 3.0, 12.0], grow: 0.0, faces: [5, 65535, 6, 6, 7, 65535] },
        ] },
        Bone { name: "skull", parent: Some(0), pivot: [11.0, 0.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, 38.0, 10.0], cubes: &[
            Cube { from: [8.0, -1.0, 6.0], to: [14.0, 5.0, 12.0], grow: 0.0, faces: [9, 65535, 10, 10, 11, 10] },
        ] },
        Bone { name: "neck0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, -2.0, -1.0], to: [2.0, 2.0, 12.0], grow: 0.0, faces: [12, 13, 14, 14, 65535, 65535] },
            Cube { from: [-0.02, 2.0, 0.0], to: [0.02, 4.0, 11.0], grow: 0.0, faces: [65535, 65535, 15, 15, 65535, 65535] },
        ] },
        Bone { name: "neck1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, -2.0, -1.0], to: [2.0, 2.0, 12.0], grow: 0.0, faces: [16, 17, 18, 18, 65535, 65535] },
            Cube { from: [-0.02, 2.0, 0.0], to: [0.02, 4.0, 11.0], grow: 0.0, faces: [65535, 65535, 15, 15, 65535, 65535] },
        ] },
        Bone { name: "neck2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, -2.0, -1.0], to: [2.0, 2.0, 12.0], grow: 0.0, faces: [19, 20, 21, 21, 65535, 65535] },
            Cube { from: [-0.02, 2.0, 0.0], to: [0.02, 4.0, 11.0], grow: 0.0, faces: [65535, 65535, 15, 15, 65535, 65535] },
        ] },
        Bone { name: "neck3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, -2.0, -1.0], to: [2.0, 2.0, 12.0], grow: 0.0, faces: [22, 23, 24, 24, 65535, 65535] },
            Cube { from: [-0.02, 2.0, 0.0], to: [0.02, 4.0, 11.0], grow: 0.0, faces: [65535, 65535, 15, 15, 65535, 65535] },
        ] },
        Bone { name: "maw", parent: None, pivot: [0.0, 40.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 36.0, -4.0], to: [4.0, 44.0, -1.0], grow: 0.0, faces: [25, 26, 27, 27, 65535, 28] },
        ] },
        Bone { name: "jaw_up", parent: Some(14), pivot: [0.0, 40.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 40.0, -1.0], to: [7.0, 45.0, 13.0], grow: 0.0, faces: [29, 30, 31, 31, 32, 33] },
            Cube { from: [-5.0, 45.0, 1.0], to: [5.0, 47.0, 11.0], grow: 0.0, faces: [34, 65535, 35, 35, 35, 35] },
        ] },
        Bone { name: "jaw_low", parent: Some(14), pivot: [0.0, 40.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 36.0, -1.0], to: [7.0, 40.0, 13.0], grow: 0.0, faces: [36, 37, 38, 38, 39, 40] },
            Cube { from: [-5.0, 34.0, 1.0], to: [5.0, 36.0, 10.0], grow: 0.0, faces: [65535, 41, 42, 42, 43, 43] },
        ] },
        Bone { name: "up_front", parent: Some(15), pivot: [0.0, 40.0, 13.0], shift: [0.0, 0.0, 0.0], turn: [-16.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 33.0, 12.88], to: [7.0, 40.0, 12.92], grow: 0.0, faces: [65535, 65535, 65535, 65535, 44, 44] },
        ] },
        Bone { name: "up_right", parent: Some(15), pivot: [-7.0, 40.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [-6.92, 33.0, -1.0], to: [-6.88, 40.0, 13.0], grow: 0.0, faces: [65535, 65535, 45, 45, 65535, 65535] },
        ] },
        Bone { name: "up_left", parent: Some(15), pivot: [7.0, 40.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [6.88, 33.0, -1.0], to: [6.92, 40.0, 13.0], grow: 0.0, faces: [65535, 65535, 45, 45, 65535, 65535] },
        ] },
        Bone { name: "up_inner", parent: Some(15), pivot: [0.0, 40.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [14.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 33.0, 7.48], to: [6.0, 40.0, 7.52], grow: 0.0, faces: [65535, 65535, 65535, 65535, 46, 46] },
        ] },
        Bone { name: "low_front", parent: Some(16), pivot: [0.0, 40.0, 13.0], shift: [0.0, 0.0, 0.0], turn: [16.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 40.0, 12.88], to: [7.0, 47.0, 12.92], grow: 0.0, faces: [65535, 65535, 65535, 65535, 47, 47] },
        ] },
        Bone { name: "low_right", parent: Some(16), pivot: [-7.0, 40.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 14.0], cubes: &[
            Cube { from: [-6.92, 40.0, -1.0], to: [-6.88, 47.0, 13.0], grow: 0.0, faces: [65535, 65535, 48, 48, 65535, 65535] },
        ] },
        Bone { name: "low_left", parent: Some(16), pivot: [7.0, 40.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -14.0], cubes: &[
            Cube { from: [6.88, 40.0, -1.0], to: [6.92, 47.0, 13.0], grow: 0.0, faces: [65535, 65535, 48, 48, 65535, 65535] },
        ] },
        Bone { name: "low_inner", parent: Some(16), pivot: [0.0, 40.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [-14.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 40.0, 5.98], to: [6.0, 47.0, 6.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 49, 49] },
        ] },
        Bone { name: "collar", parent: Some(14), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 32.0, -3.5], to: [8.0, 48.0, -2.5], grow: 0.0, faces: [50, 50, 51, 51, 52, 53] },
        ] },
        Bone { name: "whorl0", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "petal0", parent: Some(26), pivot: [0.0, 48.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 47.98, -2.52], to: [8.0, 56.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 54, 55] },
        ] },
        Bone { name: "bend0", parent: Some(27), pivot: [0.0, 56.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 55.98, -2.52], to: [7.0, 64.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 56, 57] },
        ] },
        Bone { name: "tip0", parent: Some(28), pivot: [0.0, 64.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 63.98, -2.52], to: [4.0, 72.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 58, 59] },
        ] },
        Bone { name: "under0", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 45.0], cubes: &[
        ] },
        Bone { name: "sepal0", parent: Some(30), pivot: [0.0, 47.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 46.98, -3.62], to: [7.0, 55.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 60, 61] },
        ] },
        Bone { name: "point0", parent: Some(31), pivot: [0.0, 55.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 54.98, -3.62], to: [4.0, 63.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 62, 63] },
        ] },
        Bone { name: "whorl1", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 90.0], cubes: &[
        ] },
        Bone { name: "petal1", parent: Some(33), pivot: [0.0, 48.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 47.98, -2.52], to: [8.0, 56.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 54, 55] },
        ] },
        Bone { name: "bend1", parent: Some(34), pivot: [0.0, 56.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 55.98, -2.52], to: [7.0, 64.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 56, 57] },
        ] },
        Bone { name: "tip1", parent: Some(35), pivot: [0.0, 64.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 63.98, -2.52], to: [4.0, 72.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 58, 59] },
        ] },
        Bone { name: "under1", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 135.0], cubes: &[
        ] },
        Bone { name: "sepal1", parent: Some(37), pivot: [0.0, 47.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 46.98, -3.62], to: [7.0, 55.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 60, 61] },
        ] },
        Bone { name: "point1", parent: Some(38), pivot: [0.0, 55.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 54.98, -3.62], to: [4.0, 63.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 62, 63] },
        ] },
        Bone { name: "whorl2", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 180.0], cubes: &[
        ] },
        Bone { name: "petal2", parent: Some(40), pivot: [0.0, 48.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 47.98, -2.52], to: [8.0, 56.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 54, 55] },
        ] },
        Bone { name: "bend2", parent: Some(41), pivot: [0.0, 56.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 55.98, -2.52], to: [7.0, 64.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 56, 57] },
        ] },
        Bone { name: "tip2", parent: Some(42), pivot: [0.0, 64.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 63.98, -2.52], to: [4.0, 72.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 58, 59] },
        ] },
        Bone { name: "under2", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 225.0], cubes: &[
        ] },
        Bone { name: "sepal2", parent: Some(44), pivot: [0.0, 47.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 46.98, -3.62], to: [7.0, 55.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 60, 61] },
        ] },
        Bone { name: "point2", parent: Some(45), pivot: [0.0, 55.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 54.98, -3.62], to: [4.0, 63.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 62, 63] },
        ] },
        Bone { name: "whorl3", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 270.0], cubes: &[
        ] },
        Bone { name: "petal3", parent: Some(47), pivot: [0.0, 48.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 47.98, -2.52], to: [8.0, 56.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 54, 55] },
        ] },
        Bone { name: "bend3", parent: Some(48), pivot: [0.0, 56.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 55.98, -2.52], to: [7.0, 64.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 56, 57] },
        ] },
        Bone { name: "tip3", parent: Some(49), pivot: [0.0, 64.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 63.98, -2.52], to: [4.0, 72.02, -2.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 58, 59] },
        ] },
        Bone { name: "under3", parent: Some(25), pivot: [0.0, 40.0, -2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 315.0], cubes: &[
        ] },
        Bone { name: "sepal3", parent: Some(51), pivot: [0.0, 47.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 46.98, -3.62], to: [7.0, 55.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 60, 61] },
        ] },
        Bone { name: "point3", parent: Some(52), pivot: [0.0, 55.0, -3.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 54.98, -3.62], to: [4.0, 63.02, -3.58], grow: 0.0, faces: [65535, 65535, 65535, 65535, 62, 63] },
        ] },
        Bone { name: "lure", parent: Some(14), pivot: [0.0, 45.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 44.0, -3.5], to: [0.5, 52.0, -2.5], grow: 0.0, faces: [64, 65, 66, 66, 66, 66] },
            Cube { from: [-0.5, 51.0, -2.5], to: [0.5, 52.0, 10.5], grow: 0.0, faces: [67, 68, 69, 69, 65535, 65535] },
        ] },
        Bone { name: "twig", parent: Some(54), pivot: [0.0, 51.5, 10.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 51.0, 10.0], to: [0.5, 52.0, 23.0], grow: 0.0, faces: [67, 68, 69, 69, 70, 65535] },
        ] },
        Bone { name: "berries", parent: Some(55), pivot: [0.0, 51.5, 22.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 47.0, 22.0], to: [0.5, 51.0, 23.0], grow: 0.0, faces: [65535, 65535, 71, 71, 71, 71] },
            Cube { from: [-2.0, 43.0, 20.5], to: [2.0, 47.0, 24.5], grow: 0.0, faces: [72, 73, 73, 73, 73, 73] },
            Cube { from: [-4.0, 45.0, 22.48], to: [4.0, 53.0, 22.52], grow: 0.0, faces: [65535, 65535, 65535, 65535, 74, 74] },
        ] },
        Bone { name: "vine0_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [75, 76, 77, 77, 65535, 65535] },
        ] },
        Bone { name: "vine0_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [78, 79, 80, 80, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine0_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [81, 82, 83, 83, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine0_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine0_4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine0_5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine0_6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine0_7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine0_8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 8.0], to: [4.0, 0.02, 16.0], grow: 0.0, faces: [94, 94, 65535, 65535, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 8.0], to: [0.02, 4.0, 16.0], grow: 0.0, faces: [65535, 65535, 95, 95, 65535, 65535] },
        ] },
        Bone { name: "vine1_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [78, 79, 80, 80, 65535, 65535] },
        ] },
        Bone { name: "vine1_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [81, 82, 83, 83, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine1_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [75, 76, 77, 77, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine1_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine1_4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine1_5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine1_6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine1_7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine1_8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 8.0], to: [4.0, 0.02, 16.0], grow: 0.0, faces: [94, 94, 65535, 65535, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 8.0], to: [0.02, 4.0, 16.0], grow: 0.0, faces: [65535, 65535, 95, 95, 65535, 65535] },
        ] },
        Bone { name: "vine2_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [81, 82, 83, 83, 65535, 65535] },
        ] },
        Bone { name: "vine2_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [75, 76, 77, 77, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine2_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [78, 79, 80, 80, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine2_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine2_4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine2_5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine2_6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine2_7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine2_8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 8.0], to: [4.0, 0.02, 16.0], grow: 0.0, faces: [94, 94, 65535, 65535, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 8.0], to: [0.02, 4.0, 16.0], grow: 0.0, faces: [65535, 65535, 95, 95, 65535, 65535] },
        ] },
        Bone { name: "vine3_0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [75, 76, 77, 77, 65535, 65535] },
        ] },
        Bone { name: "vine3_1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [78, 79, 80, 80, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine3_2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -1.5, -0.5], to: [1.5, 1.5, 8.5], grow: 0.0, faces: [81, 82, 83, 83, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine3_3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine3_4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 84, 84, 65535, 65535] },
        ] },
        Bone { name: "vine3_5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [84, 84, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine3_6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [85, 86, 87, 87, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 0.0], to: [0.02, 4.0, 8.0], grow: 0.0, faces: [65535, 65535, 74, 74, 65535, 65535] },
        ] },
        Bone { name: "vine3_7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [88, 89, 90, 90, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 0.0], to: [4.0, 0.02, 8.0], grow: 0.0, faces: [74, 74, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "vine3_8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, -1.0, -0.5], to: [1.0, 1.0, 8.5], grow: 0.0, faces: [91, 92, 93, 93, 65535, 65535] },
            Cube { from: [-4.0, -0.02, 8.0], to: [4.0, 0.02, 16.0], grow: 0.0, faces: [94, 94, 65535, 65535, 65535, 65535] },
            Cube { from: [-0.02, -4.0, 8.0], to: [0.02, 4.0, 16.0], grow: 0.0, faces: [65535, 65535, 95, 95, 65535, 65535] },
        ] },
    ],
};
