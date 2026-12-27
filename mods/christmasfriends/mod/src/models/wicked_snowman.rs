use super::*;

pub static WICKED_SNOWMAN: Model = Model {
    id: "wicked_snowman",
    scale: 0.81,
    lift: 0.0,
    pace: 1.53,
    atlas: [4, 4],
    glow_atlas: Some([2, 1]),
    skins: &["default", "mint", "honey"],
    quads: 492,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 8.0, looped: true },
        Clip { name: "hide", seconds: 8.0, looped: true },
        Clip { name: "walk", seconds: 1.3, looped: true },
        Clip { name: "throw", seconds: 1.6, looped: false },
        Clip { name: "attack", seconds: 1.4, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Shine { tile: 0, level: 8 } },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Full(1) },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_down
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 11.0, 11.0]) }, // ff_art112
        Face { paint: 2, cut: Cut::Tiled }, // paszcza
        Face { paint: 3, cut: Cut::Tiled }, // sopel_mob
        Face { paint: 4, cut: Cut::Tiled }, // wegiel
        Face { paint: 5, cut: Cut::Tiled }, // czapka
        Face { paint: 6, cut: Cut::Tiled }, // ff_berry
        Face { paint: 7, cut: Cut::Tiled }, // ff_gold
        Face { paint: 8, cut: Cut::Tiled }, // wegiel_zar
        Face { paint: 9, cut: Cut::Tiled }, // marchew
        Face { paint: 10, cut: Cut::Tiled }, // cien
        Face { paint: 11, cut: Cut::Tiled }, // wstega
        Face { paint: 12, cut: Cut::Tiled }, // liscie_choiny
        Face { paint: 13, cut: Cut::Tiled }, // patyk
    ],
    bones: &[
        Bone { name: "lower", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 1.66, -5.74], to: [8.0, 13.14, 5.74], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.74, -0.6, -5.76], to: [5.74, 15.4, 5.76], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.76, 1.64, -8.0], to: [5.76, 13.16, 8.0], grow: 0.0, faces: [0, 0, 0, 0, 1, 0] },
        ] },
        Bone { name: "belly", parent: Some(0), pivot: [0.0, 14.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.57, 13.05, -4.57], to: [6.57, 18.35, 4.57], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.57, 13.03, -6.37], to: [4.53, 18.37, 6.37], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.35, 18.23, -4.95], to: [5.35, 18.75, 5.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.22, 18.45, 4.18], to: [-3.98, 20.41, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.895, 20.47, 4.505], to: [-4.305, 21.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.38, 18.45, 4.18], to: [-2.14, 21.01, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.055, 21.07, 4.505], to: [-2.465, 22.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.54, 18.45, 4.18], to: [-0.3, 20.41, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.215, 20.47, 4.505], to: [-0.625, 21.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.3, 18.45, 4.18], to: [1.54, 21.01, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.625, 21.07, 4.505], to: [1.215, 22.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [2.14, 18.45, 4.18], to: [3.38, 20.41, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [2.465, 20.47, 4.505], to: [3.055, 21.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.98, 18.45, 4.18], to: [5.22, 21.01, 5.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.305, 21.07, 4.505], to: [4.895, 22.77, 5.095], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.77, 18.45, -2.57], to: [-4.63, 19.93, -1.43], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.47, 19.99, -2.27], to: [-4.93, 20.97, -1.73], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.77, 18.45, -0.07], to: [-4.63, 20.53, 1.07], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.47, 20.59, 0.23], to: [-4.93, 21.97, 0.77], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.77, 18.45, 2.43], to: [-4.63, 19.93, 3.57], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.47, 19.99, 2.73], to: [-4.93, 20.97, 3.27], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.63, 18.45, -2.57], to: [5.77, 19.93, -1.43], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.93, 19.99, -2.27], to: [5.47, 20.97, -1.73], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.63, 18.45, -0.07], to: [5.77, 20.53, 1.07], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.93, 20.59, 0.23], to: [5.47, 21.97, 0.77], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.63, 18.45, 2.43], to: [5.77, 19.93, 3.57], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [4.93, 19.99, 2.73], to: [5.47, 20.97, 3.27], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.97, 15.23, 6.23], to: [0.97, 16.97, 7.07], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-2.97, 18.67, -2.97], to: [0.57, 19.97, 0.57], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "upper", parent: Some(1), pivot: [0.0, 18.6, -4.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.6, 18.62, -4.6], to: [6.6, 24.0, 4.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.6, 18.6, -6.4], to: [4.6, 24.98, 6.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.4, 18.4, -5.0], to: [5.4, 18.8, 5.2], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.5, 16.2, 3.7], to: [-3.1, 18.6, 5.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.15, 14.6, 4.05], to: [-3.45, 16.2, 4.75], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.6, 16.8, 3.7], to: [-1.2, 18.6, 5.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.25, 15.6, 4.05], to: [-1.55, 16.8, 4.75], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.7, 16.2, 3.7], to: [0.7, 18.6, 5.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.35, 14.6, 4.05], to: [0.35, 16.2, 4.75], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.2, 16.8, 3.7], to: [2.6, 18.6, 5.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.55, 15.6, 4.05], to: [2.25, 16.8, 4.75], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.1, 16.2, 3.7], to: [4.5, 18.6, 5.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.45, 14.6, 4.05], to: [4.15, 16.2, 4.75], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.0, 19.6, 6.2], to: [1.0, 21.4, 7.1], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-1.0, 22.6, 6.0], to: [1.0, 24.2, 6.9], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "scarf", parent: Some(2), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.38, 23.8, -5.38], to: [5.38, 26.4, 5.38], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.02, 15.6, 5.8], to: [4.58, 25.0, 7.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.0, 16.0, 5.75], to: [4.6, 18.0, 7.05], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-5.5, 24.0, -5.5], to: [5.5, 25.0, 5.5], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "head", parent: Some(2), pivot: [0.0, 25.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.4, 26.316, -4.084], to: [5.4, 34.484, 4.084], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.084, 25.0, -4.104], to: [4.084, 35.8, 4.104], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.104, 26.296, -5.4], to: [4.104, 34.504, 5.4], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.3, 31.0, 4.9], to: [3.3, 33.0, 5.9], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-3.1, 31.4, 4.9], to: [-1.5, 32.9, 5.9], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-3.2, 28.9, 5.0], to: [-2.2, 29.9, 5.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-1.9, 27.8, 5.0], to: [-0.9, 28.8, 5.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-0.5, 27.4, 5.0], to: [0.5, 28.4, 5.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [0.9, 27.6, 5.0], to: [1.9, 28.6, 5.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.2, 28.6, 5.0], to: [3.2, 29.6, 5.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "eyes", parent: Some(4), pivot: [0.0, 32.0, 5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.8, 31.5, 5.6], to: [2.8, 32.5, 6.05], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-2.7, 31.8, 5.6], to: [-1.9, 32.6, 6.05], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "carrot", parent: Some(4), pivot: [0.0, 30.4, 5.0], shift: [0.0, 0.0, 0.0], turn: [8.0, -14.0, 0.0], cubes: &[
            Cube { from: [-1.0, 29.4, 5.0], to: [1.0, 31.4, 9.0], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-0.6, 29.8, 9.0], to: [0.6, 31.0, 12.6], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-0.3, 30.1, 12.6], to: [0.3, 30.7, 14.4], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "top_hat", parent: Some(4), pivot: [0.0, 35.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [-4.0, 0.0, 9.0], cubes: &[
            Cube { from: [-5.4, 35.0, -5.4], to: [5.4, 36.2, 5.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.6, 36.0, -3.6], to: [3.6, 42.6, 3.6], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.8, 36.2, -3.8], to: [3.8, 37.8, 3.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [1.4, 36.4, 3.4], to: [3.4, 38.6, 4.8], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "arm_left", parent: Some(2), pivot: [6.0, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 24.0], cubes: &[
            Cube { from: [5.4, 20.8, -0.6], to: [15.0, 22.0, 0.6], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "arm_right", parent: Some(2), pivot: [-6.0, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -24.0], cubes: &[
            Cube { from: [-15.0, 20.8, -0.6], to: [-5.4, 22.0, 0.6], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "forearm_left", parent: Some(8), pivot: [14.6, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -40.0, 18.0], cubes: &[
            Cube { from: [14.2, 20.9, -0.48], to: [22.0, 21.9, 0.48], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [17.0, 21.6, -0.4], to: [17.8, 24.6, 0.4], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "forearm_right", parent: Some(9), pivot: [-14.6, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 40.0, -18.0], cubes: &[
            Cube { from: [-22.0, 20.9, -0.48], to: [-14.2, 21.9, 0.48], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-17.8, 21.6, -0.4], to: [-17.0, 24.6, 0.4], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "fingers_left", parent: Some(10), pivot: [22.0, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [21.6, 21.0, -0.4], to: [25.0, 21.8, 0.4], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [21.4, 21.6, -0.3], to: [22.2, 25.0, 0.5], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [21.4, 18.4, -0.5], to: [22.2, 21.4, 0.3], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "fingers_right", parent: Some(11), pivot: [-22.0, 21.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-25.0, 21.0, -0.4], to: [-21.6, 21.8, 0.4], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-22.2, 21.6, -0.3], to: [-21.4, 25.0, 0.5], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
            Cube { from: [-22.2, 18.4, -0.5], to: [-21.4, 21.4, 0.3], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
    ],
};
