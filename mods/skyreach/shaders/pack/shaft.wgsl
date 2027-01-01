// Daylight that comes down through fulgurite. Its colour follows the sun outside without steps, whatever hour the blocks
// are set to.

// The pack lights these by itself (rays/lamp_rays.wgsl), as one tall and wide source and not as a row of lamps.
fn is_shaft(material: u32) -> bool {
    return material >= M_SHAFT && material <= M_FULGURITE_FLASH;
}

const FLASH_IN_SHAFT: vec4<f32> = vec4<f32>(0.86, 0.93, 1.0, 1.15);

// The same light on its way over mirrors, and what a sender throws.
fn is_beam(material: u32) -> bool {
    return material >= M_BEAM && material <= M_BEAM_SIGNAL;
}

// The colour, and how strong it is next to noon.
fn shaft_daylight(flash: bool) -> vec4<f32> {
    if flash { return FLASH_IN_SHAFT; }
    return climate[C_SHAFT_DAY];
}
