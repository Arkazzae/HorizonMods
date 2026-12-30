//! The client's side: the driver's own client rides, and every client keeps what it needs to draw rides.

use std::{
    collections::{HashMap, HashSet},
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
};

use crate::physics::{
    Keys, Patch, Ride, RideInput, Route, Seat, TICK, Terrain, Trail, Vehicle, game_yaw, heading_of,
    seat_at,
    tuning::{blocks, pace::MOVING},
};
use mod_api::{
    AttachmentHolder, AttachmentQueries, CameraPoseEvent, ClientHost, DrawContext,
    EntityFootstepEvent, EntityInteractEvent, FirstPersonBody, FirstPersonBodyLayer, Flow,
    GuiLayer, GuiLayerPlacement, HumanoidPart, InteractionResult, LivingModelPosedEvent,
    MovementInputEvent, PlayerRef, RenderFirstPersonBodyEvent, RenderFramePreEvent,
    RenderLivingPreEvent, RightClickItemEvent, Text, text::TextContent,
};

use super::{
    DRIVING, Driving, LEAN_TO_SERVER, Lean, SADDLE, TO_SERVER, Telemetry, feel, ground::Ground,
    height, team,
};

/// The part of the ride's speed that somebody who jumps off takes along.
const KEPT: f64 = 0.8;
/// A ride without a driver of which nothing was heard for so long isn't there.
const LOOSE_TICKS: u32 = 10;
/// The bar over which a reindeer's jump is gathered.
const JUMP_BAR: &str = "snowbound:jump_bar";

/// How a ride looks in one tick and the one before, to draw it in between.
#[derive(Clone, Copy, Default)]
pub(super) struct Seen {
    pub now: Telemetry,
    before: Telemetry,
    /// What was told last, and in how many ticks the drawn ride looks like that.
    told: Telemetry,
    left: u32,
}

impl Seen {
    fn new(told: Telemetry) -> Self {
        Self {
            now: told,
            before: told,
            told,
            left: 0,
        }
    }

    /// The own ride, known in every tick.
    fn rides(&mut self, now: Telemetry) {
        *self = Self {
            before: self.now,
            ..Self::new(now)
        };
    }

    /// Somebody else's ride.
    fn hears(&mut self, told: Telemetry) {
        (self.told, self.left) = (told.after(&self.told), MOVING);
    }

    /// A tick of somebody else's ride.
    fn step(&mut self) {
        self.before = self.now;
        let way = Self {
            now: self.told,
            ..*self
        };
        self.now = way.at(1.0 / self.left.max(1) as f32);
        self.left = self.left.saturating_sub(1);
        self.told.calm();
    }

    pub fn at(self, partial: f32) -> Telemetry {
        let (a, b) = (self.before, self.now);
        let mix = |from: f32, to: f32| from + (to - from) * partial;
        let turn = (b.heading - a.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        Telemetry {
            driver: b.driver,
            heading: a.heading + turn * partial,
            pitch: mix(a.pitch, b.pitch),
            roll: mix(a.roll, b.roll),
            steer: mix(a.steer, b.steer),
            air: mix(a.air, b.air),
            brake: mix(a.brake, b.brake),
            speed: mix(a.speed, b.speed),
            ..b
        }
    }
}

/// The game interpolates both entities between ticks. Interpolate the difference
/// on the same clock, so a passenger follows the drawn seat even on a turn.
#[derive(Clone, Copy)]
struct Passenger {
    driver: u32,
    mount: u32,
    before: [f64; 3],
    now: [f64; 3],
}

impl Passenger {
    fn sample(previous: Option<&Self>, driver: u32, mount: u32, now: [f64; 3]) -> Self {
        let before = previous
            .filter(|last| last.driver == driver && last.mount == mount)
            .map_or(now, |last| last.now);
        Self {
            driver,
            mount,
            before,
            now,
        }
    }

    fn at(self, partial: f32) -> (u32, [f64; 3]) {
        let t = f64::from(partial.clamp(0.0, 1.0));
        (
            self.driver,
            std::array::from_fn(|i| self.before[i] + (self.now[i] - self.before[i]) * t),
        )
    }
}

#[derive(Default)]
pub(super) struct Client {
    /// Movement after Horizon copied the local player's transform for rendering.
    model_delta: [f64; 3],
    /// Drivers by their entity.
    pub drivers: HashMap<u32, Driving>,
    pub seen: HashMap<u32, Seen>,
    /// Rides without a driver that move, by their entity: how they look, what they are, and for how many more ticks that
    /// is believed.
    pub loose: HashMap<u32, (Telemetry, Vehicle, u32)>,
    /// The ride of this client's own player.
    ride: Option<(u32, Ride)>,
    home: [f64; 2],
    /// What the server hasn't heard of that ride yet, and for how many ticks.
    untold: Option<(Telemetry, u32)>,
    /// Degrees by which the driver's view turns with the sled in this tick, and how much of that is done.
    turn: [f64; 2],
    local: Option<u32>,
    /// Passengers: whose sled they are on, and by how much their model is moved from their entity to the drawn sled, in
    /// blocks of the world.
    moved: HashMap<u32, Passenger>,
    /// How the passenger behind this client's player leans, 1 to the left.
    pub lean: f32,
    /// What this client's player told as a passenger.
    leans: i32,
    /// Reindeer that wear a saddle.
    saddled: HashSet<u32>,
}

impl Client {
    fn seated(&self, id: u32) -> bool {
        self.moved.contains_key(&id) || self.drivers.contains_key(&id)
    }

    // The camera interpolates to the end of player_tick_post. The model still interpolates
    // to the position before that hook. Both start at the same previous position.
    pub(super) fn model_offset(&self, id: u32, partial: f32) -> [f32; 3] {
        if self.local == Some(id) && self.drivers.contains_key(&id) {
            self.model_delta.map(|v| v as f32 * partial)
        } else {
            [0.; 3]
        }
    }

    /// Takes down how the own ride looks, and gives what to tell when it is time.
    fn report(&mut self, now: Telemetry) -> Option<Telemetry> {
        let (told, ticks) = match self.untold.take() {
            Some((earlier, ticks)) => (now.after(&earlier), ticks + 1),
            None => (now, 1),
        };
        if ticks >= MOVING {
            return Some(told);
        }
        self.untold = Some((told, ticks));
        None
    }
}

static CLIENT: LazyLock<Mutex<Client>> = LazyLock::new(Mutex::default);
static LOG: LazyLock<bool> = LazyLock::new(|| std::env::var_os("SNOWBOUND_RIDE_LOG").is_some());

pub(super) fn client() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The server passes on how somebody else's ride looks.
pub(super) fn seen(told: Telemetry) {
    let mut client = client();
    let driver = told.driver as u32;
    if let Some(vehicle) = told.loose_kind() {
        if told.stands() {
            client.loose.remove(&driver);
        } else {
            client.loose.insert(driver, (told, vehicle, LOOSE_TICKS));
        }
        return;
    }
    if client.local == Some(driver) {
        return;
    }
    client
        .seen
        .entry(driver)
        .or_insert_with(|| Seen::new(told))
        .hears(told);
}

/// Belongs to `client_tick_post`.
pub fn client_tick(host: &mut dyn ClientHost) {
    if let Some(way) = follow(host) {
        host.set_local_player_velocity(way);
    }
    lean_along(host);
    feel::tick(host);
}

/// A passenger leans with the keys they would walk with.
fn lean_along(host: &mut dyn ClientHost) {
    let keys = keys(host);
    let side = {
        let mut client = client();
        let rides = client
            .local
            .is_some_and(|me| client.moved.contains_key(&me));
        let side = if rides {
            i32::from(keys.left) - i32::from(keys.right)
        } else {
            0
        };
        if client.leans == side {
            return;
        }
        client.leans = side;
        side
    };
    if let Some(up) = LEAN_TO_SERVER.get() {
        let _ = up.send(host, &Lean { side });
    }
}

/// Who drives what now, and where their passengers are drawn.
/// Returns the way a driver flies on when they have just got off, in blocks a tick.
fn follow(host: &dyn ClientHost) -> Option<[f64; 3]> {
    let mut drivers = HashMap::new();
    if let Ok(rows) = host.query(&DRIVING) {
        for row in rows.iter().flatten() {
            if let (AttachmentHolder::Player(player), Some(driving)) = (row.holder, *row.value) {
                drivers.insert(player.entity().id(), driving);
            }
        }
    }
    let local = host.local_player().map(|p| p.entity().id());
    {
        let mut client = client();
        for (&body, seen) in &mut client.seen {
            if local != Some(body) {
                seen.step();
            }
        }
    };
    let mut moved = HashMap::new();
    for (&body, driving) in &drivers {
        let Some(mount) = host.entity(driving.mount) else {
            continue;
        };
        let Some(passengers) = mount.passengers(host) else {
            continue;
        };
        let (Some(feet), Some(driver)) = (
            host.entity(body).and_then(|e| e.position(host)),
            host.entity(body),
        ) else {
            continue;
        };
        let heading = client()
            .seen
            .get(&driver.id())
            .map_or(0.0, |s| f64::from(s.now.heading));
        let vehicle = driving.vehicle();
        let seat = seat_at(vehicle, Seat::Passenger, feet, heading, 0.0);
        let driver_seat = seat_at(vehicle, Seat::Driver, [0.0; 3], heading, 0.0);
        for passenger in passengers {
            // a passenger's hips are three quarters of a block over their feet, the seat is lower
            let want = [
                seat[0] - driver_seat[0],
                feet[1] + vehicle.seat(Seat::Passenger)[1] - 0.75,
                seat[2] - driver_seat[2],
            ];
            if let Some(at) = passenger.position(host) {
                let by = [0, 1, 2].map(|i| want[i] - at[i]);
                let id = passenger.id();
                moved.insert(
                    id,
                    Passenger::sample(client().moved.get(&id), body, driving.mount, by),
                );
            }
        }
    }
    let mut saddled = HashSet::new();
    if let Ok(rows) = host.query(&SADDLE) {
        for row in rows.iter().flatten() {
            if let (AttachmentHolder::Entity(animal), Some(_)) = (row.holder, *row.value) {
                saddled.insert(animal.id());
            }
        }
    }
    let mut client = client();
    client.saddled = saddled;
    client.local = local;
    client.moved = moved;
    client.seen.retain(|body, _| drivers.contains_key(body));
    client.loose.retain(|_, (told, _, ticks)| {
        // a blow counts once, however late the next word comes
        (told.landed, told.bumped) = (0.0, 0.0);
        *ticks -= 1;
        *ticks > 0
    });
    let mut thrown = None;
    if local.is_none_or(|local| !drivers.contains_key(&local)) {
        (client.turn, client.untold) = ([0.0; 2], None);
        thrown = client
            .ride
            .take()
            .map(|(_, ride)| ride.vel.map(|v| v * TICK * KEPT));
    }
    client.drivers = drivers;
    thrown
}

fn keys(host: &dyn ClientHost) -> Keys {
    let down = |name: &str| {
        host.mapping(name)
            .ok()
            .flatten()
            .is_some_and(|key| key.down)
    };
    Keys {
        forward: down("key.forward"),
        back: down("key.back"),
        left: down("key.left"),
        right: down("key.right"),
        action: down("key.jump"),
    }
}

/// Turns the view with the sled, `part` of the way through the tick: all at once it would stutter.
fn turn_view(host: &mut dyn ClientHost, part: f64) {
    let by = {
        let client = &mut *client();
        let by = client.turn[0] * part - client.turn[1];
        client.turn[1] += by;
        by
    };
    if by != 0.0
        && let Some([yaw, pitch]) = host.local_rotation()
    {
        let _ = host.set_local_rotation(yaw + by as f32, pitch);
    }
}

/// Belongs to `render_frame_pre`.
pub fn frame(host: &mut dyn ClientHost, event: &RenderFramePreEvent) {
    turn_view(host, f64::from(event.world_partial_tick).clamp(0.0, 1.0));
}

/// Rides one tick and takes the player there. Run after vanilla snapshots the previous position for interpolation.
pub fn drive(host: &mut dyn ClientHost, player: PlayerRef) {
    let entity = player.entity();
    if host.local_player().map(|p| p.entity().id()) != Some(entity.id()) {
        return;
    }
    client().model_delta = [0.; 3];
    let Some(driving) = client().drivers.get(&entity.id()).copied() else {
        return;
    };
    // The server steps the player beside the sled before the attachment update arrives.
    // A final predicted step would pull them right back onto the seat.
    if entity.is_shift_key_down(host) == Some(true) {
        return;
    }
    turn_view(host, 1.0);
    client().turn = [0.0; 2];
    let (Some(level), Some(mount), Some(body)) = (
        entity.level(host),
        host.entity(driving.mount),
        entity.position(host),
    ) else {
        return;
    };
    let vehicle = driving.vehicle();
    let kept = client().ride.clone().filter(|(of, _)| *of == driving.mount);
    let mut ride = match kept {
        Some((_, ride)) => ride,
        None => {
            let (Some(at), Some(turn)) = (mount.position(host), mount.rotation(host)) else {
                return;
            };
            let terrain = Patch::read(&Ground::new(host, level, at), at, blocks::REACH);
            let heading = heading_of(turn[0]);
            let at = team::middle(vehicle, at, heading);
            client().home = [at[0], at[2]];
            let mut ride = Ride::mount(vehicle, driving.saddle(), at, heading, &terrain);
            ride.pace = driving.pace();
            let off = Text::translate(
                "mount.onboard",
                vec![Text::new(TextContent::Keybind("key.sneak".into()))],
            );
            let _ = host.show_action_bar(off);
            ride
        }
    };
    // the server or a command took the player somewhere else: the ride goes on from there
    let seat = ride.seat(Seat::Driver);
    let gone = [
        body[0] - seat[0],
        body[1] - (seat[1] - vehicle.seat(Seat::Driver)[1]),
        body[2] - seat[2],
    ];
    if (ride.airtime > 0.0 || ride.speed() > 0.0)
        && gone.iter().any(|d| d.abs() > blocks::TELEPORTED)
    {
        ride.moved_to(body);
    }
    let terrain = Patch::read(&Ground::new(host, level, ride.pos), ride.pos, ride.reach());
    if !terrain.known(ride.pos[0], ride.pos[2]) {
        // the ground ahead isn't here yet: the ride waits for it
        host.set_local_player_velocity([0.0; 3]);
        client().ride = Some((driving.mount, ride));
        return;
    }

    let look = host
        .local_rotation()
        .map_or(ride.heading, |[yaw, _]| heading_of(yaw));
    let keys = keys(host);
    let mut input = RideInput::from_keys(keys, look, &ride);
    ride.load.cargo = driving.cargo;
    ride.load.passenger = mount.passengers(host).is_some_and(|p| !p.is_empty());
    input.lean = client().lean.into();
    let from = ride.heading;
    let home = if ride.homeward {
        Trail::new(vec![client().home])
    } else {
        None
    };
    let mut events = ride.step(&input, &terrain, home.as_ref().map(|t| t as &dyn Route));
    let _ = host.move_local_player_by(ride.body_over(body, &terrain));
    let Some(over) = entity.position(host) else {
        return;
    };
    let _ = host.move_local_player_by(ride.body_down(over, &terrain));
    let Some(after) = entity.position(host) else {
        return;
    };
    events.extend(ride.settle(after));
    // a touch downwards lets the game itself see that the player stands, and count a fall
    host.set_local_player_velocity([0.0, if ride.airborne { 0.0 } else { -0.01 }, 0.0]);
    host.set_local_player_on_ground(!ride.airborne);
    let ground = terrain.surface(ride.pos[0], ride.pos[2]);
    let told = Telemetry::of(
        entity.id(),
        &ride,
        ground,
        input.throttle > 0.0 || ride.homeward,
        &events,
    );
    if *LOG {
        let target = ride.body_target(&terrain);
        let lag = mount
            .position(host)
            .map(|at| (at[0] - after[0]).hypot(at[2] - after[2]));
        eprintln!(
            "ride: keys {}{}{}{} speed {:.2} heading {:.2} ride {:.2?} feet {:.2?} off {:.3} height {:.3} entity {:.2?} {events:?}",
            u8::from(keys.forward),
            u8::from(keys.back),
            u8::from(keys.left),
            u8::from(keys.right),
            ride.forward_speed(),
            ride.heading,
            ride.pos,
            after,
            (target[0] - after[0]).hypot(target[2] - after[2]),
            after[1] - target[1],
            lag,
        );
    }
    let mut client = client();
    client.model_delta = std::array::from_fn(|i| after[i] - body[i]);
    if !vehicle.astride() {
        client.turn = [feel::turned(from, ride.heading), 0.0];
    }
    client
        .seen
        .entry(entity.id())
        .or_insert_with(|| Seen::new(told))
        .rides(told);
    client.ride = Some((driving.mount, ride));
    let news = client.report(told);
    drop(client);
    if let (Some(told), Some(up)) = (news, TO_SERVER.get()) {
        let _ = up.send(host, &told);
    }
}

/// Belongs to `register_gui_layers`.
pub fn hud_layers(layers: &mut Vec<GuiLayer>) {
    layers.push(GuiLayer {
        id: JUMP_BAR.into(),
        placement: GuiLayerPlacement::Above("minecraft:hotbar".into()),
    });
}

/// The bar of a jump that is being gathered, as over the hotbar of a horse's rider. Belongs to `gui_layer_draw`.
pub fn hud(_host: &dyn ClientHost, layer: &str, draw: &mut dyn DrawContext) {
    if layer != JUMP_BAR {
        return;
    }
    let gathered = match &client().ride {
        Some((_, ride)) if ride.gathering > 0 => ride.gathered() as f32,
        _ => return,
    };
    let [width, height] = draw.size();
    let [x, y] = [(width / 2.0).floor() - 91.0, height - 29.0];
    draw.sprite(
        "hud/jump_bar_background",
        [0.0, 0.0, 182.0, 5.0],
        [x, y, 182.0, 5.0],
        None,
    );
    let full = (gathered * 183.0).floor().min(182.0);
    draw.sprite(
        "hud/jump_bar_progress",
        [0.0, 0.0, full, 5.0],
        [x, y, full, 5.0],
        None,
    );
}

/// Somebody who rides makes no steps. Belongs to `entity_footstep`.
pub fn footstep(event: &EntityFootstepEvent<'_>) -> Flow {
    if client().seated(event.entity) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// The driver looks over their own mount, not at it, and from as high as they sit. Belongs to `entity_size`, on the
/// client's side of it.
pub(super) fn size(entity: u32, size: &mut [f32; 3]) {
    let client = client();
    let mine = client.local.and_then(|me| client.drivers.get(&me));
    if mine.is_some_and(|d| d.mount == entity || d.dogs.contains(&entity)) {
        *size = [0.0; 3];
    } else if let Some(driving) = client.drivers.get(&entity) {
        size[2] += height(driving.vehicle()) as f32;
    }
}

/// A driver's keys steer the ride and don't walk. Sneaking still gets off. Belongs to `movement_input`.
pub fn input(event: &mut MovementInputEvent) {
    if client().ride.is_none() {
        return;
    }
    event.forward = 0.0;
    event.strafe = 0.0;
    event.jump = false;
    event.sprint = false;
    event.forward_key = false;
    event.backward_key = false;
    event.left_key = false;
    event.right_key = false;
}

/// The dog whistle in a driver's hand loosens the reins. Belongs to `right_click_item` on the client.
pub fn loosen(host: &dyn ClientHost, event: &RightClickItemEvent<'_>) {
    let mut client = client();
    let Some((_, ride)) = client.ride.as_mut() else {
        return;
    };
    if event
        .click
        .stack
        .item()
        .id(host)
        .to_string()
        .strip_prefix(crate::MOD_ID)
        == Some(":dog_whistle")
    {
        ride.release_reins();
    }
}

/// A driven mount's entity and its dogs trail behind, so they aren't drawn. Belongs to `render_living_pre`.
pub fn hide(event: &mut RenderLivingPreEvent<'_>) {
    let id = event.entity.id;
    if client()
        .drivers
        .values()
        .any(|d| d.mount == id || d.dogs.contains(&id))
    {
        event.cancelled = true;
    }
}

/// Convert a world displacement to the player's model frame. Horizon draws the
/// player at 15/16 scale, with +Y down and the front toward -Z.
fn rider_translation([x, y, z]: [f32; 3], body_yaw: f32) -> [f32; 3] {
    let (sin, cos) = body_yaw.to_radians().sin_cos();
    [x * cos + z * sin, -y, x * sin - z * cos].map(|v| v * (16.0 * 16.0 / 15.0))
}

/// Sits drivers down, and moves passengers to the sled as it is drawn. Belongs to `living_model_posed`.
pub fn pose(event: &mut LivingModelPosedEvent<'_>) {
    if !event.layer.starts_with("minecraft:player") {
        return;
    }
    let id = event.entity.id;
    let (vehicle, moved, heading) = {
        let client = client();
        let heading = client
            .seen
            .get(&id)
            .map(|s| s.at(event.entity.partial).heading);
        (
            client.drivers.get(&id).map(|d| d.vehicle()),
            client.moved.get(&id).map(|p| p.at(event.entity.partial)),
            heading,
        )
    };
    let lift = feel::lift(moved.map_or(id, |(driver, _)| driver), event.entity.partial) as f32;
    let drives = vehicle.is_some();
    let up = vehicle.map_or(0.0, height);
    let astride = vehicle.is_some_and(Vehicle::astride);
    // a driver faces where the ride does, not where their legs would walk
    let turn = match heading {
        Some(heading) if drives => {
            (yaw(heading) - event.entity.living.map_or(0.0, |l| l.body_rot)).to_radians()
        }
        _ => 0.0,
    };
    let (sin_turn, cos_turn) = turn.sin_cos();
    // in the model's frame: sixteenths, +y down, the front towards -z
    let shift = match moved {
        Some(_) => [0.0; 3],
        None if astride => [0.0, -up as f32 * 16.0, 0.0],
        // the seat of a sled is this much lower than the hips of somebody who sits on the ground
        None if drives => [0.0, 3.0, 0.0],
        None => return,
    };
    let mut offset = match moved {
        Some((_, by)) => by.map(|v| v as f32),
        None => client().model_offset(id, event.entity.partial),
    };
    offset[1] += lift;
    let translation = rider_translation(offset, event.entity.living.map_or(0.0, |l| l.body_rot));
    for name in [
        "head",
        "body",
        "right_arm",
        "left_arm",
        "right_leg",
        "left_leg",
    ] {
        let Some(mut pose) = event.model.pose_by_name(name) else {
            continue;
        };
        pose.x += shift[0];
        pose.y += shift[1];
        pose.z += shift[2];
        if drives {
            match name {
                "right_leg" if astride => (pose.x_rot, pose.y_rot, pose.z_rot) = (-1.2, 0.35, 0.45),
                "left_leg" if astride => {
                    (pose.x_rot, pose.y_rot, pose.z_rot) = (-1.2, -0.35, -0.45)
                }
                "right_leg" => (pose.x_rot, pose.y_rot, pose.z_rot) = (-1.45, 0.12, 0.05),
                "left_leg" => (pose.x_rot, pose.y_rot, pose.z_rot) = (-1.45, -0.12, -0.05),
                "right_arm" | "left_arm" => {
                    (pose.x_rot, pose.y_rot, pose.z_rot) = (-0.75, 0.0, 0.0)
                }
                _ => {}
            }
        }
        if drives {
            (pose.x, pose.z) = (
                pose.x * cos_turn + pose.z * sin_turn,
                -pose.x * sin_turn + pose.z * cos_turn,
            );
            pose.y_rot += turn;
        }
        // Turning the rider changes the limbs around the seat. The seat itself
        // must stay fixed even when the player looks over their shoulder.
        pose.x += translation[0];
        pose.y += translation[1];
        pose.z += translation[2];
        event.model.set_pose_by_name(name, pose);
    }
}

/// A driver's eyes glide over the steps of the ground, a passenger's go with their model. Belongs to `camera_pose`.
pub fn camera(event: &mut CameraPoseEvent<'_>) {
    let client = client();
    let Some(local) = client.local else { return };
    let moved = client.moved.get(&local).map(|p| p.at(event.partial));
    drop(client);
    let (driver, by) = moved.unwrap_or((local, [0.0; 3]));
    let lift = feel::lift(driver, event.partial);
    let position = [
        event.position[0] + by[0],
        event.position[1] + by[1] + lift,
        event.position[2] + by[2],
    ];
    *event.position = position;
}

/// A driver sees their own legs and the sled. Belongs to `render_first_person_body`.
pub fn first_person(event: &mut RenderFirstPersonBodyEvent<'_>) {
    if client().ride.is_none() {
        return;
    }
    show_below_the_neck(event.body);
}

/// Nothing may stand in front of the eyes: a hidden head still wears its helmet, and hidden arms hold their items.
fn show_below_the_neck(body: &mut FirstPersonBody) {
    use FirstPersonBodyLayer::{Cosmetics, Ears, HeadItem, HeldItems, Helmet, StuckItems};
    body.show = true;
    for part in [
        HumanoidPart::Head,
        HumanoidPart::RightArm,
        HumanoidPart::LeftArm,
    ] {
        body.hidden.hide(part);
    }
    for layer in [Helmet, HeadItem, Ears, Cosmetics, HeldItems, StuckItems] {
        body.hide_layer(layer);
    }
}

/// The click on a mount is the server's to answer: this side only swings, when the click is ours. Belongs to
/// `entity_interact`.
pub fn clicks(host: &dyn ClientHost, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let held = event
        .stack
        .map(|stack| stack.item().id(host).to_string())
        .unwrap_or_default();
    let ours = match event.kind.strip_prefix(crate::MOD_ID)? {
        ":sled" | ":dog_sled" => !matches!(held.as_str(), "minecraft:lead" | "minecraft:name_tag"),
        ":husky" | ":reindeer" => !matches!(held.as_str(), "minecraft:lead" | "minecraft:name_tag"),
        _ => false,
    };
    ours.then_some(InteractionResult::Success)
}

/// The game's yaw of a ride's heading, in degrees.
pub(super) fn yaw(heading: f32) -> f32 {
    game_yaw(heading.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passenger_tracks_the_seat_between_ticks_and_resets_on_remount() {
        let mut client = Client::default();
        let start = Passenger::sample(None, 1, 2, [-0.5, 0.1, 1.0]);
        let end = Passenger::sample(Some(&start), 1, 2, [0.5, -0.3, 0.0]);
        assert_eq!(end.at(0.0), start.at(1.0));
        for (got, want) in end.at(1.0).1.into_iter().zip(end.now) {
            assert!((got - want).abs() < 1e-12);
        }
        let middle = end.at(0.5).1;
        assert_eq!([middle[0], middle[2]], [0.0, 0.5]);
        assert!((middle[1] + 0.1).abs() < 1e-6);
        for (driver, mount) in [(1, 3), (3, 2)] {
            let other = Passenger::sample(Some(&end), driver, mount, [1.0; 3]);
            assert_eq!(other.at(0.0), (driver, other.now));
        }
        client.drivers.insert(1, Driving::default());
        client.moved.insert(4, end);
        assert!(client.seated(1) && client.seated(4));
        assert!(!client.seated(5));
        client.moved.clear();
        assert!(!client.seated(4));
    }

    #[test]
    fn rider_translation_matches_the_layer_at_any_view_angle() {
        let travel = [0.41, -0.07, 0.53];
        for yaw in [-172.0_f32, -90.0, 0.0, 70.0, 149.0] {
            let [x, y, z] = rider_translation(travel, yaw).map(|p| p / 16.0 * (15.0 / 16.0));
            let (sin, cos) = yaw.to_radians().sin_cos();
            let world = [x * cos + z * sin, -y, x * sin - z * cos];
            for i in 0..3 {
                assert!((travel[i] - world[i]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn local_model_and_camera_finish_the_same_step() {
        let mut client = Client {
            local: Some(12),
            ..Client::default()
        };
        client.drivers.insert(12, Driving::default());
        client.drivers.insert(13, Driving::default());
        let before = [2.0_f64, 171.0, 3.0];
        let vanilla = [2.0, 170.99, 2.96];
        let after = [2.25, 171.25, 3.50];
        client.model_delta = std::array::from_fn(|i| after[i] - vanilla[i]);
        for frame in 0..=12 {
            let partial = frame as f32 / 12.0;
            let correction = client.model_offset(12, partial);
            for i in 0..3 {
                let part = f64::from(partial);
                let layer = before[i] + (vanilla[i] - before[i]) * part;
                let camera = before[i] + (after[i] - before[i]) * part;
                assert!((layer + f64::from(correction[i]) - camera).abs() < 1e-6);
            }
            assert_eq!(client.model_offset(13, partial), [0.0; 3]);
        }
        client.drivers.clear();
        assert_eq!(client.model_offset(12, 1.0), [0.0; 3]);
    }

    #[test]
    fn a_ride_is_told_every_other_tick_and_no_blow_is_lost() {
        let mut client = Client::default();
        let told: Vec<_> = (0..6u8)
            .filter_map(|tick| {
                let bumped = if tick == 2 { 5.0 } else { 0.0 };
                client.report(Telemetry {
                    heading: tick.into(),
                    bumped,
                    ..Default::default()
                })
            })
            .map(|t| (t.heading, t.bumped))
            .collect();
        assert_eq!(told, [(1.0, 0.0), (3.0, 5.0), (5.0, 0.0)]);
    }

    #[test]
    fn a_driver_looks_out_past_their_helmet() {
        let mut body = FirstPersonBody::default();
        show_below_the_neck(&mut body);
        assert!(body.show && body.layer_hidden(FirstPersonBodyLayer::Helmet));
        assert!(body.layer_hidden(FirstPersonBodyLayer::HeadItem));
        assert!(
            !body.layer_hidden(FirstPersonBodyLayer::CustomLayers),
            "a jacket stays on"
        );
    }

    #[test]
    fn others_see_an_even_ride_and_one_blow() {
        let at = |speed: f32, landed: f32| Telemetry {
            speed,
            landed,
            ..Default::default()
        };
        let mut seen = Seen::new(at(2.0, 0.0));
        let mut shown = Vec::new();
        for (speed, landed) in [(4.0, 3.0), (6.0, 0.0)] {
            seen.hears(at(speed, landed));
            for _ in 0..MOVING {
                seen.step();
                shown.push((seen.at(0.0).speed, seen.now.speed, seen.now.landed));
            }
        }
        assert_eq!(
            shown,
            [
                (2.0, 3.0, 3.0),
                (3.0, 4.0, 0.0),
                (4.0, 5.0, 0.0),
                (5.0, 6.0, 0.0)
            ]
        );
    }
}
