//! The grappling hook: a launcher with a winch, a rope that gives a little and a player who hangs on it
//! Simulation runs on the client holding the launcher.
//!
//! The rope is a spring that only pulls. It lies on corners it is drawn against, and then the player swings around the
//! last corner and not around the hook. What the hook caught may weigh less than the player: then it comes to them.

mod line;
mod wrap;

pub use line::Line;

use crate::TICK;
use crate::maths::{Vec3, add, dot, finite, length, scale, settle, sub, unit};
use crate::tuning::grapple::*;
use crate::tuning::{RopeKind, rope_kind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rope {
    /// The braided rope gives and bounces.
    #[default]
    Vine,
    /// The chain reaches further and stretches less.
    Chain,
}

/// What the hook sits in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Grip {
    #[default]
    Block,
    /// Something that moves. Its weight is counted in players.
    Body { id: u32, weight: f64 },
}

/// A reeling player has leverage against a target of roughly their own size.
/// Heavier bodies anchor the rope and never receive a tug.
pub fn towable(weight: f64) -> bool {
    weight <= 1.15
}

/// What the flying hook met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub at: Vec3,
    pub grip: Grip,
    /// False for things a hook slides off, which is up to the glue.
    pub holds: bool,
}

/// The world as a rope sees it. Lines end a hair before the place they are drawn to.
pub trait Space {
    /// Where a line meets the first block.
    fn clip(&self, from: Vec3, to: Vec3) -> Option<Vec3>;
    /// What a flying hook meets first, blocks and bodies.
    fn strike(&self, from: Vec3, to: Vec3) -> Option<Strike>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hook {
    #[default]
    Stowed,
    Flying {
        at: Vec3,
        vel: Vec3,
    },
    Holding(Grip),
    /// On its way back to the launcher.
    Returning {
        at: Vec3,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GrappleInput {
    /// 1 pulls in, -1 lets the rope out.
    pub reel: f64,
    /// Where the walking keys point, in the world: X and Z, no longer than 1.
    pub swing: [f64; 2],
    /// Lets go and jumps: over the edge the hook sits on, or just a little up.
    pub hop: bool,
    /// Lets go.
    pub release: bool,
}

/// The player as the game has them this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Body {
    /// The feet.
    pub pos: Vec3,
    /// Blocks per second.
    pub vel: Vec3,
    pub on_ground: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GrappleEvent {
    /// The hook sits.
    Caught {
        at: Vec3,
        grip: Grip,
    },
    /// It hit something it can't hold on to.
    Slipped {
        at: Vec3,
    },
    /// Nothing within reach.
    Missed,
    LetGo,
    /// Back in the launcher.
    Home,
}

/// What the rope does to the body on the hook. The server moves it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tug {
    pub body: u32,
    /// Where the rope leads from it.
    pub towards: Vec3,
    /// Blocks per second along the rope.
    pub speed: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GrappleStep {
    /// Set while the rope carries the player: move them by this instead of the game's own walking and falling,
    /// then call [`Grapple::settle`].
    pub carry: Option<Vec3>,
    /// Set in the tick of letting go: the player flies on with this speed, in blocks per second.
    pub fling: Option<Vec3>,
    pub tug: Option<Tug>,
    pub event: Option<GrappleEvent>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grapple {
    pub rope: Rope,
    pub hook: Hook,
    /// Where the rope is held: the hook first, then every corner it lies on. Empty unless the hook sits.
    pub pins: Vec<Vec3>,
    /// Rope that is out, in blocks.
    pub out: f64,
    /// Speed of the winch, blocks per second, positive when it pulls in.
    pub winch: f64,
    /// Speed of the hanging player, blocks per second.
    pub vel: Vec3,
    /// The rope carried the player last tick.
    pub carrying: bool,
    /// How hard the rope is stretched, 1 when the player just hangs on it.
    pub load: f64,
    /// Time without steering, in seconds.
    idle: f64,
    /// Previous sample, even when a corner hid the pin.
    last: Option<Vec3>,
    /// Where the hand last saw the last pin.
    clear: Vec3,
}

/// Where the rope leaves the player.
pub fn hand(feet: Vec3) -> Vec3 {
    [feet[0], feet[1] + HAND, feet[2]]
}

impl Grapple {
    pub fn new(rope: Rope) -> Self {
        Self {
            rope,
            ..Self::default()
        }
    }

    fn kind(&self) -> &'static RopeKind {
        rope_kind(self.rope)
    }

    /// Shoots from the eyes, `along` with the player's own speed. False when the hook is not in the launcher.
    pub fn fire(&mut self, eyes: Vec3, look: Vec3, along: Vec3) -> bool {
        let direction = unit(look);
        if self.hook != Hook::Stowed || !finite(eyes) || !finite(direction) || direction == [0.0; 3]
        {
            return false;
        }
        let along = if finite(along) { along } else { [0.0; 3] };
        self.hook = Hook::Flying {
            at: eyes,
            vel: add(scale(direction, HOOK_SPEED), along),
        };
        self.out = 0.0;
        self.idle = 0.;
        self.carrying = false;
        true
    }

    /// Where the hook is, unless it is in the launcher.
    pub fn at(&self) -> Option<Vec3> {
        match self.hook {
            Hook::Stowed => None,
            Hook::Flying { at, .. } | Hook::Returning { at } => Some(at),
            Hook::Holding(_) => self.pins.first().copied(),
        }
    }

    /// One game tick.
    pub fn step(&mut self, body: &Body, input: &GrappleInput, space: &impl Space) -> GrappleStep {
        // Never project a relocated player back onto an old arc. Also guard the
        // standalone simulation, where the game's teleport callbacks are absent.
        if !finite(body.pos)
            || (self.hook != Hook::Stowed
                && self
                    .last
                    .replace(body.pos)
                    .is_some_and(|last| length(sub(body.pos, last)) > MAX_SPEED * TICK + 1.))
        {
            self.stow();
            return GrappleStep::default();
        }
        match self.hook {
            Hook::Stowed => GrappleStep::default(),
            Hook::Flying { at, vel } => {
                let event = self.fly(body, at, vel, input.release, space);
                GrappleStep {
                    event,
                    ..GrappleStep::default()
                }
            }
            Hook::Returning { at } => GrappleStep {
                event: self.come_back(body, at),
                ..GrappleStep::default()
            },
            Hook::Holding(grip) => self.hang(body, input, grip, space),
        }
    }

    fn fly(
        &mut self,
        body: &Body,
        at: Vec3,
        mut vel: Vec3,
        release: bool,
        space: &impl Space,
    ) -> Option<GrappleEvent> {
        let hand = hand(body.pos);
        vel[1] -= HOOK_GRAVITY * TICK;
        let to = add(at, scale(vel, TICK));
        let strike = if release { None } else { space.strike(at, to) };
        let end = strike.map_or(to, |s| s.at);
        self.out = length(sub(end, hand));
        // a hit at the very end of the rope counts: it stretches
        if release || self.out > self.kind().reach + if strike.is_some() { 1.0 } else { 0.0 } {
            self.hook = Hook::Returning { at: end };
            return Some(if release {
                GrappleEvent::LetGo
            } else {
                GrappleEvent::Missed
            });
        }
        let Some(strike) = strike else {
            self.hook = Hook::Flying { at: to, vel };
            return None;
        };
        if !strike.holds {
            self.hook = Hook::Returning { at: end };
            return Some(GrappleEvent::Slipped { at: end });
        }
        self.out = self.out.clamp(SHORTEST, self.kind().reach);
        self.hook = Hook::Holding(strike.grip);
        self.pins = vec![strike.at];
        self.clear = hand;
        self.winch = 0.0;
        Some(GrappleEvent::Caught {
            at: strike.at,
            grip: strike.grip,
        })
    }

    fn come_back(&mut self, body: &Body, at: Vec3) -> Option<GrappleEvent> {
        let way = sub(hand(body.pos), at);
        self.out = length(way) - RETURN_SPEED * TICK;
        if self.out <= 0.5 {
            self.stow();
            return Some(GrappleEvent::Home);
        }
        self.hook = Hook::Returning {
            at: add(at, scale(unit(way), RETURN_SPEED * TICK)),
        };
        None
    }

    fn hang(
        &mut self,
        body: &Body,
        input: &GrappleInput,
        grip: Grip,
        space: &impl Space,
    ) -> GrappleStep {
        let kind = self.kind();
        if !self.carrying {
            self.vel = body.vel;
        }
        self.follow_corners(hand(body.pos), space);
        let Some(&pivot) = self.pins.last() else {
            self.stow();
            return GrappleStep::default();
        };
        if input.release || input.hop {
            let fling = if input.hop {
                self.hop(body, pivot, grip, space)
            } else {
                self.vel
            };
            self.let_go();
            return GrappleStep {
                fling: Some(fling),
                event: Some(GrappleEvent::LetGo),
                ..GrappleStep::default()
            };
        }

        let towing = matches!(grip, Grip::Body { weight, .. } if towable(weight));
        let wound = self.wound();
        let away = length(sub(hand(body.pos), pivot));
        let reel = if input.reel.is_finite() {
            input.reel.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let goal = if reel > 0.0 {
            reel * kind.reel
        } else {
            reel * PAY_OUT
        };
        if reel > 0.0 {
            // it starts pulling from where the player is, not from the end of a slack rope
            self.out = self.out.min((wound + away).max(wound + SHORTEST));
        } else if body.on_ground && grip == Grip::Block {
            // walking about: the rope runs out freely
            self.out = (wound + away).clamp(self.out.min(kind.reach), kind.reach);
        }
        let stretch = wound + away - self.out;
        let walks = towing || (body.on_ground && reel <= 0.0 && stretch <= 0.0);

        let dt = TICK / f64::from(SUBSTEPS);
        let mut pos = body.pos;
        let mut swing = [input.swing[0], 0.0, input.swing[1]];
        if !finite(swing) || body.on_ground {
            swing = [0.0; 3];
        } else if length(swing) > 1.0 {
            swing = unit(swing);
        }
        // Keep the first sweep lively for a jump or a push from a weapon.
        self.idle = if walks || swing != [0.; 3] {
            0.
        } else {
            self.idle + TICK
        };
        let braking = ((self.idle - 0.5) / 0.8).clamp(0.1, 1.);
        let least = wound + SHORTEST;
        self.load = 0.0;
        for _ in 0..SUBSTEPS {
            self.winch += (goal - self.winch) * settle(dt, WINCH_LAG);
            self.out =
                (self.out - self.winch * dt).clamp(least.min(self.out), kind.reach.max(least));
            if walks {
                continue;
            }
            let free = (self.out - wound).max(0.0);
            let out = sub(hand(pos), pivot);
            let away = length(out);
            let n = unit(out);
            // the legs push along the arc, not along the rope
            let push = if away > free {
                sub(swing, scale(n, dot(swing, n)))
            } else {
                swing
            };
            if swing == [0.; 3] && away >= free {
                // Brake only along the arc. Matching the pendulum frequency keeps
                // short and long lines calm without damping the winch or the spring.
                let tangent = sub(self.vel, scale(n, dot(self.vel, n)));
                let drag = braking * (GRAVITY / away.max(SHORTEST)).sqrt();
                self.vel = sub(self.vel, scale(tangent, 1. - (-drag * dt).exp()));
            } else {
                let along = unit(push);
                let speed = dot(self.vel, along);
                if speed < 0. {
                    // Reduce the opposing component towards zero without reflecting it.
                    self.vel = sub(self.vel, scale(along, speed * settle(dt, 0.14)));
                } else {
                    self.vel = add(self.vel, scale(push, PUMP * dt));
                }
            }
            self.vel[1] -= GRAVITY * dt;
            if away > free {
                let pull = kind.stiff * kind.stiff * (away - free)
                    + 2.0 * kind.calm * kind.stiff * dot(self.vel, n);
                let pull = pull.max(0.0);
                self.vel = sub(self.vel, scale(n, pull * dt));
                self.load += pull / GRAVITY / f64::from(SUBSTEPS);
            }
            self.vel = scale(self.vel, (-AIR * dt).exp());
            pos = add(pos, scale(self.vel, dt));
            let out = sub(hand(pos), pivot);
            let most = free + kind.give;
            if length(out) > most {
                // the end of what the rope gives
                let n = unit(out);
                pos = add(pos, scale(n, most - length(out)));
                self.vel = sub(self.vel, scale(n, dot(self.vel, n).max(0.0)));
            }
            let speed = length(self.vel);
            if speed > MAX_SPEED {
                self.vel = scale(self.vel, MAX_SPEED / speed);
            }
        }

        let tug = match grip {
            Grip::Body { id, .. } if towing => {
                let first = if self.pins.len() > 1 {
                    self.pins[1]
                } else {
                    hand(pos)
                };
                let speed = self.winch.max(0.0) + stretch.clamp(0.0, 2.0) * TUG;
                let near = length(sub(first, self.pins[0])) < SHORTEST && self.pins.len() == 1;
                (speed > 0.1 && !near).then_some(Tug {
                    body: id,
                    towards: first,
                    speed,
                })
            }
            _ => None,
        };
        // A corner or a moving anchor can shorten the free line instantly.
        // Limit the actual displacement as well as next tick's velocity.
        let way = sub(pos, body.pos);
        if length(way) > MAX_SPEED * TICK {
            pos = add(body.pos, scale(unit(way), MAX_SPEED * TICK));
        }
        self.carrying = !walks;
        GrappleStep {
            carry: (!walks).then(|| sub(pos, body.pos)),
            tug,
            ..GrappleStep::default()
        }
    }

    /// Speed after jumping off the rope. Close under an edge the jump goes over it.
    fn hop(&self, body: &Body, pivot: Vec3, grip: Grip, space: &impl Space) -> Vec3 {
        let mut fling = self.vel;
        let way = sub(pivot, hand(body.pos));
        let above = [pivot[0], pivot[1] + 0.15, pivot[2]];
        let ledge = grip == Grip::Block
            && length(way) < CLIMB_FROM
            && way[1] > 0.0
            && space.clip(above, add(above, [0.0, 1.8, 0.0])).is_none();
        if ledge {
            let up = (2.0 * GRAVITY * (pivot[1] + CLIMB_OVER - body.pos[1]))
                .max(0.0)
                .sqrt();
            let flat = unit([way[0], 0.0, way[2]]);
            fling = add(
                scale(flat, CLIMB_IN),
                [0.0, up.max(fling[1] + HOP).min(CLIMB_MOST), 0.0],
            );
        } else {
            fling[1] += HOP;
        }
        fling
    }

    /// Takes what the game allowed of the last carry: a player who swings into a wall bounces off it.
    pub fn settle(&mut self, wanted: Vec3, moved: Vec3) {
        for axis in 0..3 {
            if (wanted[axis] - moved[axis]).abs() > 1e-4 {
                let speed = self.vel[axis];
                self.vel[axis] = if speed.abs() > BOUNCE_FROM && axis != 1 {
                    -speed * BOUNCE
                } else {
                    0.0
                };
            }
        }
    }

    /// A push from outside, such as the kick of a gun, in blocks per second.
    pub fn push(&mut self, by: Vec3) {
        if self.carrying && finite(by) {
            self.vel = add(self.vel, by);
            self.idle = 0.;
        }
    }

    /// Follows an anchor that moves, such as a hooked mob.
    pub fn move_anchor(&mut self, to: Vec3) {
        if let (Hook::Holding(_), Some(anchor)) = (self.hook, self.pins.first_mut()) {
            if !finite(to) || length(sub(*anchor, to)) > MAX_SPEED * TICK + 1. {
                self.stow();
            } else {
                *anchor = to;
            }
        }
    }

    /// Opens the hook. It comes back by itself.
    pub fn let_go(&mut self) {
        if let Some(at) = self.at() {
            self.hook = Hook::Returning { at };
        }
        self.pins.clear();
        (self.carrying, self.vel, self.winch, self.load) = (false, [0.0; 3], 0.0, 0.0);
    }

    /// Puts the hook away without a word: the player died, sat down or put the item away.
    pub fn stow(&mut self) {
        *self = Self::new(self.rope);
    }
}

#[cfg(test)]
mod tests;
