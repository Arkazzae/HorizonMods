use super::*;

pub static HUSKY: Model = Model {
    id: "husky",
    scale: 1.1,
    lift: 0.0,
    pace: 2.04,
    atlas: [4, 3],
    glow_atlas: Some([1, 1]),
    skins: &["black", "grey", "red", "white", "cream", "chocolate", "silver"],
    quads: 366,
    options: &[
        Choice { name: "harness", on: false, bones: &[23] },
        Choice { name: "kerchief", on: false, bones: &[24] },
        Choice { name: "boots", on: false, bones: &[9, 10, 11, 12] },
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 0.8, looped: true },
        Clip { name: "run", seconds: 0.42, looped: true },
        Clip { name: "call", seconds: 6.0, looped: true },
        Clip { name: "dig", seconds: 2.4, looped: true },
        Clip { name: "shake", seconds: 2.0, looped: true },
        Clip { name: "rest", seconds: 6.0, looped: true },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Shine { tile: 0, level: 9 } },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
        Paint { tile: Some(7), game: None, glow: Glow::Never },
        Paint { tile: Some(8), game: None, glow: Glow::Never },
        Paint { tile: Some(9), game: None, glow: Glow::Never },
        Paint { tile: Some(10), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // husky_ciemna
        Face { paint: 1, cut: Cut::Tiled }, // husky_biala
        Face { paint: 2, cut: Cut::Tiled }, // dzianka_husky
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 7.0]) }, // twarz_husky_ciemna
        Face { paint: 4, cut: Cut::Tiled }, // kopyto
        Face { paint: 5, cut: Cut::Tiled }, // jezyk
        Face { paint: 6, cut: Cut::Tiled }, // skora_nietoperza
        Face { paint: 7, cut: Cut::Tiled }, // wstega
        Face { paint: 8, cut: Cut::Tiled }, // mosiadz
        Face { paint: 9, cut: Cut::Tiled }, // koc_kratka
        Face { paint: 10, cut: Cut::Tiled }, // puch
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 10.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.5, 6.8, -0.4], to: [3.5, 14.6, 7.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.0, 7.4, -7.0], to: [3.0, 13.9, 0.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.7, 6.1, -5.0], to: [2.7, 7.8, 6.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-2.8, 6.9, 6.4], to: [2.8, 13.0, 8.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.7, 7.0, -1.6], to: [-3.0, 10.38, 6.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [3.0, 7.0, -1.6], to: [3.7, 10.38, 6.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_left", parent: Some(0), pivot: [2.0, 8.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.45, 3.5, 3.05], to: [3.55, 10.0, 6.55], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_front_left", parent: Some(1), pivot: [2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.95, 1.6, 3.75], to: [3.05, 4.6, 5.85], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.55, 0.0, 3.35], to: [3.45, 2.2, 6.75], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_right", parent: Some(0), pivot: [-2.0, 8.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.55, 3.5, 3.05], to: [-0.45, 10.0, 6.55], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_front_right", parent: Some(3), pivot: [-2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.05, 1.6, 3.75], to: [-0.95, 4.6, 5.85], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.45, 0.0, 3.35], to: [-0.55, 2.2, 6.75], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_left", parent: Some(0), pivot: [2.0, 8.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.45, 3.5, -6.75], to: [3.55, 10.0, -3.25], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_back_left", parent: Some(5), pivot: [2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.98, 1.63, -6.02], to: [3.02, 4.57, -3.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.58, 0.03, -6.42], to: [3.42, 2.17, -3.08], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_right", parent: Some(0), pivot: [-2.0, 8.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.55, 3.5, -6.75], to: [-0.45, 10.0, -3.25], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "lower_back_right", parent: Some(7), pivot: [-2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.02, 1.63, -6.02], to: [-0.98, 4.57, -3.98], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.42, 0.03, -6.42], to: [-0.58, 2.17, -3.08], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "boot_front_left", parent: Some(2), pivot: [2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.3, -0.06, 3.1], to: [3.7, 2.5, 7.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [0.4, 2.3, 3.2], to: [3.6, 3.1, 6.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "boot_front_right", parent: Some(4), pivot: [-2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.7, -0.06, 3.1], to: [-0.3, 2.5, 7.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.6, 2.3, 3.2], to: [-0.4, 3.1, 6.4], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "boot_back_left", parent: Some(6), pivot: [2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.33, -0.03, -6.67], to: [3.67, 2.47, -2.83], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [0.43, 2.33, -6.57], to: [3.57, 3.07, -3.43], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "boot_back_right", parent: Some(8), pivot: [-2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.67, -0.03, -6.67], to: [-0.33, 2.47, -2.83], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
            Cube { from: [-3.57, 2.33, -6.57], to: [-0.43, 3.07, -3.43], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "neck", parent: Some(0), pivot: [0.0, 12.4, 6.0], shift: [0.0, 0.0, 0.0], turn: [6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.1, 10.8, 4.4], to: [3.1, 18.0, 9.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.7, 9.8, 7.4], to: [2.7, 15.4, 10.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "head", parent: Some(13), pivot: [0.0, 17.0, 7.6], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.38, 14.8, 6.0], to: [3.38, 20.4, 11.6], grow: 0.0, faces: [0, 1, 0, 0, 3, 0] },
            Cube { from: [-4.0, 14.4, 6.6], to: [-3.1, 17.6, 10.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [3.1, 14.4, 6.6], to: [4.0, 17.6, 10.6], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.6, 14.82, 11.42], to: [1.6, 17.1, 15.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.1, 16.9, 11.4], to: [1.1, 17.6, 14.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-0.9, 16.3, 14.8], to: [0.9, 17.8, 15.8], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "eyelids", parent: Some(14), pivot: [0.0, 18.0, 11.6], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.4, 17.2, 11.5], to: [-0.9, 18.3, 11.9], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.9, 17.2, 11.5], to: [3.4, 18.3, 11.9], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "jaw", parent: Some(14), pivot: [0.0, 14.76, 11.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.3, 13.8, 10.8], to: [1.3, 14.76, 14.8], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "tongue", parent: Some(16), pivot: [0.0, 14.8, 14.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.85, 14.8, 13.6], to: [0.85, 15.02, 16.2], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "ear_left", parent: Some(14), pivot: [2.2, 20.0, 8.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -6.0], cubes: &[
            Cube { from: [1.0, 19.8, 7.8], to: [3.4, 22.0, 9.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.5, 22.0, 8.0], to: [2.9, 23.8, 9.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [1.6, 20.2, 9.1], to: [2.8, 22.4, 9.35], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "ear_right", parent: Some(14), pivot: [-2.2, 20.0, 8.4], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 6.0], cubes: &[
            Cube { from: [-3.4, 19.8, 7.8], to: [-1.0, 22.0, 9.2], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.9, 22.0, 8.0], to: [-1.5, 23.8, 9.0], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.8, 20.2, 9.1], to: [-1.6, 22.4, 9.35], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 13.2, -6.4], shift: [0.0, 0.0, 0.0], turn: [-24.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.47, 12.63, -7.97], to: [1.47, 18.57, -5.23], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail1", parent: Some(20), pivot: [0.0, 18.0, -6.6], shift: [0.0, 0.0, 0.0], turn: [58.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.8, 17.4, -8.4], to: [1.8, 22.6, -4.8], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail2", parent: Some(21), pivot: [0.0, 22.2, -6.6], shift: [0.0, 0.0, 0.0], turn: [62.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 21.6, -8.2], to: [1.5, 26.0, -5.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "harness", parent: Some(0), pivot: [0.0, 12.0, 2.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.9, 6.5, 2.0], to: [3.9, 14.9, 3.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.9, 14.4, -6.8], to: [0.9, 15.1, 6.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-3.4, 9.0, 6.6], to: [3.4, 10.6, 8.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-4.0, 9.2, 2.6], to: [-3.4, 10.4, 7.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [3.4, 9.2, 2.6], to: [4.0, 10.4, 7.4], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.7, 14.8, -7.4], to: [0.7, 15.6, -6.2], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "kerchief", parent: Some(13), pivot: [0.0, 13.0, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.4, 12.2, 4.2], to: [3.4, 14.2, 10.5], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-2.4, 9.6, 10.12], to: [2.4, 13.0, 10.68], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
            Cube { from: [-1.2, 8.0, 10.1], to: [1.2, 9.8, 10.7], grow: 0.0, faces: [9, 9, 9, 9, 9, 9] },
        ] },
        Bone { name: "clod0", parent: None, pivot: [-2.0, 1.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 0.2, -2.0], to: [-1.4, 1.8, -0.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "clod1", parent: None, pivot: [-1.0, 1.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.6, 0.22, -1.98], to: [-0.4, 1.78, -0.42], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "clod2", parent: None, pivot: [0.0, 1.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 0.2, -2.0], to: [0.6, 1.8, -0.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "clod3", parent: None, pivot: [1.0, 1.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.4, 0.22, -1.98], to: [1.6, 1.78, -0.42], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
        Bone { name: "clod4", parent: None, pivot: [2.0, 1.0, -1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 0.2, -2.0], to: [2.6, 1.8, -0.4], grow: 0.0, faces: [10, 10, 10, 10, 10, 10] },
        ] },
    ],
};
