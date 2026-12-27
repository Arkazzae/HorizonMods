use super::*;

pub static VINE_SNATCHER_GROUND: Model = Model {
    id: "vine_snatcher_ground",
    scale: 1.0,
    lift: 0.0,
    pace: 2.0,
    atlas: [3, 3],
    glow_atlas: None,
    skins: &["default", "honey", "rose"],
    quads: 570,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 4.0, looped: true },
        Clip { name: "hide", seconds: 6.0, looped: true },
        Clip { name: "reveal", seconds: 5.0, looped: false },
        Clip { name: "grab", seconds: 1.5, looped: false },
        Clip { name: "hold", seconds: 4.0, looped: true },
        Clip { name: "grow", seconds: 5.0, looped: false },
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
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 9.0, 6.0]) }, // ff_art166
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 5.0, 6.0]) }, // ff_art165
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 4.0, 6.0]) }, // ff_art164
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 12.0, 8.0]) }, // ff_art172
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art171
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 10.0, 9.0]) }, // ff_art167
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 10.0, 8.0]) }, // ff_art168
        Face { paint: 7, cut: Cut::Window([0.0, 0.0, 10.0, 3.0]) }, // ff_art169
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 2.0, 3.0]) }, // ff_art170
    ],
    bones: &[
        Bone { name: "growth", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "ground", parent: Some(0), pivot: [0.0, 22.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 180.0], cubes: &[
        ] },
        Bone { name: "root", parent: Some(1), pivot: [0.0, 44.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 41.0, -7.0], to: [7.0, 44.96, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.0, 42.02, -3.0], to: [12.0, 44.98, 3.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.0, 42.0, -10.0], to: [4.0, 45.0, 10.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-4.0, 38.0, -4.0], to: [4.0, 42.0, 4.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "stem0", parent: Some(2), pivot: [0.0, 39.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 33.7, -2.5], to: [2.5, 39.2, 2.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "stem1", parent: Some(3), pivot: [0.0, 34.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.48, 19.7, -2.48], to: [2.48, 34.2, 2.46], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.0, 26.0, -2.0], to: [-2.0, 28.0, 1.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-10.0, 24.0, -1.0], to: [-6.0, 27.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [2.0, 26.0, -2.0], to: [8.0, 28.0, 1.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [6.0, 24.0, -1.0], to: [10.0, 27.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "stem2", parent: Some(4), pivot: [0.0, 29.0, 0.0], shift: [0.0, -9.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 23.7, -2.5], to: [2.5, 29.2, 2.48], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "left_leaf", parent: Some(3), pivot: [2.0, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 12.0, -30.0], cubes: &[
            Cube { from: [-1.0, 36.0, -1.98], to: [5.0, 37.98, 1.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [2.0, 35.0, -2.0], to: [8.0, 38.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.0, 34.0, -1.0], to: [10.0, 37.0, 1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "right_leaf", parent: Some(3), pivot: [-2.0, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -12.0, 30.0], cubes: &[
            Cube { from: [-5.0, 36.0, -1.98], to: [1.0, 37.98, 1.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-8.0, 35.0, -2.0], to: [-2.0, 38.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-10.0, 34.0, -1.0], to: [-6.0, 37.0, 1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "head", parent: Some(5), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 19.0, -5.0], to: [5.0, 29.0, -2.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-7.0, 17.0, -2.0], to: [7.0, 31.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 3, 0] },
            Cube { from: [-5.0, 19.0, 1.0], to: [5.0, 29.0, 2.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "core", parent: Some(8), pivot: [0.0, 24.0, 2.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 22.0, 2.0], to: [2.0, 26.0, 6.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "axis0", parent: Some(8), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "petal0", parent: Some(10), pivot: [0.0, 30.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 28.5, 0.02], to: [6.0, 31.5, 9.94], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-5.0, 28.2, 6.02], to: [4.98, 28.98, 9.96], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.0, 26.52, 7.02], to: [-2.52, 28.5, 8.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.52, 26.52, 7.02], to: [4.0, 28.5, 8.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tip0", parent: Some(11), pivot: [0.0, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 28.75, 8.0], to: [4.5, 31.25, 13.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-3.0, 29.0, 14.0], to: [3.0, 31.0, 16.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 26.0, 12.0], to: [1.0, 29.0, 14.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "axis1", parent: Some(8), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 90.0], cubes: &[
        ] },
        Bone { name: "petal1", parent: Some(13), pivot: [0.0, 30.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 28.5, 0.0], to: [6.0, 31.5, 9.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-5.0, 28.2, 6.0], to: [5.0, 28.98, 10.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.0, 26.52, 7.02], to: [-2.52, 28.5, 8.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.5, 26.5, 7.0], to: [4.0, 28.5, 8.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tip1", parent: Some(14), pivot: [0.0, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 28.75, 8.0], to: [4.5, 31.25, 13.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-3.0, 29.0, 14.0], to: [3.0, 31.0, 16.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 26.0, 12.0], to: [1.0, 29.0, 14.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "axis2", parent: Some(8), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 180.0], cubes: &[
        ] },
        Bone { name: "petal2", parent: Some(16), pivot: [0.0, 30.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 28.5, 0.02], to: [6.0, 31.5, 9.94], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-4.98, 28.2, 6.02], to: [5.0, 28.98, 9.96], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.0, 26.52, 7.02], to: [-2.52, 28.5, 8.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.5, 26.5, 7.0], to: [4.0, 28.5, 8.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tip2", parent: Some(17), pivot: [0.0, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 28.75, 8.0], to: [4.5, 31.25, 13.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-3.0, 29.0, 14.0], to: [3.0, 31.0, 16.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 26.0, 12.0], to: [1.0, 29.0, 14.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "axis3", parent: Some(8), pivot: [0.0, 24.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 270.0], cubes: &[
        ] },
        Bone { name: "petal3", parent: Some(19), pivot: [0.0, 30.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 28.5, 0.0], to: [6.0, 31.5, 9.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-5.0, 28.2, 6.0], to: [5.0, 29.0, 10.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.0, 26.5, 7.0], to: [-2.5, 28.5, 8.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.5, 26.5, 7.0], to: [4.0, 28.5, 8.5], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "tip3", parent: Some(20), pivot: [0.0, 30.0, 9.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 28.75, 8.0], to: [4.5, 31.25, 13.98], grow: 0.0, faces: [5, 6, 1, 1, 7, 1] },
            Cube { from: [-3.0, 29.0, 14.0], to: [3.0, 31.0, 16.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 26.0, 12.0], to: [1.0, 29.0, 14.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "left_arm", parent: Some(2), pivot: [10.0, 42.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "work0l", parent: Some(22), pivot: [10.0, 42.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [8.5, 35.75, -3.5], to: [11.5, 42.25, -0.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work1l", parent: Some(23), pivot: [10.0, 36.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [8.52, 29.75, -3.48], to: [11.48, 36.25, -0.52], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [10.0, 31.0, -2.98], to: [14.0, 33.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [13.0, 32.0, -3.0], to: [15.0, 34.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "work2l", parent: Some(24), pivot: [10.0, 30.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [8.5, 23.75, -3.5], to: [11.5, 30.25, -0.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work3l", parent: Some(25), pivot: [10.0, 24.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [9.0, 17.75, -3.0], to: [11.0, 24.25, -1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [10.0, 19.0, -2.98], to: [14.0, 21.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [13.0, 20.0, -3.0], to: [15.0, 22.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "work4l", parent: Some(26), pivot: [10.0, 18.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [9.02, 11.75, -2.98], to: [10.98, 18.25, -1.02], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work5l", parent: Some(27), pivot: [10.0, 12.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [9.0, 5.75, -3.0], to: [11.0, 12.25, -1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [8.0, 5.0, -4.0], to: [12.0, 9.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [9.0, 3.02, -2.98], to: [11.0, 4.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [7.5, 3.0, -3.0], to: [9.5, 5.0, -1.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "right_arm", parent: Some(2), pivot: [-10.0, 42.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "work0p", parent: Some(29), pivot: [-10.0, 42.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.5, 35.75, -3.5], to: [-8.5, 42.25, -0.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work1p", parent: Some(30), pivot: [-10.0, 36.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.48, 29.75, -3.48], to: [-8.52, 36.25, -0.52], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-14.0, 31.0, -2.98], to: [-10.0, 33.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-15.0, 32.0, -3.0], to: [-13.0, 34.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "work2p", parent: Some(31), pivot: [-10.0, 30.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.5, 23.75, -3.5], to: [-8.5, 30.25, -0.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work3p", parent: Some(32), pivot: [-10.0, 24.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.0, 17.75, -3.0], to: [-9.0, 24.25, -1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-14.0, 19.0, -2.98], to: [-10.0, 21.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-15.0, 20.0, -3.0], to: [-13.0, 22.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "work4p", parent: Some(33), pivot: [-10.0, 18.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.98, 11.75, -2.98], to: [-9.02, 18.25, -1.02], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "work5p", parent: Some(34), pivot: [-10.0, 12.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-11.0, 5.75, -3.0], to: [-9.0, 12.25, -1.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-12.0, 5.0, -4.0], to: [-8.0, 9.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-11.0, 3.02, -2.98], to: [-9.0, 4.98, -1.02], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-9.5, 3.0, -3.0], to: [-7.5, 5.0, -1.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "left_rear", parent: Some(2), pivot: [7.0, 43.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [14.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "rear0l", parent: Some(36), pivot: [7.0, 43.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.65, 37.7, -4.35], to: [8.35, 43.25, -1.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear1l", parent: Some(37), pivot: [7.0, 38.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.67, 32.7, -4.33], to: [8.33, 38.25, -1.67], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear2l", parent: Some(38), pivot: [7.0, 33.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.65, 27.7, -4.35], to: [8.35, 33.25, -1.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.0, 30.0, -5.0], to: [9.0, 33.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "rear3l", parent: Some(39), pivot: [7.0, 28.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.0, 22.7, -4.0], to: [8.0, 28.25, -2.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear4l", parent: Some(40), pivot: [7.0, 23.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.02, 17.7, -3.98], to: [7.98, 23.25, -2.02], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.0, 20.0, -5.0], to: [9.0, 23.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "rear5l", parent: Some(41), pivot: [7.0, 18.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.0, 12.7, -4.0], to: [8.0, 18.25, -2.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [5.0, 12.0, -5.0], to: [9.0, 16.0, -1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.0, 10.0, -4.0], to: [8.0, 12.0, -2.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "right_rear", parent: Some(2), pivot: [-7.0, 43.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [14.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "rear0p", parent: Some(43), pivot: [-7.0, 43.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.35, 37.7, -4.35], to: [-5.65, 43.25, -1.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear1p", parent: Some(44), pivot: [-7.0, 38.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.33, 32.7, -4.33], to: [-5.67, 38.25, -1.67], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear2p", parent: Some(45), pivot: [-7.0, 33.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.35, 27.7, -4.35], to: [-5.65, 33.25, -1.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-9.0, 30.0, -5.0], to: [-5.0, 33.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "rear3p", parent: Some(46), pivot: [-7.0, 28.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 22.7, -4.0], to: [-6.0, 28.25, -2.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "rear4p", parent: Some(47), pivot: [-7.0, 23.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.98, 17.7, -3.98], to: [-6.02, 23.25, -2.02], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-9.0, 20.0, -5.0], to: [-5.0, 23.0, -1.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "rear5p", parent: Some(48), pivot: [-7.0, 18.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 12.7, -4.0], to: [-6.0, 18.25, -2.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-9.0, 12.0, -5.0], to: [-5.0, 16.0, -1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.0, 10.0, -4.0], to: [-6.0, 12.0, -2.0], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
    ],
};
