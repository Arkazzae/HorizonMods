#[rustfmt::skip]
mod blind_fish;
#[rustfmt::skip]
mod brood_burrower;
#[rustfmt::skip]
mod brood_keeper;
#[rustfmt::skip]
mod brood_larva;
#[rustfmt::skip]
mod brood_mother;
#[rustfmt::skip]
mod brood_pet;
#[rustfmt::skip]
mod brood_spitter;
#[rustfmt::skip]
mod capling;
#[rustfmt::skip]
mod catfish;
#[rustfmt::skip]
mod crevice_eel;
#[rustfmt::skip]
mod crystal_sloth;
#[rustfmt::skip]
mod frizzle;
#[rustfmt::skip]
mod frozen_whale;
#[rustfmt::skip]
mod glass_fish;
#[rustfmt::skip]
mod glow_bud;
#[rustfmt::skip]
mod icicle_lurker;
#[rustfmt::skip]
mod lantern_fish;
#[rustfmt::skip]
mod leviathan;
#[rustfmt::skip]
mod moss_snail;
#[rustfmt::skip]
mod pill_bug;
#[rustfmt::skip]
mod pot_hermit;
#[rustfmt::skip]
mod ring_keeper;
#[rustfmt::skip]
mod sandman;
#[rustfmt::skip]
mod scolopendra_head;
#[rustfmt::skip]
mod scolopendra_ring;
#[rustfmt::skip]
mod scolopendra_tail;
#[rustfmt::skip]
mod shardling;
#[rustfmt::skip]
mod springback;
#[rustfmt::skip]
mod tardigrade;
#[rustfmt::skip]
mod vine_snatcher;
#[rustfmt::skip]
mod vine_snatcher_ground;
#[rustfmt::skip]
mod whale;
/// It is no mob: a block of a Glacier Crevasse draws it.
pub use frozen_whale::FROZEN_WHALE;
pub static MODELS: [&Model; 27] = [
    &icicle_lurker::ICICLE_LURKER,
    &whale::WHALE,
    &glow_bud::GLOW_BUD,
    &capling::CAPLING,
    &crystal_sloth::CRYSTAL_SLOTH,
    &moss_snail::MOSS_SNAIL,
    &pill_bug::PILL_BUG,
    &ring_keeper::RING_KEEPER,
    &shardling::SHARDLING,
    &springback::SPRINGBACK,
    &tardigrade::TARDIGRADE,
    &vine_snatcher::VINE_SNATCHER,
    &brood_larva::BROOD_LARVA,
    &brood_spitter::BROOD_SPITTER,
    &brood_burrower::BROOD_BURROWER,
    &brood_keeper::BROOD_KEEPER,
    &brood_mother::BROOD_MOTHER,
    &brood_pet::BROOD_PET,
    &frizzle::FRIZZLE,
    &pot_hermit::POT_HERMIT,
    &sandman::SANDMAN,
    &blind_fish::BLIND_FISH,
    &catfish::CATFISH,
    &crevice_eel::CREVICE_EEL,
    &glass_fish::GLASS_FISH,
    &lantern_fish::LANTERN_FISH,
    &leviathan::LEVIATHAN,
];

pub fn all() -> impl Iterator<Item = &'static Model> {
    // These are parts of others or their second form.
    MODELS.into_iter().chain([
        &vine_snatcher_ground::VINE_SNATCHER_GROUND,
        &FROZEN_WHALE,
        &scolopendra_head::SCOLOPENDRA_HEAD,
        &scolopendra_ring::SCOLOPENDRA_RING,
        &scolopendra_tail::SCOLOPENDRA_TAIL,
    ])
}
pub fn swims(id: &str) -> bool {
    ["blind_fish", "catfish", "crevice_eel", "glass_fish", "lantern_fish", "leviathan", "whale"].contains(&id)
}

#[test]
fn every_model_has_its_files() {
    let exists = |path: String| {
        assert!(
            std::path::Path::new("assets/deepwild").join(&path).exists(),
            "{path} is missing"
        );
    };
    for model in all() {
        assert_eq!(model.mesh().len(), model.quads);
        for clip in model.clips {
            exists(format!(
                "neoforge/animations/entity/{}/{}.json",
                model.id, clip.name
            ));
        }
        for paint in model.paints {
            if let Some((sprite, _)) = paint.game
                && let Some(path) = sprite.strip_prefix("deepwild:")
            {
                exists(format!("textures/{path}.png"));
            }
        }
        for skin in 0..model.skins.len() {
            exists(format!("textures/{}.png", model.texture(skin, false)));
        }
    }
}

#[test]
fn mobs_have_the_clips_they_ask_for() {
    let needs: [(&str, &[&str]); 18] = [
        (crate::capling::ID, &["idle", "walk", "hide", "dance", "sneeze"]),
        (crate::gravity::fauna::keeper::ID, &["idle", "leap", "strike", "broken", "mend", "die"]),
        (crate::gravity::fauna::shardling::ID, &["idle", "walk", "dig"]),
        (crate::gravity::fauna::tardigrade::ID, &["swim", "idle", "curl", "uncurl"]),
        (crate::pill_bug::ID, &["idle", "walk", "graze", "curl", "roll", "uncurl"]),
        (
            crate::lurker::ID,
            &["idle", "hide", "reveal", "land", "attack", "walk", "die"],
        ),
        (
            crate::snail::ID,
            &["idle", "walk", "graze", "hide", "peek", "harvest"],
        ),
        (
            crate::sloth::ID,
            &["idle", "climb", "eat", "brush", "shed", "grow", "wave"],
        ),
        (
            crate::snatcher::ID,
            &[
                "idle", "hide", "reveal", "grab", "reel", "chew", "spit", "grow", "die",
            ],
        ),
        ("deepwild:brood_larva", &["idle", "walk", "die"]),
        ("deepwild:brood_spitter", &["idle", "walk", "die"]),
        ("deepwild:brood_burrower", &["idle", "walk", "lurk", "die"]),
        ("deepwild:brood_keeper", &["shut", "walk", "die"]),
        ("deepwild:brood_mother", &["idle", "walk", "sleep", "die"]),
        ("deepwild:brood_pet", &["idle", "walk", "die"]),
        ("deepwild:frizzle", &["idle", "walk", "dash", "rub", "charged"]),
        ("deepwild:pot_hermit", &["idle", "walk", "hide", "peek", "stand", "duck", "pinch"]),
        ("deepwild:sandman", &["idle", "walk", "lurk", "rise", "sink", "throw", "slap"]),
    ];
    for (id, clips) in needs {
        let model = MODELS
            .into_iter()
            .find(|m| format!("deepwild:{}", m.id) == id)
            .unwrap();
        for clip in clips {
            assert!(model.clip(clip).is_some(), "{id} has no {clip}");
        }
    }
}
