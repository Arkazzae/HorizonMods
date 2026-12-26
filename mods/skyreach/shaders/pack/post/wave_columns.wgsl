// Short waves 2/2: the columns of the transform, and the finished tiles with their seams.

fn compute(input: ComputeInput) {
    let band = input.cell.x / TILE;
    let at = vec2<u32>(input.cell.x % TILE, input.cell.y % TILE);
    line[line_place(at.y)] = wave_rows[(band * TILE + at.y) * TILE + at.x];
    let done = line_sum(at.y);
    if !input.in_bounds { return; }
    let corner = vec2<i32>(vec2<u32>(band % 4u, band / 4u) * TILE_CELL) + 2;
    let place = vec2<i32>(at);
    let side = i32(TILE);
    // Texels next to an edge are written once more beyond the opposite one.
    var other = place;
    if place.x < 2 { other.x += side; } else if place.x >= side - 2 { other.x -= side; }
    if place.y < 2 { other.y += side; } else if place.y >= side - 2 { other.y -= side; }
    textureStore(wave_map, corner + place, done);
    if other.x != place.x { textureStore(wave_map, corner + vec2<i32>(other.x, place.y), done); }
    if other.y != place.y { textureStore(wave_map, corner + vec2<i32>(place.x, other.y), done); }
    if all(other != place) { textureStore(wave_map, corner + other, done); }
}
