// Empties the bins of the lamps. A pack may have only eight stages before the world, so the hot air of the Nether moves in
// this one too.
fn compute(input: ComputeInput) {
    if !input.in_bounds { return; }
    atomicStore(&local_sources[input.cell.x], 0u);
    heat_air(input.cell.x);
}
