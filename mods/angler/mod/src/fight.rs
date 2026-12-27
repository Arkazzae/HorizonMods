//! The fight on the line. The client and the server run it from the same setup and the same reel, step by step,
//! and get the same result. That is why it uses only basic arithmetic: `exp`, `sin` and the like can differ
//! between systems in the last bit, and here such a bit would grow.

use crate::fish::{SizeClass, Style};
use crate::rng::Rng;
use crate::tuning::{self as t, STEPS_PER_SECOND};

/// Seconds per step.
pub const DT: f64 = 1.0 / STEPS_PER_SECOND as f64;

/// `1 - e^(-rate * DT)`: how much of the way to the target one step covers. Computed at build time.
const fn ease(rate: f64) -> f64 {
    let x = -rate * DT;
    let (mut sum, mut term, mut n) = (0.0, 1.0, 1);
    while n < 24 {
        term *= x / n as f64;
        sum += term;
        n += 1;
    }
    -sum
}

const PULL_EASE: f64 = ease(13.0);
const TIGHTEN_EASE: f64 = ease(t::TIGHTEN_RATE);
const LOOSEN_EASE: f64 = ease(t::LOOSEN_RATE);
const GRUDGE_EASE: (f64, f64) = (
    ease(1.0 / t::CONTRARY_DELAY.0),
    ease(1.0 / t::CONTRARY_DELAY.1),
);
const SWIM_EASE: (f64, f64) = (ease(3.0), ease(11.0));
const LUNGE_EASE: f64 = ease(10.0);

/// What the fish is doing right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    Rest,
    /// The shadow shows that something is about to happen.
    Warning,
    Jerk,
    /// Between two jerks.
    Gap,
    Dive,
    Swim,
    /// Belly up, playing dead.
    Sham,
    BreakAway,
    Drag,
    Snag,
    Contrary,
    /// Before the giant: silence.
    Hush,
    Giant,
}

/// One phase of a style: how hard it pulls and for how many seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub phase: Phase,
    pub pull: f64,
    pub seconds: Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Span {
    Exactly(f64),
    Between(f64, f64),
}

/// A style: its beats in a loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Script {
    /// Reeling pace.
    pub pace: f64,
    pub beats: &'static [Beat],
    /// The beats from the first number to the end repeat in a series: at least the second number of times,
    /// plus a draw below the third.
    pub series: Option<(usize, u32, u32)>,
    /// Where the loop goes back to.
    pub repeats_from: usize,
}

/// Levels of the upgrades, 0 to 3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rod {
    pub line: u8,
    pub hook: u8,
    pub reel: u8,
    pub bonus: [i8; 3],
}

/// Everything that decides a fight, besides the reel. The server sends it with the bite.
/// It says nothing about the species: the player sees only the size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FightSetup {
    pub seed: u64,
    pub style: Style,
    pub class: SizeClass,
    pub strength: f32,
    pub rod: Rod,
    /// A treasure glints when it is close.
    pub glints: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FightEnd {
    Landed,
    /// Too tight for too long.
    Snapped,
    /// Too slack for too long.
    Escaped,
    /// It was the giant. Only its scale stays on the hook.
    Giant,
}

#[derive(Clone, Debug)]
pub struct Fight {
    pub setup: FightSetup,
    pub rng: Rng,
    pub steps: u32,
    pub time: f64,
    /// 1 is an empty spool, 0 is out of the water.
    pub distance: f64,
    /// The lights on the frame. See the bands in `tuning`.
    pub tension: f64,
    /// How hard the catch pulls.
    pub pull: f64,
    /// At 1 the line snaps.
    pub fray: f64,
    /// At 1 the hook slips out.
    pub slip: f64,
    /// Seconds spent in the green.
    pub green: f64,
    pub phase: Phase,
    /// The phase began in this step.
    pub phase_began: bool,
    pub phase_left: f64,
    pub phase_pull: f64,
    pub beat: usize,
    pub series_left: u32,
    /// Which way it dashes: 1 or -1.
    pub side: f64,
    /// The shadow: 0 is right under the surface, 1 at the bottom.
    pub depth: f64,
    /// Sideways jump of the shadow.
    pub lunge: f64,
    /// How hard the stranger on the other end pulls.
    pub grudge: f64,
    pub end: Option<FightEnd>,
}

impl Fight {
    pub fn new(setup: FightSetup) -> Self {
        let mut fight = Self {
            setup,
            rng: Rng::new(setup.seed),
            steps: 0,
            time: 0.0,
            distance: t::START_DISTANCE,
            tension: t::START_TENSION,
            pull: 0.2,
            fray: 0.0,
            slip: 0.0,
            green: 0.0,
            phase: Phase::Rest,
            phase_began: false,
            phase_left: 0.0,
            phase_pull: 0.0,
            beat: usize::MAX,
            series_left: 0,
            side: 1.0,
            depth: 0.5,
            lunge: 0.0,
            grudge: 0.0,
            end: None,
        };
        fight.next_beat();
        fight
    }

    fn unit(&mut self) -> f64 {
        f64::from(self.rng.unit())
    }

    fn next_beat(&mut self) {
        let script = t::script(self.setup.style);
        let last = script.beats.len() - 1;
        self.beat = match (self.beat, script.series) {
            (usize::MAX, _) => 0,
            (beat, Some((from, _, _))) if beat == last && self.series_left > 0 => from,
            (beat, _) if beat == last => script.repeats_from,
            (beat, _) => beat + 1,
        };
        if let Some((from, least, more)) = script.series {
            if self.beat < from {
                self.series_left = 0;
            } else if self.beat == from {
                if self.series_left == 0 {
                    self.series_left = least + (self.unit() * f64::from(more)) as u32;
                }
                self.series_left -= 1;
            }
        }
        let beat = script.beats[self.beat];
        self.phase = beat.phase;
        self.phase_pull = beat.pull;
        self.phase_left = match beat.seconds {
            Span::Exactly(s) => s,
            Span::Between(a, b) => a + (b - a) * self.unit(),
        };
        self.phase_began = true;
        self.side = if self.unit() < 0.5 { -1.0 } else { 1.0 };
    }

    /// One step of 1/60 s. `held` is the button: reeling in or letting go. Does nothing after the end.
    pub fn step(&mut self, held: bool) -> Option<FightEnd> {
        if self.end.is_some() {
            return self.end;
        }
        let Self {
            setup:
                FightSetup {
                    style,
                    class,
                    strength,
                    rod,
                    ..
                },
            ..
        } = *self;
        let (_, class_strength, class_pace) = t::size_class(class);
        let giant = style == Style::Giant;

        self.steps += 1;
        self.time += DT;
        self.phase_began = false;
        self.phase_left -= DT;
        if self.phase_left <= 0.0 {
            self.next_beat();
        }

        // how hard it pulls; after a few seconds a fish really does get tired
        let tired = (1.0 - (self.time - t::TIRES_AFTER).max(0.0) * t::TIRES_BY).max(t::TIRED_FLOOR);
        let mut pull = self.phase_pull;
        if style == Style::Contrary {
            let (goal, by) = if held {
                (t::CONTRARY_PULL.0, GRUDGE_EASE.0)
            } else {
                (t::CONTRARY_PULL.1, GRUDGE_EASE.1)
            };
            self.grudge += (goal - self.grudge) * by;
            pull = self.grudge;
        }
        if self.phase == Phase::Giant {
            pull = 0.5 + (self.time - t::HUSH_SECONDS) * t::GIANT_GROWTH;
        }
        if pull > 0.3 {
            pull *= f64::from(strength) * class_strength * if giant { 1.0 } else { tired };
        }
        self.pull += (pull - self.pull) * PULL_EASE;

        // tension follows the pull and the reel
        let mut goal = if held {
            0.42 + 0.62 * self.pull
        } else {
            0.46 * self.pull - 0.1
        };
        if self.distance >= 1.0 && self.pull > 0.5 {
            goal += 0.55 * self.pull; // no line left on the spool
        }
        if giant {
            goal += (self.time - t::GIANT_TIGHTENS.0).max(0.0) * t::GIANT_TIGHTENS.1;
        }
        let goal = goal.max(0.0);
        let by = if goal > self.tension {
            TIGHTEN_EASE
        } else {
            LOOSEN_EASE
        };
        self.tension += (goal.min(1.3) - self.tension) * by;

        // against a strong pull the reel almost stops
        if held {
            let pace = class_pace
                * t::script(style).pace
                * (1.0 + f64::from(rod.reel) * t::REEL_BONUS + f64::from(rod.bonus[2]) / 100.);
            self.distance -= DT * t::REEL_SPEED * pace * (1.0 - 1.02 * self.pull).max(-0.25);
        } else {
            self.distance += DT * (t::DRIFT_SPEED + t::RUN_SPEED * (self.pull - 0.1).max(0.0));
        }
        if giant {
            self.distance += DT * 0.03;
        }
        self.distance = self.distance.min(1.0);

        if self.tension > t::RED_FROM {
            let lasts = t::SNAP_SECONDS
                * (1.0 + f64::from(rod.line) * t::LINE_BONUS + f64::from(rod.bonus[0]) / 100.);
            self.fray += DT / lasts
                * if self.tension > t::OVERLOAD.0 {
                    t::OVERLOAD.1
                } else {
                    1.0
                };
        } else {
            self.fray = (self.fray - DT * t::FRAY_HEAL).max(0.0);
        }
        if self.tension < t::SLIP_BELOW {
            self.slip += DT
                / (t::SLIP_SECONDS
                    * (1.0 + f64::from(rod.hook) * t::HOOK_BONUS + f64::from(rod.bonus[1]) / 100.));
        } else {
            self.slip = (self.slip - DT * t::SLIP_HEAL).max(0.0);
        }
        if (t::GREEN_FROM..=t::YELLOW_FROM).contains(&self.tension) {
            self.green += DT;
        }

        self.move_shadow();
        self.end = self.check_end(giant);
        self.end
    }

    fn move_shadow(&mut self) {
        let rest = 0.12 + 0.55 * self.distance;
        let depth = match self.phase {
            Phase::Dive => 1.0,
            Phase::Warning if self.setup.style == Style::Diving => rest + 0.12,
            Phase::Jerk => rest + self.side * 0.3,
            Phase::BreakAway => rest + 0.3,
            Phase::Sham => rest - 0.16,
            Phase::Snag => rest + 0.1,
            Phase::Giant => 0.6,
            _ => rest,
        };
        let lunge = match self.phase {
            Phase::Jerk => self.side * 0.07 + 0.05,
            Phase::BreakAway => 0.1,
            Phase::Dive => 0.05,
            _ => 0.0,
        };
        let by = if matches!(self.phase, Phase::Jerk | Phase::BreakAway) {
            SWIM_EASE.1
        } else {
            SWIM_EASE.0
        };
        self.depth += (depth.clamp(0.04, 1.0) - self.depth) * by;
        self.lunge += (lunge - self.lunge) * LUNGE_EASE;
    }

    fn check_end(&self, giant: bool) -> Option<FightEnd> {
        if giant {
            let over = self.fray >= 1.0 || self.time > t::GIANT_SECONDS;
            return over.then_some(FightEnd::Giant);
        }
        if self.fray >= 1.0 {
            Some(FightEnd::Snapped)
        } else if self.slip >= 1.0 {
            Some(FightEnd::Escaped)
        } else if self.distance <= t::LANDED_DISTANCE {
            Some(FightEnd::Landed)
        } else if self.steps >= t::FIGHT_LIMIT_SECONDS * STEPS_PER_SECOND {
            Some(FightEnd::Escaped)
        } else {
            None
        }
    }

    /// Share of the fight spent in the green, 0 to 1.
    pub fn clean(&self) -> f64 {
        if self.time > 0.0 {
            self.green / self.time
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(style: Style, class: SizeClass, seed: u64) -> FightSetup {
        FightSetup {
            seed,
            style,
            class,
            strength: 1.0,
            ..FightSetup::default()
        }
    }

    fn run(setup: FightSetup, mut reel: impl FnMut(&Fight) -> bool) -> Fight {
        let mut fight = Fight::new(setup);
        while fight.end.is_none() {
            let held = reel(&fight);
            fight.step(held);
        }
        fight
    }

    /// Reads the shadow and the lights like a person does, with a reaction time in steps.
    fn careful(delay: usize) -> impl FnMut(&Fight) -> bool {
        let mut seen = std::collections::VecDeque::from(vec![true; delay]);
        move |f| {
            use Phase::*;
            let danger =
                matches!(f.phase, Warning | Jerk | Dive | BreakAway | Snag) || f.tension > 0.76;
            seen.push_back(!danger || f.tension < 0.2);
            seen.pop_front().unwrap()
        }
    }

    #[test]
    fn easing_matches_the_exponential() {
        for rate in [0.5, 1.0 / 1.5, 3.0, 3.7, 4.4, 13.0] {
            assert!((ease(rate) - (1.0 - (-rate * DT).exp())).abs() < 1e-15);
        }
    }

    #[test]
    fn a_careful_player_lands_everything_in_time() {
        for style in [
            Style::Jerky,
            Style::Diving,
            Style::Shamming,
            Style::DeadWeight,
        ] {
            for class in SizeClass::ALL {
                let mut times = Vec::new();
                for seed in 0..60 {
                    let fight = run(setup(style, class, seed), careful(15));
                    assert_eq!(
                        fight.end,
                        Some(FightEnd::Landed),
                        "{style:?} {class:?} {seed}"
                    );
                    times.push(fight.time);
                }
                times.sort_by(f64::total_cmp);
                // the spec: 5 to 15 seconds, the largest up to about 17
                assert!(
                    (5.0..15.0).contains(&times[30]),
                    "{style:?} {class:?}: {}",
                    times[30]
                );
                assert!(times[59] < 17.5, "{style:?} {class:?}: {}", times[59]);
            }
        }
    }

    #[test]
    fn letting_go_loses_every_catch_and_holding_on_loses_every_large_fish() {
        for style in Style::ALL {
            for class in SizeClass::ALL {
                for seed in 0..20 {
                    assert_ne!(
                        run(setup(style, class, seed), |_| false).end,
                        Some(FightEnd::Landed)
                    );
                }
            }
        }
        for style in [
            Style::Jerky,
            Style::Diving,
            Style::Shamming,
            Style::Contrary,
        ] {
            for seed in 0..50 {
                assert_eq!(
                    run(setup(style, SizeClass::Large, seed), |_| true).end,
                    Some(FightEnd::Snapped)
                );
            }
        }
    }

    #[test]
    fn the_giant_never_loses() {
        for seed in 0..50 {
            for reel in [true, false] {
                let fight = run(setup(Style::Giant, SizeClass::Huge, seed), |_| reel);
                assert_eq!(fight.end, Some(FightEnd::Giant));
            }
            let fight = run(setup(Style::Giant, SizeClass::Huge, seed), careful(12));
            assert_eq!(fight.end, Some(FightEnd::Giant));
            assert!(fight.time > 5.0 && fight.time <= 10.1);
        }
    }

    #[test]
    fn upgrades_do_what_they_say() {
        let with = |rod| FightSetup {
            rod,
            ..setup(Style::Diving, SizeClass::Large, 7)
        };
        let steps = |rod, reel| run(with(rod), |_| reel).steps;
        assert!(
            steps(
                Rod {
                    line: 3,
                    ..Rod::default()
                },
                true
            ) > steps(Rod::default(), true)
        );
        assert!(
            steps(
                Rod {
                    hook: 3,
                    ..Rod::default()
                },
                false
            ) > steps(Rod::default(), false)
        );
        let time = |rod| -> f64 {
            (0..40)
                .map(|seed| run(FightSetup { seed, ..with(rod) }, careful(15)).time)
                .sum::<f64>()
        };
        assert!(
            time(Rod {
                reel: 3,
                ..Rod::default()
            }) < time(Rod::default())
        );
    }
}
