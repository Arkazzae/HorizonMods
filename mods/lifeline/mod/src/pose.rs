const BACK_TO_WALL: f64 = 0.29;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pose {
    #[default]
    Back,
    /// On the belly, one arm stretched out.
    Reaching,
    /// Arms and legs every which way.
    Sprawled,
    /// On the side with the knees up, against the cold.
    Curled,
    /// The back against a wall.
    Seated,
    /// Bent over with the head in the hands.
    Kneeling,
    /// Under water, the arms up.
    Drifting,
}

impl Pose {
    pub const ALL: [Self; 7] = [
        Self::Back,
        Self::Reaching,
        Self::Sprawled,
        Self::Curled,
        Self::Seated,
        Self::Kneeling,
        Self::Drifting,
    ];

    /// Persistent pose ID.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Back => "on_back",
            Self::Reaching => "reaching",
            Self::Sprawled => "sprawled",
            Self::Curled => "curled",
            Self::Seated => "seated",
            Self::Kneeling => "kneeling",
            Self::Drifting => "drifting",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pose| pose.id() == id)
    }

    /// What somebody died of, by the name of the damage. `wall` is whether there is one to lean on.
    pub fn of(damage: &str, wall: bool, roll: u64) -> Self {
        let id = damage.split_once(':').map_or(damage, |(_, id)| id);
        let (alone, leans): (&[Self], bool) = match id {
            "drown" => (&[Self::Drifting], false),
            "fall" | "fly_into_wall" | "stalagmite" | "falling_stalactite" | "falling_block"
            | "falling_anvil" | "lightning_bolt" | "mace_smash" | "ender_pearl" => {
                (&[Self::Sprawled], false)
            }
            _ if id.contains("explosion") || id.contains("firework") => (&[Self::Sprawled], false),
            "cold" | "freeze" | "starve" => (&[Self::Curled], true),
            "corruption" | "pressure" | "magic" | "indirect_magic" | "wither" | "wither_skull"
            | "sonic_boom" | "dragon_breath" => (&[Self::Kneeling], false),
            "lava" | "in_fire" | "on_fire" | "hot_floor" | "campfire" => (&[Self::Reaching], false),
            _ => (&[Self::Back, Self::Reaching], true),
        };
        if leans && wall && roll % 100 < 65 {
            Self::Seated
        } else {
            alone[(roll as usize / 100) % alone.len()]
        }
    }

    /// How it looks where it lies now: only under water do the arms stay up.
    pub const fn shown(self, under_water: bool) -> Self {
        match self {
            Self::Drifting if !under_water => Self::Sprawled,
            pose => pose,
        }
    }
}

/// Where somebody sits who leans on the wall in the next block towards `wall` (one step along x or z), and which way
/// they face.
pub fn against(at: [f64; 3], wall: [i32; 2]) -> ([f64; 3], f32) {
    let to = |v: f64, step: i32| match step {
        0 => v,
        1.. => v.floor() + 1.0 - BACK_TO_WALL,
        _ => v.floor() + BACK_TO_WALL,
    };
    let yaw = f64::from(wall[0]).atan2(f64::from(-wall[1])).to_degrees() as f32;
    ([to(at[0], wall[0]), at[1], to(at[2], wall[1])], yaw)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cause_and_wall_determine_the_pose() {
        for (cause, pose) in [
            ("minecraft:drown", Pose::Drifting),
            ("fall", Pose::Sprawled),
            ("mod:explosion", Pose::Sprawled),
            ("mod:cold", Pose::Curled),
            ("magic", Pose::Kneeling),
            ("lava", Pose::Reaching),
            ("arrow", Pose::Back),
        ] {
            assert_eq!(Pose::of(cause, false, 0), pose);
        }
        assert_eq!(Pose::of("arrow", true, 0), Pose::Seated);
        assert_eq!(Pose::of("arrow", true, 199), Pose::Reaching);
        assert_eq!(Pose::of("lava", true, 0), Pose::Reaching);
        assert_eq!(Pose::Drifting.shown(false), Pose::Sprawled);
        for pose in Pose::ALL {
            assert_eq!(Pose::from_id(pose.id()), Some(pose));
        }
    }
    #[test]
    fn who_leans_on_a_wall_faces_away_from_it() {
        let at = [10.4, 64.0, -3.6];
        // a wall to the north: they look south, their back right by it
        assert_eq!(
            against(at, [0, -1]),
            ([10.4, 64.0, -4.0 + BACK_TO_WALL], 0.0)
        );
        let (east, yaw) = against(at, [1, 0]);
        assert_eq!((east[0], yaw), (11.0 - BACK_TO_WALL, 90.0));
        assert_eq!(against(at, [-1, 0]).1, -90.0);
        assert_eq!(against(at, [0, 1]).1.abs(), 180.0);
    }
}
