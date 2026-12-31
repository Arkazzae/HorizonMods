//! How the body carries a tool that a mod draws in the hands itself, and how
//! such a tool leaves the hand and comes into it. It feels like the hands of
//! Better Perspective, which draws the rest. Time is in ticks.
use mod_api::*;
use std::f32::consts::PI;

/// Only hand off slot changes while the player has selected the animation pack.
pub(crate) fn perspective_active(host: &dyn ClientHost) -> bool {
    host.is_loaded("betterperspective")
        && Identifier::parse("betterperspective:animations/clips.json")
            .ok()
            .and_then(|id| host.resource(PackType::ClientResources, &id))
            .is_some()
}

/// How long a hand takes to put something away.
const AWAY: f64 = 2.2;

/// A damped spring, stepped in ticks.
#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    at: f32,
    speed: f32,
}
impl Spring {
    fn step(&mut self, target: f32, stiffness: f32, damping: f32, mut ticks: f32) {
        while ticks > 0. {
            let dt = ticks.min(0.2);
            self.speed += ((target - self.at) * stiffness - self.speed * damping) * dt;
            self.at += self.speed * dt;
            ticks -= dt;
        }
    }
}
fn follow(value: &mut f32, target: f32, rate: f32, ticks: f32) {
    *value += (target - *value) * (1. - (-rate * ticks).exp());
}

/// What the body does to the hand on the right. The left one mirrors it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Body {
    /// Running, 0 to 1.
    pub(crate) run: f32,
    /// Blocks to the right, up and towards the player.
    pub(crate) at: [f32; 3],
    /// Degrees: the front up, the front to the left and the top to the left.
    pub(crate) turn: [f32; 3],
}
impl Body {
    pub(crate) fn mirrored(mut self) -> Self {
        self.at[0] = -self.at[0];
        self.turn[1] = -self.turn[1];
        self.turn[2] = -self.turn[2];
        self
    }
    /// Less of it, for a tool that is held still. Running stays as it is.
    pub(crate) fn calmed(mut self, part: f32) -> Self {
        self.at = self.at.map(|v| v * part);
        self.turn = self.turn.map(|v| v * part);
        self
    }
}

/// How the player moves in a frame.
#[derive(Clone, Copy, Debug, Default)]
struct Motion {
    /// Yaw and pitch of the view in degrees.
    view: [f32; 2],
    /// Blocks a tick to the right, up and ahead.
    way: [f32; 3],
    grounded: bool,
    /// Nothing falls: it swims, climbs, rides or flies.
    held: bool,
    rides: bool,
    runs: bool,
    sneaks: bool,
}

/// Steps, leaps and turns of the view.
#[derive(Default)]
pub(crate) struct Sway {
    seen: f64,
    view: Option<[f32; 2]>,
    lag: [Spring; 2],
    lift: Spring,
    stride: f32,
    walk: f32,
    run: f32,
    sneak: f32,
    /// The way of the body to the right and ahead, now and a moment ago.
    pace: [f32; 2],
    before: [f32; 2],
    fell: f32,
    grounded: bool,
}
impl Sway {
    pub(crate) fn step(&mut self, h: &dyn ClientHost, now: f64) {
        let (Some(player), Some(view)) = (h.local_player(), h.local_rotation()) else {
            return;
        };
        let e = player.entity();
        let [x, y, z] = match (e.position(h), e.previous_position(h)) {
            (Some(p), Some(q)) => std::array::from_fn(|i| (p[i] - q[i]) as f32),
            _ => [0.; 3],
        };
        let (sin, cos) = view[0].to_radians().sin_cos();
        let rides = e.vehicle(h).is_some();
        let grounded = h.local_is_on_ground();
        let climbs = !grounded && h.living(e).is_some_and(|l| l.is_climbing(h) == Some(true));
        self.moves(
            now,
            Motion {
                view,
                way: [-x * cos - z * sin, y, z * cos - x * sin],
                grounded,
                held: rides || climbs || h.local_is_swimming() || h.local_is_fall_flying(),
                rides,
                runs: e.is_sprinting(h) == Some(true),
                sneaks: e.is_crouching(h) == Some(true),
            },
        )
    }
    fn moves(&mut self, now: f64, m: Motion) {
        let ticks = (now - self.seen) as f32;
        if ticks <= 0. && self.view.is_some() {
            return;
        }
        self.seen = now;
        if !(0. ..10.).contains(&ticks) {
            // Seen again after a while: nothing of the last time is left.
            *self = Self {
                seen: now,
                view: Some(m.view),
                grounded: m.grounded,
                ..Self::default()
            };
            return;
        }
        let ticks = ticks.min(3.);
        let was = self.view.replace(m.view).unwrap_or(m.view);
        let turned = [
            (m.view[0] - was[0] + 180.).rem_euclid(360.) - 180.,
            m.view[1] - was[1],
        ];
        for (spring, turned) in self.lag.iter_mut().zip(turned) {
            spring.step((turned / ticks).clamp(-14., 14.), 0.22, 0.62, ticks);
        }
        let [right, up, ahead] = m.way;
        for (i, way) in [right, ahead].into_iter().enumerate() {
            follow(&mut self.pace[i], way.clamp(-0.5, 0.5), 0.75, ticks);
            follow(&mut self.before[i], self.pace[i], 0.22, ticks);
        }
        let flat = if m.rides {
            0.
        } else {
            right.hypot(ahead).min(0.6)
        };
        let steps = m.grounded && !m.held;
        let walk = if steps { (flat / 0.215).min(1.) } else { 0. };
        let runs = m.runs && !m.held && flat > 0.15;
        for (value, target, rate) in [
            (&mut self.walk, walk, 0.35),
            (&mut self.run, f32::from(runs), 0.25),
            (&mut self.sneak, f32::from(m.sneaks), 0.4),
        ] {
            follow(value, target, rate, ticks);
        }
        self.stride += flat * 0.6 * PI * ticks;
        if m.grounded && !self.grounded {
            self.lift.speed -= (self.fell * 0.11).min(0.11);
        }
        self.grounded = m.grounded;
        self.fell = if m.grounded { 0. } else { (-up).max(0.) };
        let float = if m.grounded || m.held {
            0.
        } else {
            (-up * 0.16).clamp(-0.05, 0.10)
        };
        self.lift.step(float, 0.30, 0.55, ticks);
    }
    /// `weight` is 1 for a sword. What is heavier stays further behind.
    pub(crate) fn body(&self, weight: f32) -> Body {
        let (sin, cos) = self.stride.sin_cos();
        let [yaw, pitch] = [0, 1].map(|i| self.lag[i].at * weight);
        let lift = self.lift.at;
        let (walk, run) = (self.walk * (1. - self.run), self.run);
        // The hands stay behind when the body starts, and go on when it stops.
        let late = [0, 1].map(|i| 0.30 * weight.min(1.) * (self.pace[i] - self.before[i]));
        Body {
            run,
            at: [
                0.010 * walk * sin + 0.030 * run * sin - 0.0045 * yaw - late[0],
                lift + 0.0040 * pitch
                    - (0.010 * walk + 0.030 * run) * cos.abs()
                    - 0.022 * self.sneak,
                0.022 * run * (2. * self.stride).sin() + 0.03 * self.sneak + late[1],
            ],
            turn: [
                0.75 * pitch - 40. * lift
                    + 60. * late[1]
                    + 2.5 * run * (2. * self.stride).cos()
                    + 0.5 * walk * cos.abs(),
                0.75 * yaw + (0.8 * walk + 4.5 * run) * sin,
                0.55 * yaw + 50. * late[0]
                    - 9. * self.before[0] * weight
                    - (0.9 * walk + 3.5 * run) * sin,
            ],
        }
    }
}

/// A tool in the hand: which one, for how many ticks, and how far it is put
/// away, 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Held<T> {
    pub(crate) what: T,
    pub(crate) taken: f32,
    pub(crate) gone: f32,
}
/// Changes one tool for another. The game does it at once after a blow, when
/// its own hand is still down.
pub(crate) struct Swap<T> {
    held: Option<(T, f64)>,
    /// Since when something is put away.
    leaves: Option<f64>,
    seen: f64,
}
impl<T> Default for Swap<T> {
    fn default() -> Self {
        Self {
            held: None,
            leaves: None,
            seen: f64::MIN,
        }
    }
}
impl<T: Clone + PartialEq> Swap<T> {
    /// `next` is the tool that belongs in the hand, if it is one of ours. `shown`
    /// is whether the game shows it already. With `helped`, Better Perspective
    /// puts away what the hand held before, and takes as long as we do.
    pub(crate) fn step(
        &mut self,
        now: f64,
        next: Option<T>,
        shown: bool,
        helped: bool,
    ) -> Option<Held<T>> {
        let again = now - self.seen > 3.;
        self.seen = now;
        if again {
            // The hands were not in the view.
            self.held = next.clone().map(|what| (what, now - 100.));
            self.leaves = None;
        }
        let was = self.held.as_ref().map(|(what, _)| what);
        if was == next.as_ref() {
            self.leaves = None;
        } else {
            let empty = *self.leaves.get_or_insert(now) + AWAY;
            let (ready, since) = if was.is_some() || helped {
                (now >= empty, empty)
            } else {
                (shown, now)
            };
            if ready {
                self.held = next.map(|what| (what, since));
                self.leaves = None;
            } else if was.is_none() {
                return None;
            }
        }
        let gone = self.leaves.map_or(0., |since| (now - since) / AWAY);
        self.held.clone().map(|(what, since)| Held {
            what,
            taken: (now - since) as f32,
            gone: gone.clamp(0., 1.) as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(s: &mut Sway, from: f64, ticks: u32, m: impl Fn(f64) -> Motion) -> Vec<Body> {
        (1..=ticks * 10)
            .map(|i| {
                let now = from + f64::from(i) * 0.1;
                s.moves(now, m(now));
                s.body(1.)
            })
            .collect()
    }
    fn still() -> Motion {
        Motion {
            grounded: true,
            ..Motion::default()
        }
    }
    fn size(b: &Body) -> f32 {
        b.at.iter().map(|v| v.abs()).sum::<f32>() + b.turn.iter().map(|v| v.abs()).sum::<f32>()
    }

    #[test]
    fn it_stays_behind_a_turn_swings_past_and_settles() {
        let mut s = Sway::default();
        play(&mut s, 0., 5, |_| still());
        let turning = play(&mut s, 5., 5, |now| Motion {
            view: [(now as f32 - 5.) * 10., 0.],
            ..still()
        });
        // The view turns to the right, so the tool hangs back on the left.
        let last = turning.last().unwrap();
        assert!(last.at[0] < -0.02 && last.turn[1] > 4., "{last:?}");
        let after = play(&mut s, 10., 40, |_| Motion {
            view: [50., 0.],
            ..still()
        });
        assert!(
            after.iter().any(|b| b.at[0] > 0.0004),
            "it never swings past"
        );
        assert!(size(after.last().unwrap()) < 0.02);
    }
    #[test]
    fn a_start_a_stop_and_a_landing_are_felt() {
        let mut s = Sway::default();
        play(&mut s, 0., 5, |_| still());
        let ahead = |_| Motion {
            way: [0., 0., 0.28],
            runs: true,
            ..still()
        };
        let starts = play(&mut s, 5., 3, ahead);
        assert!(starts.iter().any(|b| b.at[2] > 0.02));
        let runs = play(&mut s, 8., 30, ahead);
        assert!(runs.last().unwrap().run > 0.95);
        let stops = play(&mut s, 38., 30, |_| still());
        assert!(stops.iter().any(|b| b.at[2] < -0.02));
        assert!(size(stops.last().unwrap()) < 0.05);
        play(&mut s, 68., 10, |_| Motion {
            way: [0., -0.8, 0.],
            ..Motion::default()
        });
        let lands = play(&mut s, 78., 30, |_| still());
        assert!(lands.iter().any(|b| b.at[1] < -0.03));
        assert!(size(lands.last().unwrap()) < 0.05);
    }
    #[test]
    fn it_never_leaps() {
        let mut s = Sway::default();
        let all = play(&mut s, 0., 200, |now| {
            let t = now as f32;
            Motion {
                view: [120. * (t * 0.3).sin(), 60. * (t * 0.21).cos()],
                way: [0.2 * (t * 0.5).sin(), 0.3 * (t * 0.4).cos(), 0.28],
                grounded: (t * 0.4).cos() < 0.,
                runs: t as u32 % 40 < 20,
                sneaks: t as u32 % 30 < 10,
                ..Motion::default()
            }
        });
        for pair in all.windows(2) {
            for i in 0..3 {
                assert!((pair[0].at[i] - pair[1].at[i]).abs() < 0.03, "{pair:?}");
                assert!((pair[0].turn[i] - pair[1].turn[i]).abs() < 4., "{pair:?}");
            }
        }
        // Seen again much later, it starts anew.
        s.moves(500., still());
        assert_eq!(s.body(1.), Body::default());
    }

    fn step(s: &mut Swap<char>, now: f64, next: Option<char>) -> Option<Held<char>> {
        s.step(now, next, true, true)
    }
    #[test]
    fn a_tool_is_put_away_before_the_next_one_comes() {
        let mut s = Swap::default();
        assert_eq!(step(&mut s, 0., Some('a')).unwrap().taken, 100.);
        assert_eq!(step(&mut s, 1., Some('b')).unwrap().gone, 0.);
        let half = step(&mut s, 2.1, Some('b')).unwrap();
        assert!(half.what == 'a' && (half.gone - 0.5).abs() < 1e-3);
        // It comes as soon as the hand is empty, however late the frame is.
        let next = step(&mut s, 3.3, Some('b')).unwrap();
        assert!(next.what == 'b' && (next.taken - 0.1).abs() < 1e-3 && next.gone == 0.);
        // Back to it before it has left the hand.
        step(&mut s, 4., None);
        assert_eq!(step(&mut s, 5., Some('b')).unwrap().gone, 0.);
        step(&mut s, 6., None);
        assert_eq!(step(&mut s, 8.3, None), None);
    }
    #[test]
    fn what_another_mod_or_the_game_puts_away_has_its_time() {
        for helped in [true, false] {
            let mut s = Swap::default();
            assert_eq!(s.step(0., None, false, helped), None);
            assert_eq!(s.step(1., Some('a'), false, helped), None);
            assert_eq!(s.step(2., Some('a'), helped, helped), None);
            let held = s.step(3.3, Some('a'), true, helped).unwrap();
            assert!(held.what == 'a' && held.taken < 0.11);
        }
    }
}
