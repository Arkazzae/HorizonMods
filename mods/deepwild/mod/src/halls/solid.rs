//! The resource pack that gives the red and brown mushrooms and both Nether fungi of the game a body. A mod can't change
//! files of the game on its own, but it can bring a pack that does.
use crate::ID;
use mod_api::*;

const PACK: &str = "assets/deepwild/resourcepacks/solid_mushrooms";

pub fn offer(packs: &mut dyn PackFinders) {
    let Ok(place) = Identifier::parse(&format!("{ID}:{PACK}")) else { return };
    let title = Text::translate("pack.deepwild.solid_mushrooms", vec![]);
    let mut pack = PackRegistration::new(place, PackType::ClientResources, title);
    pack.always_active = true;
    // Below the packs that a player picks, so that theirs win.
    pack.position = PackPosition::Bottom;
    if let Err(why) = packs.add_pack_finders(pack) {
        eprintln!("Deepwild: the mushrooms of the game stay flat: {why}");
    }
}
