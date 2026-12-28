//! Horizon splits the frame after the HUD, before it draws inventory slots
//! and tooltips. Request its background pass without changing game options.
use mod_api::{ClientHost, MenuBackgroundEvent};

pub(super) fn inventory(host: &dyn ClientHost, event: &mut MenuBackgroundEvent<'_>, strength: u8) {
    if strength == 0 {
        return;
    }
    if let Some(screen) = host.current_screen()
        && let Some(radius) = radius(&screen.id, screen.menu.as_deref(), strength)
    {
        *event.radius = Some(radius);
    }
}

fn radius(screen: &str, menu: Option<&str>, strength: u8) -> Option<f32> {
    // Chests, workstations and mod containers also report "inventory".
    (strength > 0 && menu.is_none() && matches!(screen, "inventory" | "creative"))
        .then(|| f32::from(strength.min(10)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_player_inventory_and_creative_receive_a_radius() {
        for id in ["inventory", "creative"] {
            assert_eq!(radius(id, None, 6), Some(6.0));
            assert_eq!(radius(id, None, 0), None);
            assert_eq!(radius(id, None, 255), Some(10.0));
        }
        for menu in [
            "minecraft:generic_9x3",
            "minecraft:furnace",
            "foodandfestivities:pot",
        ] {
            assert_eq!(radius("inventory", Some(menu), 5), None);
        }
        for id in ["title", "paused", "options", "chat", "mod"] {
            assert_eq!(radius(id, None, 7), None);
        }
    }
}
