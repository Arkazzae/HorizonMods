//! Mobs that look different every time: one entity type, whose skins are models of their own.

use crate::Model;

/// A skin of a mob that is another model. Its clips have the names of the mob's own, in the same order, and what the
/// server times (a blow, a roar) lasts equally long in all of them.
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub mob: &'static str,
    pub skin: &'static str,
    pub model: &'static str,
}

pub const FORMS: [Form; 2] = [
    Form { mob: "krampus", skin: "postman", model: "krampus_postman" },
    Form { mob: "krampus", skin: "sack", model: "krampus_sack" },
];

impl Model {
    /// The models a mob can look like, with the names of the skins.
    pub fn forms(&self) -> impl Iterator<Item = (&'static str, &'static Model)> {
        let mob = self.id;
        FORMS.iter().filter(move |form| form.mob == mob).filter_map(|form| Some((form.skin, Model::find(form.model)?)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forms_of_a_mob_can_do_the_same() {
        for form in FORMS {
            let (mob, other) = (Model::find(form.mob).unwrap(), Model::find(form.model).unwrap());
            assert!(mob.forms().any(|(skin, model)| skin == form.skin && model.id == form.model));
            assert_eq!(mob.clips.len(), other.clips.len(), "{}", form.model);
            for (a, b) in mob.clips.iter().zip(other.clips) {
                assert_eq!(a.name, b.name, "{}", form.model);
                // What goes round may have its own length.
                assert!(a.looped || (!b.looped && a.seconds == b.seconds), "{}: {}", form.model, a.name);
            }
            let options = |model: &Model| model.options.iter().map(|o| o.name).collect::<Vec<_>>();
            assert_eq!(options(mob), options(other), "{}", form.model);
            assert_eq!(mob.default_options(), other.default_options(), "{}", form.model);
        }
    }
}
