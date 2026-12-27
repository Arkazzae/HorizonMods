use super::*;

pub static HUSKY: Model = Model {
    id: "husky",
    scale: 1.1,
    lift: 0.0,
    pace: 2.04,
    atlas: [4, 4],
    glow_atlas: None,
    skins: &["black", "grey", "red", "white", "cream", "chocolate", "silver"],
    quads: 312,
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // husky_ciemna
        Face { paint: 1, cut: Cut::Tiled }, // husky_biala
        Face { paint: 2, cut: Cut::Tiled }, // dzianka_husky
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 8.0, 7.0]) }, // twarz_husky_ciemna
        Face { paint: 4, cut: Cut::Tiled }, // kopyto
        Face { paint: 5, cut: Cut::Tiled }, // jezyk
        Face { paint: 6, cut: Cut::Window([0.0, 0.0, 3.0, 3.0]) }, // skora_nietoperza
        Face { paint: 7, cut: Cut::Tiled }, // wstega
        Face { paint: 8, cut: Cut::Tiled }, // mosiadz
        Face { paint: 9, cut: Cut::Tiled }, // koc_kratka
        Face { paint: 10, cut: Cut::Tiled }, // puch
        Face { paint: 11, cut: Cut::Window([0.0, 0.0, 7.0, 7.0]) }, // cheek
        Face { paint: 12, cut: Cut::Window([0.0, 0.0, 14.0, 8.0]) }, // flank
        Face { paint: 13, cut: Cut::Window([0.0, 0.0, 4.0, 5.0]) }, // sock
        Face { paint: 14, cut: Cut::Tiled }, // sole
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 10.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.4, 6.6, -7.0], to: [3.4, 14.5, 7.0], grow: 0.0, faces: [0, 1, 12, 12, 1, 0] },
            Cube { from: [-3.75, 6.7, 3.3], to: [3.75, 14.4, 7.9], grow: 0.0, faces: [0, 1, 12, 12, 1, 0] },
        ] },
        Bone { name: "leg_front_left", parent: Some(0), pivot: [2.0, 8.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.48, 3.52, 3.175], to: [3.52, 9.32, 6.425], grow: 0.0, faces: [0, 1, 13, 13, 13, 13] },
        ] },
        Bone { name: "lower_front_left", parent: Some(1), pivot: [2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.84, 1.2, 3.66], to: [3.16, 4.65, 5.94], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.65, 0.0, 3.545], to: [3.35, 1.87, 6.675], grow: 0.0, faces: [1, 14, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_right", parent: Some(0), pivot: [-2.0, 8.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.52, 3.52, 3.175], to: [-0.48, 9.32, 6.425], grow: 0.0, faces: [0, 1, 13, 13, 13, 13] },
        ] },
        Bone { name: "lower_front_right", parent: Some(3), pivot: [-2.0, 4.0, 4.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.16, 1.2, 3.66], to: [-0.84, 4.65, 5.94], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.35, 0.0, 3.545], to: [-0.65, 1.87, 6.675], grow: 0.0, faces: [1, 14, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_left", parent: Some(0), pivot: [2.0, 8.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.48, 3.52, -6.625], to: [3.52, 9.32, -3.375], grow: 0.0, faces: [0, 1, 13, 13, 13, 13] },
        ] },
        Bone { name: "lower_back_left", parent: Some(5), pivot: [2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.84, 1.2, -6.14], to: [3.16, 4.65, -3.86], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [0.65, 0.0, -6.255], to: [3.35, 1.87, -3.125], grow: 0.0, faces: [1, 14, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_right", parent: Some(0), pivot: [-2.0, 8.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.52, 3.52, -6.625], to: [-0.48, 9.32, -3.375], grow: 0.0, faces: [0, 1, 13, 13, 13, 13] },
        ] },
        Bone { name: "lower_back_right", parent: Some(7), pivot: [-2.0, 4.0, -5.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.16, 1.2, -6.14], to: [-0.84, 4.65, -3.86], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-3.35, 0.0, -6.255], to: [-0.65, 1.87, -3.125], grow: 0.0, faces: [1, 14, 1, 1, 1, 1] },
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
            Cube { from: [-3.1, 10.45, 3.6], to: [3.1, 17.8, 9.3], grow: 0.0, faces: [0, 1, 11, 11, 1, 0] },
            Cube { from: [-2.8, 10.15, 8.3], to: [2.8, 15.3, 10.2], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "head", parent: Some(13), pivot: [0.0, 17.0, 7.6], shift: [0.0, 0.0, 0.0], turn: [-6.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 14.2, 5.12], to: [4.0, 21.2, 11.92], grow: 0.0, faces: [0, 1, 11, 11, 3, 0] },
            Cube { from: [-1.9, 15.0, 11.7], to: [1.9, 17.4, 15.1], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
            Cube { from: [-1.075, 16.45, 14.3], to: [1.075, 17.73, 15.6], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "eyelids", parent: Some(14), pivot: [0.0, 17.64, 11.92], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.925, 17.1, 11.825], to: [3.075, 18.27, 12.055], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-3.075, 17.1, 11.825], to: [-0.925, 18.27, 12.055], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "jaw", parent: Some(14), pivot: [0.0, 14.76, 11.2], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.575, 14.17, 11.03], to: [1.575, 15.21, 14.73], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "tongue", parent: Some(16), pivot: [0.0, 14.8, 14.8], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.86, 15.0, 14.0], to: [0.86, 15.23, 15.68], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "ear_left", parent: Some(14), pivot: [2.6, 20.8, 8.38], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -8.0], cubes: &[
            Cube { from: [1.3, 20.55, 7.605], to: [3.9, 23.55, 9.155], grow: 0.0, faces: [0, 0, 0, 0, 6, 0] },
            Cube { from: [2.02, 23.48, 7.68], to: [3.5, 24.38, 9.08], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "ear_right", parent: Some(14), pivot: [-2.6, 20.8, 8.38], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 8.0], cubes: &[
            Cube { from: [-3.9, 20.55, 7.605], to: [-1.3, 23.55, 9.155], grow: 0.0, faces: [0, 0, 0, 0, 6, 0] },
            Cube { from: [-3.5, 23.48, 7.68], to: [-2.02, 24.38, 9.08], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 13.2, -6.4], shift: [0.0, 0.0, 0.0], turn: [-34.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.625, 12.26, -8.34], to: [1.625, 18.11, -5.04], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail1", parent: Some(20), pivot: [0.0, 17.6, -6.69], shift: [0.0, 0.0, 0.0], turn: [58.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.9, 16.87, -8.59], to: [1.9, 22.01, -4.79], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail2", parent: Some(21), pivot: [0.0, 21.5, -6.69], shift: [0.0, 0.0, 0.0], turn: [69.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.725, 20.87, -8.455], to: [1.725, 25.01, -4.925], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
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
