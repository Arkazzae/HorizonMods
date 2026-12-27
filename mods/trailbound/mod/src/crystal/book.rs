//! Saved signposts travel with the stack. The original, single waypoint key
//! stays readable as the active destination, including on pre-list crystals.
use super::{WAYPOINT, Waypoint, apply_link, custom};
use mod_api::*;

const SAVED: &str = "trailbound:waypoints";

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

    pub fn save(&mut self, sign: Waypoint) {
        let index = self
            .signs
            .iter()
            .position(|old| old.dimension == sign.dimension && old.pos() == sign.pos())
            .unwrap_or(self.signs.len());
        if index == self.signs.len() {
            self.signs.push(sign);
        } else {
            self.signs[index] = sign;
        }
        self.selected = Some(index as i32);
    }

    // Only operate on a matching entry read from the server's own stack.
    pub fn change(&mut self, sign: &Waypoint, remove: bool) -> bool {
        let Some(index) = self.signs.iter().position(|saved| saved == sign) else {
            return false;
        };
        if remove {
            self.signs.remove(index);
            self.selected = self
                .selected
                .filter(|i| *i != index as i32)
                .map(|i| if i > index as i32 { i - 1 } else { i });
        } else if sign.dimension == self.dimension {
            self.selected = Some(index as i32);
        } else {
            return false;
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
        assert!(book.change(&mine(12), false));
        let saved = book.encode(old);
        assert_eq!(saved.get(&"unrelated".into()), Some(&Tag::Int(7)));
        let copy = Book::from_data(Some(&saved), mine(12).dimension);
        assert_eq!(copy.signs, book.signs);
        assert_eq!(copy.active(), Some(&mine(12)));
    }

    #[test]
    fn entries_are_specific_to_the_dimension_and_position() {
        let mut book = Book::from_data(None, mine(0).dimension);
        let mut nether = mine(3);
        nether.dimension = "minecraft:the_nether".into();
        book.save(nether.clone());
        book.save(mine(3));
        assert!(!book.change(&nether, false));
        let mut replaced = mine(3);
        replaced.block = "trailbound:mine_sign_left".into();
        book.save(replaced.clone());
        assert_eq!(book.signs.len(), 2);
        assert!(!book.change(&mine(3), true));
        assert!(!book.change(&mine(899), false));
        assert_eq!(book.active(), Some(&replaced));
    }

    #[test]
    fn removing_an_entry_never_retargets_a_crystal() {
        let mut book = Book::from_data(None, mine(0).dimension);
        for x in 0..4 {
            book.save(mine(x));
        }
        assert!(book.change(&mine(1), true));
        assert_eq!(book.active(), Some(&mine(3)));
        assert!(book.change(&mine(3), true));
        let saved = book.encode(Compound::default());
        let copy = Book::from_data(Some(&saved), mine(0).dimension);
        assert_eq!(copy.signs, vec![mine(0), mine(2)]);
        assert!(copy.active().is_none());
    }
}
