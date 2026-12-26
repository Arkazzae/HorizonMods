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
}
