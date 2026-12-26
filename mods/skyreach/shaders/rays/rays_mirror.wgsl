// Whether rays do the reflections on rock, ice and crystals, so that nobody does them twice.

override traced_mirrors: bool = true;

fn rays_mirror() -> bool {
    return traced_mirrors && frame.has_ray_tracing == 1u;
}
