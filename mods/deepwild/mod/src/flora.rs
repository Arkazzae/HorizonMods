use crate::{Pos, achievements::earn, block_timers};
use mod_api::*;

pub const BLOSSOM: &str = "deepwild:echo_blossom";
pub const FAN: &str = "deepwild:ice_fan";
pub const COCOON: &str = "deepwild:cryococoon";
pub const MIMOSA: &str = "deepwild:frost_mimosa";
pub const HEART: &str = "deepwild:winter_heart";
pub const ALL: [&str; 5] = [BLOSSOM, FAN, COCOON, MIMOSA, HEART];
pub struct Plant(pub &'static str);

fn support(level: &dyn LevelHost, at: BlockPos, state: BlockState, id: &str) -> Option<bool> {
    let BlockPos { x, y, z } = at;
    let pos = match id {
        BLOSSOM | FAN => match level.state_property(state, "mount")? {
            "north" => [x, y, z + 1],
            "south" => [x, y, z - 1],
            "west" => [x + 1, y, z],
            "east" => [x - 1, y, z],
            _ => return Some(false),
        },
        COCOON => [x, y + 1, z],
        _ => [x, y - 1, z],
    };
    let base = level.state_block(level.block_state(pos)?)?;
    Some(
        matches!(
            base,
            "minecraft:ice"
                | "minecraft:packed_ice"
                | "minecraft:blue_ice"
                | "minecraft:calcite"
                | crate::ICE
                | "deepwild:ice_crystal_lamp"
        ) || (id == HEART && base == "minecraft:water"),
    )
}

fn phase(
    h: &mut dyn ServerHost,
    l: LevelRef,
    pos: Pos,
    from: &str,
    to: &str,
    ticks: i64,
) -> Result<(), ()> {
    let s = l
        .block_state(h, pos)
        .and_then(|b| h.block_state_string(b))
        .ok_or(())?;
    if !s.contains(from) {
        return Err(());
    }
    let next = h.block_state_id(&s.replace(from, to)).ok_or(())?;
    if l.set_block(h, pos, next, BlockUpdateFlags::CLIENTS) != Ok(true) {
        return Err(());
    }
    block_timers::arm(h, l, pos, ticks)
}

pub fn advance(state: &str) -> Option<(String, i64)> {
    if !ALL.contains(&state.split_once('[')?.0) {
        return None;
    }
    for (from, to, delay) in [
        ("rising", "open", 100),
        ("open", "folding", 5),
        ("folding", "closed", 0),
        ("spent", "closed", 0),
    ] {
        let token = format!("phase={from}");
        if state.contains(&token) {
            return Some((state.replace(&token, &format!("phase={to}")), delay));
        }
    }
    None
}

fn motes(h: &mut dyn ServerHost, l: LevelRef, pos: Pos, dir: Pos, gold: bool) {
    let Some(&(amber, ice)) = PARTICLES.get() else {
        return;
    };
    let key = if gold { amber } else { ice };
    for i in 0..6 {
        let at = std::array::from_fn(|j| pos[j] as f64 + 0.5 + dir[j] as f64 * i as f64 * 0.28);
        l.send_particles(
            h,
            &ParticleOptions::simple(key),
            None,
            at,
            [0.09; 3],
            0.012,
            2,
        );
    }
}

fn open(h: &mut dyn ServerHost, l: LevelRef, pos: Pos, dir: Pos, gold: bool) {
    if l.block_property(h, pos, "phase").as_deref() != Some("closed") {
        return;
    }
    if h.transaction(|h, _| phase(h, l, pos, "phase=closed", "phase=rising", 5))
        .is_ok()
    {
        motes(h, l, pos, dir, gold);
        l.play_sound(
            h,
            "minecraft:block.amethyst_block.chime",
            pos.map(|n| n as f64 + 0.5),
            SoundSource::Blocks,
            0.6,
            1.3,
        );
    }
}

pub fn echo(h: &mut dyn ServerHost, l: LevelRef, at: Pos, normal: Pos) {
    let Some(key) = h.block_key(BLOSSOM) else {
        return;
    };
    for dy in -1..=1 {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                if l.is_loaded(h, p) && l.block(h, p) == Some(key) {
                    open(h, l, p, normal.map(|n| -n), true)
                }
            }
        }
    }
}

// Longest loaded air lane is a local hint, never a search through unloaded chunks.
pub fn draft(h: &mut dyn ServerHost, e: &PlayerDestroyedBlockEvent) {
    if Some(e.state.block()) != h.block_key(COCOON) {
        return;
    }
    let Some(l) = h
        .players()
        .acting_player()
        .and_then(|p| p.entity().level(h))
    else {
        return;
    };
    let mut best = 0;
    let mut dir = [0, 1, 0];
    for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
        for i in 1..=10 {
            let p = std::array::from_fn(|j| e.pos[j] + d[j] * i);
            if !l.is_loaded(h, p)
                || l.block(h, p).is_none_or(|b| {
                    !matches!(
                        b.id(h).to_string().as_str(),
                        "minecraft:air" | "minecraft:cave_air"
                    )
                })
            {
                break;
            }
            if i > best {
                best = i;
                dir = d
            }
        }
    }
    motes(h, l, e.pos, dir, true)
}

pub fn nearby(h: &mut dyn ServerHost, p: PlayerRef) {
    let entity = p.entity();
    let Some(l) = entity.level(h) else { return };
    if l.game_time(h).is_none_or(|t| t % 4 != 0)
        || p.is_spectator(h) != Some(false)
        || entity.on_ground(h) != Some(true)
    {
        return;
    }
    let Some(feet) = entity.position(h) else {
        return;
    };
    let [x, y, z] = feet.map(|a| a.floor() as i32);
    let at = [x, y, z];
    if l.block(h, at) == h.block_key(FAN) && (feet[1] - y as f64 - 0.25).abs() < 0.04 {
        open(h, l, at, [0, 1, 0], false);
    }
    if entity.is_shift_key_down(h) != Some(false) {
        return;
    }
    let Some(key) = h.block_key(MIMOSA) else {
        return;
    };
    for dx in -1..=1 {
        for dz in -1..=1 {
            let pos = [x + dx, y, z + dz];
            if l.is_loaded(h, pos) && l.block(h, pos) == Some(key) {
                open(h, l, pos, [0, 1, 0], true)
            }
        }
    }
}

fn freeze(h: &mut dyn ServerHost, p: PlayerRef, l: LevelRef, [x, y, z]: Pos) {
    let Some(ice) = h.block_state_id("minecraft:ice") else {
        return;
    };
    let Some(water) = h.block_state_id("minecraft:water") else {
        return;
    };
    for dx in -2..=2 {
        for dz in -2..=2 {
            if dx * dx + dz * dz > 4 {
                continue;
            }
            let at = [x + dx, y - 1, z + dz];
            if l.is_loaded(h, at)
                && l.block_state(h, at) == Some(water)
                && p.may_interact(h, at) == Some(true)
            {
                let _ = l.set_block(
                    h,
                    at,
                    ice,
                    BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
                );
            }
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn state_for_placement(
        &self,
        l: &dyn LevelHost,
        e: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if !matches!(self.0, BLOSSOM | FAN) {
            return None;
        }
        let dir = match e.context.face {
            Direction::East => "east",
            Direction::West => "west",
            Direction::South => "south",
            Direction::North => "north",
            _ => return Some(None),
        };
        Some(l.state_with_property(e.state, "mount", dir))
    }
    fn can_survive(&self, l: &dyn LevelHost, e: &mut CanSurviveEvent) -> Option<bool> {
        support(l, e.pos, e.state, self.0)
    }
    fn update_shape(
        &self,
        l: &mut dyn LevelTicksHost,
        e: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if support(l, e.pos, e.state, self.0)? {
            None
        } else {
            l.block_state_id("minecraft:air")
        }
    }
    fn use_without_item(
        &self,
        h: &mut dyn ServerHost,
        e: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let c = e.click;
        if c.hand != Hand::Main || c.stack.is_some() || self.0 == COCOON {
            return None;
        }
        let p = h.player(c.player)?;
        if p.is_spectator(h)? || !p.may_build(h)? || !p.may_interact(h, c.pos)? {
            return None;
        }
        let l = p.entity().level(h)?;
        let current = l.block_property(h, c.pos, "phase")?;
        if self.0 == HEART && current == "closed" {
            freeze(h, p, l, c.pos);
            open(h, l, c.pos, [0, 1, 0], false);
            earn(h, p, "deepwild:heart");
            return Some(InteractionResult::SuccessServer);
        }
        if current != "open" && current != "rising" {
            return None;
        }
        let items: &[&str] = match self.0 {
            MIMOSA => &["deepwild:mimosa_seeds"],
            FAN => &["deepwild:fan_rim"],
            HEART => &["deepwild:winter_petal"],
            BLOSSOM => &["deepwild:echo_stamen", "deepwild:echo_pollen"],
            _ => return None,
        };
        h.transaction(|h, _| {
            phase(
                h,
                l,
                c.pos,
                &format!("phase={current}"),
                "phase=spent",
                1200,
            )?;
            for id in items {
                let key = h
                    .item_key(&Identifier::parse(id).map_err(|_| ())?)
                    .ok_or(())?;
                p.give_stack(h, ItemStack::of(key)).map_err(|_| ())?;
            }
            Ok::<_, ()>(())
        })
        .ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

static PARTICLES: std::sync::OnceLock<(ParticleKey, ParticleKey)> = std::sync::OnceLock::new();
pub fn register(r: &mut dyn Registrar) {
    let _ = PARTICLES.set((
        r.particle_key("minecraft:wax_on"),
        r.particle_key("minecraft:snowflake"),
    ));
}

#[test]
fn opening_and_regrowth_preserve_the_mount() {
    let mut s = "deepwild:ice_fan[mount=east,phase=rising]".to_string();
    for (stage, delay) in [("open", 100), ("folding", 5), ("closed", 0)] {
        let next = advance(&s).unwrap();
        assert_eq!(
            next,
            (format!("deepwild:ice_fan[mount=east,phase={stage}]"), delay)
        );
        s = next.0;
    }
    assert!(advance(&s).is_none());
    assert_eq!(
        advance("deepwild:frost_mimosa[phase=spent]"),
        Some(("deepwild:frost_mimosa[phase=closed]".into(), 0))
    );
    assert!(advance("other:plant[phase=open]").is_none());
}
