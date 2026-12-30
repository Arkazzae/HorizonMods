//! Only appearance is public. Stacks and components stay on the server.
use crate::{
    MOD_ID, lock,
    model::{self, Fit, Garment},
    outfits,
    slots::{COUNT, Place, Slot, WORN},
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

// Keep the old wire width. The last byte tells Creative when another mod occupies the back.
static STYLE: AttachmentType<[u8; 8]> = AttachmentType {
    namespace: MOD_ID,
    name: "appearance",
    default: || [0; 8],
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |style| {
            Ok(Compound::from([(
                "look".into(),
                Tag::Long(i64::from_le_bytes(*style)),
            )]))
        },
        decode: |data| match data.get(&"look".into()) {
            Some(Tag::Long(n)) => Ok(n.to_le_bytes()),
            _ => Err(AttachmentError::Decode),
        },
    }),
};

// A player has only one back slot. When Trailbound is present its provider owns it.
fn dressed(h: &mut dyn ServerHost, p: PlayerRef) -> Option<[u8; 8]> {
    let items = WORN
        .get_existing(h, Holder::Player(p.uuid()))
        .ok()?
        .unwrap_or_default();
    let mut ids = [0; 8];
    let shared = h.is_loaded("trailbound");
    for place in Place::ALL {
        let index = place as usize;
        let stack = if place == Place::Back && shared {
            place.at(h, p).stack(h)
        } else {
            items
                .get(index)
                .and_then(Option::as_ref)
                .and_then(|(what, _)| what.to_stack(1))
        };
        let Some(stack) = stack else { continue };
        let id = stack.item().id(h).to_string();
        if let Some(n) = model::number(&id)
            && model::by_number(n).is_some_and(|g| g.slot.equipped() == place)
        {
            ids[index] = n;
        } else if place == Place::Back && id.starts_with("trailbound:") {
            ids[COUNT] = 1;
        } else if place == Place::Back && id == crate::back_slot::GLIDER {
            ids[COUNT] = 2;
        }
    }
    Some(ids)
}

pub fn refresh(h: &mut dyn ServerHost, p: PlayerRef) {
    let holder = Holder::Player(p.uuid());
    let Some(ids) = dressed(h, p) else { return };
    if STYLE
        .get_existing(h, holder)
        .ok()
        .flatten()
        .unwrap_or_default()
        != ids
    {
        if ids == [0; 8] {
            let _ = STYLE.remove(h, holder);
        } else {
            let _ = STYLE.set(h, holder, ids);
        }
        award(h, p, &ids);
    }
}

fn award(h: &mut dyn ServerHost, p: PlayerRef, ids: &[u8; 8]) {
    let clothes: Vec<_> = ids[..COUNT]
        .iter()
        .filter_map(|&n| Some(model::by_number(n)?.id))
        .collect();
    outfits::award(h, p, &clothes);
}

/// Players who dressed up before these achievements existed get them too. The saved appearance may
/// hold the numbers of an older catalog, so this looks at the clothes themselves.
pub fn welcome(h: &mut dyn ServerHost, p: PlayerRef) {
    if let Some(ids) = dressed(h, p) {
        award(h, p, &ids);
    }
}

#[derive(Clone, Copy, Default)]
pub struct Look {
    pub equipped: [Option<&'static Garment>; COUNT],
    clothes: [Option<&'static Garment>; COUNT + 1],
    fit: Fit,
    pub pack: bool,
    pub glider: bool,
}
impl Look {
    fn draw(
        &self,
        d: &mut dyn BlockEntityDrawContext,
        bone: HumanoidPart,
        fit: Fit,
        stride: f32,
        time: f32,
    ) {
        for garment in self.clothes.iter().flatten() {
            garment.draw(d, bone, fit, stride, time);
        }
    }
}

static VISIBLE: LazyLock<Mutex<HashMap<u32, Look>>> = LazyLock::new(Default::default);
pub fn clear() {
    lock(&VISIBLE).clear();
}
fn is_rod(id: &str) -> bool {
    id == "minecraft:fishing_rod"
        || id
            .strip_prefix("angler:")
            .is_some_and(|name| name.ends_with("_rod"))
}

pub fn client(h: &dyn ClientHost) {
    let mut next = HashMap::new();
    if let Ok(rows) = h.query(&STYLE) {
        for row in rows.iter().flatten() {
            let AttachmentHolder::Player(p) = row.holder else {
                continue;
            };
            if p.is_spectator(h) == Some(true) {
                continue;
            }
            let mut equipped = [None; COUNT];
            for place in Place::ALL {
                let i = place as usize;
                equipped[i] = model::by_number(row.value[i]).filter(|g| g.slot.equipped() == place);
            }
            let mut clothes = [None; COUNT + 1];
            if let Some(body) = equipped[Place::Outfit as usize] {
                if body.layers.is_empty() {
                    clothes[body.slot as usize] = Some(body);
                } else {
                    for &id in body.layers {
                        if let Some(part) = model::find(id) {
                            clothes[part.slot as usize] = Some(part);
                        }
                    }
                }
            }
            clothes[Slot::Hat as usize] = equipped[Place::Head as usize];
            if let Some(back) = equipped[Place::Back as usize] {
                // A back accessory can sit over a built-in belt. Two belts would overlap.
                let layer = match back.id {
                    "wardrobe:end_wings"
                    | "wardrobe:life_ring"
                    | "wardrobe:sloth_ornament"
                    | "wardrobe:exterminator_ornament"
                    | "wardrobe:larva_ornament" => COUNT,
                    _ => Slot::Ornament as usize,
                };
                clothes[layer] = Some(back);
            }
            let living = LivingRef::new(p.entity());
            let worn = |slot| living.equipment(h, slot).is_some();
            let fit = Fit {
                helmet: worn(EquipmentSlot::Head),
                chest: worn(EquipmentSlot::Chest),
                legs: worn(EquipmentSlot::Legs),
                feet: worn(EquipmentSlot::Feet),
                sweater: clothes[Slot::Sweater as usize].is_some(),
                boots: clothes[Slot::Boots as usize].is_some(),
                slim: false,
                rod: clothes[Slot::Ornament as usize]
                    .is_some_and(|g| g.id == "wardrobe:fisher_ornament")
                    && [Hand::Main, Hand::Off].into_iter().any(|hand| {
                        living
                            .hand_item(h, hand)
                            .is_some_and(|s| is_rod(&s.item().id(h).to_string()))
                    }),
            };
            next.insert(
                p.entity().id(),
                Look {
                    equipped,
                    clothes,
                    fit,
                    pack: row.value[COUNT] == 1,
                    glider: row.value[COUNT] == 2,
                },
            );
        }
    }
    *lock(&VISIBLE) = next;
}
pub fn own(h: &dyn ClientHost) -> Option<Look> {
    let id = h.local_player()?.entity().id();
    lock(&VISIBLE).get(&id).copied()
}

pub fn layers(e: &mut RegisterEntityLayersEvent<'_>) {
    for (shape, slim) in [(PlayerModel::Wide, false), (PlayerModel::Slim, true)] {
        if let Err(why) = e
            .layers
            .add(LayerTarget::Player(shape), Arc::new(Clothes { slim }))
        {
            eprintln!("wardrobe: cannot add player layer: {why:?}");
        }
    }
}
struct Clothes {
    slim: bool,
}
impl EntityRenderLayer for Clothes {
    fn submit(
        &self,
        e: &EntityRenderState,
        parts: Option<&PosedParts>,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(parts) = parts else { return Ok(()) };
        let Some(look) = lock(&VISIBLE).get(&e.id).copied() else {
            return Ok(());
        };
        let stride = e.living.as_ref().map_or(0., |s| {
            (s.walk_animation_pos * 0.6662).cos() * s.walk_animation_speed.clamp(0., 1.)
        });
        let fit = Fit {
            slim: self.slim,
            ..look.fit
        };
        use HumanoidPart::*;
        for bone in [Head, Body, LeftArm, RightArm, LeftLeg, RightLeg] {
            let Some(posed) = parts.get(bone).filter(|p| p.visible) else {
                continue;
            };
            d.push();
            d.model_frame();
            model::pose(d, posed.pose);
            look.draw(d, bone, fit, stride, e.age);
            d.pop();
        }
        Ok(())
    }
}

pub fn arm(h: &dyn ClientHost, e: &mut RenderArmEvent<'_>) {
    let Some(look) = own(h) else { return };
    if !look.fit.sweater && look.clothes[Slot::Mittens as usize].is_none() {
        return;
    }
    let Some((_, slim)) = h.local_player_arm_skin() else {
        return;
    };
    static SHOULDERS: Mutex<[Option<[PartPose; 2]>; 2]> = Mutex::new([None; 2]);
    let pose = {
        let mut poses = lock(&SHOULDERS);
        let pair = &mut poses[usize::from(slim)];
        if pair.is_none() {
            let Some(body) = h.bake_layer(if slim {
                "minecraft:player_slim#main"
            } else {
                "minecraft:player#main"
            }) else {
                return;
            };
            let (Some(right), Some(left)) =
                (body.get_child("right_arm"), body.get_child("left_arm"))
            else {
                return;
            };
            *pair = Some([right.initial_pose(), left.initial_pose()]);
        }
        pair.unwrap()[usize::from(e.left)]
    };
    let bone = if e.left {
        HumanoidPart::LeftArm
    } else {
        HumanoidPart::RightArm
    };
    let mut p = pose;
    (p.x_rot, p.y_rot, p.z_rot) = (0., 0., if e.left { -0.1 } else { 0.1 });
    let time = e.draw.animation_time() as f32;
    e.draw.push();
    model::pose(e.draw, p);
    look.draw(
        e.draw,
        bone,
        Fit {
            slim,
            sweater: look.fit.sweater,
            ..Fit::default()
        },
        0.,
        time,
    );
    e.draw.pop();
}

#[test]
fn belt_only_responds_to_vanilla_or_angler_rods() {
    assert!(is_rod("minecraft:fishing_rod"));
    assert!(is_rod("angler:abyssal_rod"));
    assert!(!is_rod("minecraft:blaze_rod"));
    assert!(!is_rod("angler:album"));
}
