// Written by design/storm-caves/frizzle.mjs.
use super::*;
pub static FRIZZLE: Model = Model {
    id: "frizzle",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 3], glow_atlas: Some([1, 1]),
    skins: &["default","charged"], quads: 70,
    options: &[],
    clips: &[
        Clip { name: "idle", seconds: 4.0, looped: true },
        Clip { name: "walk", seconds: 0.5, looped: true },
        Clip { name: "dash", seconds: 0.4, looped: true },
        Clip { name: "rub", seconds: 3.0, looped: false },
        Clip { name: "charged", seconds: 2.0, looped: true },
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
        Paint { tile: Some(0), game: None, glow: Glow::Shine { tile: 0, level: 13 } },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 10.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 10.0, 10.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) },
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 0.0, 4.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 1.0, 4.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 0.0, 1.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 2.0, 4.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 5.0, 4.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 3.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 6.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 8.0, 3.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 9.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 1.0, 1.0, 1.0]) },
        Face { paint: 1, cut: Cut::Window([10.0, 0.0, 1.0, 8.0]) },
        Face { paint: 1, cut: Cut::Window([11.0, 0.0, 1.0, 8.0]) },
        Face { paint: 9, cut: Cut::Window([0.0, 10.0, 2.0, 2.0]) },
        Face { paint: 9, cut: Cut::Window([2.0, 10.0, 2.0, 2.0]) },
        Face { paint: 9, cut: Cut::Window([4.0, 10.0, 2.0, 3.0]) },
        Face { paint: 9, cut: Cut::Window([6.0, 10.0, 5.0, 6.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "body", parent: Some(0), pivot: [0.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 2.0, -5.0], to: [5.0, 11.0, 5.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 4] },
        ] },
        Bone { name: "fuzz_a", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, -1.5, 3.98], to: [8.0, 14.5, 4.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 5, 5] },
        ] },
        Bone { name: "fuzz_b", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, -1.5, -0.02], to: [8.0, 14.5, 0.02], grow: 0.0, faces: [65535, 65535, 65535, 65535, 6, 6] },
        ] },
        Bone { name: "fuzz_c", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, -1.5, -4.02], to: [8.0, 14.5, -3.98], grow: 0.0, faces: [65535, 65535, 65535, 65535, 5, 5] },
        ] },
        Bone { name: "fuzz_d", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.98, -1.5, -8.0], to: [4.02, 14.5, 8.0], grow: 0.0, faces: [65535, 65535, 7, 7, 65535, 65535] },
        ] },
        Bone { name: "fuzz_e", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.02, -1.5, -8.0], to: [0.02, 14.5, 8.0], grow: 0.0, faces: [65535, 65535, 8, 8, 65535, 65535] },
        ] },
        Bone { name: "fuzz_f", parent: Some(1), pivot: [0.0, 6.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.02, -1.5, -8.0], to: [-3.98, 14.5, 8.0], grow: 0.0, faces: [65535, 65535, 7, 7, 65535, 65535] },
        ] },
        Bone { name: "ear_l", parent: Some(1), pivot: [4.0, 10.0, 1.5], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, -14.0], cubes: &[
            Cube { from: [2.0, 10.5, 1.0], to: [6.0, 13.5, 2.0], grow: 0.0, faces: [9, 10, 11, 11, 12, 13] },
        ] },
        Bone { name: "fore_l", parent: Some(0), pivot: [2.5, 2.5, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.5, 0.0, 2.0], to: [3.5, 2.0, 5.0], grow: 0.0, faces: [14, 15, 16, 16, 17, 17] },
        ] },
        Bone { name: "hind_l", parent: Some(0), pivot: [2.5, 2.5, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.5, 0.0, -4.0], to: [3.5, 2.0, -1.0], grow: 0.0, faces: [14, 15, 16, 16, 17, 17] },
        ] },
        Bone { name: "ear_r", parent: Some(1), pivot: [-4.0, 10.0, 1.5], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, 14.0], cubes: &[
            Cube { from: [-6.0, 10.5, 1.0], to: [-2.0, 13.5, 2.0], grow: 0.0, faces: [9, 10, 11, 11, 12, 13] },
        ] },
        Bone { name: "fore_r", parent: Some(0), pivot: [-2.5, 2.5, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 0.0, 2.0], to: [-1.5, 2.0, 5.0], grow: 0.0, faces: [14, 15, 16, 16, 17, 17] },
        ] },
        Bone { name: "hind_r", parent: Some(0), pivot: [-2.5, 2.5, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 0.0, -4.0], to: [-1.5, 2.0, -1.0], grow: 0.0, faces: [14, 15, 16, 16, 17, 17] },
        ] },
        Bone { name: "tail", parent: Some(1), pivot: [0.0, 8.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [-18.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 7.5, -6.0], to: [0.5, 15.5, -5.0], grow: 0.0, faces: [18, 19, 20, 21, 21, 21] },
        ] },
        Bone { name: "tuft", parent: Some(14), pivot: [0.0, 15.5, -5.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 15.0, -6.5], to: [1.0, 18.0, -4.5], grow: 0.0, faces: [22, 23, 24, 24, 24, 24] },
            Cube { from: [-2.5, 14.0, -5.52], to: [2.5, 20.0, -5.48], grow: 0.0, faces: [65535, 65535, 65535, 65535, 25, 25] },
            Cube { from: [-0.02, 14.0, -8.0], to: [0.02, 20.0, -3.0], grow: 0.0, faces: [65535, 65535, 25, 25, 65535, 65535] },
        ] },
    ],
};
