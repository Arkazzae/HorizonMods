use crate::*;

pub static KRAMPUS: Model = Model {
    id: "krampus",
    scale: 1.0,
    lift: 0.0,
    pace: 2.45,
    atlas: [1, 1],
    glow_atlas: Some([2, 1]),
    skins: &["default"],
    quads: 570,
    options: &[
        Choice { name: "basket", on: true, bones: &[21, 22] },
        Choice { name: "sack", on: false, bones: &[23, 24, 25, 26, 27, 28] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 4.0, looped: true },
        Clip { name: "walk", seconds: 1.2, looped: true },
        Clip { name: "notice", seconds: 5.0, looped: false },
        Clip { name: "call", seconds: 5.8, looped: false },
        Clip { name: "chase", seconds: 1.2, looped: true },
        Clip { name: "attack", seconds: 3.0, looped: false },
        Clip { name: "door", seconds: 8.0, looped: true },
        Clip { name: "stare", seconds: 4.0, looped: true },
        Clip { name: "cringe", seconds: 4.0, looped: true },
        Clip { name: "listen", seconds: 4.0, looped: true },
        Clip { name: "fit", seconds: 2.0, looped: false },
        Clip { name: "hurt", seconds: 1.2, looped: false },
        Clip { name: "die", seconds: 10.4, looped: false },
    ],
    paints: &[
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: None, game: None, glow: Glow::Full(1) },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // kw_otchlan
        Face { paint: 1, cut: Cut::Tiled }, // kw_punkt
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "strip0", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.3, 0.04, -3.16], to: [-0.15, 6.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.15, 0.04, -3.16], to: [6.3, 6.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip1", parent: Some(0), pivot: [0.0, 9.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.3, 6.0, -3.16], to: [-0.15, 13.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.15, 6.0, -3.16], to: [6.3, 13.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip2", parent: Some(0), pivot: [0.0, 16.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.3, 13.0, -3.16], to: [-0.15, 19.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.15, 13.0, -3.16], to: [6.3, 19.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip3", parent: Some(0), pivot: [0.0, 22.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.46, 19.0, -3.16], to: [6.46, 25.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip4", parent: Some(0), pivot: [0.0, 28.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.46, 25.0, -3.16], to: [6.46, 31.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip5", parent: Some(0), pivot: [0.0, 34.5, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.43, 31.03, -3.13], to: [6.43, 37.93, 3.13], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_left", parent: Some(6), pivot: [9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 3.5], cubes: &[
            Cube { from: [6.8, 31.0, -3.16], to: [13.0, 38.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_right", parent: Some(6), pivot: [-9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -3.5], cubes: &[
            Cube { from: [-13.0, 31.0, -3.16], to: [-6.8, 38.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_left", parent: Some(5), pivot: [9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 3.5], cubes: &[
            Cube { from: [6.8, 25.0, -3.16], to: [13.0, 31.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_right", parent: Some(5), pivot: [-9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -3.5], cubes: &[
            Cube { from: [-13.0, 25.0, -3.16], to: [-6.8, 31.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hand_left", parent: Some(4), pivot: [9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 3.5], cubes: &[
            Cube { from: [6.8, 19.0, -3.16], to: [13.0, 25.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hand_right", parent: Some(4), pivot: [-9.8, 37.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -3.5], cubes: &[
            Cube { from: [-13.0, 19.0, -3.16], to: [-6.8, 25.0, 3.16], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 38.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "strip6", parent: Some(13), pivot: [0.0, 40.25, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.46, 38.04, -6.46], to: [6.46, 42.5, 6.46], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip7", parent: Some(13), pivot: [0.0, 44.75, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.46, 42.5, -6.46], to: [6.46, 47.0, 6.46], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "strip8", parent: Some(13), pivot: [0.0, 49.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.46, 47.0, -6.46], to: [6.46, 50.96, 6.46], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "horn_left", parent: Some(16), pivot: [4.0, 50.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 49.0, 0.0], to: [6.4, 53.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.8, 52.0, 0.0], to: [7.6, 55.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.4, 54.6, 0.0], to: [8.6, 58.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [7.4, 57.6, 0.0], to: [8.8, 61.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [7.4, 60.8, 0.0], to: [8.0, 64.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "horn_right", parent: Some(16), pivot: [-4.0, 50.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.4, 49.0, 0.0], to: [-3.0, 53.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-7.6, 52.0, 0.0], to: [-4.8, 55.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.6, 54.6, 0.0], to: [-6.4, 58.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.8, 57.6, 0.0], to: [-7.4, 61.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.0, 60.8, 0.0], to: [-7.4, 64.4, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "eye_right", parent: Some(13), pivot: [1.0, 45.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.4, 44.6, 6.6], to: [1.7, 45.9, 7.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "eye_left", parent: Some(13), pivot: [3.6, 46.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 45.6, 6.6], to: [4.3, 46.9, 7.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "basket", parent: Some(6), pivot: [6.0, 34.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 23.02, -14.0], to: [13.0, 40.98, -3.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [3.0, 20.02, -13.0], to: [11.0, 43.6, -4.02], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [13.0, 26.02, -13.0], to: [14.8, 38.0, -4.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [5.4, 43.0, -10.0], to: [9.0, 46.0, -5.02], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.4, 45.4, -10.6], to: [10.0, 47.6, -4.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "handle", parent: Some(21), pivot: [8.0, 40.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "sack", parent: Some(6), pivot: [0.0, 40.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.0, 20.0, -22.0], to: [10.0, 41.0, -4.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.0, 17.0, -20.0], to: [8.0, 44.0, -5.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.6, 23.0, -19.0], to: [12.6, 37.0, -6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.0, 43.0, -15.0], to: [4.0, 47.0, -7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "sack_head", parent: Some(23), pivot: [0.0, 39.0, -14.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 35.0, -25.0], to: [4.0, 43.0, -16.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "sack_foot_left", parent: Some(23), pivot: [4.0, 23.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 19.0, -25.0], to: [7.0, 25.0, -19.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "sack_foot_right", parent: Some(23), pivot: [-4.0, 23.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.0, 19.0, -25.0], to: [-2.0, 25.0, -19.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "sack_side_left", parent: Some(23), pivot: [11.0, 29.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [10.0, 26.0, -17.0], to: [14.0, 32.0, -10.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "sack_side_right", parent: Some(23), pivot: [-11.0, 29.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-14.0, 26.0, -17.0], to: [-10.0, 32.0, -10.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link0", parent: Some(12), pivot: [-11.4, 20.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -28.0], cubes: &[
            Cube { from: [-13.525, 14.9, 0.375], to: [-12.338, 20.5, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-10.463, 14.9, 0.375], to: [-9.275, 20.5, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.338, 19.55, 0.375], to: [-10.463, 20.5, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.338, 14.9, 0.375], to: [-10.463, 15.85, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link1", parent: Some(12), pivot: [-13.56, 15.938, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, -39.0], cubes: &[
            Cube { from: [-15.685, 10.838, 0.375], to: [-14.497, 16.438, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.622, 10.838, 0.375], to: [-11.435, 16.438, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-14.497, 15.488, 0.375], to: [-12.622, 16.438, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-14.497, 10.838, 0.375], to: [-12.622, 11.788, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link2", parent: Some(12), pivot: [-16.454, 12.364, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -50.0], cubes: &[
            Cube { from: [-18.579, 7.264, 0.375], to: [-17.392, 12.864, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-15.517, 7.264, 0.375], to: [-14.329, 12.864, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-17.392, 11.914, 0.375], to: [-15.517, 12.864, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-17.392, 7.264, 0.375], to: [-15.517, 8.214, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link3", parent: Some(12), pivot: [-19.978, 9.407, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, -60.0], cubes: &[
            Cube { from: [-22.103, 4.307, 0.375], to: [-20.916, 9.907, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-19.041, 4.307, 0.375], to: [-17.853, 9.907, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-20.916, 8.957, 0.375], to: [-19.041, 9.907, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-20.916, 4.307, 0.375], to: [-19.041, 5.257, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link4", parent: Some(12), pivot: [-23.962, 7.107, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -69.0], cubes: &[
            Cube { from: [-26.087, 2.007, 0.375], to: [-24.899, 7.607, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-23.024, 2.007, 0.375], to: [-21.837, 7.607, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-24.899, 6.657, 0.375], to: [-23.024, 7.607, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-24.899, 2.007, 0.375], to: [-23.024, 2.957, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link5", parent: Some(12), pivot: [-28.256, 5.458, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, -77.0], cubes: &[
            Cube { from: [-30.381, 0.358, 0.375], to: [-29.194, 5.958, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-27.319, 0.358, 0.375], to: [-26.131, 5.958, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-29.194, 5.008, 0.375], to: [-27.319, 5.958, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-29.194, 0.358, 0.375], to: [-27.319, 1.308, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link6", parent: Some(12), pivot: [-32.739, 4.423, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -85.0], cubes: &[
            Cube { from: [-34.864, -0.677, 0.375], to: [-33.676, 4.923, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-31.801, -0.677, 0.375], to: [-30.614, 4.923, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-33.676, 3.973, 0.375], to: [-31.801, 4.923, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-33.676, -0.677, 0.375], to: [-31.801, 0.273, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link7", parent: Some(12), pivot: [-37.321, 4.023, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, -93.0], cubes: &[
            Cube { from: [-39.446, -1.077, 0.375], to: [-38.259, 4.523, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-36.384, -1.077, 0.375], to: [-35.196, 4.523, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-38.259, 3.573, 0.375], to: [-36.384, 4.523, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-38.259, -1.077, 0.375], to: [-36.384, -0.127, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "link8", parent: Some(12), pivot: [-41.915, 4.263, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -100.0], cubes: &[
            Cube { from: [-44.04, -0.837, 0.375], to: [-42.852, 4.763, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-40.977, -0.837, 0.375], to: [-39.79, 4.763, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-42.852, 3.813, 0.375], to: [-40.977, 4.763, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-42.852, -0.837, 0.375], to: [-40.977, 0.113, 1.625], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "bell", parent: Some(12), pivot: [-46.445, 5.062, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -106.0], cubes: &[
            Cube { from: [-47.045, 3.662, 0.4], to: [-45.845, 5.862, 1.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-48.245, 2.062, -0.8], to: [-44.645, 3.862, 2.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-48.845, -0.338, -1.4], to: [-44.045, 2.062, 3.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "copy1", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.48, 0.02, -3.18], to: [6.48, 37.98, 3.18], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-12.98, 19.02, -3.18], to: [-7.02, 37.98, 3.18], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [7.02, 19.02, -3.18], to: [12.98, 37.98, 3.18], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-6.48, 38.02, -6.48], to: [6.48, 50.98, 6.48], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-7.0, 51.0, 0.0], to: [-4.6, 55.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.4, 55.0, 0.0], to: [-6.6, 60.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.6, 51.0, 0.0], to: [7.0, 55.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.6, 55.0, 0.0], to: [8.4, 60.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "copy2", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.5, 0.0, -3.2], to: [6.5, 38.0, 3.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-13.0, 19.0, -3.2], to: [-7.0, 38.0, 3.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [7.0, 19.0, -3.2], to: [13.0, 38.0, 3.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-6.5, 38.0, -6.5], to: [6.5, 51.0, 6.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-7.0, 51.0, 0.0], to: [-4.6, 55.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-8.4, 55.0, 0.0], to: [-6.6, 60.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.6, 51.0, 0.0], to: [7.0, 55.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [6.6, 55.0, 0.0], to: [8.4, 60.0, 0.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
    ],
};
