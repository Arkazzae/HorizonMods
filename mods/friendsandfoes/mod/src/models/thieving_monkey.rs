use super::*;

pub static THIEVING_MONKEY: Model = Model {
    id: "thieving_monkey",
    scale: 0.77,
    lift: 0.0,
    pace: 2.24,
    atlas: [3, 3],
    glow_atlas: None,
    skins: &["default", "honey", "silver"],
    quads: 172,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 0.7, looped: true },
        Clip { name: "run", seconds: 0.44, looped: true },
        Clip { name: "grab", seconds: 2.4, looped: true },
        Clip { name: "threaten", seconds: 4.0, looped: true },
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
        Paint { tile: None, game: Some(("block/jungle_log", 0xffffff)), glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_fur
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 6.0, 4.0]) }, // ff_art13
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 8.0, 7.0]) }, // ff_art10
        Face { paint: 3, cut: Cut::Tiled }, // ff_milk
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 4.0, 2.0]) }, // ff_art11
        Face { paint: 5, cut: Cut::Tiled }, // ff_nut
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 2.0, 4.0]) }, // ff_art12
        Face { paint: 7, cut: Cut::Tiled }, // ff_gold
        Face { paint: 8, cut: Cut::Tiled }, // kora_drzewa
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 3.0, -1.98], to: [2.0, 6.0, 1.98], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "torso", parent: Some(0), pivot: [0.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 5.0, -2.0], to: [3.0, 9.0, 2.0], grow: 0.0, faces: [0, 0, 0, 0, 1, 0] },
        ] },
        Bone { name: "head", parent: Some(1), pivot: [0.0, 9.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.97, 9.03, -1.97], to: [3.97, 15.97, 3.97], grow: 0.0, faces: [0, 0, 0, 0, 2, 0] },
            Cube { from: [-1.97, 9.03, 4.03], to: [1.97, 10.97, 4.97], grow: 0.0, faces: [3, 3, 3, 3, 4, 3] },
            Cube { from: [-1.97, 16.03, -0.97], to: [0.97, 16.97, 1.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-0.97, 16.03, 2.03], to: [0.97, 16.97, 2.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "ear_left", parent: Some(2), pivot: [3.0, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [4.0, 10.0, 0.0], to: [6.0, 14.0, 2.0], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "ear_right", parent: Some(2), pivot: [-3.0, 11.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-6.0, 10.0, 0.0], to: [-4.0, 14.0, 2.0], grow: 0.0, faces: [5, 5, 5, 5, 6, 5] },
        ] },
        Bone { name: "cap", parent: Some(2), pivot: [0.0, 14.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 9.0], cubes: &[
        ] },
        Bone { name: "cap1", parent: Some(5), pivot: [0.0, 18.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-26.0, 0.0, 34.0], cubes: &[
        ] },
        Bone { name: "cap2", parent: Some(6), pivot: [0.0, 21.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [-10.0, 0.0, 44.0], cubes: &[
        ] },
        Bone { name: "arm_left", parent: Some(1), pivot: [4.0, 8.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 5.0, -1.0], to: [5.0, 9.0, 1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "arm_right", parent: Some(1), pivot: [-4.0, 8.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, 5.0, -1.0], to: [-3.0, 9.0, 1.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_left", parent: Some(8), pivot: [4.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.03, 2.03, -0.97], to: [4.97, 4.97, 0.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "forearm_right", parent: Some(9), pivot: [-4.0, 5.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.97, 2.03, -0.97], to: [-3.03, 4.97, 0.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "hand_left", parent: Some(10), pivot: [4.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [3.0, 0.0, -1.0], to: [5.0, 2.0, 2.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "hand_right", parent: Some(11), pivot: [-4.0, 2.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.95, 0.03, -0.95], to: [-3.05, 1.97, 1.97], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "leg_left", parent: Some(0), pivot: [2.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.03, 1.03, -0.97], to: [2.97, 4.97, 0.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.03, 0.03, -0.97], to: [2.97, 0.97, 2.97], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "leg_right", parent: Some(0), pivot: [-2.0, 4.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.97, 1.03, -0.97], to: [-1.03, 4.97, 0.97], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.97, 0.03, -0.97], to: [-1.03, 0.97, 2.97], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail0", parent: Some(0), pivot: [0.0, 5.0, -2.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.98, 4.0, -6.0], to: [0.98, 6.0, -2.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail1", parent: Some(16), pivot: [0.0, 5.0, -6.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -10.0], to: [1.0, 6.0, -6.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail2", parent: Some(17), pivot: [0.0, 5.0, -10.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.98, 4.0, -14.0], to: [0.98, 6.0, -10.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail3", parent: Some(18), pivot: [0.0, 5.0, -14.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -18.0], to: [1.0, 6.0, -14.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail4", parent: Some(19), pivot: [0.0, 5.0, -18.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.98, 4.0, -22.0], to: [0.98, 6.0, -18.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "tail5", parent: Some(20), pivot: [0.0, 5.0, -22.0], shift: [0.0, 0.0, 0.0], turn: [24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 4.0, -26.0], to: [1.0, 6.0, -22.0], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "loot", parent: Some(13), pivot: [-4.0, 0.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-5.0, -2.0, -1.0], to: [-3.0, 1.0, 1.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-5.5, -1.0, -0.5], to: [-5.0, 0.0, 0.5], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "branch", parent: None, pivot: [0.0, 34.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-16.0, 33.0, -5.0], to: [16.0, 36.0, -2.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
            Cube { from: [6.0, 36.0, -4.0], to: [8.0, 40.0, -2.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
    ],
};
