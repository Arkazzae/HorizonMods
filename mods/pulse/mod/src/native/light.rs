fn uniform_light(slice: &[u8]) -> Option<u8> {
    let first = *slice.first()?;
    if first >> 4 != first & 15 {
        return None;
    }
    if let Some((head, _)) = slice.split_first_chunk::<8>()
        && head != &[first; 8]
    {
        return None;
    }
    // A sky gradient often differs at the opposite end of the layer.
    // In the uniform case, compare 64 bytes at a time before the tail.
    if slice[slice.len() - 1] != first {
        return None;
    }
    let (lines, tail) = slice.as_chunks::<64>();
    let expected = [first; 64];
    if lines.iter().all(|line| *line == expected) && tail.iter().all(|&b| b == first) {
        Some(first & 15)
    } else {
        None
    }
}
