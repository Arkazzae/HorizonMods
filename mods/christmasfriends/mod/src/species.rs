#[derive(Debug, Clone, Copy)]
pub struct Kind {
    pub id: &'static str,
    pub width: f64,
    pub height: f64,
    pub damage: f32,
    pub peaceful: bool,
}
include!("kinds.rs");
impl Kind {
    pub fn from(id: &str) -> Option<Self> {
        SPECIES.iter().find(|k| k.id == id).copied()
    }
    pub fn name(self) -> &'static str {
        self.id.split_once(':').unwrap().1
    }
    pub fn swims(self) -> bool {
        matches!(self.name(), "narwhal" | "jellyfish")
    }
    pub fn hangs(self) -> bool {
        matches!(self.name(), "icicle_lurker" | "vine_snatcher")
    }
    pub fn flies(self) -> bool {
        matches!(self.name(), "candle_bee" | "echo_bat")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_creature_has_a_complete_mesh_and_clips() {
        let mut names = std::collections::BTreeSet::new();
        for model in crate::models::all() {
            assert!(!model.skins.is_empty(), "{}", model.id);
            assert!(names.insert(model.id));
            assert_eq!(model.mesh().len(), model.quads as usize, "{}", model.id);
            assert!(model.clip("idle").is_some());
            let path = std::path::Path::new("assets/christmasfriends");
            for clip in model.clips {
                assert!(
                    path.join(format!(
                        "neoforge/animations/entity/{}/{}.json",
                        model.id, clip.name
                    ))
                    .exists()
                );
            }
            for (skin, _) in model.skins.iter().enumerate() {
                for glow in [false, true] {
                    if if glow {
                        model.glow_atlas.is_some()
                    } else {
                        model.paints.iter().any(|p| p.tile.is_some())
                    } {
                        let file = path.join(format!("textures/{}.png", model.texture(skin, glow)));
                        assert!(file.exists(), "{}", file.display());
                    }
                }
            }
        }
        assert!(names.remove("vine_snatcher_ground"));
        assert_eq!(names.len(), SPECIES.len());
        for k in SPECIES {
            assert!(names.contains(k.name()));
        }
    }

    #[test]
    fn centipede_has_the_clips_used_in_combat_and_movement() {
        let model = crate::models::all()
            .find(|m| m.id == "giant_centipede")
            .unwrap();
        for clip in ["attack", "bite", "dig", "walk"] {
            assert!(model.clip(clip).is_some());
        }
    }
}
