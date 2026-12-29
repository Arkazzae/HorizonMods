//! Read-only integration. No Essentials command writes a different mod's
//! attachments or grants access to a private encounter.
use crate::*;
use server_activity::{CRYSTAL, RECOVERY, RESCUE, RIDE};

const WAIT: Bad = Bad(
    "Finish the rescue, crystal charge or ride first.",
    "Najpierw zakończ ratowanie, ładowanie kryształu lub jazdę.",
);
pub const GRAVE: Bad = Bad(
    "Recover the gear in Lifeline first.",
    "Najpierw odbierz przedmioty z ciała w Lifeline.",
);
const GRAVE_INDEX: Bad = Bad(
    "Could not check the Lifeline recovery records. Check the world folder.",
    "Nie można sprawdzić rejestru ciał Lifeline. Sprawdź katalog świata.",
);
pub const WORN: Bad = Bad(
    "An item of this type is equipped in Trailbound or Wardrobe. Check the extra slots first.",
    "Przedmiot tego typu jest założony w Trailbound lub Wardrobe. Sprawdź dodatkowe sloty.",
);
pub fn outside_encounter(dimension: &str) -> Result {
    if dimension == "heknockstwice:krampus_realm"
        || dimension.starts_with("heknockstwice:solitude/")
    {
        Err(Bad(
            "Finish He Knocks Twice first.",
            "Najpierw ukończ He Knocks Twice.",
        ))
    } else {
        Ok(())
    }
}
pub fn available(h: &mut dyn ServerHost, id: u128) -> Result {
    for marker in [&RESCUE, &CRYSTAL, &RIDE] {
        if marker.has(h, Holder::Player(id)).map_err(|_| WAIT)? {
            return Err(WAIT);
        }
    }
    Ok(())
}
// Host attachment reads are level-local. Cross-level TPA checks the latest
// snapshot from the other level rather than treating a missing holder as idle.
#[derive(Default)]
pub struct Activities {
    players: HashMap<String, HashSet<u128>>,
}
impl Activities {
    pub fn unload(&mut self, level: &str) {
        self.players.remove(level);
    }
    pub fn scan(&mut self, h: &dyn ServerHost) {
        let mut active = HashSet::new();
        for marker in [&RESCUE, &CRYSTAL, &RIDE] {
            if !h.is_loaded(marker.namespace) {
                continue;
            }
            let Ok(rows) = h.query(marker) else { return };
            for row in rows.iter() {
                let Ok(row) = row else { return };
                if let AttachmentHolder::Player(p) = row.holder {
                    active.insert(p.uuid());
                }
            }
        }
        if active.is_empty() {
            self.unload(h.dimension())
        } else {
            self.players.insert(h.dimension().into(), active);
        }
    }
    pub fn traveler(&self, h: &mut dyn ServerHost, p: PlayerRef) -> Result {
        let dimension = p.dimension(h).ok_or(MISSING)?.to_string();
        if h.dimension() == dimension {
            available(h, p.uuid())?;
        } else if self
            .players
            .get(&dimension)
            .is_some_and(|ids| ids.contains(&p.uuid()))
        {
            return Err(WAIT);
        }
        if p.entity().vehicle(h).is_some()
            || LivingRef::new(p.entity()).is_sleeping(h) == Some(true)
        {
            return Err(Bad(
                "Wake up or dismount before travelling.",
                "Przed podróżą wstań z łóżka lub zsiądź z pojazdu.",
            ));
        }
        outside_encounter(&dimension)
    }
}

// Use the same public ItemResource codec and copy policy as the providers.
// Reading a missing attachment must never initialize an empty equipment slot.
const fn gear(
    namespace: &'static str,
    name: &'static str,
) -> AttachmentType<StackList<ItemResource>> {
    AttachmentType {
        namespace,
        name,
        default: Vec::new,
        codec: Some(ITEM_STACKS),
        copy_on_death: true,
        sync: false,
    }
}
static PACK: AttachmentType<StackList<ItemResource>> = gear("trailbound", "worn_pack");
static CLOTHES: AttachmentType<StackList<ItemResource>> = gear("wardrobe", "clothes");
pub fn worn(h: &mut dyn ServerHost, id: u128) -> Result<Vec<String>> {
    let mut ids = Vec::new();
    for key in [&PACK, &CLOTHES] {
        let stacks = key.get_existing(h, Holder::Player(id)).map_err(|_| WORN)?;
        for (resource, count) in stacks.into_iter().flatten().flatten() {
            let stack = resource.to_stack(count).ok_or(WORN)?;
            ids.push(stack.item().id(h).to_string());
        }
    }
    Ok(ids)
}

#[derive(Default)]
pub struct Recovery {
    by_level: HashMap<String, HashSet<u128>>,
}
impl Recovery {
    pub fn unload(&mut self, level: &str) {
        self.by_level.remove(level);
    }
    pub fn scan(&mut self, h: &dyn ServerHost) {
        let Ok(rows) = h.query(&RECOVERY) else { return };
        let owners = rows
            .iter()
            .map(|r| r.map(|row| *row.value))
            .collect::<std::result::Result<HashSet<_>, _>>();
        if let Ok(owners) = owners {
            if owners.is_empty() {
                self.unload(h.dimension())
            } else {
                self.by_level.insert(h.dimension().to_string(), owners);
            }
        }
    }
    pub fn check(&self, h: &dyn ServerHost, id: u128) -> Result {
        if self.by_level.values().any(|ids| ids.contains(&id)) {
            return Err(GRAVE);
        }
        // A missing entity in a level query can mean the chunk was unloaded.
        // Lifeline keeps one marker per body, independent of dimension and session.
        let world = h.world_dir().ok_or(GRAVE_INDEX)?;
        let dir = world.join(format!("lifeline/recovery/{id:032x}"));
        match std::fs::read_dir(dir) {
            Ok(mut entries) => match entries.next() {
                Some(Ok(_)) => Err(GRAVE),
                Some(Err(_)) => Err(GRAVE_INDEX),
                None => Ok(()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(GRAVE_INDEX),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::FakeHost;
    #[test]
    fn removing_one_activity_does_not_unlock_another() {
        let mut h = FakeHost::new();
        server_activity::mark(&mut h, &CRYSTAL, 7, true);
        server_activity::mark(&mut h, &RESCUE, 7, true);
        server_activity::mark(&mut h, &CRYSTAL, 7, false);
        assert_eq!(available(&mut h, 7), Err(WAIT));
        server_activity::mark(&mut h, &RESCUE, 7, false);
        assert_eq!(available(&mut h, 7), Ok(()));
    }
    #[test]
    fn loaded_graves_in_another_level_still_block_recovery() {
        let mut h = FakeHost::new();
        h.world_dir = Some(std::env::temp_dir().join(format!("ess-empty-{}", std::process::id())));
        let mut index = Recovery::default();
        index.by_level.insert(NETHER.into(), HashSet::from([1, 2]));
        index.by_level.insert(END.into(), HashSet::from([2]));
        index.unload(NETHER);
        assert!(index.check(&h, 1).is_ok());
        assert_eq!(index.check(&h, 2), Err(GRAVE));
    }

    #[test]
    fn recovery_checks_each_body_again_after_unload_and_restart() {
        let world = std::env::temp_dir().join(format!("ess-graves-{}", std::process::id()));
        let mut h = FakeHost::new();
        h.world_dir = Some(world.clone());
        let dir = world.join(format!("lifeline/recovery/{:032x}", u128::MAX));
        std::fs::create_dir_all(&dir).unwrap();
        let grave = |id: u128| dir.join(format!("{id:032x}"));
        let mut index = Recovery::default();
        assert_eq!(index.check(&h, u128::MAX), Ok(()));
        for id in [1, 2] {
            std::fs::File::create(grave(id)).unwrap();
        }
        index.unload(NETHER);
        assert_eq!(index.check(&h, u128::MAX), Err(GRAVE));
        assert_eq!(index.check(&h, 7), Ok(()));
        std::fs::remove_file(grave(2)).unwrap();
        let restarted = Recovery::default();
        assert_eq!(restarted.check(&h, u128::MAX), Err(GRAVE));
        h.world_dir = Some(world.join("other"));
        assert_eq!(restarted.check(&h, u128::MAX), Ok(()));
        h.world_dir = Some(world.clone());
        std::fs::remove_file(grave(1)).unwrap();
        assert_eq!(restarted.check(&h, u128::MAX), Ok(()));
        std::fs::remove_dir(&dir).unwrap();
        std::fs::File::create(&dir).unwrap();
        assert_eq!(restarted.check(&h, u128::MAX), Err(GRAVE_INDEX));
        std::fs::remove_dir_all(world).unwrap();
    }
    #[test]
    fn private_realms_are_never_valid_homes_or_travel_targets() {
        assert!(
            outside_encounter("heknockstwice:solitude/0000000000000000000000000000000a").is_err()
        );
        assert!(outside_encounter("heknockstwice:krampus_realm").is_err());
        assert!(outside_encounter("other:realm").is_ok());
    }
}
