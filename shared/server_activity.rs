//! Transient, server-only signals shared by optional mods. Only the owner
//! writes its key. Presence means the action is active, including on the tick
//! when the action starts. Nothing here changes the world save format.
use mod_api::{AttachmentType, Holder, ServerHost};

const fn flag(namespace: &'static str, name: &'static str) -> AttachmentType<()> {
    AttachmentType {
        namespace,
        name,
        default: || (),
        codec: None,
        copy_on_death: false,
        sync: false,
    }
}

pub static RESCUE: AttachmentType<()> = flag("lifeline", "active_rescue");
pub static CRYSTAL: AttachmentType<()> = flag("trailbound", "charging_crystal");
pub static RIDE: AttachmentType<()> = flag("snowbound", "active_ride");

/// Owner of a loaded body that still holds gear. Rebuilt on chunk load.
pub static RECOVERY: AttachmentType<u128> = AttachmentType {
    namespace: "lifeline",
    name: "recovery_owner",
    default: || 0,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub fn mark(h: &mut dyn ServerHost, key: &AttachmentType<()>, id: u128, active: bool) {
    let holder = Holder::Player(id);
    if active {
        let _ = key.set(h, holder, ());
    } else {
        let _ = key.remove(h, holder);
    }
}
