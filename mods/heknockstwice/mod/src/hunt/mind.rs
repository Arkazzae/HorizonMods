//! Navigation only gets observations. In particular a lost target has no live coordinates.
use super::Point;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Observe,
    Stalk,
    Visit,
    Circle,
    Hide,
    Feint,
    Ambush,
    Chase,
    Investigate,
    Search,
    Retreat,
}
use Phase::*;

pub struct Mind {
    pub phase: Phase,
    pub since: i64,
    pub last: Point,
    pub goal: Option<Point>,
    pub corner: Option<Point>,
    pub seen: i64,
    pub side: f64,
    pub spotted: Option<i64>,
    pub dangerous: bool,
    pub until: i64,
    pub strike: bool,
    last_noise: i64,
    failures: u8,
}

pub fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2]).hypot(a[1] - b[1])
}

pub fn hearing(speed: f64, quiet: bool, sprint: bool, grounded: bool) -> f64 {
    if quiet || !grounded || speed < 0.035 {
        0.
    } else if sprint || speed > 0.24 {
        15.
    } else {
        6.
    }
}
pub fn sight(distance: f64, light: i32, quiet: bool, pursuit: bool) -> bool {
    let range = if quiet {
        5. + f64::from(light) * 1.3
    } else {
        23. + f64::from(light)
    };
    distance <= range + if pursuit { 4. } else { 0. }
}

impl Mind {
    pub fn new(phase: Phase, last: Point, now: i64, side: f64) -> Self {
        let dangerous = matches!(phase, Chase | Ambush | Feint);
        Self {
            phase,
            since: now,
            last,
            goal: None,
            corner: None,
            seen: now,
            side,
            spotted: None,
            dangerous,
            until: now
                + if dangerous {
                    if phase == Chase { 420 } else { 640 }
                } else {
                    480
                },
            strike: false,
            last_noise: now - 20,
            failures: 0,
        }
    }
    /// Whether it runs after somebody or looks for them.
    pub fn pursues(&self) -> bool {
        matches!(self.phase, Chase | Investigate | Search)
    }
    pub fn enter(&mut self, phase: Phase, now: i64) {
        self.phase = phase;
        self.goal = None;
        self.corner = None;
        self.since = now;
        self.spotted = None;
        self.failures = 0;
    }
    pub fn mining(&mut self, now: i64, at: Point, source: Point) {
        if self.dangerous
            && self.seen < now - 2
            && distance(source, at) < 16.
            && matches!(self.phase, Chase | Search | Investigate)
            && now - self.last_noise >= 16
        {
            self.last = source;
            self.last_noise = now;
            self.enter(Investigate, now);
        }
    }
    pub fn path(&mut self, ok: bool, now: i64) {
        if ok {
            self.failures = 0;
            return;
        }
        self.failures += 1;
        if self.failures >= 3 {
            self.side = -self.side;
            self.goal = None;
            self.failures = 0;
            match self.phase {
                Circle | Hide | Stalk => self.enter(Retreat, now),
                Chase | Investigate => self.enter(Search, now),
                _ => {}
            }
        }
    }
    pub fn tick(
        &mut self,
        now: i64,
        at: Point,
        visible: Option<Point>,
        noise: Option<Point>,
        watched: bool,
    ) -> bool {
        let elapsed = now - self.since;
        self.strike = false;
        if self.phase == Retreat {
            return elapsed < 120 && (elapsed < 22 || watched);
        }
        if now >= self.until {
            self.enter(Retreat, now);
            return true;
        }
        if watched {
            self.spotted.get_or_insert(now);
        } else {
            self.spotted = None;
        }
        let noticed = self.spotted.map_or(0, |t| now - t);
        if let Some(pos) = visible {
            self.last = pos;
            self.seen = now;
        } else if let Some(sound) = noise
            && now - self.last_noise >= 16
            && self.dangerous
        {
            self.last = sound.map(|v| v.floor() + 0.5);
            self.last_noise = now;
            if matches!(self.phase, Search | Chase) {
                self.enter(Investigate, now);
            }
        }
        let elapsed = now - self.since;
        let d = distance(at, self.last);
        let lost = now - self.seen;
        if self.phase == Circle && self.corner.is_some() && self.arrived(at) {
            self.goal = self.corner.take();
        }
        let next = match self.phase {
            Observe if noticed >= 54 || d < 8. => Hide,
            Observe if elapsed >= 110 => Stalk,
            Stalk if noticed >= 10 || d < 9. || elapsed > 170 => Hide,
            Visit if elapsed >= 140 => Circle,
            Circle if elapsed >= 260 || self.arrived(at) => Retreat,
            Hide if elapsed >= 90 || self.arrived(at) => Retreat,
            Feint if elapsed >= 56 || self.arrived(at) => Ambush,
            Ambush if elapsed >= 45 && visible.is_some() && (d < 8. || noticed >= 30) => Chase,
            Ambush if elapsed >= 215 => Retreat,
            Chase if lost > 24 => Investigate,
            Investigate | Search if visible.is_some() && self.dangerous => Chase,
            Investigate if d < 1.6 || elapsed >= 68 => Search,
            Search if elapsed >= 112 => Retreat,
            _ => self.phase,
        };
        if next != self.phase {
            if next == Chase {
                self.until = self.until.min(now + 420);
            }
            // Finish walking behind the house instead of picking an unrelated
            // escape direction the instant the window falls out of view.
            let finish = self.phase == Circle && next == Retreat && !watched && self.arrived(at);
            let goal = self.goal;
            self.enter(next, now);
            if finish {
                self.goal = goal;
            }
        }
        self.strike = self.phase == Chase && now - self.since >= 15 && visible.is_some();
        true
    }
    fn arrived(&self, at: Point) -> bool {
        // Switch legs while the vanilla navigator still has forward momentum.
        let radius = if self.phase == Circle { 2.15 } else { 1.4 };
        self.goal.is_some_and(|p| distance(p, at) < radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Point = [0., 0., 0.];
    const B: Point = [10., 0., 0.];
    #[test]
    fn breaking_sight_leaves_only_a_last_position() {
        let mut m = Mind::new(Chase, B, 0, 1.);
        for t in 0..=270 {
            m.tick(t, A, None, None, false);
            assert_eq!(m.last, B);
            assert!(!m.strike);
            match t {
                25 => assert_eq!(m.phase, Investigate),
                95 => assert_eq!(m.phase, Search),
                220 => assert_eq!(m.phase, Retreat),
                _ => {}
            }
        }
        assert!(!m.tick(271, A, Some(A), None, false));
    }
    #[test]
    fn noise_is_a_clue_and_never_permission_to_grab() {
        let mut m = Mind::new(Chase, B, 0, 1.);
        m.tick(40, A, None, Some([3.17, 0., 4.22]), false);
        assert_eq!(m.last, [3.5, 0.5, 4.5]);
        assert!(!m.strike);
        m.tick(41, A, None, Some(A), false);
        assert_eq!(m.last, [3.5, 0.5, 4.5]);
        m.tick(50, A, Some(A), None, false);
        assert_eq!(m.phase, Chase);
        assert!(!m.strike);
        m.tick(66, A, Some(A), None, false);
        assert!(m.strike);
        assert_eq!(hearing(0.1, true, false, true), 0.);
        assert!(hearing(0.29, false, true, true) > 10.);
        assert!(!sight(11., 0, true, true));
        assert!(sight(11., 12, true, true));
    }
    #[test]
    fn mining_redirects_a_search_but_not_an_observer() {
        let mut m = Mind::new(Chase, B, 0, 1.);
        m.tick(40, A, None, None, false);
        let source = [3.5, 1.5, 2.5];
        m.mining(50, A, source);
        assert_eq!(m.last, source);
        m.enter(Retreat, 60);
        m.mining(90, A, B);
        assert_eq!(m.last, source);
        let mut watch = Mind::new(Observe, B, 0, 1.);
        watch.mining(90, A, source);
        assert_eq!(watch.last, B);
    }
    #[test]
    fn a_window_route_commits_to_one_side_until_past_the_corner() {
        let mut m = Mind::new(Circle, A, 0, 1.);
        m.goal = Some([8., 0., 0.]);
        m.corner = Some([8., 0., -5.]);
        m.tick(72, [4., 0., 0.], Some([-6., 0., 0.]), None, false);
        assert_eq!(m.goal, Some([8., 0., 0.]));
        m.tick(96, [6.1, 0., 0.], None, None, false);
        assert_eq!(m.phase, Circle);
        assert_eq!(m.goal, Some([8., 0., -5.]));
        m.tick(161, [8., 0., -3.1], None, None, false);
        assert_eq!(m.phase, Retreat);
    }
    #[test]
    fn a_visit_never_turns_into_a_hunt() {
        for phase in [Visit, Observe, Stalk] {
            let mut m = Mind::new(phase, B, 0, 1.);
            let end = (0..700).find(|&t| {
                let done = !m.tick(t, A, Some(A), Some(A), true);
                assert!(!m.strike);
                done
            });
            assert!(end.is_some());
        }
    }
    #[test]
    fn a_lure_has_a_hard_deadline_even_in_full_view() {
        let mut m = Mind::new(Ambush, A, 0, 1.);
        for t in 0..=640 {
            m.tick(t, A, Some(A), None, true);
            if t == 99 {
                assert!(m.strike);
            }
        }
        assert_eq!(m.phase, Retreat);
        assert!(!m.strike);
    }
}
