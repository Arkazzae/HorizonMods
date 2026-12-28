//! Small helpers for players, items and blocks.
use crate::Pos;
use mod_api::*;

pub type Point = [f64; 3];

pub struct Player {
    pub who: PlayerRef,
    pub entity: EntityRef,
}

pub fn players(h: &mut dyn ServerHost, l: LevelRef) -> Vec<Player> {
    let mut players = Vec::new();
    for who in l.online_players(h).unwrap_or_default() {
        let entity = who.entity();
        let gone = who.is_spectator(h) != Some(false) || entity.is_alive(h) != Some(true);
        if !gone {
            players.push(Player { who, entity });
        }
    }
    players
}

pub fn stack(h: &dyn ServerHost, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?, count)
}

pub fn name(h: &dyn ServerHost, l: LevelRef, pos: Pos) -> Option<String> {
    Some(l.block(h, pos)?.id(h).to_string())
}
