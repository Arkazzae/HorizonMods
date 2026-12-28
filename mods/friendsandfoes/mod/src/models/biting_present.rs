use super::*;

pub static BITING_PRESENT: Model = Model {
    id: "biting_present",
    scale: 1.0,
    lift: 0.0,
    pace: 2.0,
    atlas: [3, 3],
    glow_atlas: Some([1, 1]),
    skins: &["default", "fir", "frost", "vanilla", "plum", "ginger"],
    quads: 570,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 0.8, looped: true },
        Clip { name: "hide", seconds: 7.0, looped: true },
        Clip { name: "reveal", seconds: 1.0, looped: false },
        Clip { name: "walk", seconds: 0.8, looped: true },
        Clip { name: "attack", seconds: 0.8, looped: false },
    ],
    paints: &[
        Paint { tile: Some(0), game: None, glow: Glow::Never },
        Paint { tile: Some(1), game: None, glow: Glow::Never },
        Paint { tile: Some(2), game: None, glow: Glow::Never },
        Paint { tile: Some(3), game: None, glow: Glow::Never },
        Paint { tile: None, game: None, glow: Glow::Full(0) },
        Paint { tile: Some(4), game: None, glow: Glow::Never },
        Paint { tile: Some(5), game: None, glow: Glow::Never },
        Paint { tile: Some(6), game: None, glow: Glow::Never },
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // paszcza
        Face { paint: 1, cut: Cut::Window([0.0, 0.0, 16.0, 16.0]) }, // ff_art178
        Face { paint: 2, cut: Cut::Window([0.0, 0.0, 16.0, 10.0]) }, // ff_art176
        Face { paint: 3, cut: Cut::Tiled }, // zab
        Face { paint: 4, cut: Cut::Tiled }, // oko_krew
        Face { paint: 5, cut: Cut::Window([0.0, 0.0, 16.0, 6.0]) }, // ff_art177
        Face { paint: 6, cut: Cut::Tiled }, // jezyk
        Face { paint: 7, cut: Cut::Tiled }, // brudna_laska
    ],
    bones: &[
        Bone { name: "box", parent: None, pivot: [0.0, 6.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-8.0, 0.0, -8.0], to: [8.0, 9.98, 8.0], grow: 0.0, faces: [0, 1, 2, 2, 2, 2] },
            Cube { from: [-6.65, 10.02, 5.75], to: [-5.35, 11.2, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.325, 11.2, 6.075], to: [-5.675, 12.0, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.65, 10.02, 5.75], to: [-3.35, 11.56, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.325, 11.56, 6.075], to: [-3.675, 12.6, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.65, 10.02, 5.75], to: [-1.35, 11.92, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.325, 11.92, 6.075], to: [-1.675, 13.2, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.65, 10.02, 5.75], to: [0.65, 11.2, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-0.325, 11.2, 6.075], to: [0.325, 12.0, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.35, 10.02, 5.75], to: [2.65, 11.56, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.675, 11.56, 6.075], to: [2.325, 12.6, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.35, 10.02, 5.75], to: [4.65, 11.92, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.675, 11.92, 6.075], to: [4.325, 13.2, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.35, 10.02, 5.75], to: [6.65, 11.2, 7.05], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.675, 11.2, 6.075], to: [6.325, 12.0, 6.725], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.0, 10.02, 3.4], to: [-5.8, 11.2, 4.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.7, 11.2, 3.7], to: [-6.1, 12.0, 4.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.0, 10.02, 1.4], to: [-5.8, 11.8, 2.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.7, 11.8, 1.7], to: [-6.1, 13.0, 2.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.0, 10.02, -0.6], to: [-5.8, 11.2, 0.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.7, 11.2, -0.3], to: [-6.1, 12.0, 0.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.0, 10.02, -2.6], to: [-5.8, 11.8, -1.4], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.7, 11.8, -2.3], to: [-6.1, 13.0, -1.7], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-7.0, 10.02, -4.6], to: [-5.8, 11.2, -3.4], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.7, 11.2, -4.3], to: [-6.1, 12.0, -3.7], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.8, 10.02, 3.4], to: [7.0, 11.2, 4.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.1, 11.2, 3.7], to: [6.7, 12.0, 4.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.8, 10.02, 1.4], to: [7.0, 11.8, 2.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.1, 11.8, 1.7], to: [6.7, 13.0, 2.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.8, 10.02, -0.6], to: [7.0, 11.2, 0.6], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.1, 11.2, -0.3], to: [6.7, 12.0, 0.3], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.8, 10.02, -2.6], to: [7.0, 11.8, -1.4], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.1, 11.8, -2.3], to: [6.7, 13.0, -1.7], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.8, 10.02, -4.6], to: [7.0, 11.2, -3.4], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [6.1, 11.2, -4.3], to: [6.7, 12.0, -3.7], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "eyes", parent: Some(0), pivot: [0.0, 10.0, -3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.6, 9.0, -5.0], to: [-1.6, 13.0, -2.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.6, 9.0, -5.0], to: [4.6, 13.0, -2.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.8, 10.6, -2.2], to: [-2.4, 12.2, -1.6], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
            Cube { from: [2.4, 10.6, -2.2], to: [3.8, 12.2, -1.6], grow: 0.0, faces: [4, 4, 4, 4, 4, 4] },
        ] },
        Bone { name: "lid", parent: Some(0), pivot: [0.0, 10.0, -7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-7.97, 10.03, -7.97], to: [7.97, 15.97, 7.97], grow: 0.0, faces: [1, 0, 5, 5, 5, 5] },
            Cube { from: [-6.62, 8.59, 5.58], to: [-5.38, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.295, 7.63, 5.905], to: [-5.705, 8.53, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.906, 7.63, 5.58], to: [-3.666, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-4.581, 6.03, 5.905], to: [-3.991, 7.57, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-3.191, 8.11, 5.58], to: [-1.951, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-2.866, 6.83, 5.905], to: [-2.276, 8.05, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.477, 8.59, 5.58], to: [-0.237, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-1.152, 7.63, 5.905], to: [-0.562, 8.53, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.237, 7.63, 5.58], to: [1.477, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [0.562, 6.03, 5.905], to: [1.152, 7.57, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [1.951, 8.11, 5.58], to: [3.191, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [2.276, 6.83, 5.905], to: [2.866, 8.05, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.666, 8.59, 5.58], to: [4.906, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [3.991, 7.63, 5.905], to: [4.581, 8.53, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.38, 7.63, 5.58], to: [6.62, 9.97, 6.82], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.705, 6.03, 5.905], to: [6.295, 7.57, 6.495], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.72, 8.71, 3.48], to: [-5.68, 9.97, 4.52], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.445, 7.83, 3.755], to: [-5.955, 8.65, 4.245], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.72, 8.71, 1.147], to: [-5.68, 9.97, 2.187], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.445, 7.83, 1.422], to: [-5.955, 8.65, 1.912], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.72, 8.71, -1.187], to: [-5.68, 9.97, -0.147], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.445, 7.83, -0.912], to: [-5.955, 8.65, -0.422], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.72, 8.71, -3.52], to: [-5.68, 9.97, -2.48], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [-6.445, 7.83, -3.245], to: [-5.955, 8.65, -2.755], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.68, 8.71, 3.48], to: [6.72, 9.97, 4.52], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.955, 7.83, 3.755], to: [6.445, 8.65, 4.245], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.68, 8.71, 1.147], to: [6.72, 9.97, 2.187], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.955, 7.83, 1.422], to: [6.445, 8.65, 1.912], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.68, 8.71, -1.187], to: [6.72, 9.97, -0.147], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.955, 7.83, -0.912], to: [6.445, 8.65, -0.422], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.68, 8.71, -3.52], to: [6.72, 9.97, -2.48], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
            Cube { from: [5.955, 7.83, -3.245], to: [6.445, 8.65, -2.755], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "knot", parent: Some(2), pivot: [0.0, 13.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "bow_left", parent: Some(3), pivot: [1.0, 14.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 20.0], cubes: &[
        ] },
        Bone { name: "bow_right", parent: Some(3), pivot: [-1.0, 14.6, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, -20.0], cubes: &[
        ] },
        Bone { name: "end_left", parent: Some(3), pivot: [1.0, 14.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -34.0, -24.0], cubes: &[
        ] },
        Bone { name: "end_right", parent: Some(3), pivot: [-1.0, 14.0, 1.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 34.0, 24.0], cubes: &[
        ] },
        Bone { name: "tongue0", parent: Some(0), pivot: [0.0, 10.2, -1.0], shift: [0.0, 0.0, 0.0], turn: [-8.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 9.8, -1.0], to: [2.0, 10.8, 3.3], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tongue1", parent: Some(8), pivot: [0.0, 10.2, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.75, 9.82, 3.0], to: [1.75, 10.78, 7.3], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tongue2", parent: Some(9), pivot: [0.0, 10.2, 7.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 9.8, 7.0], to: [1.5, 10.8, 11.3], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tongue3", parent: Some(10), pivot: [0.0, 10.2, 11.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.25, 9.82, 11.0], to: [1.25, 10.78, 15.3], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "tongue4", parent: Some(11), pivot: [0.0, 10.2, 15.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 9.8, 15.0], to: [1.0, 10.8, 19.3], grow: 0.0, faces: [6, 6, 6, 6, 6, 6] },
        ] },
        Bone { name: "leg0_left", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 38.0, 0.0], cubes: &[
        ] },
        Bone { name: "leg0_right", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -38.0, 0.0], cubes: &[
        ] },
        Bone { name: "thigh0_left", parent: Some(13), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "thigh0_right", parent: Some(14), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "shin0_left", parent: Some(15), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin0_right", parent: Some(16), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "leg1_left", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 90.0, 0.0], cubes: &[
        ] },
        Bone { name: "leg1_right", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -90.0, 0.0], cubes: &[
        ] },
        Bone { name: "thigh1_left", parent: Some(19), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "thigh1_right", parent: Some(20), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "shin1_left", parent: Some(21), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin1_right", parent: Some(22), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "leg2_left", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 142.0, 0.0], cubes: &[
        ] },
        Bone { name: "leg2_right", parent: Some(0), pivot: [0.0, 3.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, -142.0, 0.0], cubes: &[
        ] },
        Bone { name: "thigh2_left", parent: Some(25), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "thigh2_right", parent: Some(26), pivot: [0.0, 3.0, 6.0], shift: [0.0, 0.0, 0.0], turn: [-52.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.9, 2.1, 5.0], to: [0.9, 3.9, 15.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
        ] },
        Bone { name: "shin2_left", parent: Some(27), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
        Bone { name: "shin2_right", parent: Some(28), pivot: [0.0, 3.0, 14.6], shift: [0.0, 0.0, 0.0], turn: [118.0, 0.0, 0.0], cubes: &[
            Cube { from: [-0.8, 2.2, 14.0], to: [0.8, 3.8, 29.0], grow: 0.0, faces: [7, 7, 7, 7, 7, 7] },
            Cube { from: [-0.45, 2.5, 29.0], to: [0.45, 3.5, 33.0], grow: 0.0, faces: [3, 3, 3, 3, 3, 3] },
        ] },
    ],
};
