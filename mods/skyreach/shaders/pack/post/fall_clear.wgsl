// The material pass has finished reading the previous frame.
fn compute(input: ComputeInput) {
    let cell = input.cell.x + input.cell.y * 128u;
    atomicStore(&lamp_seen[FALL_POOL + cell], 0u);
    atomicStore(&lamp_seen[TURN_GRID + cell], 0u);
    atomicStore(&lamp_seen[TURN_GRID + cell + FALL_AREA], 0u);
    atomicStore(&lamp_seen[TURN_Z + cell], 0u);
    atomicStore(&lamp_seen[TURN_Z + cell + FALL_AREA], 0u);
    if cell < 6u { atomicStore(&lamp_seen[FALL_BOUNDS + cell], 0u); }
    atomicStore(&lamp_seen[FALL_GRID + cell], 0u);
    atomicStore(&lamp_seen[FALL_GRID + cell + FALL_AREA], 0u);
    atomicStore(&lamp_seen[FALL_GRID + cell + 2u * FALL_AREA], 0u);
}
