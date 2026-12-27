//! Corners: the rope lies on an edge it is drawn against and comes off it again.

use super::{Grapple, Space};
use crate::maths::{Vec3, add, length, scale, sub, unit};

/// More corners than this and the rope goes straight through the rest.
const MOST: usize = 8;
/// How far from the edge the rope lies.
const OFF: f64 = 0.05;
/// Corners closer than this to each other are one.
const APART: f64 = 0.15;

fn between(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    add(a, scale(sub(b, a), t))
}

impl Grapple {
    /// Rope that lies between the hook and the last corner.
    pub fn wound(&self) -> f64 {
        self.pins.windows(2).map(|p| length(sub(p[1], p[0]))).sum()
    }

    /// Takes the rope off corners the hand came back around and lays it on those it went around.
    pub(super) fn follow_corners(&mut self, hand: Vec3, space: &impl Space) {
        let blocked = |pin: Vec3, hand: Vec3| space.clip(hand, pin);
        while let [.., before, corner] = self.pins[..] {
            let off = [1.0, 0.75, 0.5, 0.25]
                .iter()
                .all(|t| blocked(before, between(corner, hand, *t)).is_none());
            if !off {
                break;
            }
            self.pins.pop();
        }
        for _ in 0..4 {
            let Some(&pin) = self.pins.last() else { return };
            if blocked(pin, hand).is_none() {
                self.clear = hand;
                return;
            }
            if self.pins.len() > MOST || blocked(pin, self.clear).is_some() {
                return;
            }
            // the last place from which the hand saw the pin: there the rope just touches the edge
            let (mut sees, mut hidden) = (self.clear, hand);
            for _ in 0..12 {
                let middle = between(sees, hidden, 0.5);
                if blocked(pin, middle).is_none() {
                    sees = middle
                } else {
                    hidden = middle
                }
            }
            let Some(hit) = blocked(pin, hidden) else {
                return;
            };
            let t = length(sub(hit, hidden)) / length(sub(pin, hidden)).max(1e-9);
            let beside = between(sees, pin, t);
            let mut corner = add(beside, scale(unit(sub(beside, hit)), OFF));
            if blocked(pin, corner).is_some() {
                corner = beside;
            }
            if length(sub(corner, pin)) < APART || length(sub(corner, hand)) < APART {
                return;
            }
            self.pins.push(corner);
            self.clear = sees;
        }
    }
}
