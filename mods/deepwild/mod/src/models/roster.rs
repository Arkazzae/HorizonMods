#[rustfmt::skip]
mod icicle_lurker;
pub static MODELS: [&Model; 1] = [&icicle_lurker::ICICLE_LURKER];

pub fn all() -> impl Iterator<Item = &'static Model> {
    MODELS.into_iter()
}
pub fn swims(_: &str) -> bool {
    false
}

#[test]
fn lurker_has_all_skins_and_clips() {
    let model = MODELS[0];
    assert_eq!(model.mesh().len(), model.quads);
    assert_eq!(format!("deepwild:{}", model.id), crate::lurker::ID);
    for clip in ["idle", "hide", "reveal", "attack", "walk"] {
        assert!(model.clip(clip).is_some());
        assert!(
            std::path::Path::new(&format!(
                "assets/deepwild/neoforge/animations/entity/{}/{clip}.json",
                model.id
            ))
            .exists()
        );
    }
    for paint in model.paints {
        if let Some((sprite, _)) = paint.game
            && let Some(path) = sprite.strip_prefix("deepwild:")
        {
            assert!(std::path::Path::new(&format!("assets/deepwild/textures/{path}.png")).exists());
        }
    }
    for i in 0..model.skins.len() {
        assert!(
            std::path::Path::new(&format!(
                "assets/deepwild/textures/{}.png",
                model.texture(i, false)
            ))
            .exists()
        );
    }
}
