//! Only appearance is public. Stacks and components stay on the server.
use crate::{
    MOD_ID, lock,
    model::{self, Fit, Garment},
    outfits,
    slots::{COUNT, Slot, WORN},
};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

// One catalog index per slot and a flag for back ornaments obscured by a pack.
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

fn on_back(id: &str) -> bool {
    matches!(id, "wardrobe:life_ring" | "wardrobe:end_wings")
}

pub fn refresh(h: &mut dyn ServerHost, p: PlayerRef) {
    let holder = Holder::Player(p.uuid());
    let Ok(items) = WORN.get_existing(h, holder) else {
        return;
    };
    let mut ids = [0; 8];
    for (slot, item) in Slot::ALL
        .into_iter()
        .zip(items.as_deref().unwrap_or_default())
    {
        let Some(stack) = item.as_ref().and_then(|(what, _)| what.to_stack(1)) else {
            continue;
        };
        let id = stack.item().id(h).to_string();
        if let Some(n) = model::number(&id)
            && model::by_number(n).is_some_and(|g| g.slot == slot)
        {
            ids[slot as usize] = n;
            if on_back(&id) {
                let pack = ItemPlace::Mod {
                    provider: "trailbound:worn_pack",
                    key: p.entity().id().into(),
                };
                ids[COUNT] = u8::from(pack.stack(h).is_some());
            }
        }
    }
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

/// Players who dressed up before these achievements existed get them too.
pub fn welcome(h: &mut dyn ServerHost, p: PlayerRef) {
    if let Ok(Some(ids)) = STYLE.get_existing(h, Holder::Player(p.uuid())) {
        award(h, p, &ids);
    }
}

#[derive(Clone, Copy, Default)]
pub struct Look {
    pub clothes: [Option<&'static Garment>; COUNT],
    fit: Fit,
    pack: bool,
}
impl Look {
    fn draw(
        &self,
        d: &mut dyn BlockEntityDrawContext,
        bone: HumanoidPart,
        fit: Fit,
        stride: f32,
        tick: i64,
    ) {
        for garment in self.clothes.iter().flatten() {
            if self.pack && on_back(garment.id) {
                continue;
            }
            garment.draw(d, bone, fit, stride, tick);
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
            let clothes =
                Slot::ALL.map(|s| model::by_number(row.value[s as usize]).filter(|g| g.slot == s));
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
                    clothes,
                    fit,
                    pack: row.value[COUNT] != 0,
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
            look.draw(d, bone, fit, stride, e.age as i64);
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
    let tick = e.draw.animation_time() as i64;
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
        tick,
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
