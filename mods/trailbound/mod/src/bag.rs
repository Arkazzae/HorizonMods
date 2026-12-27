#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bag {
    Travel,
    Fur,
    /// Four places side by side.
    Quilt,
}

impl Bag {
    pub const ALL: [Self; 3] = [Self::Travel, Self::Fur, Self::Quilt];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Travel => "travel_sleeping_bag",
            Self::Fur => "fur_sleeping_bag",
            Self::Quilt => "crew_quilt",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|bag| bag.id() == id)
    }
}

/// Where the four places of a quilt have their feet when it is unrolled at `at` with the heads towards `ahead`, a step
/// along x or z. The clicked place is the second, so the quilt lies around whoever unrolls it.
pub fn places(at: [i32; 3], ahead: [i32; 3]) -> [[i32; 3]; 4] {
    // to the right of somebody who looks ahead
    let right = [-ahead[2], ahead[0]];
    std::array::from_fn(|i| first(at, right, i as i32 - 1))
}

fn first([x, y, z]: [i32; 3], [dx, dz]: [i32; 2], by: i32) -> [i32; 3] {
    [x + dx * by, y, z + dz * by]
}

/// The feet of all four places, from the feet of one of them.
pub fn whole(at: [i32; 3], ahead: [i32; 3], place: i32) -> [[i32; 3]; 4] {
    places(first(at, [-ahead[2], ahead[0]], 1 - place), ahead)
}

/* ---------- The respawn point before a bag ---------- */

/// A respawn point: where, and which way one looks there.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub dimension: String,
    pub at: [i32; 3],
    pub yaw: f32,
    pub forced: bool,
}

/// Somebody wakes up at a bag as long as it lies there. `before` is what they had until then.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub player: u128,
    pub dimension: String,
    /// The block with the head.
    pub at: [i32; 3],
    pub before: Option<Point>,
    /// The bag went while they weren't here. They learn it when they come back.
    pub gone: bool,
}

/// One line each: player, dimension, x y z, and the same with yaw and `forced` for the point before, or `-`.
/// Then a `!` when the bag is gone.
pub fn encode(all: &[Claim]) -> String {
    let line = |claim: &Claim| {
        let [x, y, z] = claim.at;
        let before = claim.before.as_ref().map_or_else(
            || "-".to_owned(),
            |Point {
                 dimension,
                 at: [x, y, z],
                 yaw,
                 forced,
             }| { format!("{dimension} {x} {y} {z} {yaw} {}", u8::from(*forced)) },
        );
        let gone = if claim.gone { " !" } else { "" };
        format!(
            "{:032x} {} {x} {y} {z} {before}{gone}\n",
            claim.player, claim.dimension
        )
    };
    all.iter().map(line).collect()
}

/// Leaves out every line it doesn't understand.
pub fn decode(text: &str) -> Vec<Claim> {
    fn place<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<[i32; 3]> {
        Some([
            words.next()?.parse().ok()?,
            words.next()?.parse().ok()?,
            words.next()?.parse().ok()?,
        ])
    }
    let line = |line: &str| {
        let mut words = line.split_whitespace();
        let player = u128::from_str_radix(words.next()?, 16).ok()?;
        let (dimension, at) = (words.next()?.to_owned(), place(&mut words)?);
        let before = match words.next()? {
            "-" => None,
            dimension => Some(Point {
                dimension: dimension.to_owned(),
                at: place(&mut words)?,
                yaw: words.next()?.parse().ok()?,
                forced: words.next()? == "1",
            }),
        };
        Some(Claim {
            player,
            dimension,
            at,
            before,
            gone: words.next() == Some("!"),
        })
    };
    text.lines().filter_map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quilt_reassembles_from_every_place_and_direction() {
        let origin = [-1, 64, 15];
        for ahead in [[0, 0, -1], [0, 0, 1], [1, 0, 0], [-1, 0, 0]] {
            let footprint = places(origin, ahead);
            assert_eq!(footprint[1], origin);
            for (i, pos) in footprint.into_iter().enumerate() {
                assert_eq!(whole(pos, ahead, i as i32), footprint);
            }
        }
    }

    #[test]
    fn respawn_round_trip_keeps_the_previous_bed() {
        let claim = Claim {
            player: u128::MAX,
            at: [8, 63, 24],
            dimension: "minecraft:overworld".into(),
            gone: true,
            before: Some(Point {
                dimension: "minecraft:overworld".into(),
                at: [20, 72, -1748],
                yaw: 37.5,
                forced: false,
            }),
        };
        let claims = vec![claim];
        assert_eq!(decode(&encode(&claims)), claims);
    }
}
