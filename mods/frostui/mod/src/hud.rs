use crate::{layout, screen};
use mod_api::*;

fn place(at: u16, travel: u16, available: i32) -> i32 {
    (at as f32 / travel as f32 * available.max(0) as f32).round() as i32
}

pub fn chat(e: &mut CustomizeChatOverlayEvent) {
    if e.focused {
        return;
    }
    if let Some(w) = layout::current().hud.iter().find(|w| w.id == "chat") {
        // Focused chat uses the original origin for correct text hit tests.
        if w.x != 0 {
            e.x = place(w.x, 280, e.gui_width - 200)
        }
        if w.y != 192 {
            e.y = 38 + place(w.y, 232, e.gui_height - 38)
        }
    }
}

pub fn boss(h: &dyn ClientHost, e: &mut CustomizeBossEventProgressEvent<'_>) -> Flow {
    if let Some(w) = layout::current().hud.iter().find(|w| w.id == "boss") {
        if !w.visible {
            return Flow::Cancel;
        }
        if let (Some([width, height]), Some(scale)) = (h.window_size(), h.gui_scale()) {
            let unit = scale.max(1);
            if w.x != 149 {
                e.x = place(w.x, 298, width.div_ceil(unit) as i32 - 182)
            }
            if w.y != 2 {
                e.y = (e.y - 2 + place(w.y, 255, height.div_ceil(unit) as i32 - 15))
                    .min(height.div_ceil(unit) as i32 - 5)
            }
        }
    }
    Flow::Continue
}

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    let Some(player) = host.local_player() else {
        return;
    };
    for w in layout::current().hud.iter().filter(|w| w.visible) {
        match w.id.as_str() {
            "coords" => {
                if let Some([x, y, z]) = player.entity().position(host) {
                    let label = format!(
                        "X {}  Y {}  Z {}",
                        x.floor() as i32,
                        y.floor() as i32,
                        z.floor() as i32
                    );
                    screen::text(d, w, &label)
                }
            }
            "clock" => {
                if let Some(tick) = player.entity().level(host).and_then(|l| l.day_time(host)) {
                    let minutes = (tick.rem_euclid(24000) + 6000) % 24000 * 60 / 1000;
                    screen::text(d, w, &format!("{:02}:{:02}", minutes / 60, minutes % 60))
                }
            }
            id if id.starts_with("text-") || w.image_slot().is_some() => {
                screen::text(d, w, &w.localized(host));
            }
            _ => {}
        }
    }
}
