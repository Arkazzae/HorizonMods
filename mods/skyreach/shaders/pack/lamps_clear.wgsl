fn compute(input: ComputeInput) {
    if input.in_bounds { atomicStore(&local_sources[input.cell.x], 0u); }
}
