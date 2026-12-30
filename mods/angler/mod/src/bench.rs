// Shared by the preview and the server's final inventory check.
use crate::{catalog::POLES, rules::ACID, wire::*};

pub const BASIC: &str = "minecraft:fishing_rod";
pub const NONE: u8 = u8::MAX;
pub const SLOTS: usize = 36;

#[derive(Default, Debug)]
pub struct Slot {
    pub id: String,
    pub n: u8,
    pub parts: [u8; 3],
    pub damage: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub serial: u32,
    /// For crafting this is the explicitly chosen base rod, or NONE.
    pub slot: u8,
    pub pole: u8,
    /// Fitting parts and crafting a new model are mutually exclusive.
    pub fit: Option<[u8; 3]>,
}

impl Order {
    pub fn write(self) -> Writer {
        let mut w = Writer(vec![if self.fit.is_some() { FIT } else { CRAFT }]);
        w.u32(self.serial);
        w.u8(self.slot);
        w.u8(self.pole);
        if let Some(levels) = self.fit {
            w.0.extend(levels);
        }
        w
    }
    pub fn read(tag: u8, r: &mut Reader) -> Option<Self> {
        let order = Self {
            serial: r.u32()?,
            slot: r.u8()?,
            pole: r.u8()?,
            fit: match tag {
                FIT => Some(r.three()?),
                CRAFT => None,
                _ => return None,
            },
        };
        r.0.is_empty().then_some(order)
    }
}

pub fn recipes(deepwild: bool) -> impl Iterator<Item = usize> {
    POLES.iter().enumerate().filter_map(move |(i, pole)| {
        (!pole.recipe.is_empty() && (pole.scene != ACID || deepwild)).then_some(i)
    })
}

#[derive(Debug, PartialEq)]
pub struct Craft {
    pub output: usize,
    /// Number to consume from each slot, including the base if required.
    pub take: [u8; SLOTS],
}

pub fn plan(
    inv: &[Slot; SLOTS],
    stage: usize,
    creative: bool,
    deepwild: bool,
    pole: usize,
    base: u8,
) -> Result<Craft, &'static str> {
    if !recipes(deepwild).any(|i| i == pole) || usize::from(POLES[pole].stage) > stage {
        return Err("locked");
    }
    let mut take = [0; SLOTS];
    let mut output = None;
    if !creative {
        for &(id, mut need) in POLES[pole].recipe {
            if id == BASIC {
                let i = usize::from(base);
                if inv.get(i).is_none_or(|s| s.id != BASIC || s.n != 1) {
                    return Err("pick_base");
                }
                output = Some(i);
                take[i] = 1;
                continue;
            }
            while need > 0 {
                // Empty small stacks first so a full inventory can still accept the result.
                let (i, s) = inv
                    .iter()
                    .enumerate()
                    .filter(|(i, s)| s.id == id && s.n > 0 && take[*i] == 0)
                    .min_by_key(|(_, s)| s.n)
                    .ok_or("short")?;
                take[i] = need.min(s.n);
                need -= take[i];
            }
        }
    }
    // A fully consumed ingredient also frees a slot in a full inventory.
    let output = output
        .or_else(|| inv.iter().enumerate().position(|(i, s)| s.n == take[i]))
        .ok_or("full")?;
    Ok(Craft { output, take })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear::rod;

    fn item(id: &str, n: u8) -> Slot {
        Slot {
            id: id.into(),
            n,
            ..Slot::default()
        }
    }

    #[test]
    fn each_model_uses_its_own_recipe_and_gate() {
        for i in recipes(true) {
            let pole = &POLES[i];
            let mut inv = std::array::from_fn(|_| Slot::default());
            for (s, &(id, count)) in inv.iter_mut().zip(pole.recipe) {
                *s = item(id, count);
            }
            let stage = usize::from(pole.stage);
            if stage > 0 {
                assert_eq!(plan(&inv, stage - 1, false, true, i, 0), Err("locked"));
            }
            if pole.scene == ACID {
                assert_eq!(plan(&inv, stage, false, false, i, 0), Err("locked"));
            }
            let chosen = plan(&inv, stage, false, true, i, 0).unwrap();
            assert!(inv.iter().zip(chosen.take).all(|(s, n)| s.n == n));
            inv[1].n -= 1;
            assert_eq!(plan(&inv, stage, false, true, i, 0), Err("short"));
        }
    }

    #[test]
    fn only_the_chosen_copy_is_used_even_in_a_full_inventory() {
        let pole = rod("angler:reinforced_rod").unwrap();
        let mut inv = std::array::from_fn(|_| item("minecraft:dirt", 64));
        inv[1] = item(BASIC, 1);
        inv[2] = item(BASIC, 1);
        inv[2].damage = 40;
        inv[3] = item("minecraft:copper_ingot", 1);
        inv[10] = item("minecraft:copper_ingot", 3);
        inv[11] = item("minecraft:iron_ingot", 5);
        for slot in [NONE, 0, 3, 36] {
            assert_eq!(plan(&inv, 1, false, true, pole, slot), Err("pick_base"));
        }
        let craft = plan(&inv, 1, false, true, pole, 2).unwrap();
        assert_eq!(craft.output, 2);
        let mut expected = [0; SLOTS];
        for i in [2, 3, 10, 11] {
            expected[i] = 1;
        }
        assert_eq!(craft.take, expected);
        assert!(plan(&inv, 4, false, true, usize::MAX, 1).is_err());
    }

    #[test]
    fn bamboo_requires_room_unless_a_slot_is_freed() {
        let pole = rod("angler:bamboo_rod").unwrap();
        let mut inv = std::array::from_fn(|_| item("minecraft:dirt", 64));
        inv[12] = item("minecraft:bamboo", 4);
        inv[7] = item("minecraft:string", 3);
        assert_eq!(plan(&inv, 0, false, false, pole, NONE), Err("full"));
        inv[19] = item("minecraft:string", 2);
        assert_eq!(plan(&inv, 0, false, false, pole, NONE).unwrap().output, 19);
        inv[29] = Slot::default();
        let free = plan(&inv, 4, true, false, pole, NONE).unwrap();
        assert_eq!(free.output, 29);
        assert_eq!(free.take, [0; SLOTS]);
    }
}
