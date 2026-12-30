use super::*;

pub static FEATHERED_RAPTOR: Model = Model {
    id: "feathered_raptor",
    scale: 1.2125,
    lift: 0.0,
    pace: 3.0625,
    atlas: [4, 4],
    glow_atlas: None,
    skins: &["default", "cherry", "blue"],
    quads: 326,
    options: &[
        Choice { name: "saddle", on: false, bones: &[28] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 1.1, looped: true },
        Clip { name: "run", seconds: 0.5, looped: true },
        Clip { name: "notice", seconds: 5.0, looped: true },
        Clip { name: "call", seconds: 3.2, looped: true },
        Clip { name: "jump", seconds: 0.5, looped: false },
        Clip { name: "attack", seconds: 0.8, looped: false },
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
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
        Paint { tile: Some(11), game: None, glow: Glow::Never },
        Paint { tile: Some(12), game: None, glow: Glow::Never },
        Paint { tile: Some(13), game: None, glow: Glow::Never },
        Paint { tile: Some(14), game: None, glow: Glow::Never },
        Paint { tile: Some(15), game: None, glow: Glow::Never },
        Paint { tile: None, game: Some(("block/brown_terracotta", 0xffffff)), glow: Glow::Never },
        Paint { tile: None, game: Some(("block/dark_oak_planks", 0xffffff)), glow: Glow::Never },
        Paint { tile: None, game: Some(("block/cut_copper", 0xffffff)), glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Window([0.0, 0.0, 6.0, 10.0]) }, // raptor_grzbiet
        Face { paint: 1, cut: Cut::Tiled }, // raptor_brzuch
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 10.0, 6.0]) }, // ff_art109
        Face { paint: 3, cut: Cut::Tiled }, // raptor_skora
        Face { paint: 4, cut: Cut::Window([10.0, 1.0, 3.0, 6.0]) }, // pioro_raptora
        Face { paint: 0, cut: Cut::Window([1.0, 0.0, 4.0, 5.0]) }, // raptor_grzbiet
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 5.0, 4.0]) }, // ff_art106
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 4.0, 4.0]) }, // ff_art107
        Face { paint: 7, cut: Cut::Tiled }, // raptor_paszcza
        Face { paint: 8, cut: Cut::Window([0.0, 0.0, 5.0, 2.0]) }, // raptor_pysk
        Face { paint: 8, cut: Cut::Window([8.0, 0.0, 4.0, 2.0]) }, // raptor_pysk
        Face { paint: 9, cut: Cut::Window([0.0, 0.0, 7.0, 1.0]) }, // raptor_zuchwa
        Face { paint: 10, cut: Cut::Window([0.0, 0.0, 5.0, 3.0]) }, // ff_art108
        Face { paint: 11, cut: Cut::Tiled }, // ff_gold
        Face { paint: 4, cut: Cut::Window([10.0, 0.0, 6.0, 7.0]) }, // pioro_raptora
        Face { paint: 12, cut: Cut::Tiled }, // raptor_noga
        Face { paint: 13, cut: Cut::Tiled }, // raptor_pazur
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 9.0, 7.0]) }, // pioro_raptora
        Face { paint: 14, cut: Cut::Tiled }, // raptor_sierp
        Face { paint: 15, cut: Cut::Tiled }, // raptor_ogon
        Face { paint: 4, cut: Cut::Window([0.0, 7.0, 9.0, 9.0]) }, // pioro_raptora
        Face { paint: 16, cut: Cut::Tiled },
        Face { paint: 17, cut: Cut::Tiled },
        Face { paint: 18, cut: Cut::Tiled },
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 12.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 9.0, -6.0], to: [3.0, 15.0, 4.0], grow: 0.0, faces: [0, 1, 2, 2, 1, 3] },
            Cube { from: [-2.0, 9.0, 4.0], to: [2.0, 14.0, 6.0], grow: 0.0, faces: [3, 1, 3, 3, 1, 3] },
        ] },
        Bone { name: "neck", parent: Some(0), pivot: [0.0, 13.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [28.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.98, 12.0, 2.0], to: [1.98, 19.0, 6.0], grow: 0.0, faces: [3, 3, 3, 3, 1, 3] },
            Cube { from: [0.1, 13.0, -1.0], to: [0.1, 19.0, 2.0], grow: 0.0, faces: [65535, 65535, 4, 4, 65535, 65535] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 18.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 17.0, 2.0], to: [2.0, 20.98, 6.98], grow: 0.0, faces: [5, 1, 6, 6, 7, 3] },
            Cube { from: [-2.0, 17.04, 7.0], to: [2.0, 19.0, 12.0], grow: 0.0, faces: [3, 8, 9, 9, 10, 9] },
            Cube { from: [-1.0, 19.0, 7.0], to: [1.0, 20.0, 10.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.0, 20.0, 4.0], to: [-1.0, 21.0, 7.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.0, 20.0, 4.0], to: [3.0, 21.0, 7.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "jaw", parent: Some(2), pivot: [0.0, 17.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 16.0, 4.0], to: [2.0, 17.0, 11.0], grow: 0.0, faces: [8, 1, 11, 11, 1, 11] },
            Cube { from: [-1.0, 15.0, 4.0], to: [1.0, 16.0, 8.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "crest", parent: Some(2), pivot: [0.0, 21.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [-14.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.5, 21.0, 0.0], to: [0.5, 24.0, 5.0], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-0.5, 22.0, -2.0], to: [0.5, 24.0, 0.0], grow: 0.0, faces: [13, 13, 13, 13, 13, 13] },
        ] },
        Bone { name: "plume_left", parent: Some(2), pivot: [1.0, 20.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, 24.0, -14.0], cubes: &[
            Cube { from: [1.0, 18.0, -2.0], to: [1.0, 25.0, 4.0], grow: 0.0, faces: [65535, 65535, 14, 14, 65535, 65535] },
        ] },
        Bone { name: "plume_right", parent: Some(2), pivot: [-1.0, 20.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [-34.0, -24.0, 14.0], cubes: &[
            Cube { from: [-1.0, 18.0, -2.0], to: [-1.0, 25.0, 4.0], grow: 0.0, faces: [65535, 65535, 14, 14, 65535, 65535] },
        ] },
        Bone { name: "arm_left", parent: Some(0), pivot: [4.0, 12.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [44.0, 0.0, 6.0], cubes: &[
            Cube { from: [3.05, 7.03, 2.03], to: [4.95, 12.97, 3.97], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "arm_right", parent: Some(0), pivot: [-4.0, 12.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [44.0, 0.0, -6.0], cubes: &[
            Cube { from: [-4.95, 7.03, 2.03], to: [-3.05, 12.97, 3.97], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "forearm_left", parent: Some(7), pivot: [4.0, 8.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [-112.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 4.0, 2.0], to: [5.0, 8.0, 4.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.0, 2.0, 2.0], to: [5.0, 4.0, 4.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [3.0, 1.0, 2.0], to: [4.0, 2.0, 3.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [4.0, 0.0, 2.0], to: [5.0, 2.0, 3.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [3.0, 0.0, 3.0], to: [4.0, 2.0, 4.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "forearm_right", parent: Some(8), pivot: [-4.0, 8.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [-112.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 4.0, 2.0], to: [-3.0, 8.0, 4.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.0, 2.0, 2.0], to: [-3.0, 4.0, 4.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-4.0, 1.0, 2.0], to: [-3.0, 2.0, 3.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-5.0, 0.0, 2.0], to: [-4.0, 2.0, 3.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-4.0, 0.0, 3.0], to: [-3.0, 2.0, 4.0], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "flight_feathers_left", parent: Some(9), pivot: [5.0, 8.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [80.0, 0.0, 10.0], cubes: &[
            Cube { from: [5.0, 2.0, -5.0], to: [5.0, 9.0, 4.0], grow: 0.0, faces: [65535, 65535, 17, 17, 65535, 65535] },
        ] },
        Bone { name: "flight_feathers_right", parent: Some(10), pivot: [-5.0, 8.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [80.0, 0.0, -10.0], cubes: &[
            Cube { from: [-5.0, 2.0, -5.0], to: [-5.0, 9.0, 4.0], grow: 0.0, faces: [65535, 65535, 17, 17, 65535, 65535] },
        ] },
        Bone { name: "thigh_left", parent: Some(0), pivot: [4.0, 12.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [-25.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, 7.0, -3.0], to: [4.98, 14.0, 2.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_right", parent: Some(0), pivot: [-4.0, 12.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [-25.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.98, 7.0, -3.0], to: [-2.0, 14.0, 2.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin_left", parent: Some(13), pivot: [4.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [65.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.03, 2.03, -1.97], to: [4.97, 7.97, -0.03], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin_right", parent: Some(14), pivot: [-4.0, 7.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [65.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.97, 2.03, -1.97], to: [-3.03, 7.97, -0.03], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "foot_left", parent: Some(15), pivot: [4.0, 2.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [-48.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.02, -2.0, -2.0], to: [4.98, 3.0, 0.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "foot_right", parent: Some(16), pivot: [-4.0, 2.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [-48.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.98, -2.0, -2.0], to: [-3.02, 3.0, 0.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
        ] },
        Bone { name: "paw_left", parent: Some(17), pivot: [4.0, -1.7, -1.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.03, -1.97, -1.97], to: [4.97, -1.03, 1.97], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [3.03, -1.97, 2.03], to: [3.97, -1.03, 3.97], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [5.03, -1.97, 0.03], to: [5.97, -1.03, 2.97], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [5.03, -1.97, 3.03], to: [5.97, -1.03, 3.97], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "paw_right", parent: Some(18), pivot: [-4.0, -1.7, -1.0], shift: [0.0, 0.0, 0.0], turn: [8.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.97, -1.97, -1.97], to: [-3.03, -1.03, 1.97], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-3.97, -1.97, 2.03], to: [-3.03, -1.03, 3.97], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-5.97, -1.97, 0.03], to: [-5.03, -1.03, 2.97], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-5.97, -1.97, 3.03], to: [-5.03, -1.03, 3.97], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
        ] },
        Bone { name: "sickle_claw_left", parent: Some(19), pivot: [2.5, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.0, -2.0, -1.0], to: [3.0, 0.0, 1.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [2.0, 0.0, 0.0], to: [3.0, 2.0, 1.0], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [2.0, 1.0, 1.0], to: [3.0, 2.0, 2.0], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
        ] },
        Bone { name: "sickle_claw_right", parent: Some(20), pivot: [-2.5, -1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, -2.0, -1.0], to: [-2.0, 0.0, 1.0], grow: 0.0, faces: [15, 15, 15, 15, 15, 15] },
            Cube { from: [-3.0, 0.0, 0.0], to: [-2.0, 2.0, 1.0], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-3.0, 1.0, 1.0], to: [-2.0, 2.0, 2.0], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
        ] },
        Bone { name: "tail0", parent: Some(0), pivot: [0.0, 13.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [4.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 11.0, -12.0], to: [2.0, 15.0, -6.0], grow: 0.0, faces: [19, 1, 19, 19, 19, 19] },
        ] },
        Bone { name: "tail1", parent: Some(23), pivot: [0.0, 13.0, -12.0], shift: [0.0, 0.0, 0.0], turn: [3.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 12.0, -18.0], to: [1.0, 15.0, -12.0], grow: 0.0, faces: [19, 1, 19, 19, 19, 19] },
        ] },
        Bone { name: "tail_fan", parent: Some(24), pivot: [0.0, 14.0, -16.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 14.0, -26.0], to: [4.5, 14.0, -17.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "tail_fan_side_left", parent: Some(25), pivot: [0.0, 14.0, -16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -22.0, -24.0], cubes: &[
            Cube { from: [-4.5, 14.2, -24.0], to: [4.5, 14.2, -15.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "tail_fan_side_right", parent: Some(25), pivot: [0.0, 14.0, -16.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 22.0, 24.0], cubes: &[
            Cube { from: [-4.5, 14.2, -24.0], to: [4.5, 14.2, -15.0], grow: 0.0, faces: [20, 20, 65535, 65535, 65535, 65535] },
        ] },
        Bone { name: "saddle", parent: Some(0), pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.4, 14.7, -5.7], to: [3.4, 15.9, 1.9], grow: 0.0, faces: [21; 6] },
            Cube { from: [-3.3, 15.9, -5.7], to: [3.3, 17.0, -4.5], grow: 0.0, faces: [22; 6] },
            Cube { from: [-2.8, 15.9, 0.7], to: [2.8, 16.75, 1.9], grow: 0.0, faces: [22; 6] },
            Cube { from: [3.0, 12.4, -3.3], to: [3.39, 14.7, -1.7], grow: 0.0, faces: [22; 6] },
            Cube { from: [-3.39, 12.4, -3.3], to: [-3.0, 14.7, -1.7], grow: 0.0, faces: [22; 6] },
            Cube { from: [3.39, 12.7, -3.4], to: [3.7, 14.2, -1.6], grow: 0.0, faces: [23; 6] },
            Cube { from: [-3.7, 12.7, -3.4], to: [-3.39, 14.2, -1.6], grow: 0.0, faces: [23; 6] },
        ] },
    ],
};
