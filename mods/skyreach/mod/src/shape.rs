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
#[derive(Default)]
pub struct Silhouette([[u16; 16]; 3]);

impl Silhouette {
    pub fn outline(boxes: &[[f64; 6]]) -> Self {
        let mut shape = Self::default();
        for bounds in boxes {
            let [x, y, z, right, top, back] = bounds.map(|n| n as f32);
            let mut face = [0.; 12];
            face[..6].copy_from_slice(&[y, top, z, back, x, right]);
            shape.solid(face);
        }
        shape
    }

    pub fn solid(&mut self, face: [f32; 12]) {
        // Horizon's bounds start with down, up, north, south, west, east.
        let bounds = [face[4], face[5], face[0], face[1], face[2], face[3]]
            .map(|v| (v * 16.).round().clamp(0., 16.) as usize);
        for (axis, rows) in self.0.iter_mut().enumerate() {
            let x = 2 * ((axis + 1) % 3);
            let y = 2 * ((axis + 2) % 3);
            let bits = (1u32 << bounds[x + 1]) - (1u32 << bounds[x]);
            for row in &mut rows[bounds[y]..bounds[y + 1]] {
                *row |= bits as u16;
            }
        }
    }

    // A bar can be a single quad with the gaps in the sprite. Sample at
    // block texel centres, following the face's UV rotation and flips.
    pub fn cutout(&mut self, points: [[f32; 3]; 4], uv: [[f32; 2]; 4], side: usize, pixels: &[u8]) {
        let span = |i: usize, axis: usize| points[i][axis] - points[0][axis];
        for axis in 0..3 {
            let x = (axis + 1) % 3;
            let y = (axis + 2) % 3;
            let det = span(1, x) * span(3, y) - span(3, x) * span(1, y);
            if det.abs() < 1e-6 {
                continue;
            }
            for (row, bits) in self.0[axis].iter_mut().enumerate() {
                let dy = (row as f32 + 0.5) / 16. - points[0][y];
                for column in 0..16 {
                    let dx = (column as f32 + 0.5) / 16. - points[0][x];
                    let a = (dx * span(3, y) - dy * span(3, x)) / det;
                    let b = (dy * span(1, x) - dx * span(1, y)) / det;
                    if !(0.0..1.0).contains(&a) || !(0.0..1.0).contains(&b) {
                        continue;
                    }
                    let texel = |i: usize| {
                        let t = uv[0][i] + a * (uv[1][i] - uv[0][i]) + b * (uv[3][i] - uv[0][i]);
                        ((t * side as f32) as usize).min(side - 1)
                    };
                    if pixels[4 * (texel(1) * side + texel(0)) + 3] >= 128 {
                        *bits |= 1 << column;
                    }
                }
            }
        }
    }

    pub fn word(self, word: u32, panel: Option<&[f64; 6]>) -> u32 {
        let areas = self.0.map(|rows| {
            let area: u32 = rows.iter().map(|row| row.count_ones()).sum();
            (area * 15 + 128) / 256
        });
        if areas == [0; 3] {
            return word;
        }
        // Bit 7 distinguishes silhouettes from stairs. Bit 6 retains the
        // wood reflectance (M_WOOD). Leave the fluid and filled bits alone.
        let wood = u32::from(word & 0xff == 32);
        let tag = (word & !0xffff) | 0x80 | (wood << 6);
        if let Some(bounds) = panel {
            for axis in 0..3 {
                let (low, high) = (bounds[axis], bounds[axis + 3]);
                let thickness = ((high - low) * 16.).round() as u32;
                if (1..=8).contains(&thickness) && (low == 0. || high == 1.) {
                    // Bit 5 marks a panel. Bit 4 says which side of the
                    // cell it occupies. The upper byte holds axis and depth.
                    return tag
                        | 0x20
                        | (u32::from(high == 1.) << 4)
                        | areas[axis]
                        | ((axis as u32) << 8)
                        | (thickness << 10);
                }
            }
        }
        tag | areas[0] | (areas[1] << 8) | (areas[2] << 12)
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

    #[test]
    fn fence_projections_count_overlapping_faces_once() {
        let mut face = [0.; 12];
        face[..6].copy_from_slice(&[0., 1., 0.375, 0.625, 0.375, 0.375]);
        let mut back = face;
        back[4] = 0.625;
        back[5] = 0.625;
        let wet = OAK | (1 << 20) | (8 << 16);
        let mut shape = Silhouette::default();
        shape.solid(face);
        shape.solid(back);
        assert_eq!(shape.word(wet, None), (wet & !0xffff) | 0xc4);
        assert_eq!(Silhouette::default().word(OAK, None), OAK);
    }

    #[test]
    fn turned_rail_changes_its_projected_area() {
        let mut face = [0.; 12];
        face[..6].copy_from_slice(&[0.25, 0.75, 0.5, 0.5, 0., 1.]);
        let mut first = Silhouette::default();
        first.solid(face);
        assert_eq!(first.word(0, None), 0x8080);
        face[..6].copy_from_slice(&[0.25, 0.75, 0., 1., 0.5, 0.5]);
        let mut turned = Silhouette::default();
        turned.solid(face);
        assert_eq!(turned.word(0, None), 0x0088);
    }

    #[test]
    fn placed_pack_casts_a_partial_shadow_that_turns_with_it() {
        let filled = 1 << 22;
        let south = Silhouette::outline(&[[0., 0., 0.25, 0.94, 1., 0.75]]).word(filled, None);
        let east = Silhouette::outline(&[[0.25, 0., 0., 0.75, 1., 0.94]]).word(filled, None);
        let areas = |word: u32| [word & 15, (word >> 8) & 15, (word >> 12) & 15];
        let [side, top, front] = areas(south);
        assert!(side > 0 && side < front && front < 15);
        assert_eq!(areas(east), [front, top, side]);
        assert_eq!(south & (filled | 0x80), filled | 0x80);
        assert_eq!(Silhouette::outline(&[]).word(filled, None), filled);
    }

    const QUAD: [[f32; 3]; 4] = [[0., 0., 0.5], [1., 0., 0.5], [1., 1., 0.5], [0., 1., 0.5]];
    const UV: [[f32; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];

    #[test]
    fn cutouts_follow_uvs_and_overlap_only_once() {
        let mut pixels = [0; 16];
        pixels[3] = 128;
        pixels[7] = 127;
        let mut shape = Silhouette::default();
        shape.cutout(QUAD, UV, 2, &pixels);
        assert_eq!(shape.0[2][0], 0x00ff);
        assert_eq!(shape.0[2][8], 0);
        shape.cutout(QUAD, UV, 2, &pixels);
        let mut rotated = UV;
        rotated.rotate_right(1);
        shape.cutout(QUAD, rotated, 2, &pixels);
        assert_eq!(shape.0[2][0], 0xffff);
        assert_eq!(shape.word(0, None), 0x8080);
    }

    #[test]
    fn panel_records_axis_side_thickness_and_water() {
        let wet = OAK | (1 << 20) | (8 << 16);
        let mut shape = Silhouette::default();
        shape.cutout(QUAD, UV, 1, &[0, 0, 0, 255]);
        let back = [0., 0., 13. / 16., 1., 1., 1.];
        assert_eq!(shape.word(wet, Some(&back)), (wet & !0xffff) | 0x0eff);
        let mut flat = Silhouette::default();
        flat.cutout(QUAD.map(|[x, y, z]| [x, z, y]), UV, 1, &[0, 0, 0, 255]);
        let bottom = [0., 0., 0., 1., 3. / 16., 1.];
        assert_eq!(flat.word(0, Some(&bottom)), 0x0daf);
    }
}
