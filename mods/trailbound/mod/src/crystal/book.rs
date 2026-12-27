//! Saved signposts travel with the stack. The original, single waypoint key
//! stays readable as the active destination, including on pre-list crystals.
use super::{WAYPOINT, Waypoint, apply_link, custom};
use mod_api::*;

const SAVED: &str = "trailbound:waypoints";

#[derive(Clone, PayloadCodec)]
pub enum SignChange {
    Select,
    Remove,
    Edit { name: String, icon: Option<String> },
}

#[derive(PayloadCodec)]
pub struct Book {
    pub signs: Vec<Waypoint>,
    pub selected: Option<i32>,
    pub dimension: String,
}

impl Book {
    pub fn read(h: &dyn Host, item: &ItemStack) -> Self {
        Self::from_data(custom(item), h.dimension().into())
    }

    fn from_data(data: Option<&Compound>, dimension: String) -> Self {
        let mut book = Self {
            signs: Vec::new(),
            selected: None,
            dimension,
        };
        let Some(data) = data else { return book };
        if let Some(Tag::List(entries)) = data.get(&SAVED.into()) {
            book.signs = entries.iter().filter_map(Waypoint::decode).collect();
        }
        if let Some(active) = data.get(&WAYPOINT.into()).and_then(Waypoint::decode) {
            book.save(active);
        }
        book
    }

    pub fn save(&mut self, mut sign: Waypoint) -> &Waypoint {
        let index = self
            .signs
            .iter()
            .position(|old| old.dimension == sign.dimension && old.pos() == sign.pos())
            .unwrap_or(self.signs.len());
        if index == self.signs.len() {
            self.signs.push(sign);
        } else {
            // Touching an existing sign selects it without erasing its customization.
            let old = &mut self.signs[index];
            if old.block == sign.block {
                sign.label = sign.label.or_else(|| old.label.take());
                sign.icon = sign.icon.or_else(|| old.icon.take());
            }
            *old = sign;
        }
        self.selected = Some(index as i32);
        &self.signs[index]
    }

    // Only operate on a matching entry read from the server's own stack.
    pub fn change(&mut self, sign: &Waypoint, change: SignChange) -> bool {
        let Some(index) = self.signs.iter().position(|saved| saved == sign) else {
            return false;
        };
        match change {
            SignChange::Edit { name, icon } => {
                if icon.as_deref().is_some_and(|id| !Waypoint::valid_icon(id)) {
                    return false;
                }
                self.signs[index].label = Waypoint::clean_label(&name);
                self.signs[index].icon = icon;
            }
            SignChange::Select if sign.dimension == self.dimension => {
                self.selected = Some(index as i32)
            }
            SignChange::Select => return false,
            SignChange::Remove => {
                self.signs.remove(index);
                self.selected = self
                    .selected
                    .filter(|i| *i != index as i32)
                    .map(|i| if i > index as i32 { i - 1 } else { i });
            }
        }
        true
    }

    fn active(&self) -> Option<&Waypoint> {
        self.selected.and_then(|i| self.signs.get(i as usize))
    }

    fn encode(&self, mut data: Compound) -> Compound {
        if let Some(active) = self.active() {
            data.insert(WAYPOINT.into(), active.encode());
        } else {
            data.remove(&WAYPOINT.into());
        }
        if self.signs.is_empty() {
            data.remove(&SAVED.into());
        } else {
            data.insert(
                SAVED.into(),
                Tag::List(self.signs.iter().map(Waypoint::encode).collect()),
            );
        }
        data
    }

    pub fn write(&self, h: &dyn Host, item: &mut ItemStack) -> Option<()> {
        let data = self.encode(custom(item).cloned().unwrap_or_default());
        let mut lines = if let Some(active) = self.active() {
            vec![
                active.name(),
                active.coordinates(),
                Text::translate("tip.trailbound.bound", vec![]),
            ]
        } else {
            vec![Text::translate("tip.trailbound.crystal", vec![])]
        };
        lines.push(Text::translate("tip.trailbound.return_list", vec![]));
        apply_link(h, item, data, lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mine(x: i32) -> Waypoint {
        Waypoint::new(
            "minecraft:overworld".into(),
            "trailbound:trail_sign_mine".into(),
            [x, 85, 34],
        )
    }

    fn edit(name: &str, icon: Option<&str>) -> SignChange {
        SignChange::Edit {
            name: name.into(),
            icon: icon.map(str::to_owned),
        }
    }

    #[test]
    fn legacy_destination_survives_saving_and_switching() {
        let old = Compound::from([
            (WAYPOINT.into(), mine(12).encode()),
            ("unrelated".into(), Tag::Int(7)),
        ]);
        let mut book = Book::from_data(Some(&old), mine(12).dimension);
        assert_eq!(book.active(), Some(&mine(12)));
        book.save(mine(-60));
        book.save(mine(-60));
        assert_eq!(book.signs.len(), 2);
        assert!(book.change(&mine(12), SignChange::Select));
        let saved = book.encode(old);
        assert_eq!(saved.get(&"unrelated".into()), Some(&Tag::Int(7)));
        let copy = Book::from_data(Some(&saved), mine(12).dimension);
        assert_eq!(copy.signs, book.signs);
        assert_eq!(copy.active(), Some(&mine(12)));
    }

    #[test]
    fn names_stay_with_each_mine_across_relink_and_reload() {
        let mut book = Book::from_data(None, mine(0).dimension);
        for x in 1..=3 {
            book.save(mine(x));
        }
        for (x, name) in [(1, "Żelazna Dolina"), (2, "Stary Szyb"), (3, "Złoty Wąwóz")] {
            assert!(book.change(&mine(x), edit(name, None)));
        }
        assert_eq!(book.active().unwrap().label.as_deref(), Some("Złoty Wąwóz"));
        assert_eq!(book.save(mine(1)).label.as_deref(), Some("Żelazna Dolina"));
        let data = book.encode(Compound::default());
        let copy = Book::from_data(Some(&data), mine(0).dimension);
        assert_eq!(copy.signs.len(), 3);
        assert_eq!(copy.signs, book.signs);
        assert_eq!(copy.active(), Some(&copy.signs[0]));
        assert_eq!(copy.signs[1].label.as_deref(), Some("Stary Szyb"));
    }

    #[test]
    fn icons_survive_relink_and_reload_and_reset_independently_of_names() {
        let mut book = Book::from_data(None, mine(0).dimension);
        for (x, item) in Waypoint::ICONS.into_iter().enumerate() {
            let sign = mine(x as i32);
            book.save(sign.clone());
            assert!(book.change(&sign, edit("Mine", Some(item))));
        }
        assert_eq!(
            book.save(mine(0)).icon.as_deref(),
            Some("minecraft:diamond")
        );
        let data = book.encode(Compound::default());
        let mut copy = Book::from_data(Some(&data), mine(0).dimension);
        assert_eq!(copy.signs, book.signs);
        assert_eq!(copy.active(), book.active());
        let current = copy.signs[0].clone();
        assert!(copy.change(&current, edit("Mine", None)));
        assert_eq!(copy.signs[0].label.as_deref(), Some("Mine"));
        assert!(copy.signs[0].icon.is_none());
        assert!(!copy.change(&current, edit("Stale", Some("minecraft:gold_ingot"))));
        let other = copy.signs[1].clone();
        assert!(copy.change(&other, edit("", other.icon.as_deref())));
        assert!(copy.signs[1].label.is_none());
        assert_eq!(copy.signs[1].icon, other.icon);
        assert_eq!(copy.selected, Some(0));
    }

    #[test]
    fn unknown_icons_fail_edits_but_do_not_break_saved_destinations() {
        let mut book = Book::from_data(None, mine(0).dimension);
        book.save(mine(1));
        assert!(!book.change(&mine(1), edit("Changed", Some("minecraft:air"))));
        assert_eq!(book.active(), Some(&mine(1)));
        let mut old = mine(1);
        old.icon = Some("unknown:missing".into());
        assert_eq!(Waypoint::decode(&old.encode()), Some(mine(1)));
        assert!(book.change(&mine(1), edit("Old", Some("minecraft:gold_ingot"))));
        let mut other = mine(1);
        other.block = "trailbound:trail_sign_house".into();
        assert_eq!(book.save(other.clone()), &other);
    }

    #[test]
    fn stale_edits_are_rejected_and_blank_names_restore_the_default() {
        let mut book = Book::from_data(None, mine(0).dimension);
        book.save(mine(1));
        assert!(book.change(&mine(1), edit("  Szyb A  ", None)));
        assert!(!book.change(&mine(1), edit("Szyb B", None)));
        let current = book.active().unwrap().clone();
        assert_eq!(current.label.as_deref(), Some("Szyb A"));
        assert!(book.change(&current, edit("  ", None)));
        assert_eq!(book.active(), Some(&mine(1)));
        assert_eq!(book.signs[0].encode(), mine(1).encode());
    }

    #[test]
    fn names_follow_the_text_field_limit_without_splitting_unicode() {
        assert_eq!(Waypoint::clean_label("\n§\t  "), None);
        let prefix = "ł".repeat(Waypoint::NAME_LIMIT - 1);
        assert_eq!(Waypoint::clean_label(&format!("{prefix}🪨")), Some(prefix));
    }

    #[test]
    fn entries_are_specific_to_the_dimension_and_position() {
        let mut book = Book::from_data(None, mine(0).dimension);
        let mut nether = mine(3);
        nether.dimension = "minecraft:the_nether".into();
        book.save(nether.clone());
        book.save(mine(3));
        assert!(!book.change(&nether, SignChange::Select));
        let mut replaced = mine(3);
        replaced.block = "trailbound:mine_sign_left".into();
        book.save(replaced.clone());
        assert_eq!(book.signs.len(), 2);
        assert!(!book.change(&mine(3), SignChange::Remove));
        assert!(!book.change(&mine(899), SignChange::Select));
        assert_eq!(book.active(), Some(&replaced));
    }

    #[test]
    fn removing_an_entry_never_retargets_a_crystal() {
        let mut book = Book::from_data(None, mine(0).dimension);
        for x in 0..4 {
            book.save(mine(x));
        }
        assert!(book.change(&mine(1), SignChange::Remove));
        assert_eq!(book.active(), Some(&mine(3)));
        assert!(book.change(&mine(3), SignChange::Remove));
        let saved = book.encode(Compound::default());
        let copy = Book::from_data(Some(&saved), mine(0).dimension);
        assert_eq!(copy.signs, vec![mine(0), mine(2)]);
        assert!(copy.active().is_none());
    }
}
