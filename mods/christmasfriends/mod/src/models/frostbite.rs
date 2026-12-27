use super::*;

pub static FROSTBITE: Model = Model {
    id: "frostbite",
    scale: 0.96,
    lift: 0.0,
    pace: 2.32,
    atlas: [5, 4],
    glow_atlas: Some([3, 3]),
    skins: &["default", "mint", "lilac"],
    quads: 808,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 8.0, looped: true },
        Clip { name: "walk", seconds: 1.2, looped: true },
        Clip { name: "throw", seconds: 1.8, looped: false },
        Clip { name: "attack", seconds: 1.2, looped: false },
        Clip { name: "hurt", seconds: 3.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Shine { tile: 0, level: 8 } },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: None, game: Some(("block/spruce_log", 0xffffff)), glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Shine { tile: 1, level: 9 } },
        Paint { tile: Some(12), game: None, glow: Glow::Shine { tile: 2, level: 9 } },
        Paint { tile: Some(13), game: None, glow: Glow::Shine { tile: 3, level: 9 } },
        Paint { tile: None, game: None, glow: Glow::Full(4) },
        Paint { tile: Some(14), game: None, glow: Glow::Never },
        Paint { tile: Some(15), game: None, glow: Glow::Never },
        Paint { tile: Some(16), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(5) },
        Paint { tile: Some(17), game: None, glow: Glow::Never },
        Paint { tile: Some(18), game: None, glow: Glow::Shine { tile: 6, level: 6 } },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // spodnie_szron
        Face { paint: 1, cut: Cut::Tiled }, // but_szron
        Face { paint: 2, cut: Cut::Tiled }, // sopel_mob
        Face { paint: 3, cut: Cut::Tiled }, // lod_ciemny
        Face { paint: 4, cut: Cut::Tiled }, // kubrak_szron
        Face { paint: 5, cut: Cut::Tiled }, // rzemien
        Face { paint: 6, cut: Cut::Tiled }, // mosiadz
        Face { paint: 7, cut: Cut::Tiled }, // szalik_lod
        Face { paint: 8, cut: Cut::Tiled }, // swierk_pien
        Face { paint: 9, cut: Cut::Tiled }, // zelazo
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 10.0, 10.0]) }, // lampion_gora
        Face { paint: 11, cut: Cut::Tiled }, // lampion_dno
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_bok
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_twarz
        Face { paint: 14, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_tyl
        Face { paint: 15, cut: Cut::Tiled }, // lampion_srodek
        Face { paint: 16, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_bok_zimny
        Face { paint: 17, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_twarz_zimny
        Face { paint: 18, cut: Cut::Window([0.0, 0.0, 10.0, 11.0]) }, // lampion_tyl_zimny
        Face { paint: 19, cut: Cut::Tiled }, // plomyk
        Face { paint: 20, cut: Cut::Tiled }, // skora_sina
        Face { paint: 21, cut: Cut::Tiled }, // kula_lodu
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 10.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.4, 9.2, -2.2], to: [3.4, 11.8, 2.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "leg_left", parent: Some(0), pivot: [2.1, 10.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.72, 5.0, -1.5], to: [3.5, 10.4, 1.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "calf_left", parent: Some(1), pivot: [2.1, 5.2, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 1.2, -1.2], to: [3.2, 5.6, 1.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "foot_left", parent: Some(2), pivot: [2.1, 1.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.7, 0.0, -1.7], to: [3.5, 2.0, 3.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [1.4, 0.6, 3.2], to: [2.8, 2.8, 4.7], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [1.7, 2.7, 3.7], to: [2.5, 3.8, 4.6], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "leg_right", parent: Some(0), pivot: [-2.1, 10.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.48, 5.0, -1.5], to: [-0.7, 10.4, 1.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.88, 5.4, -1.88], to: [-2.0, 8.4, 1.1], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "calf_right", parent: Some(4), pivot: [-2.1, 5.2, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.9, 2.42, -1.9], to: [-0.4, 5.8, 1.9], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "foot_right", parent: Some(5), pivot: [-2.1, 1.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.8, 0.0, -2.6], to: [0.1, 2.6, 3.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.2, 2.2, -2.2], to: [-0.3, 3.8, 2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.9, 2.4, 1.5], to: [-3.5, 3.72, 2.9], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.55, 3.72, 1.85], to: [-3.85, 4.8, 2.55], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.3, 2.4, -2.7], to: [-2.9, 4.05, -1.3], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.95, 4.05, -2.35], to: [-3.25, 5.4, -1.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "torso", parent: Some(0), pivot: [0.0, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [7.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.8, 11.0, -2.2], to: [3.8, 19.2, 2.28], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.1, 9.0, -2.5], to: [4.1, 12.0, 2.6], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.0, 11.6, -2.45], to: [4.0, 12.9, 2.55], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-1.0, 11.4, 2.5], to: [1.0, 13.1, 3.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.8, 8.255, 1.5], to: [-2.6, 9.3, 2.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.5, 7.4, 1.8], to: [-2.92, 8.255, 2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.8, 8.695, 1.5], to: [-0.6, 9.3, 2.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.5, 8.2, 1.8], to: [-0.9, 8.695, 2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [0.4, 8.035, 1.5], to: [1.6, 9.3, 2.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [0.7, 7.0, 1.8], to: [1.3, 8.035, 2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.4, 8.53, 1.5], to: [3.6, 9.3, 2.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.7, 7.9, 1.8], to: [3.3, 8.53, 2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.0, 7.98, -2.6], to: [-1.8, 9.3, -1.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-2.7, 6.9, -2.3], to: [-2.1, 7.98, -1.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.4, 8.42, -2.6], to: [0.8, 9.3, -1.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.1, 7.7, -2.3], to: [0.5, 8.42, -1.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.0, 7.87, -2.6], to: [3.2, 9.3, -1.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.3, 6.7, -2.3], to: [2.9, 7.87, -1.7], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.4, 13.6, -1.6], to: [-1.2, 19.6, 2.9], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.2, 15.4, 2.6], to: [-0.2, 18.6, 3.5], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "scarf", parent: Some(7), pivot: [0.0, 19.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.3, 17.8, -3.2], to: [4.3, 20.18, 3.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "scarf1", parent: Some(8), pivot: [3.4, 19.0, -2.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 34.0, 6.0], cubes: &[
            Cube { from: [3.0, 17.7, -3.4], to: [9.6, 20.3, -2.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [4.45, 16.91, -3.25], to: [5.55, 17.9, -2.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.725, 16.1, -2.975], to: [5.275, 16.91, -2.425], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.0, 16.25, -3.3], to: [8.2, 17.9, -2.1], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [7.3, 14.9, -3.0], to: [7.9, 16.25, -2.4], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "scarf2", parent: Some(9), pivot: [9.4, 19.0, -2.7], shift: [0.0, 0.0, 0.0], turn: [0.0, 26.0, 26.0], cubes: &[
            Cube { from: [9.0, 17.7, -3.4], to: [14.0, 20.3, -2.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [11.85, 16.69, -3.25], to: [12.95, 17.9, -2.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [12.125, 15.7, -2.975], to: [12.675, 16.69, -2.425], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "pickaxe", parent: Some(7), pivot: [0.0, 15.0, -3.4], shift: [0.0, 0.0, 0.0], turn: [-4.0, 0.0, 40.0], cubes: &[
            Cube { from: [-0.7, 4.6, -4.2], to: [0.7, 24.98, -2.8], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-5.4, 23.0, -4.3], to: [5.4, 25.0, -2.7], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-7.2, 21.6, -4.1], to: [-5.2, 24.2, -2.9], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [5.2, 21.6, -4.1], to: [7.2, 24.2, -2.9], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.2, 21.4, -4.9], to: [2.4, 25.8, -2.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "head", parent: Some(7), pivot: [0.0, 19.4, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 18.6, -3.0], to: [3.0, 20.0, 3.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.6, 29.4, -5.6], to: [5.6, 31.2, -3.8], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.6, 29.4, 3.8], to: [5.6, 31.2, 5.6], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.6, 29.4, -3.8], to: [-3.8, 31.2, 3.8], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.8, 29.4, -3.8], to: [5.6, 31.2, 3.8], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.55, 31.0, 4.05], to: [-4.05, 31.88, 5.55], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.175, 31.88, 4.425], to: [-4.425, 32.6, 5.175], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-2.35, 31.0, 4.25], to: [-0.85, 31.55, 5.75], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.975, 31.55, 4.625], to: [-1.225, 32.0, 5.375], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.05, 31.0, 3.85], to: [5.55, 32.32, 5.35], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.425, 32.32, 4.225], to: [5.175, 33.4, 4.975], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.15, 31.0, -1.15], to: [5.65, 31.66, 0.35], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.525, 31.66, -0.775], to: [5.275, 32.2, -0.025], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.85, 31.0, -5.55], to: [5.35, 31.99, -4.05], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.225, 31.99, -5.175], to: [4.975, 32.8, -4.425], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.35, 31.0, -5.65], to: [0.15, 31.715, -4.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.975, 31.715, -5.275], to: [-0.225, 32.3, -4.525], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.55, 31.0, -5.35], to: [-4.05, 32.43, -3.85], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.175, 32.43, -4.975], to: [-4.425, 33.6, -4.225], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.65, 31.0, -0.15], to: [-4.15, 31.77, 1.35], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.275, 31.77, 0.225], to: [-4.525, 32.4, 0.975], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.75, 18.59, 3.65], to: [-3.25, 19.8, 5.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.375, 17.6, 4.025], to: [-3.625, 18.59, 4.775], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-2.75, 17.93, 3.85], to: [-1.25, 19.8, 5.35], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-2.375, 16.4, 4.225], to: [-1.625, 17.93, 4.975], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.35, 18.37, 3.75], to: [1.15, 19.8, 5.25], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [0.025, 17.2, 4.125], to: [0.775, 18.37, 4.875], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [1.85, 17.6, 3.85], to: [3.35, 19.8, 5.35], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.225, 15.8, 4.225], to: [2.975, 17.6, 4.975], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.55, 18.7, 3.25], to: [5.05, 19.8, 4.75], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.925, 17.8, 3.625], to: [4.675, 18.7, 4.375], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.25, 18.37, -0.75], to: [-3.75, 19.8, 0.75], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.875, 17.2, -0.375], to: [-4.125, 18.37, 0.375], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.75, 18.15, -1.35], to: [5.25, 19.8, 0.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.125, 16.8, -0.975], to: [4.875, 18.15, -0.225], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-4.35, 18.26, -5.15], to: [-2.85, 19.8, -3.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.975, 17.0, -4.775], to: [-3.225, 18.26, -4.025], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.75, 18.7, -5.25], to: [0.75, 19.8, -3.75], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-0.375, 17.8, -4.875], to: [0.375, 18.7, -4.125], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [2.65, 18.04, -5.15], to: [4.15, 19.8, -3.65], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [3.025, 16.6, -4.775], to: [3.775, 18.04, -4.025], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "warm", parent: Some(12), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.98, 19.62, -4.98], to: [4.98, 30.58, 4.98], grow: 0.0, faces: [10, 11, 12, 12, 13, 14] },
            Cube { from: [-4.7, 20.0, -4.7], to: [4.7, 29.0, -4.6], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-4.7, 20.02, -4.6], to: [-4.6, 29.0, 4.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [4.6, 20.0, -4.6], to: [4.7, 29.0, 4.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "cold", parent: Some(12), pivot: [0.0, 25.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 19.6, -5.0], to: [5.0, 30.6, 5.0], grow: 0.0, faces: [10, 11, 16, 16, 17, 18] },
        ] },
        Bone { name: "lamp", parent: Some(12), pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 19.8, -2.0], to: [2.0, 20.8, 2.0], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.68, 26.2, -1.68], to: [1.68, 27.2, 1.68], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.7, 20.6, -1.7], to: [-1.1, 26.4, -1.1], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.1, 20.6, -1.7], to: [1.7, 26.4, -1.1], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.7, 20.6, 1.1], to: [-1.1, 26.4, 1.7], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.1, 20.6, 1.1], to: [1.7, 26.4, 1.7], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "flame", parent: Some(15), pivot: [0.0, 21.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.1, 20.8, -1.1], to: [1.1, 24.0, 1.1], grow: 0.0, faces: [19, 19, 19, 19, 19, 19] },
            Cube { from: [-0.6, 24.0, -0.6], to: [0.6, 25.6, 0.6], grow: 0.0, faces: [19, 19, 19, 19, 19, 19] },
        ] },
        Bone { name: "glimmer", parent: Some(12), pivot: [0.0, 26.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "ear_left", parent: Some(12), pivot: [4.8, 25.0, -0.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 22.0, 14.0], cubes: &[
            Cube { from: [4.6, 24.0, -1.2], to: [9.0, 26.6, 0.0], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [9.0, 24.7, -1.1], to: [11.4, 26.2, -0.1], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [6.75, 23.21, -1.05], to: [7.65, 24.2, -0.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [6.975, 22.4, -0.825], to: [7.425, 23.21, -0.375], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "ear_right", parent: Some(12), pivot: [-4.8, 25.0, -0.6], shift: [0.0, 0.0, 0.0], turn: [0.0, -22.0, -14.0], cubes: &[
            Cube { from: [-9.0, 24.0, -1.2], to: [-4.6, 26.6, 0.0], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-11.4, 24.7, -1.1], to: [-9.0, 26.2, -0.1], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-7.65, 23.21, -1.05], to: [-6.75, 24.2, -0.15], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.425, 22.4, -0.825], to: [-6.975, 23.21, -0.375], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "arm_left", parent: Some(7), pivot: [5.0, 18.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.8, 12.6, -1.4], to: [6.4, 18.8, 1.4], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "forearm_left", parent: Some(20), pivot: [5.1, 13.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.03, 8.03, -1.12], to: [6.17, 13.27, 1.12], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [3.83, 7.63, -1.32], to: [6.37, 8.77, 1.32], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [4.15, 5.63, -0.97], to: [6.07, 7.77, 0.97], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [4.13, 3.83, -0.37], to: [4.62, 5.77, 0.37], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [4.88, 3.83, -0.37], to: [5.37, 5.77, 0.37], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [5.63, 3.83, -0.37], to: [6.12, 5.77, 0.37], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
        ] },
        Bone { name: "arm_right", parent: Some(7), pivot: [-5.0, 18.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.8, 12.6, -1.7], to: [-3.7, 19.0, 1.7], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-7.8, 15.0, -2.4], to: [-3.9, 20.2, 2.4], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.7, 20.0, -1.8], to: [-5.9, 21.65, 0.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.25, 21.65, -1.35], to: [-6.35, 23.0, -0.45], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.7, 20.0, 0.5], to: [-4.3, 20.99, 1.9], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.35, 20.99, 0.85], to: [-4.65, 21.8, 1.55], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "forearm_right", parent: Some(22), pivot: [-5.1, 13.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.37, 6.63, -2.27], to: [-2.93, 13.17, 2.27], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.87, 4.23, -2.77], to: [-2.43, 8.37, 2.77], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.17, 3.23, -1.97], to: [-3.23, 4.57, 2.17], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.97, 10.6, -2.77], to: [-4.43, 11.97, -1.23], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-5.57, 9.43, -2.37], to: [-4.83, 10.54, -1.63], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-7.17, 9.43, -3.37], to: [-5.63, 11.37, -2.03], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-8.57, 7.43, -0.97], to: [-7.23, 10.57, 0.77], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "ball", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.3, -1.636, -1.636], to: [2.3, 1.636, 1.636], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
            Cube { from: [-1.636, -2.3, -1.656], to: [1.636, 2.3, 1.656], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
            Cube { from: [-1.656, -1.656, -2.3], to: [1.656, 1.656, 2.3], grow: 0.0, faces: [21, 21, 21, 21, 21, 21] },
        ] },
    ],
};
