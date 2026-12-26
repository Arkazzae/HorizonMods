// The block grid stores a 16-bit material. Skyreach uses the upper byte
// for the eight occupied half-blocks of a slab or stair, in x, y, z order.
pub fn shape_word(word: u32, boxes: &[[f64; 6]]) -> u32 {
    let mut mask = 0;
    for bit in 0..8 {
        if boxes.iter().any(|b| {
            (0..3).all(|axis| {
                let centre = if bit & (1 << axis) == 0 { 0.25 } else { 0.75 };
                b[axis] <= centre && centre < b[axis + 3]
            })
        }) {
            mask |= 1 << bit;
        }
    }
    if mask == 255 || mask == 0 {
        word
    } else {
        word | (mask << 8)
    }
}

// Rails are narrower than the slab grid. Project the baked quads onto
// three 16x16 planes once per block state. A bit can be covered by both
// faces of a rail or by several overlapping parts of the gate.
pub fn fence_word(word: u32, faces: impl IntoIterator<Item = [f32; 12]>) -> u32 {
    let mut planes = [[0u16; 16]; 3];
    for face in faces {
        // Horizon's bounds start with down, up, north, south, west, east.
        let bounds = [face[4], face[5], face[0], face[1], face[2], face[3]]
            .map(|v| (v * 16.).round().clamp(0., 16.) as usize);
        for (axis, rows) in planes.iter_mut().enumerate() {
            let x = 2 * ((axis + 1) % 3);
            let y = 2 * ((axis + 2) % 3);
            let bits = (1u32 << bounds[x + 1]) - (1u32 << bounds[x]);
            for row in &mut rows[bounds[y]..bounds[y + 1]] {
                *row |= bits as u16;
            }
        }
    }
    let [x, y, z] = planes.map(|rows| {
        let area: u32 = rows.iter().map(|row| row.count_ones()).sum();
        (area * 15 + 128) / 256
    });
    if x | y | z == 0 {
        return word;
    }
    // Material bit 7 distinguishes the three 4-bit areas from a stair
    // mask. Bit 6 retains the wood reflectance (M_WOOD). Preserve fluids.
    let wood = u32::from(word & 0xff == 32);
    (word & !0xffff) | 0x80 | (wood << 6) | x | (y << 8) | (z << 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    const OAK: u32 = 32 | (1 << 22);
    const BOTTOM: [f64; 6] = [0., 0., 0., 1., 0.5, 1.];
    const TOP: [f64; 6] = [0., 0.5, 0., 1., 1., 1.];

    #[test]
    fn slab_keeps_material_and_water() {
        let waterlogged = OAK | (1 << 20) | (8 << 16);
        assert_eq!(shape_word(waterlogged, &[BOTTOM]), waterlogged | 0x3300);
        assert_eq!(shape_word(OAK, &[TOP]), OAK | 0xcc00);
        assert_eq!(shape_word(OAK, &[TOP, BOTTOM]), OAK);
        assert_eq!(shape_word(OAK, &[]), OAK);
    }

    #[test]
    fn stair_corners_follow_the_outline() {
        let east = [0.5, 0.5, 0., 1., 1., 1.];
        let south = [0., 0.5, 0.5, 1., 1., 1.];
        let corner = [0.5, 0.5, 0.5, 1., 1., 1.];
        assert_eq!(shape_word(OAK, &[BOTTOM, east]), OAK | 0xbb00);
        assert_eq!(shape_word(OAK, &[BOTTOM, east, south]), OAK | 0xfb00);
        assert_eq!(shape_word(OAK, &[BOTTOM, corner]), OAK | 0xb300);
    }

    #[test]
    fn fence_projections_count_overlapping_faces_once() {
        let mut face = [0.; 12];
        face[..6].copy_from_slice(&[0., 1., 0.375, 0.625, 0.375, 0.375]);
        let mut back = face;
        back[4] = 0.625;
        back[5] = 0.625;
        let wet = OAK | (1 << 20) | (8 << 16);
        assert_eq!(fence_word(wet, [face, back]), (wet & !0xffff) | 0xc4);
        assert_eq!(fence_word(OAK, []), OAK);
    }

    #[test]
    fn turned_rail_changes_its_projected_area() {
        let mut face = [0.; 12];
        face[..6].copy_from_slice(&[0.25, 0.75, 0.5, 0.5, 0., 1.]);
        assert_eq!(fence_word(0, [face]), 0x8080);
        face[..6].copy_from_slice(&[0.25, 0.75, 0., 1., 0.5, 0.5]);
        assert_eq!(fence_word(0, [face]), 0x0088);
    }
}
