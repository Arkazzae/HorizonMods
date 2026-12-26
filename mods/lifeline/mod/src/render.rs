//! Pose the player and skeleton layers baked by the game. Coordinates below are
//! pixels, +Y up, +Z forward. The hips are the common pivot for the torso and legs.
use crate::{body::WHOSE, decay::Stage, lock, pose::Pose};
use mod_api::{
    AttachmentHolder, AttachmentQueries, BlockEntityDrawContext, ClientHost, CubeFace,
    EntityRenderState, EntityRenderer, ModelPart,
};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const DEFAULT: &str = "entity/player/wide/steve";
static BODIES: LazyLock<Mutex<HashMap<u32, Look>>> = LazyLock::new(Default::default);
#[derive(Default)]
struct Look {
    pose: Pose,
    stage: Stage,
    skin: String,
    slim: bool,
}

pub fn clear() {
    lock(&BODIES).clear();
}

pub fn tick(host: &dyn ClientHost) {
    let Ok(rows) = host.query(&WHOSE) else { return };
    let mut skins = None;
    let mut bodies = lock(&BODIES);
    bodies.clear();
    for row in rows.iter().flatten() {
        if let AttachmentHolder::Entity(e) = row.holder {
            let players = skins.get_or_insert_with(|| {
                host.client_session()
                    .client_player_skins()
                    .map(|list| list.entries)
                    .unwrap_or_default()
            });
            let player = players.iter().find(|p| p.uuid == row.value.owner);
            bodies.insert(
                e.id(),
                Look {
                    pose: row.value.pose,
                    stage: row.value.stage,
                    skin: player.map_or_else(|| DEFAULT.to_owned(), |p| p.skin.clone()),
                    slim: player.is_some_and(|p| p.slim),
                },
            );
        }
    }
}

const SKELETON: &str = "entity/skeleton/skeleton";
static MODELS: Mutex<Option<Models>> = Mutex::new(None);
struct Models {
    wide: ModelPart,
    slim: ModelPart,
    bones: ModelPart,
}

pub fn load(host: &dyn ClientHost) {
    let bake = |layer: &str| {
        let mut root = host.bake_layer(layer)?;
        for (_, child) in root.children_mut() {
            child.set_pos(0., 0., 0.);
            child.set_rotation(0., 0., 0.);
        }
        Some(root)
    };
    let models = (|| {
        Some(Models {
            wide: bake("minecraft:player#main")?,
            slim: bake("minecraft:player_slim#main")?,
            bones: bake("minecraft:skeleton#main")?,
        })
    })();
    if models.is_none() {
        eprintln!("lifeline: missing vanilla player or skeleton layer");
    }
    *lock(&MODELS) = models;
}

pub struct Body;
impl EntityRenderer for Body {
    fn submit(
        &self,
        e: &EntityRenderState,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let bodies = lock(&BODIES);
        let Some(look) = bodies.get(&e.id) else {
            return Ok(());
        };
        let models = lock(&MODELS);
        let Some(models) = models.as_ref() else {
            return Ok(());
        };
        let (model, skin) = match look.stage {
            Stage::Fresh if look.slim => (&models.slim, look.skin.as_str()),
            Stage::Fresh => (&models.wide, look.skin.as_str()),
            _ => (&models.bones, SKELETON),
        };
        let pose = look.pose.shown(e.living.is_some_and(|l| l.is_in_water));
        d.push();
        d.rotate_about([0., 1., 0.], -e.yaw, [0.; 3]);
        if look.stage == Stage::Buried {
            mound(d, model);
        } else {
            figure(d, model, skin, joints(pose, e.age));
        }
        d.pop();
        Ok(())
    }
}

type V = [f32; 3];
const ZERO: V = [0.; 3];
#[derive(Default)]
struct Joints {
    hips: V,
    root: V,
    torso: V,
    neck_z: f32,
    head: V,
    arms: [V; 2],
    legs: [V; 2],
    tuck: [f32; 2],
}

fn joints(pose: Pose, age: f32) -> Joints {
    match pose {
        Pose::Back => Joints {
            hips: [0., 2.3, 4.],
            root: [-90., 0., 0.],
            neck_z: 2.2,
            arms: [[0., 0., 16.], [0., 0., -9.]],
            legs: [[0., 0., 5.], [0., 0., -5.]],
            ..Default::default()
        },
        Pose::Reaching => Joints {
            hips: [0., 2.3, -5.],
            root: [90., 0., 0.],
            neck_z: -2.8,
            head: [-24., 14., 0.],
            arms: [[0., 0., 22.], [-178., 0., 9.]],
            legs: [[0., 0., 5.], [0., 0., -34.]],
            ..Default::default()
        },
        Pose::Sprawled => Joints {
            hips: [0., 2.3, 4.],
            root: [-90., 0., 0.],
            torso: [0., 0., -9.],
            neck_z: 3.,
            head: [0., 34., 14.],
            arms: [[0., 0., 148.], [0., 0., -78.]],
            legs: [[0., 0., 38.], [0., 0., -16.]],
            ..Default::default()
        },
        Pose::Curled => Joints {
            hips: [-3., 4.4, 5.],
            root: [-90., 0., -90.],
            torso: [24., 0., 0.],
            head: [30., 0., 0.],
            arms: [[-62., 0., 0.], [-46., 0., 0.]],
            legs: [[-104., 0., 0.], [-88., 0., 0.]],
            tuck: [-4.1, 2.],
            ..Default::default()
        },
        Pose::Seated => Joints {
            hips: [0., 2.5, 0.],
            torso: [-8., 0., 0.],
            head: [34., 0., 0.],
            arms: [[4., 0., 11.], [-40., 0., 10.]],
            legs: [[-89., 11., 0.], [-89., -14., 0.]],
            ..Default::default()
        },
        Pose::Kneeling => Joints {
            hips: [0., 9., -6.],
            torso: [99., 0., 0.],
            head: [6., 0., 0.],
            arms: [[-166., 0., 15.], [-166., 0., -15.]],
            legs: [[52., 0., 6.], [52., 0., -6.]],
            ..Default::default()
        },
        Pose::Drifting => {
            let wave = |offset: f32| ((age + offset) * std::f32::consts::TAU / 120.).sin();
            let (a, b, c) = (wave(0.), wave(28.), wave(54.));
            Joints {
                hips: [0., 4.8 + a * 0.5, 4.],
                root: [-90., 0., 0.],
                torso: [12. + b * 2., 0., 4.],
                head: [-22. + c * 4., 0., 0.],
                arms: [
                    [-84. + a * 9., 0., 22. + b * 6.],
                    [-62. + c * 10., 0., -30. - a * 7.],
                ],
                legs: [[-20. + c * 4., 0., 8.], [-7. + b * 3., 0., -10.]],
                ..Default::default()
            }
        }
    }
}

fn pivot(d: &mut dyn BlockEntityDrawContext, at: V, angles: V) {
    d.translate(at.map(|n| n / 16.));
    for (axis, angle) in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
        .into_iter()
        .zip(angles)
    {
        if angle != 0. {
            d.rotate_about(axis, angle, ZERO);
        }
    }
}

fn part(
    d: &mut dyn BlockEntityDrawContext,
    model: &ModelPart,
    skin: &str,
    name: &str,
    at: V,
    angles: V,
) {
    let Some(child) = model.get_child(name) else {
        return;
    };
    d.push();
    pivot(d, at, angles);
    // Vanilla model space has +Y down and -Z forward.
    d.scale([1., -1., -1.]);
    if !d.model_part(child, skin, 0xffffff) && skin != SKELETON {
        d.model_part(child, DEFAULT, 0xffffff);
    }
    d.pop();
}

fn figure(d: &mut dyn BlockEntityDrawContext, model: &ModelPart, skin: &str, j: Joints) {
    pivot(d, j.hips, j.root);
    d.push();
    pivot(d, ZERO, j.torso);
    part(d, model, skin, "body", [0., 12., 0.], ZERO);
    part(d, model, skin, "head", [0., 12., j.neck_z], j.head);
    part(
        d,
        model,
        skin,
        "left_arm",
        [5. + j.tuck[0], 10., 0.],
        j.arms[0],
    );
    part(
        d,
        model,
        skin,
        "right_arm",
        [-5. + j.tuck[1], 10., 0.],
        j.arms[1],
    );
    d.pop();
    part(d, model, skin, "left_leg", [2., 0., 0.], j.legs[0]);
    part(d, model, skin, "right_leg", [-2., 0., 0.], j.legs[1]);
}

fn cube(d: &mut dyn BlockEntityDrawContext, sprite: &str, from: V, to: V, tint: u32) {
    let [x, y, z]: V = std::array::from_fn(|i| (to[i] - from[i]).min(16.));
    let faces = [[x, z], [x, z], [x, y], [x, y], [z, y], [z, y]]
        .map(|[w, h]| Some(CubeFace::new(sprite).with_uv([0., 0., w, h])));
    d.cube(from, to, faces, tint);
}
fn mound(d: &mut dyn BlockEntityDrawContext, model: &ModelPart) {
    for (from, to, color) in [
        ([-10., 0., -10.], [10., 1.5, 10.], 0xb3a18f),
        ([-8., 1.5, -9.], [8., 3., 9.], 0xd3c2a9),
        ([-6., 3., -7.], [5., 5., 6.], 0xffedcc),
        ([-3., 5., -4.], [4., 6., 4.], 0xfff0da),
    ] {
        cube(d, "block/dirt", from, to, color);
    }
    for (x, z) in [(-8., 3.), (5., 6.), (7., -6.), (-5., -9.)] {
        cube(
            d,
            "block/gravel",
            [x, 1.4, z],
            [x + 3., 3.4, z + 3.],
            0xcebba8,
        );
    }
    part(
        d,
        model,
        SKELETON,
        "head",
        [-1., 3., -1.],
        [-21., 24., -13.],
    );
    d.push();
    pivot(d, [-2., 3.6, 6.], [0., -12., 9.]);
    let bone = "block/bone_block_side";
    cube(d, bone, [-4., 0., -0.7], [4., 1.4, 0.7], 0xffffff);
    for x in [-4., 3.] {
        cube(d, bone, [x, -0.5, -1.], [x + 1.5, 1.8, 1.], 0xffffff);
    }
    d.pop();
}
