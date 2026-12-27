use crate::*;

pub static KRAMPUS_POSTMAN: Model = Model {
    id: "krampus_postman",
    scale: 1.0,
    lift: 0.0,
    pace: 2.45,
    atlas: [5, 5],
    glow_atlas: Some([1, 1]),
    skins: &["default"],
    quads: 1800,
    options: &[
        Choice { name: "basket", on: true, bones: &[59, 60] },
        Choice { name: "sack", on: false, bones: &[61, 62, 63, 64, 65, 66, 67, 68] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 16.0, looped: true },
        Clip { name: "walk", seconds: 4.8, looped: true },
        Clip { name: "notice", seconds: 5.0, looped: false },
        Clip { name: "call", seconds: 5.8, looped: false },
        Clip { name: "chase", seconds: 3.6, looped: true },
        Clip { name: "attack", seconds: 3.0, looped: false },
        Clip { name: "door", seconds: 8.0, looped: true },
        Clip { name: "stare", seconds: 8.0, looped: false },
        Clip { name: "cringe", seconds: 4.0, looped: true },
        Clip { name: "listen", seconds: 4.0, looped: true },
        Clip { name: "fit", seconds: 2.0, looped: false },
        Clip { name: "hurt", seconds: 1.2, looped: false },
        Clip { name: "die", seconds: 10.4, looped: false },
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
        Paint { tile: Some(16), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(17), game: None, glow: Glow::Never },
        Paint { tile: Some(18), game: None, glow: Glow::Never },
        Paint { tile: Some(19), game: None, glow: Glow::Never },
        Paint { tile: Some(20), game: None, glow: Glow::Never },
        Paint { tile: Some(21), game: None, glow: Glow::Never },
        Paint { tile: Some(22), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // plaszcz_mik
        Face { paint: 1, cut: Cut::Tiled }, // kopyto
        Face { paint: 2, cut: Cut::Tiled }, // mosiadz
        Face { paint: 3, cut: Cut::Tiled }, // kw_kopyto
        Face { paint: 4, cut: Cut::Tiled }, // kp_horn
        Face { paint: 5, cut: Cut::Tiled }, // futro_brudne
        Face { paint: 6, cut: Cut::Tiled }, // kp_keratin
        Face { paint: 7, cut: Cut::Tiled }, // kp_worn
        Face { paint: 8, cut: Cut::Tiled }, // kp_ash
        Face { paint: 9, cut: Cut::Tiled }, // futro_krampusa
        Face { paint: 10, cut: Cut::Tiled }, // kp_leather
        Face { paint: 11, cut: Cut::Tiled }, // kp_canvas
        Face { paint: 12, cut: Cut::Tiled }, // kp_thread
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 12.0, 8.0]) }, // kp_letter
        Face { paint: 14, cut: Cut::Window([0.0, 0.0, 5.0, 5.0]) }, // kp_wax
        Face { paint: 15, cut: Cut::Whole }, // kp_list
        Face { paint: 16, cut: Cut::Tiled }, // kw_czern
        Face { paint: 17, cut: Cut::Tiled }, // oko_zar
        Face { paint: 18, cut: Cut::Tiled }, // kp_mask
        Face { paint: 19, cut: Cut::Tiled }, // broda
        Face { paint: 20, cut: Cut::Tiled }, // kp_coal
        Face { paint: 21, cut: Cut::Whole }, // kp_gate
        Face { paint: 22, cut: Cut::Tiled }, // skora_blada
        Face { paint: 23, cut: Cut::Window([0.0, 0.0, 8.0, 8.0]) }, // twarz_elfa
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.68, 17.0, -3.08], to: [4.68, 22.0, 3.08], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "torso", parent: Some(0), pivot: [0.0, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.7, 19.0, -3.1], to: [4.7, 44.0, 3.1], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-5.1, 27.4, -3.5], to: [5.1, 30.6, 3.5], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-2.4, 27.0, 3.5], to: [2.4, 31.0, 4.3], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-1.6, 27.8, 4.2], to: [1.6, 30.2, 4.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_left", parent: Some(0), pivot: [2.35, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.93, 10.0, -1.42], to: [3.77, 20.5, 1.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "thigh_right", parent: Some(0), pivot: [-2.35, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.77, 10.0, -1.42], to: [-0.93, 20.5, 1.42], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin_left", parent: Some(2), pivot: [2.35, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.328, 3.02, -1.136], to: [3.372, 11.6, 1.136], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [0.93, 3.0, -1.42], to: [3.77, 5.0, 1.42], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "shin_right", parent: Some(3), pivot: [-2.35, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.372, 3.02, -1.136], to: [-1.328, 11.6, 1.136], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-3.77, 3.0, -1.42], to: [-0.93, 5.0, 1.42], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "foot_left", parent: Some(4), pivot: [2.35, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.12, 0.51, -1.47], to: [3.58, 3.54, 0.95], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.87, 0.04, -0.91], to: [3.83, 1.63, 1.61], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.79, 1.44, -2.16], to: [2.91, 2.52, -1.04], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "foot_right", parent: Some(5), pivot: [-2.35, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.58, 0.51, -1.47], to: [-1.12, 3.54, 0.95], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.83, 0.04, -0.91], to: [-0.87, 1.63, 1.61], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-2.91, 1.44, -2.16], to: [-1.79, 2.52, -1.04], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "foot_talon3_left", parent: Some(6), pivot: [2.35, 1.98, -1.96], shift: [0.0, 0.0, 0.0], turn: [-32.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.94, 1.58, -3.15], to: [2.76, 2.33, -1.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.14, 1.68, -3.75], to: [2.56, 2.12, -3.1], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_talon3_right", parent: Some(7), pivot: [-2.35, 1.98, -1.96], shift: [0.0, 0.0, 0.0], turn: [-32.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.76, 1.58, -3.15], to: [-1.94, 2.33, -1.8], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-2.56, 1.68, -3.75], to: [-2.14, 2.12, -3.1], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_finger0_left", parent: Some(6), pivot: [1.44, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, -17.0, 0.0], cubes: &[
            Cube { from: [0.93, 0.05, 0.54], to: [1.95, 1.19, 2.72], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.89, 0.22, 1.9], to: [1.99, 1.52, 3.17], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.01, 1.48, 2.11], to: [1.87, 1.63, 2.54], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_finger0_right", parent: Some(7), pivot: [-1.44, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, 17.0, 0.0], cubes: &[
            Cube { from: [-1.95, 0.05, 0.54], to: [-0.93, 1.19, 2.72], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.99, 0.22, 1.9], to: [-0.89, 1.52, 3.17], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-1.87, 1.48, 2.11], to: [-1.01, 1.63, 2.54], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_talon0_left", parent: Some(10), pivot: [1.44, 0.99, 3.08], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.01, 0.66, 2.87], to: [1.87, 1.42, 4.01], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [1.13, 0.76, 3.97], to: [1.75, 1.32, 4.55], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.246, 0.84, 4.5], to: [1.634, 1.22, 4.97], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [1.352, 0.91, 4.92], to: [1.528, 1.08, 5.33], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_talon0_right", parent: Some(11), pivot: [-1.44, 0.99, 3.08], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.87, 0.66, 2.87], to: [-1.01, 1.42, 4.01], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-1.75, 0.76, 3.97], to: [-1.13, 1.32, 4.55], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.634, 0.84, 4.5], to: [-1.246, 1.22, 4.97], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-1.528, 0.91, 4.92], to: [-1.352, 1.08, 5.33], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_finger1_left", parent: Some(6), pivot: [2.35, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.84, 0.07, 0.54], to: [2.86, 1.17, 3.58], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.8, 0.22, 2.76], to: [2.9, 1.52, 4.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.92, 1.48, 2.97], to: [2.78, 1.63, 3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_finger1_right", parent: Some(7), pivot: [-2.35, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.86, 0.07, 0.54], to: [-1.84, 1.17, 3.58], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.9, 0.22, 2.76], to: [-1.8, 1.52, 4.03], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-2.78, 1.48, 2.97], to: [-1.92, 1.63, 3.4], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_talon1_left", parent: Some(14), pivot: [2.35, 0.99, 3.94], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.92, 0.66, 3.73], to: [2.78, 1.42, 4.87], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.04, 0.76, 4.83], to: [2.66, 1.32, 5.41], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [2.156, 0.84, 5.36], to: [2.544, 1.22, 5.83], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [2.262, 0.91, 5.78], to: [2.438, 1.08, 6.19], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_talon1_right", parent: Some(15), pivot: [-2.35, 0.99, 3.94], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.78, 0.66, 3.73], to: [-1.92, 1.42, 4.87], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-2.66, 0.76, 4.83], to: [-2.04, 1.32, 5.41], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.544, 0.84, 5.36], to: [-2.156, 1.22, 5.83], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-2.438, 0.91, 5.78], to: [-2.262, 1.08, 6.19], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_finger2_left", parent: Some(6), pivot: [3.26, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, 24.0, 0.0], cubes: &[
            Cube { from: [2.75, 0.05, 0.54], to: [3.77, 1.19, 2.72], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [2.71, 0.22, 1.9], to: [3.81, 1.52, 3.17], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.83, 1.48, 2.11], to: [3.69, 1.63, 2.54], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_finger2_right", parent: Some(7), pivot: [-3.26, 0.83, 0.68], shift: [0.0, 0.0, 0.0], turn: [0.0, -24.0, 0.0], cubes: &[
            Cube { from: [-3.77, 0.05, 0.54], to: [-2.75, 1.19, 2.72], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.81, 0.22, 1.9], to: [-2.71, 1.52, 3.17], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-3.69, 1.48, 2.11], to: [-2.83, 1.63, 2.54], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "foot_talon2_left", parent: Some(18), pivot: [3.26, 0.99, 3.08], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [2.83, 0.66, 2.87], to: [3.69, 1.42, 4.01], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [2.95, 0.76, 3.97], to: [3.57, 1.32, 4.55], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.066, 0.84, 4.5], to: [3.454, 1.22, 4.97], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.172, 0.91, 4.92], to: [3.348, 1.08, 5.33], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "foot_talon2_right", parent: Some(19), pivot: [-3.26, 0.99, 3.08], shift: [0.0, 0.0, 0.0], turn: [22.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.69, 0.66, 2.87], to: [-2.83, 1.42, 4.01], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-3.57, 0.76, 3.97], to: [-2.95, 1.32, 4.55], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.454, 0.84, 4.5], to: [-3.066, 1.22, 4.97], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.348, 0.91, 4.92], to: [-3.172, 1.08, 5.33], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "coat_tail_left", parent: Some(0), pivot: [3.7, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 4.0], cubes: &[
            Cube { from: [3.0, 9.0, -3.3], to: [5.1, 22.2, 3.3], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [3.3, 6.0, -3.4], to: [4.6, 10.0, 1.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.2, 10.5, -3.6], to: [3.8, 20.0, -2.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.8, 7.6, -3.5], to: [3.2, 12.0, -2.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "coat_tail_right", parent: Some(0), pivot: [-3.7, 20.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -4.0], cubes: &[
            Cube { from: [-5.1, 9.0, -3.3], to: [-3.0, 22.2, 3.3], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-4.6, 6.0, -3.4], to: [-3.3, 10.0, 1.6], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.8, 10.5, -3.6], to: [-0.2, 20.0, -2.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.2, 7.6, -3.5], to: [-1.8, 12.0, -2.7], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_left", parent: Some(1), pivot: [7.1, 43.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 4.0], cubes: &[
            Cube { from: [5.2, 28.45, -1.9], to: [9.0, 45.0, 1.9], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.8, 42.6, -2.35], to: [9.4, 46.0, 2.35], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "arm_right", parent: Some(1), pivot: [-7.1, 43.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -4.0], cubes: &[
            Cube { from: [-9.0, 28.45, -1.9], to: [-5.2, 45.0, 1.9], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-9.4, 42.6, -2.35], to: [-4.8, 46.0, 2.35], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "forearm_left", parent: Some(24), pivot: [7.1, 29.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, -3.0], cubes: &[
            Cube { from: [5.36, 10.0, -1.8], to: [8.84, 29.5, 1.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [4.94, 9.0, -2.2], to: [9.26, 12.2, 2.2], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [7.45, 13.0, 1.78], to: [8.2, 17.0, 1.96], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "forearm_right", parent: Some(25), pivot: [-7.1, 29.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 3.0], cubes: &[
            Cube { from: [-8.84, 20.0, -1.8], to: [-5.36, 29.5, 1.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-9.26, 19.0, -2.2], to: [-4.94, 22.2, 2.2], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-8.2, 23.0, 1.78], to: [-7.45, 27.0, 1.96], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "hand_left", parent: Some(26), pivot: [7.1, 10.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.48, 6.32, -1.1], to: [8.72, 10.0, 1.24], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.12, 6.45, 0.34], to: [5.97, 8.52, 1.88], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "hand_right", parent: Some(27), pivot: [-7.1, 10.0, 0.0], shift: [0.0, 10.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.72, 6.32, -1.1], to: [-5.48, 10.0, 1.24], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.97, 6.45, 0.34], to: [-5.12, 8.52, 1.88], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "talon3_left", parent: Some(28), pivot: [5.5, 6.8, 1.56], shift: [0.0, 0.0, 0.0], turn: [-30.0, 0.0, -18.0], cubes: &[
            Cube { from: [5.01, 4.96, 1.12], to: [5.95, 7.26, 2.03], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.15, 3.85, 1.38], to: [5.86, 5.25, 2.13], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [5.31, 3.12, 1.95], to: [5.71, 4.16, 2.43], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "talon3_right", parent: Some(29), pivot: [-5.5, 6.8, 1.56], shift: [0.0, 0.0, 0.0], turn: [-30.0, 0.0, 18.0], cubes: &[
            Cube { from: [-5.95, 4.96, 1.12], to: [-5.01, 7.26, 2.03], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-5.86, 3.85, 1.38], to: [-5.15, 5.25, 2.13], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
            Cube { from: [-5.71, 3.12, 1.95], to: [-5.31, 4.16, 2.43], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "fingers_left", parent: Some(28), pivot: [7.1, 7.0, 0.25], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "fingers_right", parent: Some(29), pivot: [-7.1, 7.0, 0.25], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "finger0_left", parent: Some(32), pivot: [5.93, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-21.0, 0.0, -17.0], cubes: &[
            Cube { from: [5.38, 4.41, -0.31], to: [6.48, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.33, 4.2, -0.49], to: [6.53, 5.34, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger0_right", parent: Some(33), pivot: [-5.93, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-21.0, 0.0, 17.0], cubes: &[
            Cube { from: [-6.48, 4.41, -0.31], to: [-5.38, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.53, 4.2, -0.49], to: [-5.33, 5.34, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger0_talon_left", parent: Some(34), pivot: [5.93, 4.65, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, 5.0], cubes: &[
            Cube { from: [5.46, 2.94, -0.25], to: [6.4, 4.74, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [5.45, 2.52, -0.29], to: [6.41, 3.43, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "finger0_talon_right", parent: Some(35), pivot: [-5.93, 4.65, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, -5.0], cubes: &[
            Cube { from: [-6.4, 2.94, -0.25], to: [-5.46, 4.74, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-6.41, 2.52, -0.29], to: [-5.45, 3.43, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon0_left", parent: Some(36), pivot: [5.93, 2.8, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 6.0], cubes: &[
            Cube { from: [5.543, 1.52, -0.21], to: [6.317, 3.04, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon0_right", parent: Some(37), pivot: [-5.93, 2.8, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, -6.0], cubes: &[
            Cube { from: [-6.317, 1.52, -0.21], to: [-5.543, 3.04, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon0_2_left", parent: Some(38), pivot: [5.93, 1.65, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [5.62, 0.61, -0.075], to: [6.24, 1.85, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [5.737, -0.24, 0.045], to: [6.123, 0.66, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [5.844, -1.02, 0.147], to: [6.016, -0.21, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "talon0_2_right", parent: Some(39), pivot: [-5.93, 1.65, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.24, 0.61, -0.075], to: [-5.62, 1.85, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-6.123, -0.24, 0.045], to: [-5.737, 0.66, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-6.016, -1.02, 0.147], to: [-5.844, -0.21, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "finger1_left", parent: Some(32), pivot: [7.1, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-15.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.55, 3.78, -0.31], to: [7.65, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.5, 3.57, -0.49], to: [7.7, 4.71, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger1_right", parent: Some(33), pivot: [-7.1, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-15.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.65, 3.78, -0.31], to: [-6.55, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.7, 3.57, -0.49], to: [-6.5, 4.71, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger1_talon_left", parent: Some(42), pivot: [7.1, 4.02, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.63, 2.31, -0.25], to: [7.57, 4.11, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.62, 1.89, -0.29], to: [7.58, 2.8, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "finger1_talon_right", parent: Some(43), pivot: [-7.1, 4.02, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.57, 2.31, -0.25], to: [-6.63, 4.11, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-7.58, 1.89, -0.29], to: [-6.62, 2.8, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon1_left", parent: Some(44), pivot: [7.1, 2.17, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.713, 0.89, -0.21], to: [7.487, 2.41, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon1_right", parent: Some(45), pivot: [-7.1, 2.17, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.487, 0.89, -0.21], to: [-6.713, 2.41, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon1_2_left", parent: Some(46), pivot: [7.1, 1.02, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [6.79, -0.02, -0.075], to: [7.41, 1.22, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [6.907, -0.87, 0.045], to: [7.293, 0.03, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [7.014, -1.65, 0.147], to: [7.186, -0.84, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "talon1_2_right", parent: Some(47), pivot: [-7.1, 1.02, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.41, -0.02, -0.075], to: [-6.79, 1.22, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-7.293, -0.87, 0.045], to: [-6.907, 0.03, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-7.186, -1.65, 0.147], to: [-7.014, -0.84, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "finger2_left", parent: Some(32), pivot: [8.27, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, 17.0], cubes: &[
            Cube { from: [7.72, 4.69, -0.31], to: [8.82, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [7.67, 4.48, -0.49], to: [8.87, 5.62, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger2_right", parent: Some(33), pivot: [-8.27, 7.0, 0.24], shift: [0.0, 0.0, 0.0], turn: [-9.0, 0.0, -17.0], cubes: &[
            Cube { from: [-8.82, 4.69, -0.31], to: [-7.72, 7.48, 0.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-8.87, 4.48, -0.49], to: [-7.67, 5.62, 1.01], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "finger2_talon_left", parent: Some(50), pivot: [8.27, 4.93, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, -5.0], cubes: &[
            Cube { from: [7.8, 3.22, -0.25], to: [8.74, 5.02, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [7.79, 2.8, -0.29], to: [8.75, 3.71, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "finger2_talon_right", parent: Some(51), pivot: [-8.27, 4.93, 0.25], shift: [0.0, 0.0, 0.0], turn: [25.0, 0.0, 5.0], cubes: &[
            Cube { from: [-8.74, 3.22, -0.25], to: [-7.8, 5.02, 0.77], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-8.75, 2.8, -0.29], to: [-7.79, 3.71, 0.81], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon2_left", parent: Some(52), pivot: [8.27, 3.08, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, -6.0], cubes: &[
            Cube { from: [7.883, 1.8, -0.21], to: [8.657, 3.32, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon2_right", parent: Some(53), pivot: [-8.27, 3.08, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 6.0], cubes: &[
            Cube { from: [-8.657, 1.8, -0.21], to: [-7.883, 3.32, 0.71], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "talon2_2_left", parent: Some(54), pivot: [8.27, 1.93, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.96, 0.89, -0.075], to: [8.58, 2.13, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [8.077, 0.04, 0.045], to: [8.463, 0.94, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [8.184, -0.74, 0.147], to: [8.356, 0.07, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "talon2_2_right", parent: Some(55), pivot: [-8.27, 1.93, 0.25], shift: [0.0, 0.0, 0.0], turn: [38.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.58, 0.89, -0.075], to: [-7.96, 2.13, 0.58], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-8.463, 0.04, 0.045], to: [-8.077, 0.94, 0.45], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-8.356, -0.74, 0.147], to: [-8.184, 0.07, 0.34], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "harness", parent: Some(1), pivot: [0.0, 39.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.2, 34.0, -4.7], to: [-2.4, 44.55, -2.8], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-4.1, 43.0, -3.6], to: [-2.5, 44.56, 2.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [2.4, 34.0, -4.7], to: [4.2, 44.55, -2.8], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [2.5, 43.0, -3.6], to: [4.1, 44.56, 2.0], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "basket", parent: Some(1), pivot: [0.0, 38.0, -3.3], shift: [0.0, 0.0, 0.0], turn: [-4.0, 0.0, -6.0], cubes: &[
            Cube { from: [-4.4, 21.0, -8.6], to: [4.3, 36.0, -2.95], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-5.2, 22.0, -7.8], to: [5.25, 32.0, -3.4], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.6, 19.5, -7.9], to: [3.6, 23.0, -3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.4, 35.0, -8.0], to: [3.2, 38.0, -3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-2.4, 36.0, -7.8], to: [2.4, 40.0, -3.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.0, 37.2, -8.25], to: [3.0, 38.6, -3.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-0.7, 37.06, -8.95], to: [1.0, 38.84, -8.05], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.3, 39.02, -8.5], to: [0.3, 41.4, -3.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [0.25, 39.0, -7.2], to: [3.8, 42.4, -2.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-4.5, 22.4, -9.0], to: [4.45, 24.1, -8.45], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-3.2, 31.7, -8.94], to: [3.4, 32.9, -8.48], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.2, 24.8, -8.87], to: [-3.23, 25.26, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.2, 24.8, -8.87], to: [4.17, 25.26, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.2, 27.0, -8.87], to: [-3.23, 27.46, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.2, 27.0, -8.87], to: [4.17, 27.46, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.2, 29.3, -8.87], to: [-3.23, 29.76, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.2, 29.3, -8.87], to: [4.17, 29.76, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.2, 31.3, -8.87], to: [-3.23, 31.76, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.2, 31.3, -8.87], to: [4.17, 31.76, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.2, 33.6, -8.87], to: [-3.23, 34.06, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.2, 33.6, -8.87], to: [4.17, 34.06, -8.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-2.8, 26.5, -9.17], to: [3.2, 30.5, -8.85], grow: 0.0, faces: [12, 12, 12, 12, 12, 13] },
            Cube { from: [-0.5, 27.6, -9.46], to: [0.9, 29.0, -9.15], grow: 0.0, faces: [10, 10, 10, 10, 10, 14] },
        ] },
        Bone { name: "handle", parent: Some(59), pivot: [1.7, 38.0, -8.6], shift: [0.0, 0.0, 0.0], turn: [4.0, 0.0, 12.0], cubes: &[
            Cube { from: [1.32, 32.0, -9.44], to: [2.04, 38.0, -8.74], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [0.45, 28.0, -9.67], to: [3.0, 33.0, -9.39], grow: 0.0, faces: [12, 12, 12, 12, 12, 15] },
        ] },
        Bone { name: "sack", parent: Some(1), pivot: [0.0, 39.0, -4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -5.0], cubes: &[
            Cube { from: [-7.3, 16.0, -20.0], to: [7.3, 33.0, -3.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-8.9, 18.0, -18.7], to: [8.9, 30.0, -5.1], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-6.0, 13.8, -18.6], to: [5.7, 17.0, -6.0], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-5.4, 32.02, -17.5], to: [5.4, 36.0, -4.4], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.8, 35.0, -14.0], to: [3.8, 38.0, -4.5], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-2.4, 36.0, -11.2], to: [2.4, 40.0, -7.0], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.0, 37.2, -11.65], to: [3.0, 38.6, -6.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-0.7, 37.06, -12.35], to: [1.0, 38.84, -11.45], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.3, 39.02, -11.9], to: [0.3, 41.4, -6.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [0.25, 39.0, -10.6], to: [3.8, 42.4, -6.2], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-7.4, 16.9, -20.4], to: [7.4, 18.3, -4.5], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.45, 28.6, -20.41], to: [7.45, 30.1, -4.5], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-4.8, 24.0, -20.55], to: [5.6, 31.6, -19.7], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-5.4, 23.5, -21.1], to: [5.7, 25.9, -19.9], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
            Cube { from: [-7.0, 19.3, -20.6], to: [-5.45, 19.91, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 19.3, -20.6], to: [7.15, 19.91, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-7.0, 21.5, -20.6], to: [-5.45, 22.11, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 21.5, -20.6], to: [7.15, 22.11, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-7.0, 23.7, -20.6], to: [-5.45, 24.31, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 23.7, -20.6], to: [7.15, 24.31, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-7.0, 26.0, -20.6], to: [-5.45, 26.61, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 26.0, -20.6], to: [7.15, 26.61, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-7.0, 28.0, -20.6], to: [-5.45, 28.61, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 28.0, -20.6], to: [7.15, 28.61, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-7.0, 30.7, -20.6], to: [-5.45, 31.31, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [5.6, 30.7, -20.6], to: [7.15, 31.31, -19.88], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-4.3, 25.0, -21.3], to: [-3.61, 30.3, -20.56], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [3.5, 25.0, -21.3], to: [4.19, 30.3, -20.56], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
        ] },
        Bone { name: "sack_head", parent: Some(61), pivot: [0.0, 32.0, -19.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.5, 29.2, -21.9], to: [4.9, 33.7, -15.1], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-3.4, 32.0, -21.2], to: [3.1, 35.6, -15.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
            Cube { from: [-2.5, 27.1, -20.95], to: [-1.55, 28.15, -20.6], grow: 0.0, faces: [17, 17, 17, 17, 17, 17] },
            Cube { from: [0.12, 28.65, -22.3], to: [0.83, 30.2, -21.4], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [1.1, 28.65, -22.3], to: [1.81, 30.56, -21.4], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [2.08, 28.65, -22.3], to: [2.79, 30.92, -21.4], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [0.1, 27.4, -21.93], to: [0.85, 29.0, -20.3], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [1.08, 27.4, -21.93], to: [1.83, 29.0, -20.3], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [2.06, 27.4, -21.93], to: [2.81, 29.0, -20.3], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
        ] },
        Bone { name: "sack_foot_left", parent: Some(61), pivot: [3.4, 21.0, -18.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.5, 18.6, -21.7], to: [5.6, 23.7, -15.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
        ] },
        Bone { name: "sack_foot_right", parent: Some(61), pivot: [-3.4, 21.0, -18.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.6, 18.6, -21.7], to: [-1.5, 23.7, -15.6], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
        ] },
        Bone { name: "sack_side_left", parent: Some(61), pivot: [8.0, 24.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [7.3, 21.0, -16.0], to: [10.1, 27.0, -8.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
        ] },
        Bone { name: "sack_side_right", parent: Some(61), pivot: [-8.0, 24.0, -13.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-10.1, 21.0, -16.0], to: [-7.3, 27.0, -8.8], grow: 0.0, faces: [11, 11, 11, 11, 11, 11] },
        ] },
        Bone { name: "sack_letter", parent: Some(64), pivot: [-3.5, 22.0, -22.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 13.0], cubes: &[
            Cube { from: [-6.5, 19.6, -22.0], to: [-0.5, 23.6, -21.68], grow: 0.0, faces: [12, 12, 12, 12, 12, 13] },
            Cube { from: [-4.2, 20.7, -22.29], to: [-2.8, 22.1, -21.98], grow: 0.0, faces: [10, 10, 10, 10, 10, 14] },
        ] },
        Bone { name: "sack_thread", parent: Some(61), pivot: [0.0, 38.0, -12.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 24.0], cubes: &[
            Cube { from: [-0.35, 37.0, -17.0], to: [0.35, 38.0, -11.8], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-0.33, 34.0, -21.0], to: [0.33, 37.24, -16.3], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-0.35, 32.0, -22.75], to: [0.35, 34.2, -20.7], grow: 0.0, faces: [12, 12, 12, 12, 12, 12] },
            Cube { from: [-1.4, 29.0, -22.9], to: [1.0, 34.0, -22.5], grow: 0.0, faces: [12, 12, 12, 12, 12, 15] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 46.0, 3.0], shift: [0.0, 0.0, 4.2], turn: [5.0, 0.0, 13.0], cubes: &[
            Cube { from: [-4.25, 44.02, -1.0], to: [4.25, 50.0, 6.3], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-4.5, 44.0, -1.4], to: [4.5, 49.5, 2.0], grow: 0.0, faces: [19, 19, 19, 19, 19, 19] },
            Cube { from: [-0.78, 44.15, 6.2], to: [0.53, 46.2, 7.23], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
        ] },
        Bone { name: "grin", parent: Some(69), pivot: [0.0, 43.7, 6.8], shift: [0.0, 0.0, -5.7], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.7, 43.23, 6.63], to: [2.7, 43.83, 6.81], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-3.22, 43.42, 6.65], to: [-1.74, 44.05, 6.84], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-3.61, 43.72, 6.57], to: [-2.77, 44.36, 6.78], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-3.95, 44.05, 6.34], to: [-3.36, 44.75, 6.6], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-4.1, 44.49, 6.3], to: [-3.83, 45.11, 6.48], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [1.74, 43.42, 6.65], to: [3.22, 44.05, 6.84], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [2.77, 43.72, 6.57], to: [3.61, 44.36, 6.78], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [3.36, 44.05, 6.34], to: [3.95, 44.75, 6.6], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [3.83, 44.49, 6.3], to: [4.1, 45.11, 6.48], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [3.63, 44.83, 6.29], to: [3.87, 45.47, 6.43], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
        ] },
        Bone { name: "neck", parent: Some(1), pivot: [0.0, 44.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.8, 42.0, 1.0], to: [2.8, 47.0, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lip", parent: Some(69), pivot: [0.0, 44.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.24, 42.46, 0.85], to: [3.24, 43.94, 4.2], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-3.9, 42.44, 0.82], to: [-2.97, 44.0, 6.42], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-3.12, 42.42, 3.9], to: [-2.67, 43.92, 6.46], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-2.77, 42.43, 4.0], to: [-2.41, 43.96, 5.91], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [-3.18, 42.4, 4.1], to: [-1.73, 42.57, 6.52], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-3.26, 42.56, 4.15], to: [-2.1, 42.78, 6.54], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-3.28, 43.75, 4.11], to: [-1.86, 43.98, 6.58], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-2.2, 43.89, 4.15], to: [-1.31, 44.0, 6.64], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [2.97, 42.44, 0.82], to: [3.9, 44.0, 6.42], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [2.67, 42.42, 3.9], to: [3.12, 43.92, 6.46], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [2.41, 42.43, 4.0], to: [2.77, 43.96, 5.91], grow: 0.0, faces: [16, 16, 16, 16, 16, 16] },
            Cube { from: [1.73, 42.4, 4.1], to: [3.18, 42.57, 6.52], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [2.1, 42.56, 4.15], to: [3.26, 42.78, 6.54], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [1.86, 43.75, 4.11], to: [3.28, 43.98, 6.58], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [1.31, 43.89, 4.15], to: [2.2, 44.0, 6.64], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-2.9, 42.82, 5.9], to: [-2.62, 43.57, 6.49], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.57, 43.24, 5.94], to: [2.87, 43.73, 6.48], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [2.11, 42.59, 6.43], to: [2.46, 42.85, 6.59], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-2.35, 43.71, 6.38], to: [-1.92, 43.88, 6.63], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [-1.77, 42.48, 4.1], to: [1.77, 42.55, 6.39], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
            Cube { from: [-2.18, 43.87, 4.1], to: [1.54, 43.92, 6.41], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
        ] },
        Bone { name: "furrow", parent: Some(72), pivot: [0.0, 43.2, 5.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.78, 42.46, 4.17], to: [2.78, 43.94, 5.28], grow: 0.0, faces: [16, 16, 16, 16, 21, 16] },
        ] },
        Bone { name: "jaw", parent: Some(69), pivot: [0.0, 42.4, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.8, 41.55, 0.8], to: [3.87, 42.47, 6.5], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-2.66, 41.08, 3.7], to: [2.43, 41.7, 6.42], grow: 0.0, faces: [18, 18, 18, 18, 18, 18] },
            Cube { from: [-1.92, 42.25, 6.32], to: [1.65, 42.53, 6.6], grow: 0.0, faces: [20, 20, 20, 20, 20, 20] },
        ] },
        Bone { name: "horn1_left", parent: Some(69), pivot: [3.0, 49.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [-11.31, 0.0, -36.87], cubes: &[
            Cube { from: [1.15, 48.279, -0.85], to: [4.85, 54.654, 2.85], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [1.039, 49.18, -0.961], to: [4.961, 49.64, 2.961], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn1_right", parent: Some(69), pivot: [-3.0, 49.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [-11.31, 0.0, 36.87], cubes: &[
            Cube { from: [-4.85, 48.279, -0.85], to: [-1.15, 54.654, 2.85], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-4.961, 49.18, -0.961], to: [-1.039, 49.64, 2.961], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn2_left", parent: Some(69), pivot: [6.0, 53.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.636, 0.0, -75.964], cubes: &[
            Cube { from: [4.47, 52.403, -1.53], to: [7.53, 57.641, 1.53], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [4.378, 53.18, -1.622], to: [7.622, 53.64, 1.622], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn2_right", parent: Some(69), pivot: [-6.0, 53.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-9.636, 0.0, 75.964], cubes: &[
            Cube { from: [-7.53, 52.403, -1.53], to: [-4.47, 57.641, 1.53], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-7.622, 53.18, -1.622], to: [-4.378, 53.64, 1.622], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn3_left", parent: Some(69), pivot: [10.0, 54.0, -0.7], shift: [0.0, 0.0, 0.0], turn: [6.846, 0.0, -120.964], cubes: &[
            Cube { from: [8.67, 53.481, -2.03], to: [11.33, 60.272, 0.63], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [8.59, 54.18, -2.11], to: [11.41, 54.64, 0.71], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn3_right", parent: Some(69), pivot: [-10.0, 54.0, -0.7], shift: [0.0, 0.0, 0.0], turn: [6.846, 0.0, 120.964], cubes: &[
            Cube { from: [-11.33, 53.481, -2.03], to: [-8.67, 60.272, 0.63], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-11.41, 54.18, -2.11], to: [-8.59, 54.64, 0.71], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn4_left", parent: Some(69), pivot: [15.0, 51.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [24.095, 0.0, -63.435], cubes: &[
            Cube { from: [13.93, 50.583, -1.07], to: [16.07, 53.77, 1.07], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [13.866, 51.18, -1.134], to: [16.134, 51.64, 1.134], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn4_right", parent: Some(69), pivot: [-15.0, 51.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [24.095, 0.0, 63.435], cubes: &[
            Cube { from: [-16.07, 50.583, -1.07], to: [-13.93, 53.77, 1.07], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-16.134, 51.18, -1.134], to: [-13.866, 51.64, 1.134], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn5_left", parent: Some(69), pivot: [17.0, 52.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [3.724, 0.0, -12.529], cubes: &[
            Cube { from: [16.1, 51.649, 0.1], to: [17.9, 56.89, 1.9], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [16.046, 52.18, 0.046], to: [17.954, 52.64, 1.954], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn5_right", parent: Some(69), pivot: [-17.0, 52.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [3.724, 0.0, 12.529], cubes: &[
            Cube { from: [-17.9, 51.649, 0.1], to: [-16.1, 56.89, 1.9], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-17.954, 52.18, 0.046], to: [-16.046, 52.64, 1.954], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn6_left", parent: Some(69), pivot: [18.0, 56.5, 1.3], shift: [0.0, 0.0, 0.0], turn: [5.667, 0.0, 29.745], cubes: &[
            Cube { from: [17.48, 56.297, 0.78], to: [18.52, 60.707, 1.82], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [17.449, 56.68, 0.749], to: [18.551, 57.14, 1.851], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "horn6_right", parent: Some(69), pivot: [-18.0, 56.5, 1.3], shift: [0.0, 0.0, 0.0], turn: [5.667, 0.0, -29.745], cubes: &[
            Cube { from: [-18.52, 56.297, 0.78], to: [-17.48, 60.707, 1.82], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [-18.551, 56.68, 0.749], to: [-17.449, 57.14, 1.851], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "cap", parent: Some(69), pivot: [0.0, 49.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.85, 48.7, -1.8], to: [4.85, 51.0, 6.9], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
            Cube { from: [-4.1, 50.6, -1.2], to: [4.1, 54.2, 6.3], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "cap1", parent: Some(87), pivot: [-1.0, 53.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 61.0], cubes: &[
            Cube { from: [-3.9, 52.0, -0.1], to: [1.9, 59.0, 5.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "cap2", parent: Some(88), pivot: [-1.0, 58.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 77.0], cubes: &[
            Cube { from: [-3.0, 57.0, 1.0], to: [1.0, 64.0, 5.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "cap3", parent: Some(89), pivot: [-1.0, 63.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 34.0], cubes: &[
            Cube { from: [-2.2, 62.0, 1.8], to: [0.2, 69.0, 4.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "pompom", parent: Some(90), pivot: [-1.0, 69.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 8.0], cubes: &[
            Cube { from: [-2.65, 68.3, 1.4], to: [0.65, 71.6, 4.6], grow: 0.0, faces: [22, 22, 22, 22, 23, 22] },
        ] },
        Bone { name: "beard0", parent: Some(1), pivot: [-3.3, 43.0, 4.2], shift: [0.0, 0.0, 0.0], turn: [-5.0, 0.0, -8.58], cubes: &[
            Cube { from: [-4.64, 33.0, 4.0], to: [-1.96, 43.0, 4.35], grow: 0.0, faces: [12, 12, 12, 12, 15, 12] },
        ] },
        Bone { name: "beard1", parent: Some(1), pivot: [-1.35, 43.0, 4.2], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, -3.51], cubes: &[
            Cube { from: [-2.69, 28.0, 4.0], to: [-0.01, 43.0, 4.35], grow: 0.0, faces: [12, 12, 12, 12, 15, 12] },
        ] },
        Bone { name: "beard2", parent: Some(1), pivot: [1.25, 43.0, 4.2], shift: [0.0, 0.0, 0.0], turn: [-7.0, 0.0, 3.25], cubes: &[
            Cube { from: [-0.09, 31.0, 4.0], to: [2.59, 43.0, 4.35], grow: 0.0, faces: [12, 12, 12, 12, 15, 12] },
        ] },
        Bone { name: "beard3", parent: Some(1), pivot: [3.25, 43.0, 4.2], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, 8.45], cubes: &[
            Cube { from: [1.91, 35.0, 4.0], to: [4.59, 43.0, 4.35], grow: 0.0, faces: [12, 12, 12, 12, 15, 12] },
        ] },
        Bone { name: "list0", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.63, -6.88, 0.0], to: [1.63, -0.12, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list1", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.65, -6.9, 0.0], to: [1.65, -0.1, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list2", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.67, -6.92, 0.0], to: [1.67, -0.08, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list3", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.69, -6.94, 0.0], to: [1.69, -0.06, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list4", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.71, -6.96, 0.0], to: [1.71, -0.04, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list5", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.73, -6.98, 0.0], to: [1.73, -0.02, 0.0], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list6", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.75, -7.0, -0.02], to: [1.75, 0.0, 0.02], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list7", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.77, -7.02, -0.04], to: [1.77, 0.02, 0.04], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list8", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.79, -7.04, -0.06], to: [1.79, 0.04, 0.06], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list9", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.81, -7.06, -0.08], to: [1.81, 0.06, 0.08], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list10", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.83, -7.08, -0.1], to: [1.83, 0.08, 0.1], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
        Bone { name: "list11", parent: None, pivot: [0.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.85, -7.1, -0.12], to: [1.85, 0.1, 0.12], grow: 0.0, faces: [12, 12, 12, 12, 15, 15] },
        ] },
    ],
};
