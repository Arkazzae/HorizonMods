//! When the plaque comes and goes, so that it neither flickers nor jumps in at every step.

use crate::{
    plaque::{Plaque, Title},
    tuning as t,
};

/// The plaque of one client. Call [`Gaze::step`] once a frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gaze {
    /// What is on the screen, also while it fades away.
    shown: Option<Plaque>,
    /// From 0 to 1.
    alpha: f32,
    /// How long `shown` has been here.
    age: f32,
    /// Since its "???" turned into a name.
    learned: Option<f32>,
    /// How long ago the player stopped looking at `shown`.
    away: f32,
    /// What the player looks at now, and for how long.
    seen: Option<Plaque>,
    rested: f32,
}

/// What to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown<'a> {
    pub plaque: &'a Plaque,
    /// From 0 to 1.
    pub alpha: f32,
    /// Seconds since it appeared, for the way it comes in.
    pub age: f32,
    /// Seconds since the name was learned, for [`tuning::LEARNED`](crate::tuning::LEARNED) seconds after it.
    pub learned: Option<f32>,
}

fn same(a: Option<&Plaque>, b: Option<&Plaque>) -> bool {
    a.map(|p| &p.about) == b.map(|p| &p.about)
}

impl Gaze {
    /// `dt` is the time since the last call, `now` the last answer of [`plaque`](crate::plaque). It is copied only when it
    /// changes.
    pub fn step(&mut self, dt: f32, now: Option<&Plaque>) -> Option<Shown<'_>> {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.rested = if same(self.seen.as_ref(), now) {
            self.rested + dt
        } else {
            0.0
        };
        if self.seen.as_ref() != now {
            self.seen = now.cloned();
        }
        self.age += dt;
        self.away += dt;
        self.learned = self
            .learned
            .map(|since| since + dt)
            .filter(|since| *since < t::LEARNED);

        let on_it = self.shown.is_some() && same(self.shown.as_ref(), self.seen.as_ref());
        if on_it {
            // The same thing: the name may have been learned, or the second line changed.
            let unknown = |p: &Option<Plaque>| {
                p.as_ref()
                    .is_some_and(|p| !matches!(p.title, Title::Name(_)))
            };
            if unknown(&self.shown) && !unknown(&self.seen) {
                self.learned = Some(0.0);
            }
            if self.shown != self.seen {
                self.shown.clone_from(&self.seen);
            }
            self.away = 0.0;
        }
        if self.shown.is_some() && self.away < t::LINGER {
            self.alpha = (self.alpha + dt / t::FADE_IN).min(1.0);
        } else {
            self.alpha = (self.alpha - dt / t::FADE_OUT).max(0.0);
            if self.alpha == 0.0 {
                // The old one is gone, so there is room for what the player looks at now.
                self.shown = self.seen.clone().filter(|_| self.rested >= t::LOOK);
                (self.age, self.away, self.learned) = (0.0, 0.0, None);
            }
        }
        let plaque = self.shown.as_ref()?;
        Some(Shown {
            plaque,
            alpha: self.alpha,
            age: self.age,
            learned: self.learned,
        })
    }

    /// Takes the plaque away at once: a screen opened, F1, a spyglass.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glance_is_silent_and_either_mask_can_reveal() {
        for title in [Title::Bar, Title::Unknown] {
            let mut gaze = Gaze::default();
            let mut label = Plaque {
                about: "entity minecraft:bee".into(),
                title,
                line: None,
            };
            assert!(gaze.step(0., Some(&label)).is_none());
            assert!(gaze.step(0.1, Some(&label)).is_none());
            gaze.step(t::LOOK, Some(&label)).unwrap();
            label.title = Title::Name("Bee".into());
            assert_eq!(gaze.step(0.1, Some(&label)).unwrap().learned, Some(0.));
            gaze.clear();
            assert!(gaze.step(0.1, None).is_none());
        }
    }
}
