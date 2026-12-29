use super::Pos;
use crate::achievements::earn;
use mod_api::*;

const RANGE: i32 = 8;
const COOLDOWN: &str = "deepwild:listen";

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Medium {
    Air,
    Water,
    Other,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Reply {
    Hollow,
    Water,
    Solid,
}

fn face(normal: Pos) -> Option<BlockFace> {
    Some(match normal {
        [0, -1, 0] => BlockFace::Down,
        [0, 1, 0] => BlockFace::Up,
        [0, 0, -1] => BlockFace::North,
        [0, 0, 1] => BlockFace::South,
        [-1, 0, 0] => BlockFace::West,
        [1, 0, 0] => BlockFace::East,
        _ => return None,
    })
}

// A match needs four neighboring cells in each of two consecutive slices.
// An unavailable read is different from a wall that returned no echo.
fn listen(
    origin: Pos,
    normal: Pos,
    range: i32,
    mut read: impl FnMut(Pos) -> Option<Medium>,
) -> Option<Reply> {
    let axis = normal.iter().position(|&n| n != 0)?;
    let mut previous = [Medium::Other; 9];
    for depth in 1..=range {
        let mut layer = [Medium::Other; 9];
        for (i, cell) in layer.iter_mut().enumerate() {
            let mut p = origin;
            p[axis] -= depth * normal[axis];
            p[(axis + 1) % 3] += (i / 3) as i32 - 1;
            p[(axis + 2) % 3] += (i % 3) as i32 - 1;
            *cell = read(p)?;
        }
        for i in [0, 1, 3, 4] {
            let kind = layer[i];
            if kind != Medium::Other
                && [i, i + 1, i + 3, i + 4]
                    .iter()
                    .all(|&n| layer[n] == kind && previous[n] == kind)
            {
                return Some(if kind == Medium::Water {
                    Reply::Water
                } else {
                    Reply::Hollow
                });
            }
        }
        previous = layer;
    }
    Some(Reply::Solid)
}

pub struct Ice;

#[mod_api::horizon_part]
impl BlockPart for Ice {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.hand != Hand::Main || click.stack.is_some() {
            return None;
        }
        let player = host.player(click.player)?;
        if player.has_item_cooldown(host, COOLDOWN)? {
            return Some(InteractionResult::SuccessServer);
        }
        let level = player.entity().level(host)?;
        let normal = click.hit.face;
        let side = face(normal)?;
        let behind = std::array::from_fn(|i| click.pos[i] - normal[i]);
        let backing = level
            .is_loaded(host, behind)
            .then(|| level.block_face_sturdy(host, behind, side, SupportType::Full))
            .flatten();
        let reply = if backing == Some(true) {
            let air = host.block_key("minecraft:air")?;
            let cave = host.block_key("minecraft:cave_air")?;
            let water = host.block_key("minecraft:water")?;
            let range = if player.has_item_cooldown(host, crate::meals::LISTEN) == Some(true) {
                12
            } else {
                RANGE
            };
            listen(click.pos, normal, range, |pos| {
                if !level.is_loaded(host, pos) {
                    return None;
                }
                let key = level.block(host, pos)?;
                Some(if key == air || key == cave {
                    Medium::Air
                } else if key == water {
                    Medium::Water
                } else {
                    Medium::Other
                })
            })
        } else {
            None
        };
        let name = match reply {
            Some(Reply::Hollow) => "hollow",
            Some(Reply::Water) => "water",
            Some(Reply::Solid) => "solid",
            None if backing == Some(false) => "unsupported",
            None => "unknown",
        };
        if reply == Some(Reply::Hollow) {
            crate::flora::echo(host, level, click.pos, normal);
            earn(host, player, "deepwild:knock");
        }
        if reply.is_some() {
            player.set_item_cooldown(host, COOLDOWN, 30);
            level.play_sound(
                host,
                &format!("deepwild:echo.{name}"),
                click.pos.map(|n| f64::from(n) + 0.5),
                SoundSource::Blocks,
                1.0,
                1.0,
            );
        }
        let _ = player.action_bar(
            host,
            Text::translate(format!("message.deepwild.{name}"), vec![]),
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Medium::*;

    #[test]
    fn all_faces_read_inward_only() {
        for axis in 0..3 {
            for sign in [-1, 1] {
                let mut normal = [0; 3];
                normal[axis] = sign;
                assert!(face(normal).is_some());
                let origin = [-45, 6, 36];
                let mut calls = 0;
                let found = listen(origin, normal, RANGE, |pos| {
                    calls += 1;
                    let depth = (origin[axis] - pos[axis]) * sign;
                    assert!((1..=8).contains(&depth));
                    Some(if depth >= 7 { Air } else { Other })
                });
                assert_eq!(found, Some(Reply::Hollow));
                assert_eq!(calls, 72);
            }
        }
    }

    #[test]
    fn first_complete_cube_wins() {
        for (near, far, expected) in [(Air, Water, Reply::Hollow), (Water, Air, Reply::Water)] {
            let result = listen([0; 3], [0, 0, -1], RANGE, |[x, y, z]| {
                assert!(z <= 4);
                Some(if z < 3 {
                    Other
                } else if x >= 0 && y <= 0 {
                    near
                } else {
                    far
                })
            });
            assert_eq!(result, Some(expected));
        }
    }

    #[test]
    fn narrow_gaps_depth_limit_and_missing_data() {
        let probe = |f: fn(Pos) -> Option<Medium>| listen([0; 3], [0, 0, -1], RANGE, f);
        assert_eq!(
            probe(|[x, _, z]| Some(if z > 7 || x == 0 { Air } else { Other })),
            Some(Reply::Solid)
        );
        assert_eq!(
            probe(|[_, _, z]| Some(if z % 2 == 0 { Air } else { Water })),
            Some(Reply::Solid)
        );
        assert_eq!(probe(|[_, _, z]| (z < 8).then_some(Other)), None);
        assert_eq!(
            probe(|[_, _, z]| (z < 6).then_some(Water)),
            Some(Reply::Water)
        );
    }
}

#[test]
fn tea_extends_the_same_probe_by_four_blocks() {
    let check = |range| {
        listen([0; 3], [0, 0, -1], range, |p| {
            Some(if p[2] >= 11 {
                Medium::Air
            } else {
                Medium::Other
            })
        })
    };
    assert_eq!(check(RANGE), Some(Reply::Solid));
    assert_eq!(check(12), Some(Reply::Hollow));
}
