//! Connects `crate::physics` to the game. A driver isn't seated on anything: their own client moves them over the
//! ground and draws the sled under them, the server checks the moves and keeps the sled's entity next to them.
//! A passenger sits on that entity.

mod animals;
mod client;
mod draw;
mod feel;
mod ground;
mod parked;
mod saddles;
mod server;
mod shadows;
mod team;
pub(crate) mod traces;

use std::sync::{Arc, LazyLock};

use crate::MOD_ID;
use crate::physics::{Ride, RideEvent, Saddle, Surface, Vehicle};
use mod_api::{
    AttachmentCodec, AttachmentType, ClientHost, Compound, EntitySizeEvent, Host, PayloadCodec,
    PayloadId, RegisterEntityLayersEvent, Registrar, SubmitCustomGeometryEvent, Tag, ToClient,
    ToServer,
};

pub use client::*;
pub use feel::{shake, widen};
pub use parked::{hit_sled, sled_joins, sled_leaves};
pub use saddles::{spill, tough};
pub use server::*;

use super::nbt;

/// How much higher than somebody who stands beside it a reindeer's rider is, in blocks.
const ON_REINDEER: f64 = 0.65;

/// How much higher than the ground whoever drives this astride stands in the game's eyes.
fn height(vehicle: Vehicle) -> f64 {
    match vehicle {
        Vehicle::Reindeer => ON_REINDEER,
        _ => 0.0,
    }
}

/// Kept on a player who drives, and seen by everybody.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Driving {
    /// The entity of what is ridden.
    mount: u32,
    vehicle: u8,
    saddle: u8,
    /// Entities of the dogs of a team or of a sled's reindeer, zero where there is none.
    dogs: [u32; team::DOGS],
    /// `Genes::pace` of the animals, as its bits.
    pace: u32,
    /// Presents or a chest ride along.
    cargo: bool,
}

impl Driving {
    fn vehicle(self) -> Vehicle {
        Vehicle::ALL
            .get(usize::from(self.vehicle))
            .copied()
            .unwrap_or(Vehicle::Sled)
    }

    fn saddle(self) -> Saddle {
        Saddle::ALL
            .get(usize::from(self.saddle))
            .copied()
            .unwrap_or_default()
    }

    fn pace(self) -> f64 {
        f64::from(f32::from_bits(self.pace))
    }
}

const DOG_KEYS: [&str; team::DOGS] = ["dog0", "dog1", "dog2", "dog3"];

static DRIVING: AttachmentType<Option<Driving>> = AttachmentType {
    namespace: MOD_ID,
    name: "driving",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |driving| {
            let Some(d) = driving else {
                return Ok(Compound::new());
            };
            let mut data = Compound::from([
                ("mount".into(), Tag::Long(d.mount.into())),
                ("vehicle".into(), Tag::Long(d.vehicle.into())),
                ("saddle".into(), Tag::Long(d.saddle.into())),
                ("pace".into(), Tag::Long(d.pace.into())),
                ("cargo".into(), Tag::Long(d.cargo.into())),
            ]);
            for (key, dog) in DOG_KEYS.into_iter().zip(d.dogs) {
                data.insert(key.into(), Tag::Long(dog.into()));
            }
            Ok(data)
        },
        decode: |data| {
            let number = |key| nbt::long(data, key).unwrap_or(0);
            Ok(nbt::long(data, "mount").ok().map(|mount| Driving {
                mount: mount as u32,
                vehicle: number("vehicle") as u8,
                saddle: number("saddle") as u8,
                pace: number("pace") as u32,
                cargo: number("cargo") != 0,
                dogs: DOG_KEYS.map(|key| number(key) as u32),
            }))
        },
    }),
    copy_on_death: false,
    sync: true,
};

/// The saddle on a reindeer, as an index in [`Saddle::ALL`], or one of those in `server` for the other animals.
static SADDLE: AttachmentType<Option<u8>> = AttachmentType {
    namespace: MOD_ID,
    name: "saddle",
    default: || None,
    codec: Some(AttachmentCodec {
        encode: |saddle| {
            Ok(saddle.map_or_else(Compound::new, |s| {
                Compound::from([("saddle".into(), Tag::Long(s.into()))])
            }))
        },
        decode: |data| Ok(nbt::long(data, "saddle").ok().map(|s| s as u8)),
    }),
    copy_on_death: false,
    sync: true,
};

/// What the driver's client tells every other tick, for the others to draw.
#[derive(Clone, Copy, Debug, Default, PayloadCodec)]
pub struct Telemetry {
    /// Entity of the driver, or of a ride that moves without one.
    driver: i32,
    heading: f32,
    pitch: f32,
    roll: f32,
    steer: f32,
    air: f32,
    brake: f32,
    /// Along the heading, negative when it backs up.
    speed: f32,
    /// Speed into the ground and into an obstacle, when that happened in this tick.
    landed: f32,
    bumped: f32,
    /// [`Surface`] under the ride and, above it, the bits below.
    state: i32,
}

const FLIES: i32 = 1 << 8;
const PULLS: i32 = 1 << 9;
const JUMPED: i32 = 1 << 10;
/// Nobody drives it: its [`Vehicle`] is in the bits from [`KIND`] on.
const LOOSE: i32 = 1 << 11;
/// It came to rest, nothing more will be told.
const STANDS: i32 = 1 << 12;
const KIND: i32 = 16;

impl Telemetry {
    const SURFACES: [Surface; 5] = [
        Surface::Packed,
        Surface::Ice,
        Surface::Powder,
        Surface::Bare,
        Surface::Water,
    ];

    /// How a ride looks after a tick.
    fn of(entity: u32, ride: &Ride, ground: Surface, pulls: bool, events: &[RideEvent]) -> Self {
        let (mut landed, mut bumped, mut state) = (0.0_f64, 0.0_f64, ground as i32);
        for event in events {
            match event {
                RideEvent::Landed { impact, .. } => landed = landed.max(*impact),
                RideEvent::Bumped { speed } => bumped = bumped.max(*speed),
                RideEvent::Jumped => state |= JUMPED,
                _ => {}
            }
        }
        for (on, bit) in [(ride.airborne, FLIES), (pulls, PULLS)] {
            state |= if on { bit } else { 0 };
        }
        Self {
            driver: entity as i32,
            heading: ride.heading as f32,
            pitch: ride.pose.pitch as f32,
            roll: ride.pose.roll as f32,
            steer: ride.pose.steer as f32,
            air: ride.pose.air as f32,
            brake: ride.pose.brake as f32,
            speed: ride.forward_speed() as f32,
            landed: landed as f32,
            bumped: bumped as f32,
            state,
        }
    }

    /// The same with a blow and a jump of `earlier` that nobody has heard of yet.
    fn after(mut self, earlier: &Self) -> Self {
        self.landed = self.landed.max(earlier.landed);
        self.bumped = self.bumped.max(earlier.bumped);
        self.state |= earlier.state & JUMPED;
        self
    }

    /// Its blows and its jump are done, they count once.
    fn calm(&mut self) {
        (self.landed, self.bumped) = (0.0, 0.0);
        self.state &= !JUMPED;
    }

    /// The same of a ride without a driver.
    fn loose(mut self, vehicle: Vehicle, stands: bool) -> Self {
        let kind = Vehicle::ALL
            .iter()
            .position(|v| *v == vehicle)
            .unwrap_or_default() as i32;
        self.state |= LOOSE | kind << KIND | if stands { STANDS } else { 0 };
        self
    }

    /// The server says whose ride it is, whatever the client wrote there.
    fn rides_with(&mut self, body: u32) {
        self.driver = body as i32;
        self.state &= LOOSE - 1;
    }

    fn loose_kind(&self) -> Option<Vehicle> {
        (self.state & LOOSE != 0)
            .then(|| Vehicle::ALL.get((self.state >> KIND) as usize).copied())
            .flatten()
    }

    fn stands(&self) -> bool {
        self.state & STANDS != 0
    }

    fn ground(&self) -> Surface {
        Self::SURFACES
            .get((self.state & 0xff) as usize)
            .copied()
            .unwrap_or_default()
    }

    fn flies(&self) -> bool {
        self.state & FLIES != 0
    }

    fn pulls(&self) -> bool {
        self.state & PULLS != 0
    }

    fn jumped(&self) -> bool {
        self.state & JUMPED != 0
    }

    /// What a client that means no harm may tell. Nobody else's ears or eyes should suffer from the rest.
    fn sane(&self) -> bool {
        let within = |v: f32, most: f32| v.is_finite() && v.abs() <= most;
        self.heading.is_finite()
            && within(self.pitch, 90.0)
            && within(self.roll, 90.0)
            && [self.steer, self.air, self.brake]
                .into_iter()
                .all(|v| within(v, 1.5))
            && [self.speed, self.landed, self.bumped]
                .into_iter()
                .all(|v| within(v, 200.0))
    }
}

/// A passenger's lean: 1 to the left, -1 to the right.
#[derive(Clone, Copy, Debug, Default, PayloadCodec)]
pub struct Lean {
    side: i32,
}

static LEAN_TO_SERVER: LazyLock<std::sync::OnceLock<ToServer<Lean>>> =
    LazyLock::new(Default::default);
static LEAN_TO_CLIENT: LazyLock<std::sync::OnceLock<ToClient<Lean>>> =
    LazyLock::new(Default::default);
static TO_SERVER: LazyLock<std::sync::OnceLock<ToServer<Telemetry>>> =
    LazyLock::new(Default::default);
static TO_CLIENT: LazyLock<std::sync::OnceLock<ToClient<Telemetry>>> =
    LazyLock::new(Default::default);

pub fn register(registrar: &mut dyn Registrar) {
    saddles::register(registrar);
    feel::register(registrar);
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar("1");
    let up = view.play_to_server_typed::<Telemetry>(
        PayloadId(format!("{MOD_ID}:ride_drive")),
        |told, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            server::told(host, player, told);
            Ok(())
        },
    );
    let down = view.play_to_client_typed::<Telemetry>(
        PayloadId(format!("{MOD_ID}:ride_seen")),
        |told, _| {
            client::seen(told);
            Ok(())
        },
    );
    let lean_up =
        view.play_to_server_typed::<Lean>(PayloadId(format!("{MOD_ID}:ride_lean")), |lean, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            server::leans(host, player, lean);
            Ok(())
        });
    let lean_down =
        view.play_to_client_typed::<Lean>(PayloadId(format!("{MOD_ID}:ride_leans")), |lean, _| {
            client::client().lean = lean.side as f32;
            Ok(())
        });
    let _ = TO_SERVER.set(up);
    let _ = TO_CLIENT.set(down);
    let _ = LEAN_TO_SERVER.set(lean_up);
    let _ = LEAN_TO_CLIENT.set(lean_down);
}

/// Riders sit high, and nobody aims at their own mount. Belongs to `entity_size`.
pub fn size(host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
    let entity = event.entity.id();
    // in a single player's game both sides ask here, and only the level tells which one it is
    if event.entity.level(host).is_some_and(feel::is_here) {
        client::size(entity, event.size);
    } else {
        server::size(entity, event.size);
    }
}

/// Contact shadows and tracks in the snow. Belongs to `submit_custom_geometry`.
pub fn shapes(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    shadows::draw(host, event);
    feel::draw(event);
}

/// Belongs to `register_entity_layers`.
pub fn layers(event: &mut RegisterEntityLayersEvent<'_>) {
    let layer = Arc::new(draw::Under);
    for target in draw::PLAYERS {
        if let Err(why) = event.layers.add(target, layer.clone()) {
            eprintln!("{MOD_ID}: no sleds under players: {why:?}");
        }
    }
}
