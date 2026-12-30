//! Essentials publishes the three effective permissions once per settings
//! revision in each level. Only standard types cross the native mod boundary.
use mod_api::AttachmentType;
use std::collections::BTreeMap;

pub const KEYS: [&str; 3] = ["treecapitator", "cropcapitator", "veinminer"];

// The two rows cover a regular player and an operator before role assignment.
pub type Grants = [[bool; KEYS.len()]; 2];
pub type Access = (Grants, BTreeMap<u128, Grants>);

pub static ACCESS: AttachmentType<Access> = AttachmentType {
    namespace: "essentials",
    name: "harvest_access",
    default: Default::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub fn allows(access: &Access, id: u128, admin: bool, key: &str) -> bool {
    let grants = access.1.get(&id).unwrap_or(&access.0);
    KEYS.iter()
        .position(|&k| k == key)
        .is_some_and(|i| grants[usize::from(admin)][i])
}
