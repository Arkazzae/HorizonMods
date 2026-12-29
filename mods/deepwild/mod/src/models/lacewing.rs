// Written by design/hidden-oasis/lacewing.mjs.
use super::*;
pub static LACEWING: Model = Model {
    id: "lacewing",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [4, 1], glow_atlas: Some([3, 1]),
    skins: &["default","red"], quads: 86,
    options: &[],
    clips: &[
        Clip { name: "fly", seconds: 0.4, looped: true },
        Clip { name: "idle", seconds: 3.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Shine { tile: 0, level: 9 } },
        Paint { tile: Some(2), game: None, glow: Glow::Shine { tile: 1, level: 9 } },
        Paint { tile: Some(3), game: None, glow: Glow::Shine { tile: 2, level: 9 } },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 4.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([4.0, 0.0, 4.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([8.0, 0.0, 5.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([8.0, 4.0, 4.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 0.0, 2.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 4.0, 2.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 5.0, 4.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 4.0, 2.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([4.0, 5.0, 4.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 6.0, 4.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([4.0, 8.0, 3.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([7.0, 8.0, 4.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 5.0, 2.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([11.0, 8.0, 2.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 11.0, 6.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 9.0, 2.0, 2.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 2.0, 7.0]) },
        Face { paint: 1, cut: Cut::Window([2.0, 0.0, 2.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 13.0, 7.0, 2.0]) },
        Face { paint: 2, cut: Cut::Window([0.0, 7.0, 16.0, 7.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 16.0, 7.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 8.0, 1.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([6.0, 11.0, 5.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 1.0, 1.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([2.0, 9.0, 2.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 3.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([2.0, 10.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 11.0, 1.0, 3.0]) },
        Face { paint: 3, cut: Cut::Window([0.0, 7.0, 16.0, 7.0]) },
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 16.0, 7.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "body", parent: Some(0), pivot: [0.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, -2.0], to: [2.0, 7.0, 3.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 3] },
            Cube { from: [-1.0, 7.0, -2.0], to: [1.0, 8.0, 2.0], grow: 0.0, faces: [4, 5, 6, 6, 7, 7] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 5.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 4.0, 3.0], to: [2.0, 7.0, 6.0], grow: 0.0, faces: [8, 9, 10, 10, 11, 9] },
        ] },
        Bone { name: "tail_1", parent: Some(1), pivot: [0.0, 5.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -8.0], to: [1.0, 6.0, -2.0], grow: 0.0, faces: [12, 13, 14, 14, 15, 15] },
        ] },
        Bone { name: "tail_2", parent: Some(3), pivot: [0.0, 5.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -15.0], to: [1.0, 6.0, -8.0], grow: 0.0, faces: [16, 17, 18, 18, 15, 15] },
        ] },
        Bone { name: "fore_l", parent: Some(1), pivot: [1.0, 7.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -8.0, 0.0], cubes: &[
            Cube { from: [1.0, 6.98, -4.0], to: [17.0, 7.02, 3.0], grow: 0.0, faces: [19, 19, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "hind_l", parent: Some(1), pivot: [1.0, 6.6, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 16.0, 0.0], cubes: &[
            Cube { from: [1.0, 6.58, -7.0], to: [17.0, 6.62, 0.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "feeler_l", parent: Some(2), pivot: [1.5, 7.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, 26.0, 0.0], cubes: &[
            Cube { from: [1.0, 6.5, 5.0], to: [2.0, 7.5, 10.0], grow: 0.0, faces: [21, 21, 22, 22, 23, 23] },
            Cube { from: [1.0, 6.5, 10.0], to: [2.0, 7.5, 12.0], grow: 0.0, faces: [24, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "leg_l0", parent: Some(1), pivot: [1.5, 3.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 24.0], cubes: &[
            Cube { from: [1.0, 0.0, 2.0], to: [2.0, 3.0, 3.0], grow: 0.0, faces: [27, 27, 28, 28, 28, 28] },
        ] },
        Bone { name: "leg_l1", parent: Some(1), pivot: [1.5, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 24.0], cubes: &[
            Cube { from: [1.0, 0.0, 0.0], to: [2.0, 3.0, 1.0], grow: 0.0, faces: [27, 27, 28, 28, 28, 28] },
        ] },
        Bone { name: "fore_r", parent: Some(1), pivot: [-1.0, 7.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 8.0, 0.0], cubes: &[
            Cube { from: [-17.0, 6.98, -4.0], to: [-1.0, 7.02, 3.0], grow: 0.0, faces: [29, 29, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "hind_r", parent: Some(1), pivot: [-1.0, 6.6, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -16.0, 0.0], cubes: &[
            Cube { from: [-17.0, 6.58, -7.0], to: [-1.0, 6.62, 0.0], grow: 0.0, faces: [30, 30, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "feeler_r", parent: Some(2), pivot: [-1.5, 7.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, -26.0, 0.0], cubes: &[
            Cube { from: [-2.0, 6.5, 5.0], to: [-1.0, 7.5, 10.0], grow: 0.0, faces: [21, 21, 22, 22, 23, 23] },
            Cube { from: [-2.0, 6.5, 10.0], to: [-1.0, 7.5, 12.0], grow: 0.0, faces: [24, 24, 25, 25, 26, 26] },
        ] },
        Bone { name: "leg_r0", parent: Some(1), pivot: [-1.5, 3.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -24.0], cubes: &[
            Cube { from: [-2.0, 0.0, 2.0], to: [-1.0, 3.0, 3.0], grow: 0.0, faces: [27, 27, 28, 28, 28, 28] },
        ] },
        Bone { name: "leg_r1", parent: Some(1), pivot: [-1.5, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -24.0], cubes: &[
            Cube { from: [-2.0, 0.0, 0.0], to: [-1.0, 3.0, 1.0], grow: 0.0, faces: [27, 27, 28, 28, 28, 28] },
        ] },
    ],
};
