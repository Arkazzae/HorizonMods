use mod_api::*;
use std::sync::Mutex;

pub const MODEL: &str = "christmasfriends:gear/centipede_boot";
static BOOT: Mutex<Option<ModelRef>> = Mutex::new(None);

pub fn load(host: &dyn ClientHost) {
    let model = Identifier::parse(MODEL)
        .ok()
        .and_then(|id| host.render_assets().model(&id).ok());
    *BOOT.lock().unwrap() = model;
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderPlayerPostEvent<'_>) {
    let Some(player) = host.entity(event.player.id) else {
        return;
    };
    if !crate::field::wearing_boots(host, player) {
        return;
    }
    let Some(boot) = *BOOT.lock().unwrap() else {
        return;
    };
    let draw = &mut *event.draw;
    for part in [HumanoidPart::LeftLeg, HumanoidPart::RightLeg] {
        let Some(p) = event
            .parts
            .and_then(|parts| parts.get(part))
            .map(|l| l.pose)
        else {
            continue;
        };
        // Rotate around the animated hip. The model origin sits at the sole.
        draw.push();
        draw.translate([
            (p.x + p.x.signum() * 0.39) / 16.,
            (24. - p.y) / 16.,
            -p.z / 16.,
        ]);
        for (axis, angle) in [
            ([0., 0., 1.], -p.z_rot),
            ([0., 1., 0.], -p.y_rot),
            ([1., 0., 0.], p.x_rot),
        ] {
            draw.rotate_about(axis, angle.to_degrees(), [0.; 3]);
        }
        draw.translate([-0.5, -0.75, -0.5]);
        let _ = draw.model(boot, 0xffffffff);
        draw.pop();
    }
}
