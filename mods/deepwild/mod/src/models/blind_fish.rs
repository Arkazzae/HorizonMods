// Written by design/underground-ocean/catfish.mjs.
use super::*;
pub static BLIND_FISH: Model = Model {
    id: "blind_fish",
    scale: 1.0, lift: 0.0, pace: 2.0,
    atlas: [1, 1], glow_atlas: None,
    skins: &["default"], quads: 26,
    options: &[],
    clips: &[
        Clip { name: "swim", seconds: 0.6, looped: true },
        Clip { name: "rest", seconds: 2.4, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 3.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([3.0, 0.0, 3.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([6.0, 0.0, 6.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 0.0, 3.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([6.0, 4.0, 3.0, 4.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 4.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([11.0, 4.0, 2.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([13.0, 4.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 6.0, 3.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([3.0, 6.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 6.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([11.0, 7.0, 3.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 7.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 8.0, 2.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([5.0, 8.0, 4.0, 5.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "body", parent: Some(0), pivot: [0.0, 0.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, -2.0, -2.0], to: [1.5, 2.0, 4.0], grow: 0.0, faces: [0, 1, 2, 2, 3, 4] },
            Cube { from: [-1.0, -1.0, 4.0], to: [1.0, 1.5, 6.0], grow: 0.0, faces: [5, 6, 7, 7, 7, 7] },
            Cube { from: [-0.02, 2.0, -1.0], to: [0.02, 4.0, 2.0], grow: 0.0, faces: [65535, 65535, 8, 8, 65535, 65535] },
        ] },
        Bone { name: "tail", parent: Some(1), pivot: [0.0, 0.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.75, -1.0, -5.0], to: [0.75, 1.5, -2.0], grow: 0.0, faces: [9, 10, 11, 11, 12, 13] },
            Cube { from: [-0.02, -2.0, -9.0], to: [0.02, 3.0, -5.0], grow: 0.0, faces: [65535, 65535, 14, 14, 65535, 65535] },
        ] },
        Bone { name: "fin_l", parent: Some(1), pivot: [1.5, -0.5, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 30.0, 0.0], cubes: &[
            Cube { from: [1.5, -0.52, 0.0], to: [4.5, -0.48, 2.0], grow: 0.0, faces: [8, 8, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "fin_r", parent: Some(1), pivot: [-1.5, -0.5, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -30.0, 0.0], cubes: &[
            Cube { from: [-4.5, -0.52, 0.0], to: [-1.5, -0.48, 2.0], grow: 0.0, faces: [8, 8, 65535, 65535, 65535, 65535] },
        ] },
    ],
};
