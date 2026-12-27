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
            assert_eq!(model.skins.len(), 3);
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
    fn centipede_has_two_legs_per_plate_and_an_egg() {
        let model = crate::models::MODELS
            .iter()
            .find(|m| m.id == "giant_centipede")
            .unwrap();
        for i in 1..=12 {
            let plate = model.bone(&format!("plate{i}")).unwrap();
            for side in ["left", "right"] {
                let leg = model.bone(&format!("leg{i}_{side}")).unwrap();
                assert_eq!(model.bones[leg].parent, Some(plate as u16));
            }
        }
        for clip in ["attack", "bite", "dig", "walk"] {
            assert!(model.clip(clip).is_some());
        }
        assert!(
            include_str!("../data/christmasfriends/horizon/creative_tab/animals.json")
                .contains("christmasfriends:giant_centipede_spawn_egg")
        );
    }
    #[test]
    fn penguin_head_and_neck_overlap_during_look_and_idle() {
        let model = crate::models::all().find(|m| m.id == "penguin").unwrap();
        let body = model.bone("body").unwrap();
        let head = &model.bones[model.bone("head").unwrap()];
        assert_eq!(head.parent, Some(body as u16));
        // Rotation cannot separate two solids containing a ball around the
        // pivot. Reserve another half pixel on the neck for the idle bob.
        let covers = |cube: &crate::models::Cube, margin: f32| {
            (0..3).all(|axis| {
                cube.from[axis] + margin <= head.pivot[axis]
                    && head.pivot[axis] + margin <= cube.to[axis]
            })
        };
        assert!(head.cubes.iter().any(|c| covers(c, 0.6)));
        assert!(model.bones[body].cubes.iter().any(|c| covers(c, 1.1)));
    }

    #[test]
    fn underwater_animals_remain_in_friends() {
        let swimmers: Vec<_> = SPECIES
            .into_iter()
            .filter(|k| k.swims())
            .map(Kind::name)
            .collect();
        assert_eq!(swimmers, ["narwhal", "jellyfish"]);
    }
}
