// Quantise to eight chunks and wait ten seconds before shrinking the tile set.
// A brief shower should not evict tiles that will have to be generated again.
#[derive(Default)]
pub struct Sight {
    chunks: u32,
    dimension: String,
    smaller_for: u16,
    travel: Option<Travel>,
    near: u32,
}

#[derive(Default)]
struct Travel {
    anchor: Option<[f64; 2]>,
    heading: Option<f32>,
}

impl Travel {
    fn advance(&mut self, here: [f64; 2]) -> Option<f32> {
        let [x, z] = *self.anchor.get_or_insert(here);
        let (dx, dz) = (here[0] - x, here[1] - z);
        let distance2 = dx * dx + dz * dz;
        // A short stride establishes the first heading. Later turns need
        // sustained travel, so sidesteps and looking around don't churn tiles.
        let stride = if self.heading.is_some() { 5.0 } else { 2.0 };
        if distance2 < stride * stride {
            return self.heading;
        }
        self.anchor = Some(here);
        if !distance2.is_finite() || distance2 > 32.0 * 32.0 {
            self.heading = None;
            return None;
        }
        let yaw = (-dx).atan2(dz).to_degrees() as f32;
        // Hold the 15-degree sector across its boundary. The 18-degree
        // half-angle still covers the route at the edge of this dead band.
        if let Some(old) = self.heading
            && ((yaw - old + 180.).rem_euclid(360.) - 180.).abs() < 12.
        {
            return self.heading;
        }
        self.heading = Some((yaw / 15.).round() * 15.);
        self.heading
    }
}

impl Sight {
    fn set_travel(&mut self, enabled: bool) {
        if enabled {
            self.travel.get_or_insert_with(Travel::default);
        } else {
            self.travel = None;
        }
    }

    pub fn approach(
        &mut self,
        here: [f64; 2],
        chunks: u32,
        near: u32,
        reduced: bool,
    ) -> Option<f32> {
        self.near = if chunks > near { near } else { 0 };
        let travel = self.travel.as_mut()?;
        // The standard planner already keeps individual blocks out to 16 chunks.
        if reduced || chunks <= near.max(16) {
            *travel = Travel::default();
            return None;
        }
        travel.advance(here)
    }

    // Overworld row 7.z is negative on a frame carrying a strike. Leave
    // the sign intact and add the full-detail radius in chunks.
    pub fn send_radius(&self, word: &mut f32) {
        if self.near > 0 && (*word == 0. || *word == -64012.) {
            *word = (64012. + self.near as f32).copysign(*word);
        }
    }

    fn manual(&mut self) {
        self.chunks = 0;
        self.smaller_for = 0;
    }

    pub fn update(
        &mut self,
        dimension: &str,
        weather: Option<(f32, f32)>,
        adaptive: bool,
        travel: bool,
    ) {
        // A portal switches tile sources. The old world's shrink delay no
        // longer protects any tiles, even between two custom dimensions.
        if self.dimension != dimension {
            *self = Self::default();
            self.dimension.push_str(dimension);
        }
        self.set_travel(travel);
        if !adaptive {
            self.manual();
            return;
        }
        let (rain, thunder) = match dimension {
            "minecraft:the_nether" | "minecraft:the_end" => (0., 0.),
            _ => weather.unwrap_or_default(),
        };
        let blocks = 1536. / (1. + rain + 5. * thunder);
        let wanted = ((blocks / 128.).ceil() as u32).clamp(2, 12) * 8;
        if wanted >= self.chunks || self.smaller_for >= 200 {
            self.chunks = wanted;
            self.smaller_for = 0;
        } else {
            self.smaller_for += 1;
        }
    }
    pub fn distance(&self, slider: u32, offer: Option<u32>) -> u32 {
        if self.chunks == 0 {
            return slider;
        }
        let cap = if slider == 0 { self.chunks } else { slider };
        self.chunks.min(cap).min(offer.unwrap_or(u32::MAX))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Sight {
        fn step(&mut self, dimension: &str, weather: Option<(f32, f32)>) {
            self.update(dimension, weather, true, true);
        }
    }

    #[test]
    fn grass_transition_tracks_the_real_boundary_even_on_a_lightning_frame() {
        let mut sight = Sight::default();
        sight.update("minecraft:overworld", None, false, false);
        assert_eq!(sight.distance(44, None), 44);
        sight.approach([0., 0.], 44, 10, true);
        let mut word = 0.;
        sight.send_radius(&mut word);
        assert_eq!(word, 64022.);
        word = -64012.;
        sight.send_radius(&mut word);
        assert_eq!(word, -64022.);
        sight.approach([0., 0.], 8, 10, false);
        word = 0.;
        sight.send_radius(&mut word);
        assert_eq!(word, 0.);
    }

    #[test]
    fn normal_travel_keeps_the_same_detail_plan_at_starts_and_turns() {
        let mut sight = Sight::default();
        for here in [[0., 0.], [3., 0.], [8., 0.], [8., -9.], [8., 0.]] {
            sight.update("minecraft:overworld", None, true, false);
            assert_eq!(sight.approach(here, 96, 6, false), None);
            assert_eq!(sight.distance(8192, None), 96);
            let mut word = 0.;
            sight.send_radius(&mut word);
            assert_eq!(word, 64018.);
        }
    }

    #[test]
    fn a_stride_refines_ahead_and_holds_while_looking_around() {
        let mut travel = Travel::default();
        assert_eq!(travel.advance([0., 0.]), None);
        assert_eq!(travel.advance([0., 1.]), None);
        assert_eq!(travel.advance([0., 2.]), Some(0.));
        assert_eq!(travel.advance([0., 2.]), Some(0.));
        assert_eq!(travel.advance([1., 7.]), Some(0.));
        assert_eq!(travel.advance([3., 7.]), Some(0.));
        assert_eq!(travel.advance([6., 7.]), Some(-90.));
        assert_eq!(travel.advance([120., 7.]), None);
    }

    #[test]
    fn walking_north_across_the_yaw_wrap_keeps_the_same_tiles() {
        let mut travel = Travel::default();
        travel.advance([0., 0.]);
        let north = travel.advance([0.1, -6.]);
        assert_eq!(north, Some(-180.));
        assert_eq!(travel.advance([-0.8, -12.]), north);
    }

    #[test]
    fn travel_respects_graphics_limits_and_forgets_the_old_world() {
        let mut sight = Sight::default();
        sight.step("minecraft:overworld", None);
        sight.set_travel(true);
        assert_eq!(sight.approach([0., 0.], 96, 10, false), None);
        assert_eq!(sight.approach([2., 0.], 96, 10, false), Some(-90.));
        assert_eq!(sight.approach([5., 0.], 96, 10, true), None);
        assert_eq!(sight.approach([6., 0.], 16, 10, false), None);
        assert_eq!(sight.approach([8., 0.], 96, 10, false), None);
        assert_eq!(sight.approach([12., 0.], 96, 10, false), Some(-90.));
        sight.step("minecraft:the_end", None);
        sight.set_travel(true);
        assert_eq!(sight.approach([14., 0.], 96, 10, false), None);
        sight.set_travel(false);
        assert_eq!(sight.approach([19., 0.], 96, 10, false), None);
    }

    #[test]
    fn respects_server_and_manual_limits() {
        let mut sight = Sight::default();
        assert_eq!(sight.distance(0, None), 0);
        sight.step("minecraft:overworld", Some((0., 0.)));
        assert_eq!(sight.distance(0, None), 96);
        assert_eq!(sight.distance(32, Some(48)), 32);
        assert_eq!(sight.distance(0, Some(16)), 16);
    }
    #[test]
    fn a_brief_storm_does_not_evict_tiles() {
        let mut sight = Sight::default();
        sight.step("minecraft:overworld", Some((0., 0.)));
        for _ in 0..200 {
            sight.step("minecraft:overworld", Some((1., 1.)));
        }
        assert_eq!(sight.chunks, 96);
        sight.step("minecraft:overworld", Some((1., 1.)));
        assert_eq!(sight.chunks, 16);
        sight.step("minecraft:overworld", Some((0., 0.)));
        assert_eq!(sight.chunks, 96);
    }

    #[test]
    fn dry_dimensions_ignore_weather_from_the_previous_world() {
        let mut sight = Sight::default();
        for id in ["minecraft:the_nether", "minecraft:the_end"] {
            sight.step(id, Some((1., 1.)));
            assert_eq!(sight.distance(0, None), 96);
            assert_eq!(sight.distance(48, Some(32)), 32);
        }
    }

    #[test]
    fn changing_dimensions_applies_local_weather_immediately() {
        let mut sight = Sight::default();
        sight.step("test:pocket", None);
        assert_eq!(sight.distance(0, None), 96);
        sight.step("test:storm", Some((1., 1.)));
        assert_eq!(sight.distance(0, None), 16);
        sight.step("minecraft:the_end", None);
        sight.step("minecraft:overworld", Some((1., 0.)));
        assert_eq!(sight.distance(0, None), 48);
    }
}
