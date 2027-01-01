//! Lightning over the desert. The game has no thunderstorms where it never rains, so the storms over deserts and badlands
//! come from here, dry ones. They only flash: nobody's house burns down because of them. Lightning in a bottle is real.
use super::{
    caves::{BADLANDS, DESERT, GRASS},
    light::{self, SIDES, beside, opposite},
};
use crate::{
    Pos,
    mobs::{Point, name, players, stack},
    place::{Dice, mix},
};
use mod_api::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

const BOTTLE: &str = "deepwild:bottled_lightning";
const THROWN: &str = "minecraft:snowball";
/// How often, in ticks, the sky makes up its mind, and one time in so many lightning strikes near a player.
const CLOUDS: i64 = 20;
const RARE: i32 = 25;
/// Glass that sticks out of the sand draws lightning to it from so far, this often.
const DRAWS: i32 = 64;
const DRAWN: f64 = 0.6;
/// Otherwise it strikes somewhere between these distances, and this often it leaves glass in the sand.
const AROUND: [f64; 2] = [24., 80.];
const MELTS: f64 = 1. / 3.;
const SAND: [&str; 2] = ["minecraft:sand", "minecraft:red_sand"];
/// Light of the sky in a place that is no cave.
const OPEN: i32 = 12;
/// How deep lightning goes into the sand.
const DEEP: [i32; 2] = [5, 9];

/// Bottles in the air.
static SHOTS: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());
/// Set while lightning out of a bottle strikes. It leaves no charge, or one bottle would fill many.
static TAME: AtomicBool = AtomicBool::new(false);
static SMOKE: OnceLock<[ParticleKey; 2]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = SMOKE.set(["minecraft:large_smoke", "minecraft:lava"].map(|id| r.particle_key(id)));
}
pub fn clear() {
    SHOTS.lock().unwrap().clear();
}

/// Dry storms.
pub fn tick(h: &mut dyn ServerHost, l: LevelRef) {
    let Some(now) = l.game_time(h).filter(|now| now % CLOUDS == 0) else { return };
    if h.level(super::DIMENSION) != Some(l) || l.is_thundering(h) != Some(true) {
        return;
    }
    for player in players(h, l) {
        let mut dice = Dice((now as u64).rotate_left(32) ^ player.who.uuid() as u64);
        if dice.roll(1, RARE) == 1 {
            bolt(h, l, player.pos, &mut dice);
        }
    }
}
fn bolt(h: &mut dyn ServerHost, l: LevelRef, near: Point, dice: &mut Dice) -> Option<()> {
    let from = near.map(|v| v.floor() as i32);
    let glass = light::inlets(from, DRAWS);
    let at = if !glass.is_empty() && dice.unit() < DRAWN {
        beside(glass[dice.roll(0, glass.len() as i32 - 1) as usize], [0, 1, 0])
    } else {
        let (angle, far) = (dice.unit() * std::f64::consts::TAU, AROUND[0] + dice.unit() * (AROUND[1] - AROUND[0]));
        let aside = |by: f64| (by * far).round() as i32;
        // A lightning rod draws it too.
        l.lightning_target(h, [from[0] + aside(angle.cos()), from[1], from[2] + aside(angle.sin())])?
    };
    let biome = l.biome_at(h, at)?;
    if biome != DESERT && !BADLANDS.contains(&biome.as_str()) {
        return None;
    }
    if l.strike_lightning(h, middle(at), true) && dice.unit() < MELTS {
        melt(h, l, beside(at, [0, -1, 0]), dice);
    }
    Some(())
}
fn middle([x, y, z]: Pos) -> Point {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

/// Any lightning: the glass around it flashes, and what the weather brings may melt sand.
pub fn strike(h: &mut dyn ServerHost, e: &LightningStrikeEvent<'_>) {
    light::strike(e.pos, !TAME.load(Ordering::Relaxed));
    if matches!(e.cause, "weather" | "trident")
        && let Some(l) = h.level(super::DIMENSION)
        && let Some(now) = l.game_time(h)
    {
        let mut dice = Dice(now as u64 ^ u64::from(mix(e.pos)));
        if dice.unit() < MELTS {
            melt(h, l, beside(e.pos, [0, -1, 0]), &mut dice);
        }
    }
}

/// Throws a bottle of lightning.
pub fn throw(h: &mut dyn ServerHost, click: &ItemClick<'_>) -> Option<()> {
    if click.stack.item().id(h) != BOTTLE {
        return None;
    }
    let who = h.players().acting_player()?;
    let living = LivingRef::new(who.entity());
    let held = living.hand_item(h, click.hand)?;
    let shot = h.spawn_projectile_from_rotation(living, &Identifier::parse(THROWN).ok()?, &stack(h, BOTTLE, 1)?, 0., 1.1, 0.5)?;
    SHOTS.lock().unwrap().insert(shot.entity().id());
    who.entity().play_sound(h, "deepwild:item.bottled_lightning.throw", 0.6, 0.9);
    if who.is_creative(h) != Some(true) {
        living.set_hand_item(h, click.hand, held.shrink(1)).ok()?;
    }
    Some(())
}
/// Whether a bottle is in the air.
pub fn is_throwing() -> bool {
    !SHOTS.lock().unwrap().is_empty()
}
/// Where the bottle breaks, lightning strikes.
pub fn land(h: &mut dyn ServerHost, e: &ProjectileImpactEvent<'_>) -> Option<()> {
    if e.kind != THROWN || !SHOTS.lock().unwrap().remove(&e.projectile) {
        return None;
    }
    let l = h.level(e.dimension)?;
    let hit = e.at.map(|v| v.floor() as i32);
    let free = |at: Pos| light::is_empty(h, l, at);
    let at = if e.entity.is_none() {
        // On top of the block, or beside it when something is on it.
        [beside(e.block, [0, 1, 0]), hit].into_iter().find(|at| free(*at))
    } else {
        // Under whoever was hit.
        (0..3).map(|down| beside(hit, [0, -down, 0])).find(|at| !free(beside(*at, [0, -1, 0])))
    };
    let at = at.unwrap_or(hit);
    l.play_sound(h, "deepwild:item.bottled_lightning.break", middle(at), SoundSource::Players, 1., 1.);
    TAME.store(true, Ordering::Relaxed);
    let struck = l.strike_lightning(h, middle(at), false);
    TAME.store(false, Ordering::Relaxed);
    if struck {
        let now = l.game_time(h).unwrap_or_default();
        melt(h, l, beside(at, [0, -1, 0]), &mut Dice(now as u64 ^ u64::from(mix(at))));
    }
    Some(())
}

/// Lightning that struck sand leaves a twig of glass in it, and a piece that sticks out.
fn melt(h: &mut dyn ServerHost, l: LevelRef, top: Pos, dice: &mut Dice) -> Option<()> {
    if !SAND.contains(&name(h, l, top)?.as_str()) {
        return None;
    }
    let above = beside(top, [0, 1, 0]);
    let stub = light::is_empty(h, l, above) || GRASS.contains(&name(h, l, above)?.as_str());
    // It may show on the side of a dune, but it stays away from caves and cellars.
    let is_outside = |at: Pos| l.brightness(h, LightLayer::Sky, at).is_some_and(|sky| sky >= OPEN);
    let is_ground = |at: Pos| !light::is_empty(h, l, at) || is_outside(at);
    let mut glass = twig(dice, top, &|at| light::is_rock(h, l, at) && SIDES.iter().all(|(_, by)| is_ground(beside(at, *by))));
    if stub {
        *glass.get_mut(&top)? |= 1;
    }
    light::melt(h, l, &glass, stub.then_some(above));
    let [smoke, lava] = SMOKE.get()?;
    let at = middle(above);
    l.send_particles(h, &ParticleOptions::simple(*smoke), None, at, [0.3, 0.2, 0.3], 0.02, 10);
    l.send_particles(h, &ParticleOptions::simple(*lava), None, at, [0.2, 0.1, 0.2], 0., 4);
    l.play_sound(h, "deepwild:block.fulgurite.melt", at, SoundSource::Blocks, 0.9, 0.8);
    Some(())
}
/// The way of lightning through the ground: a line that winds down from `top`, and two twigs or so that leave it. Every
/// block has the sides it joins.
fn twig(dice: &mut Dice, top: Pos, fits: &dyn Fn(Pos) -> bool) -> BTreeMap<Pos, usize> {
    const DOWN: usize = 1;
    let mut glass = BTreeMap::from([(top, 0)]);
    let mut grow = |at: &mut Pos, side: usize| {
        let next = beside(*at, SIDES[side].1);
        if glass.contains_key(&next) || !fits(next) {
            return false;
        }
        *glass.entry(*at).or_default() |= 1 << side;
        glass.insert(next, 1 << opposite(side));
        *at = next;
        true
    };
    let (mut at, mut line, mut aside) = (top, Vec::new(), true);
    let deep = top[1] - dice.roll(DEEP[0], DEEP[1]);
    while at[1] > deep {
        aside = !aside && dice.unit() < 0.45 && grow(&mut at, dice.roll(2, 5) as usize);
        if !aside && !grow(&mut at, DOWN) {
            break;
        }
        line.push(at);
    }
    line.pop();
    for _ in 0..dice.roll(1, 3).min(line.len() as i32) {
        let mut at = line[dice.roll(0, line.len() as i32 - 1) as usize];
        let side = dice.roll(2, 5) as usize;
        for step in 0..dice.roll(2, 4) {
            if !grow(&mut at, if step % 2 == 0 { side } else { DOWN }) {
                break;
            }
        }
    }
    glass
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lightning_leaves_a_twig() {
        let top = [5, 70, -3];
        let mut shapes = BTreeSet::new();
        for seed in 0..200 {
            let glass = twig(&mut Dice(seed), top, &|_| true);
            assert!((6..=34).contains(&glass.len()), "{} blocks", glass.len());
            assert!(glass.keys().all(|[x, y, z]| (60..=70).contains(y) && (x - 5).abs() <= 12 && (z + 3).abs() <= 12));
            // Every joint goes both ways, and all of it hangs together.
            for (at, joins) in &glass {
                for (side, (_, by)) in SIDES.iter().enumerate().filter(|(side, _)| joins >> side & 1 == 1) {
                    assert_eq!(glass[&beside(*at, *by)] >> opposite(side) & 1, 1);
                }
            }
            let mut seen = BTreeSet::from([top]);
            let mut queue = vec![top];
            while let Some(at) = queue.pop() {
                queue.extend((0..6).filter(|side| glass[&at] >> side & 1 == 1).map(|side| beside(at, SIDES[side].1)).filter(|next| seen.insert(*next)));
            }
            assert_eq!(seen.len(), glass.len());
            shapes.insert(glass.into_keys().collect::<Vec<_>>());
        }
        assert!(shapes.len() > 150);
    }

    #[test]
    fn a_twig_stays_in_the_sand() {
        for seed in 0..100 {
            let glass = twig(&mut Dice(seed), [0, 64, 0], &|[_, y, _]| y > 60);
            assert!(glass.keys().all(|[_, y, _]| *y > 60));
        }
        assert_eq!(twig(&mut Dice(1), [0, 64, 0], &|_| false), BTreeMap::from([([0, 64, 0], 0)]));
    }
}
