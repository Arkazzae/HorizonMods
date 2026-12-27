use super::*;

pub static FENNEC: Model = Model {
    id: "fennec",
    scale: 0.67,
    lift: 0.0,
    pace: 1.83,
    atlas: [3, 3],
    glow_atlas: None,
    skins: &["default", "snow", "walnut"],
    quads: 168,
    options: &[
    ],
    clips: &[
        Clip { name: "idle", seconds: 6.0, looped: true },
        Clip { name: "walk", seconds: 0.5, looped: true },
        Clip { name: "run", seconds: 0.36, looped: true },
        Clip { name: "notice", seconds: 5.0, looped: true },
        Clip { name: "dig", seconds: 4.0, looped: true },
        Clip { name: "hold", seconds: 6.0, looped: true },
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
    ],
    faces: &[
        Face { paint: 0, cut: Cut::Tiled }, // ff_fennec_dune
        Face { paint: 1, cut: Cut::Tiled }, // ff_fennec_bib_dune
        Face { paint: 2, cut: Cut::Tiled }, // ff_fennec_tip_dune
        Face { paint: 3, cut: Cut::Window([0.0, 0.0, 6.0, 5.0]) }, // ff_art35
        Face { paint: 4, cut: Cut::Window([0.0, 0.0, 8.0, 5.0]) }, // ff_art34
        Face { paint: 5, cut: Cut::Tiled }, // ff_ink
        Face { paint: 6, cut: Cut::Window([0.0, 1.0, 5.0, 5.0]) }, // ff_art36
        Face { paint: 6, cut: Cut::Window([1.0, 0.0, 3.0, 2.0]) }, // ff_art36
        Face { paint: 7, cut: Cut::Tiled }, // piach
    ],
    bones: &[
        Bone { name: "body", parent: None, pivot: [0.0, 6.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.48, 4.0, -5.0], to: [2.48, 9.0, 4.0], grow: 0.0, faces: [0, 1, 0, 0, 0, 0] },
            Cube { from: [-2.0, 4.0, 4.0], to: [2.0, 8.0, 5.0], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_left", parent: Some(0), pivot: [1.5, 5.0, 2.75], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.5, 1.0, 1.75], to: [2.5, 5.0, 3.75], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.5, 0.0, 1.75], to: [2.5, 1.0, 3.75], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_front_right", parent: Some(0), pivot: [-1.5, 5.0, 2.75], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.5, 1.0, 1.75], to: [-0.5, 5.0, 3.75], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.5, 0.0, 1.75], to: [-0.5, 1.0, 3.75], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_left", parent: Some(0), pivot: [1.5, 5.0, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.53, 1.03, -4.47], to: [2.47, 4.97, -2.53], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [0.53, 0.03, -4.47], to: [2.47, 0.97, -2.53], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "leg_back_right", parent: Some(0), pivot: [-1.5, 5.0, -3.5], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.47, 1.03, -4.47], to: [-0.53, 4.97, -2.53], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
            Cube { from: [-2.47, 0.03, -4.47], to: [-0.53, 0.97, -2.53], grow: 0.0, faces: [1, 1, 1, 1, 1, 1] },
        ] },
        Bone { name: "tail", parent: Some(0), pivot: [0.0, 7.0, -4.5], shift: [0.0, 0.0, 0.0], turn: [-28.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.5, 5.5, -8.0], to: [1.5, 8.5, -4.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "tail1", parent: Some(5), pivot: [0.0, 7.0, -8.0], shift: [0.0, 0.0, 0.0], turn: [17.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 5.0, -14.0], to: [2.0, 9.0, -7.5], grow: 0.0, faces: [0, 1, 0, 0, 0, 0] },
            Cube { from: [-1.5, 5.5, -16.0], to: [1.5, 8.5, -14.0], grow: 0.0, faces: [2, 2, 2, 2, 2, 2] },
        ] },
        Bone { name: "head", parent: Some(0), pivot: [0.0, 8.0, 4.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 7.0, 2.0], to: [4.0, 12.0, 8.0], grow: 0.0, faces: [0, 1, 3, 3, 4, 0] },
            Cube { from: [-1.5, 7.0, 8.0], to: [1.5, 9.0, 10.0], grow: 0.0, faces: [0, 1, 1, 1, 1, 1] },
            Cube { from: [-1.0, 8.0, 9.95], to: [1.0, 9.25, 10.75], grow: 0.0, faces: [5, 5, 5, 5, 5, 5] },
        ] },
        Bone { name: "ear_left", parent: Some(7), pivot: [2.5, 11.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [-9.0, 17.0, -26.0], cubes: &[
            Cube { from: [0.5, 11.0, 3.5], to: [5.5, 16.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 6, 0] },
            Cube { from: [1.5, 16.0, 3.5], to: [4.5, 18.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 7, 0] },
            Cube { from: [2.5, 18.0, 3.5], to: [4.5, 19.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "ear_right", parent: Some(7), pivot: [-2.5, 11.0, 4.5], shift: [0.0, 0.0, 0.0], turn: [-9.0, -17.0, 26.0], cubes: &[
            Cube { from: [-5.5, 11.0, 3.5], to: [-0.5, 16.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 6, 0] },
            Cube { from: [-4.5, 16.0, 3.5], to: [-1.5, 18.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 7, 0] },
            Cube { from: [-4.5, 18.0, 3.5], to: [-2.5, 19.0, 5.5], grow: 0.0, faces: [0, 0, 0, 0, 0, 0] },
        ] },
        Bone { name: "collar", parent: Some(0), pivot: [0.0, 6.0, 3.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "treasure", parent: Some(7), pivot: [0.0, 6.0, 8.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
        ] },
        Bone { name: "clod0", parent: None, pivot: [-3.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-4.0, 0.02, -0.98], to: [-2.0, 1.98, 0.98], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "clod1", parent: None, pivot: [-2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-3.0, 0.0, -1.0], to: [-1.0, 2.0, 1.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "clod2", parent: None, pivot: [-1.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-2.0, 0.02, -0.98], to: [0.0, 1.98, 0.98], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "clod3", parent: None, pivot: [0.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [-1.0, 0.0, -1.0], to: [1.0, 2.0, 1.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "clod4", parent: None, pivot: [1.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [0.0, 0.02, -0.98], to: [2.0, 1.98, 0.98], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
        Bone { name: "clod5", parent: None, pivot: [2.0, 1.0, 0.0], shift: [0.0, 0.0, 0.0], turn: [0.0, 0.0, 0.0], cubes: &[
            Cube { from: [1.0, 0.0, -1.0], to: [3.0, 2.0, 1.0], grow: 0.0, faces: [8, 8, 8, 8, 8, 8] },
        ] },
    ],
};
