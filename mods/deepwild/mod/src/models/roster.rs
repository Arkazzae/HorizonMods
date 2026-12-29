#[rustfmt::skip]
mod capling;
#[rustfmt::skip]
mod icicle_lurker;
#[rustfmt::skip]
mod moss_snail;
#[rustfmt::skip]
mod pill_bug;
#[rustfmt::skip]
mod vine_snatcher;
#[rustfmt::skip]
mod vine_snatcher_ground;
pub static MODELS: [&Model; 5] = [
    &icicle_lurker::ICICLE_LURKER,
    &capling::CAPLING,
    &moss_snail::MOSS_SNAIL,
    &pill_bug::PILL_BUG,
    &vine_snatcher::VINE_SNATCHER,
];

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS
        .into_iter()
        .chain([&vine_snatcher_ground::VINE_SNATCHER_GROUND])
}
pub fn swims(_: &str) -> bool {
    false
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
    let needs: [(&str, &[&str]); 5] = [
        (crate::capling::ID, &["idle", "walk", "hide", "dance", "sneeze"]),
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
            crate::snatcher::ID,
            &[
                "idle", "hide", "reveal", "grab", "reel", "chew", "spit", "grow", "die",
            ],
        ),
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
