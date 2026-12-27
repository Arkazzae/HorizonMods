use super::*;

pub static NARWHAL: Model = Model {
    id: "narwhal",
    scale: 0.69,
    lift: 0.12,
    pace: 2.55,
    atlas: [4, 4],
    glow_atlas: Some([1, 1]),
    skins: &["default", "silver", "blue"],
    quads: 260,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 3.0, looped: true },
        Clip { name: "walk", seconds: 3.0, looped: true },
        Clip { name: "attack", seconds: 1.2, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Whole }, // narwal_grzbiet
        Face { paint: 1, cut: Cut::Tiled }, // narwal_brzuch
        Face { paint: 2, cut: Cut::Whole }, // narwal_bok_czysty
        Face { paint: 3, cut: Cut::Tiled }, // narwal_pletwa
        Face { paint: 4, cut: Cut::Whole }, // narwal_glowa
        Face { paint: 5, cut: Cut::Tiled }, // narwal_czaszka
        Face { paint: 6, cut: Cut::Tiled }, // oko_lod
        Face { paint: 7, cut: Cut::Tiled }, // zab
        Face { paint: 8, cut: Cut::Whole }, // narwal_kiel_gora
        Face { paint: 9, cut: Cut::Whole }, // narwal_kiel
        Face { paint: 10, cut: Cut::Whole }, // narwal_pletwa
        Face { paint: 11, cut: Cut::Whole }, // narwal_ogon0
        Face { paint: 12, cut: Cut::Whole }, // narwal_ogon1
        Face { paint: 13, cut: Cut::Whole }, // narwal_ogon2
        Face { paint: 14, cut: Cut::Whole }, // narwal_ogon3
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 9.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 1.0, -15.0], to: [8.0, 16.0, 9.0], grow: 0.0, faces: [0, 1, 2, 2, 2, 2] },
            Cube { from: [-6.6, -0.4, -13.0], to: [6.6, 3.0, 8.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 15.6, -8.0], to: [1.0, 20.0, 0.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 8.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 2.0, 7.0], to: [7.0, 14.6, 17.0], grow: 0.0, faces: [0, 1, 4, 4, 4, 4] },
            Cube { from: [-5.6, 4.02, 16.0], to: [5.6, 12.6, 21.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.3, 4.0, 12.0], to: [-4.0, 9.98, 17.4], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-7.5, 7.6, 13.0], to: [-6.0, 10.0, 15.6], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [6.0, 7.6, 13.0], to: [7.5, 10.0, 15.6], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-5.1, 3.0, 19.9], to: [-4.1, 4.2, 20.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.85, 2.2, 20.15], to: [-4.35, 3.0, 20.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.8, 2.4, 19.9], to: [-1.8, 4.2, 20.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.55, 1.2, 20.15], to: [-2.05, 2.4, 20.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.48, 3.0, 19.9], to: [0.48, 4.2, 20.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.25, 2.2, 20.15], to: [0.25, 3.0, 20.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.8, 2.4, 19.9], to: [2.8, 4.2, 20.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [2.05, 1.2, 20.15], to: [2.55, 2.4, 20.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [4.1, 3.0, 19.9], to: [5.1, 4.2, 20.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [4.35, 2.2, 20.15], to: [4.85, 3.0, 20.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.4, 9.6, 20.0], to: [1.4, 12.4, 34.0], grow: 0.0, faces: [8, 8, 9, 9, 5, 9] },
            Cube { from: [-1.0, 10.0, 34.0], to: [1.0, 12.0, 48.0], grow: 0.0, faces: [8, 8, 9, 9, 5, 9] },
            Cube { from: [-0.5, 10.4, 48.0], to: [0.5, 11.4, 58.0], grow: 0.0, faces: [8, 8, 9, 9, 5, 9] },
        ] },
        Bone { name: "jaw", parent: Some(1), pivot: [0.0, 3.6, 10.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 1.0, 10.0], to: [5.0, 3.6, 20.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-4.7, 3.4, 18.9], to: [-3.7, 4.96, 19.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.45, 4.96, 19.15], to: [-3.95, 6.0, 19.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.6, 3.4, 18.9], to: [-1.6, 4.36, 19.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.35, 4.36, 19.15], to: [-1.85, 5.0, 19.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.5, 3.4, 18.9], to: [0.5, 4.96, 19.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.25, 4.96, 19.15], to: [0.25, 6.0, 19.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.6, 3.4, 18.9], to: [2.6, 4.36, 19.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.85, 4.36, 19.15], to: [2.35, 5.0, 19.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.7, 3.4, 18.9], to: [4.7, 4.96, 19.9], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.95, 4.96, 19.15], to: [4.45, 6.0, 19.65], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "fin_left", parent: Some(0), pivot: [7.6, 4.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 24.0, -22.0], cubes: &[
            Cube { from: [7.0, 3.2, -3.0], to: [17.0, 4.8, 3.0], grow: 0.0, faces: [10, 1, 3, 3, 3, 3] },
        ] },
        Bone { name: "fin_right", parent: Some(0), pivot: [-7.6, 4.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -24.0, 22.0], cubes: &[
            Cube { from: [-17.0, 3.2, -3.0], to: [-7.0, 4.8, 3.0], grow: 0.0, faces: [10, 1, 3, 3, 3, 3] },
        ] },
        Bone { name: "harpoon", parent: Some(0), pivot: [3.0, 15.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, 0.0, -18.0], cubes: &[
        ] },
        Bone { name: "tail0", parent: Some(0), pivot: [0.0, 9.0, -14.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.4, 2.6, -23.6], to: [6.4, 14.76, -13.4], grow: 0.0, faces: [0, 1, 11, 11, 11, 11] },
        ] },
        Bone { name: "tail1", parent: Some(6), pivot: [0.0, 9.0, -23.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.1, 3.9, -32.6], to: [5.1, 13.59, -22.4], grow: 0.0, faces: [0, 1, 12, 12, 12, 12] },
            Cube { from: [-5.25, 4.4, -29.0], to: [5.25, 12.99, -26.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail2", parent: Some(7), pivot: [0.0, 9.0, -32.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.8, 5.2, -41.6], to: [3.8, 12.42, -31.4], grow: 0.0, faces: [0, 1, 13, 13, 13, 13] },
        ] },
        Bone { name: "tail3", parent: Some(8), pivot: [0.0, 9.0, -41.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 6.5, -50.6], to: [2.5, 11.25, -40.4], grow: 0.0, faces: [0, 1, 14, 14, 14, 14] },
        ] },
        Bone { name: "fin_tail", parent: Some(9), pivot: [0.0, 9.0, -50.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.0, 8.2, -57.0], to: [11.0, 9.8, -49.0], grow: 0.0, faces: [10, 1, 3, 3, 3, 3] },
            Cube { from: [-13.0, 8.4, -61.0], to: [-5.0, 9.6, -55.0], grow: 0.0, faces: [10, 1, 3, 3, 3, 3] },
            Cube { from: [5.0, 8.4, -61.0], to: [13.0, 9.6, -55.0], grow: 0.0, faces: [10, 1, 3, 3, 3, 3] },
        ] },
    ],
};
