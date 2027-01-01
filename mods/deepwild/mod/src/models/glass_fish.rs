// Written by design/underground-ocean/glass.mjs.
use super::*;
pub static GLASS_FISH: Model = Model {
    id: "glass_fish",
    scale: 1.0, lift: 0.15, pace: 2.0,
    atlas: [2, 1], glow_atlas: None,
    skins: &["default"], quads: 41,
    options: &[],
    clips: &[
        Clip { name: "swim", seconds: 1.6, looped: true },
        Clip { name: "rest", seconds: 1.6, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 10.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 0.0, 1.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([11.0, 0.0, 1.0, 3.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 0.0, 3.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([15.0, 0.0, 1.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([12.0, 2.0, 2.0, 11.0]) },
        Face { paint: 0, cut: Cut::Window([14.0, 2.0, 2.0, 11.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 5.0, 11.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 11.0, 6.0]) },
        Face { paint: 1, cut: Cut::Window([11.0, 0.0, 2.0, 6.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 11.0, 3.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([3.0, 11.0, 8.0, 2.0]) },
        Face { paint: 0, cut: Cut::Window([0.0, 13.0, 4.0, 3.0]) },
        Face { paint: 1, cut: Cut::Window([13.0, 0.0, 2.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([13.0, 4.0, 2.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([0.0, 6.0, 4.0, 4.0]) },
        Face { paint: 1, cut: Cut::Window([4.0, 6.0, 5.0, 8.0]) },
        Face { paint: 0, cut: Cut::Window([11.0, 3.0, 1.0, 5.0]) },
        Face { paint: 0, cut: Cut::Window([4.0, 13.0, 5.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([10.0, 3.0, 1.0, 1.0]) },
        Face { paint: 0, cut: Cut::Window([9.0, 13.0, 3.0, 2.0]) },
    ],
    bones: &[
        Bone { name: "root", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "body", parent: Some(0), pivot: [0.0, 0.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.02, -2.0, -3.0], to: [0.02, 3.0, 7.0], grow: 0.0, faces: [65535, 65535, 0, 0, 65535, 65535] },
            Cube { from: [-0.5, -1.5, 2.0], to: [0.5, 0.5, 5.0], grow: 0.0, faces: [1, 2, 3, 3, 4, 4] },
            Cube { from: [-1.0, -3.0, -3.0], to: [1.0, 3.0, 8.0], grow: 0.0, faces: [5, 6, 7, 8, 9, 65535] },
            Cube { from: [-0.02, 3.0, 1.0], to: [0.02, 5.0, 4.0], grow: 0.0, faces: [65535, 65535, 10, 10, 65535, 65535] },
        ] },
        Bone { name: "hem", parent: Some(1), pivot: [0.0, -3.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.02, -5.0, -5.0], to: [0.02, -3.0, 3.0], grow: 0.0, faces: [65535, 65535, 11, 11, 65535, 65535] },
        ] },
        Bone { name: "tail", parent: Some(1), pivot: [0.0, 0.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.02, -1.0, -7.0], to: [0.02, 2.0, -3.0], grow: 0.0, faces: [65535, 65535, 12, 12, 65535, 65535] },
            Cube { from: [-0.75, -2.0, -7.0], to: [0.75, 2.0, -3.0], grow: 0.0, faces: [13, 14, 15, 15, 65535, 65535] },
        ] },
        Bone { name: "fan", parent: Some(3), pivot: [0.0, 0.0, -7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.02, -4.0, -12.0], to: [0.02, 4.0, -7.0], grow: 0.0, faces: [65535, 65535, 16, 16, 65535, 65535] },
        ] },
        Bone { name: "feeler_l", parent: Some(1), pivot: [0.8, 0.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [-12.0, 26.0, 0.0], cubes: &[
            Cube { from: [0.55, -0.25, 8.0], to: [1.05, 0.25, 13.0], grow: 0.0, faces: [17, 17, 18, 18, 19, 19] },
        ] },
        Bone { name: "fin_l", parent: Some(1), pivot: [1.0, -1.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 30.0, 0.0], cubes: &[
            Cube { from: [1.0, -1.02, 2.0], to: [4.0, -0.98, 4.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "feeler_r", parent: Some(1), pivot: [-0.8, 0.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [-12.0, -26.0, 0.0], cubes: &[
            Cube { from: [-1.05, -0.25, 8.0], to: [-0.55, 0.25, 13.0], grow: 0.0, faces: [17, 17, 18, 18, 19, 19] },
        ] },
        Bone { name: "fin_r", parent: Some(1), pivot: [-1.0, -1.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -30.0, 0.0], cubes: &[
            Cube { from: [-4.0, -1.02, 2.0], to: [-1.0, -0.98, 4.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
    ],
};
