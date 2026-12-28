//! The lines round the block under the crosshair. The game draws its own round
//! the block the player faces, which is another one while the camera is free.
use mod_api::*;

/// One axis of the grid that the boxes of a shape make: where it is cut.
fn cuts(boxes: &[[f64; 6]], axis: usize) -> Vec<f64> {
    let mut all: Vec<f64> = boxes.iter().flat_map(|b| [b[axis], b[axis + 3]]).collect();
    all.sort_by(f64::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    all
}

/// The edges of a shape made of boxes, without those that lie inside a face.
fn edges(boxes: &[[f64; 6]]) -> Vec<[[f64; 3]; 2]> {
    let grid: [Vec<f64>; 3] = std::array::from_fn(|axis| cuts(boxes, axis));
    // Whether the shape fills a cell. Cells beyond the grid are empty.
    let fills = |cell: [usize; 3]| {
        let middle: Option<Vec<f64>> = (0..3)
            .map(|i| {
                let from = grid[i].get(cell[i].checked_sub(1)?)?;
                Some((from + grid[i].get(cell[i])?) / 2.)
            })
            .collect();
        middle.is_some_and(|p| {
            boxes
                .iter()
                .any(|b| (0..3).all(|i| b[i] < p[i] && p[i] < b[i + 3]))
        })
    };
    let mut found = Vec::new();
    for axis in 0..3 {
        let [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
        for (i, at_u) in grid[u].iter().enumerate() {
            for (j, at_v) in grid[v].iter().enumerate() {
                let mut start = None;
                for (k, at) in grid[axis].iter().enumerate() {
                    let around = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| {
                        let mut cell = [0; 3];
                        cell[axis] = k + 1;
                        cell[u] = i + a;
                        cell[v] = j + b;
                        fills(cell)
                    });
                    let count = around.iter().filter(|f| **f).count();
                    let edge = count % 2 == 1 || (count == 2 && around[0] == around[2]);
                    if edge && start.is_none() {
                        start = Some(*at);
                    } else if !edge && let Some(from) = start.take() {
                        let mut line = [[0.; 3]; 2];
                        for (end, along) in line.iter_mut().zip([from, *at]) {
                            end[axis] = along;
                            end[u] = *at_u;
                            end[v] = *at_v;
                        }
                        found.push(line);
                    }
                }
            }
        }
    }
    found
}

pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn WorldDrawContext,
    pos: [i32; 3],
    state: BlockState,
) {
    let Some(boxes) = host.state_outline(state) else {
        return;
    };
    // A hair larger than the block, or its faces would hide the lines.
    let place = |p: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|i| f64::from(pos[i]) + 0.5 + (p[i] - 0.5) * 1.004)
    };
    let lines: Vec<_> = edges(&boxes)
        .into_iter()
        .map(|[a, b]| WorldLine::new(place(a), place(b), 0x6600_0000, 2.5, WorldDepth::Tested))
        .collect();
    let _ = draw.lines(&lines);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_outer_edges_are_drawn() {
        let slab = [0., 0., 0., 1., 0.5, 1.];
        assert_eq!(edges(&[[0., 0., 0., 1., 1., 1.]]).len(), 12);
        assert_eq!(edges(&[slab]).len(), 12);
        // Two halves of one block leave no line where they meet.
        assert_eq!(edges(&[slab, [0., 0.5, 0., 1., 1., 1.]]).len(), 12);
        // A stair has the outline of an L, twice, and six edges across.
        let stair = edges(&[slab, [0.5, 0.5, 0., 1., 1., 1.]]);
        assert_eq!(stair.len(), 18);
        assert!(edges(&[]).is_empty());
    }
}
