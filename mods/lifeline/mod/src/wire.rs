use crate::{MOD_ID, lock, nbt};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(PayloadCodec, Clone, Copy, Debug)]
pub struct Input {
    pub action: u8,
    pub target: i32,
}
pub const HELP: u8 = 1;
pub const RELEASE: u8 = 2;
pub const GIVE_UP: u8 = 3;

static INPUT: OnceLock<ToServer<Input>> = OnceLock::new();
static PENDING: LazyLock<Mutex<HashMap<u128, Input>>> = LazyLock::new(Default::default);

pub fn register(registrar: &mut dyn Registrar) {
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel =
        view.play_to_server_typed::<Input>(PayloadId("lifeline:input".into()), |input, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            lock(&PENDING).insert(player.uuid(), input);
            Ok(())
        });
    let _ = INPUT.set(channel);
}

pub fn send(host: &mut dyn ClientHost, action: u8, target: u32) {
    if let Some(channel) = INPUT.get() {
        let _ = channel.send(
            host,
            &Input {
                action,
                target: target as i32,
            },
        );
    }
}
pub fn take(who: u128) -> Option<Input> {
    lock(&PENDING).remove(&who)
}
pub fn clear() {
    lock(&PENDING).clear();
}

// Public display data only. The rescue timer and original damage stay on the server.
#[derive(Clone, Default, PartialEq)]
pub struct Status {
    pub seconds: u32,
    pub percent: u32,
    pub progress: u32,
    pub by: Option<u32>,
    pub reach: f64,
}

pub static STATUS: AttachmentType<Status> = AttachmentType {
    namespace: MOD_ID,
    name: "status",
    default: Status::default,
    copy_on_death: false,
    sync: true,
    codec: Some(AttachmentCodec {
        encode: |s| {
            Ok(Compound::from([
                ("seconds".into(), Tag::Long(s.seconds.into())),
                ("percent".into(), Tag::Long(s.percent.into())),
                ("progress".into(), Tag::Long(s.progress.into())),
                ("by".into(), Tag::Long(s.by.map_or(-1, i64::from))),
                ("reach".into(), Tag::Long(s.reach.to_bits() as i64)),
            ]))
        },
        decode: |data| {
            Ok(Status {
                seconds: nbt::long(data, "seconds")? as u32,
                percent: nbt::long(data, "percent")? as u32,
                progress: nbt::long(data, "progress")? as u32,
                by: u32::try_from(nbt::long(data, "by")?).ok(),
                reach: f64::from_bits(nbt::long(data, "reach")? as u64),
            })
        },
    }),
};
