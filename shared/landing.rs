//! Where a teleport can put a player down. Shared by Essentials and Trailbound.
use mod_api::StateCollision;

pub fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}
/// How high feet stand in a block, or None where nobody can arrive.
pub fn landing_offset(
    feet: &str,
    collision: impl FnOnce() -> Option<StateCollision>,
    air_above: impl Fn(i32) -> bool,
) -> Option<f64> {
    let height = match feet {
        id if is_air(id) => 0.0,
        "minecraft:snow" => {
            // The first layer has no collision. Use the actual surface for deeper snow.
            let StateCollision::Fixed(boxes) = collision()? else {
                return None;
            };
            match boxes.as_slice() {
                [] => 0.0,
                &[[0.0, 0.0, 0.0, 1.0, top, 1.0]] if (0.0..1.0).contains(&top) => top,
                _ => return None,
            }
        }
        _ => return None,
    };
    // Two clear blocks measured from raised feet also reach into the next cell.
    (air_above(1) && (height == 0.0 || air_above(2))).then_some(height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_follows_snow_collision_and_keeps_two_blocks_clear() {
        let snow = "minecraft:snow";
        let dusting = || Some(StateCollision::Fixed(vec![]));
        let three_layers = || Some(StateCollision::Fixed(vec![[0.0, 0.0, 0.0, 1.0, 0.25, 1.0]]));
        assert_eq!(landing_offset(snow, dusting, |dy| dy == 1), Some(0.0));
        assert_eq!(landing_offset(snow, three_layers, |_| true), Some(0.25));
        assert_eq!(landing_offset(snow, three_layers, |dy| dy == 1), None);
        assert_eq!(landing_offset(snow, three_layers, |dy| dy == 2), None);
        for id in ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"] {
            assert_eq!(landing_offset(id, || None, |dy| dy == 1), Some(0.0));
            assert_eq!(landing_offset(id, || None, |_| false), None);
        }
    }

    #[test]
    fn landing_rejects_other_blocks_and_uncertain_snow_shapes() {
        for id in ["minecraft:powder_snow", "minecraft:lava", "other:snow"] {
            assert_eq!(
                landing_offset(id, || Some(StateCollision::Fixed(vec![])), |_| true),
                None
            );
        }
        for shape in [
            None,
            Some(StateCollision::Positional),
            Some(StateCollision::Contextual(vec![])),
            Some(StateCollision::Fixed(vec![[0.0, 0.0, 0.0, 0.5, 0.25, 1.0]])),
        ] {
            assert_eq!(landing_offset("minecraft:snow", || shape, |_| true), None);
        }
    }
}
