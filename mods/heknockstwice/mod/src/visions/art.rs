//! Pixel strips in world space. A wall in front of a sighting still occludes it.
use super::*;

const HEAD: &[&str] = &[
    " .x                   x. ",
    "  x.                 .x  ",
    " .xx.       xx      .xx. ",
    " .xxx     xxxxx     xxx. ",
    "   xxx  xxxrrrxx   xxx   ",
    "    xxxxxrrrrrrxxxxxx    ",
    "      xxxrrrrrrrxxx      ",
    "    o  xxooolllllx       ",
    "       xooolllllox       ",
    "      xxxxxxxxxxxxx      ",
    "      xxxxxxxxxxxxx      ",
    "       xollllllxlx       ",
    "       xxollloxxlx       ",
    "        xxxxxxxox        ",
    "         xxoooxx         ",
];
const BODY: &[&str] = &[
    "       xxxppppxxxx       ",
    "     xxrrxppopxrrrxx     ",
    "    xxrrrxpprpxrrrxxx    ",
    "    xxxrxppppoxxrrxxx    ",
    "   xxxxrxpprooxxrx xxx   ",
    "   xxx xxxxpopxxxx xxx   ",
    "   xxx xrrxpprxxxx xxo   ",
    "  xxxx xrrxpppxxxx xxx   ",
    "  xxx  xxxxropxxxx  xx   ",
    "  xxx  xxxxpprxxxx  x x  ",
    "  xxx  xxxxppoxxxx    x  ",
    "  xxx  xxxxxopxxxxx      ",
    " xxx   xxxxxpopxxxx      ",
    " xxx   xxxxppoxxxxx      ",
    " xxx   xxxxxpprxxxxx     ",
    " xxx    xxx ppoxxxx      ",
    " xox   xxxx prp xxx      ",
    " xxx   xxx  ppo xxx      ",
    " x x   xxx   pp xxx      ",
    " x    xxxx   pr  xxx     ",
    "      xxxx   pp  xxx     ",
    "     xxxx    po  xxxx    ",
];
const GRIN: &[&str] = &[
    "x                       x",
    "xx                    .xx",
    " xx                  xxx ",
    "  xxx              xxxl  ",
    "   .xxxxx       xxxxxl   ",
    "     lxxxxxxxxxxxxll     ",
    "        llllllll         ",
];
const CRAWL: &[&str] = &[
    "xx       x                       x  ",
    " xx     xx               x      xx  ",
    " xxx  xxx                xxx   xxx  ",
    "   xxx      x     x        xxxxx    ",
    "    xxx      xxrxx         xxx      ",
    "     xxxx    xooox      xxxx        ",
    "       xxx  xxxxxxx  xxxx           ",
    "         xxxxxllxxxxx               ",
    "         xxxrrxpxrxxx               ",
    "       xxx xxrpprrxx xxx            ",
    "      xx    xxxxxxx     xxx         ",
    "    xxx      xpxxx        xxxx      ",
    "   xx        xppxx           xx     ",
    "   xx     xxxxxrxxxx         xx     ",
    "   xx   xxx   pp   xxxx       xx    ",
    "    xx xxx    op     xxx       x    ",
    "    xx xx     pr      xx       x    ",
    "     x xx     pp      x             ",
    "       xxx    pp     xx             ",
    "          xx  op   xxx              ",
];

fn quad(out: &mut Vec<WorldQuad>, q: [Point; 4], c: u32) {
    let [a, b, c1, d] = q;
    for face in [q, [d, c1, b, a]] {
        out.push(WorldQuad::new(face, c, WorldDepth::Tested));
    }
}
fn extension(t: f64) -> f64 {
    ((t - 7.) / 42.)
        .clamp(0., 1.)
        .min(((94. - t) / 11.).clamp(0., 1.))
        * 1.68
}
fn strip(out: &mut Vec<WorldQuad>, s: Scene, t: f64) {
    let reach = extension(t);
    if reach <= 0. {
        return;
    }
    let point = |u: f64, v: f64| offset(s.at, s.normal, v, u, 0.008 * (v * 10.).sin().abs());
    for i in 0..34 {
        let v = reach - 0.05 * i as f64;
        if v <= 0. {
            break;
        }
        let y = (v - 0.05).max(0.);
        let hash = (i * 17 + 3) % 11;
        for (u, r, c) in [
            (-0.347, -0.302, 0xff653322),
            (
                -0.302,
                0.302,
                if i % 7 == 0 { 0xffa97b54 } else { 0xffd5af79 },
            ),
            (0.302, 0.347, 0xff77432a),
        ] {
            quad(out, [point(u, y), point(r, y), point(r, v), point(u, v)], c);
        }
        if i > 9 && i % 2 == 1 {
            let end = 0.03 + 0.019 * f64::from(hash);
            let ink = |u, w| offset(point(u, w), s.normal, 0., 0., 0.003);
            quad(
                out,
                [
                    ink(-0.236, y),
                    ink(end, y),
                    ink(end, y + 0.019),
                    ink(-0.236, y + 0.019),
                ],
                if i % 3 == 0 { 0xff7c100d } else { 0xff482118 },
            );
        }
    }
}

pub(super) fn draw(s: Scene, eye: Point, age: f64) -> Vec<WorldQuad> {
    let mut out = Vec::new();
    if s.kind == Kind::Letter {
        strip(&mut out, s, age);
        return out;
    }
    if matches!(s.kind, Kind::Steps | Kind::Roof | Kind::Knock | Kind::None) {
        return out;
    }
    let dx = eye[0] - s.at[0];
    let dz = eye[2] - s.at[2];
    let d = dx.hypot(dz).max(0.001);
    let normal = if matches!(s.kind, Kind::Reflection | Kind::Ceiling) {
        s.normal
    } else {
        [dx / d, dz / d]
    };
    let opacity = (age / 5.)
        .min((s.kind.duration() as f64 - age) / 6.)
        .clamp(0., 1.);
    let pixel = match s.kind {
        Kind::Shade | Kind::Blink => 0.09,
        Kind::Logout => 0.076,
        Kind::Ceiling => 0.07,
        Kind::Smile => 0.027,
        Kind::Reflection => 0.048,
        Kind::Wake => 0.058,
        _ => 0.048,
    };
    let tilt = match age as i64 {
        0..=17 => 0.06,
        18..=49 => -0.22,
        _ => 0.21,
    };
    let mut rows = |bitmap: &[&str], cy: f64, angle: f64| {
        let (sn, cs) = angle.sin_cos();
        let point = |col: usize, row: usize| {
            let x = (col as f64 - bitmap[0].len() as f64 * 0.5) * pixel;
            let y = (cy - row as f64) * pixel;
            if s.kind == Kind::Ceiling {
                offset(s.at, normal, y, x, 0.)
            } else {
                offset(s.at, normal, 0., x * cs - y * sn, y * cs + x * sn)
            }
        };
        for (y, line) in bitmap.iter().enumerate() {
            let bytes = line.as_bytes();
            let mut x = 0;
            while x < bytes.len() {
                let k = bytes[x];
                let end = x + bytes[x..].iter().take_while(|&&v| v == k).count();
                if k != b' ' {
                    let rgb = match (s.kind, k) {
                        (Kind::Shade, b'l' | b'p') => 0x1e1a20,
                        (Kind::Shade, _) => 0x08070b,
                        (Kind::Smile, b'l') => 0xa69b8a,
                        (_, b'l') => 0x917463,
                        (_, b'o') => 0x524039,
                        (_, b'p') => 0x755b49,
                        (_, b'r') => 0x360909,
                        _ => 0x070508,
                    };
                    let alpha = if s.kind == Kind::Reflection {
                        137.
                    } else {
                        246.
                    };
                    quad(
                        &mut out,
                        [
                            point(x, y),
                            point(end, y),
                            point(end, y + 1),
                            point(x, y + 1),
                        ],
                        rgb | (((alpha * opacity) as u32) << 24),
                    );
                }
                x = end;
            }
        }
    };
    match s.kind {
        Kind::Smile => rows(GRIN, 3., tilt * 0.42),
        Kind::Ceiling => rows(CRAWL, 10., 0.),
        Kind::Shade | Kind::Blink | Kind::Logout => {
            rows(HEAD, 19., 0.);
            rows(BODY, 4., 0.);
        }
        Kind::Wake => {
            rows(BODY, -5., 0.);
            rows(HEAD, 9., tilt);
        }
        Kind::Reflection | Kind::Passenger | Kind::Peek => {
            rows(&BODY[..12], -6., 0.);
            rows(HEAD, 8., tilt);
        }
        _ => {}
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_ink_stays_inside_the_letter() {
        let s = Scene {
            kind: Kind::Letter,
            normal: [0., 1.],
            ..Default::default()
        };
        let mut q = Vec::new();
        sign(&mut q, s, 4., "Player_12");
        assert!(q.is_empty());
        sign(&mut q, s, 50., "Player_12");
        assert!(!q.is_empty());
        assert_ne!(glyph('A'), glyph('a'));
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_".chars() {
            assert_ne!(glyph(c), glyph('?'));
        }
    }
    #[test]
    fn paper_goes_back_under_the_door() {
        let scene = Scene {
            kind: Kind::Letter,
            normal: [0., -1.],
            ..Default::default()
        };
        assert!(draw(scene, [0.; 3], 6.).is_empty());
        assert!(draw(scene, [0.; 3], 65.).len() > draw(scene, [0.; 3], 90.).len());
        assert!(draw(scene, [0.; 3], 95.).is_empty());
    }
}

// Ink is in paper space, so the name is occluded by the threshold
// and travels back through it with the leading edge.
fn glyph(ch: char) -> &'static [u8] {
    match ch {
        'A' => &[6, 9, 9, 15, 9, 9],
        'B' => &[14, 9, 14, 9, 9, 14],
        'C' => &[7, 8, 8, 8, 8, 7],
        'D' => &[14, 9, 9, 9, 9, 14],
        'E' => &[15, 8, 14, 8, 8, 15],
        'F' => &[15, 8, 14, 8, 8, 8],
        'G' => &[7, 8, 11, 9, 9, 7],
        'H' => &[9, 9, 15, 9, 9, 9],
        'I' => &[14, 4, 4, 4, 4, 14],
        'J' => &[7, 1, 1, 1, 9, 6],
        'K' => &[9, 10, 12, 10, 10, 9],
        'L' => &[8, 8, 8, 8, 8, 15],
        'M' => &[9, 15, 15, 9, 9, 9],
        'N' => &[9, 13, 13, 11, 11, 9],
        'O' => &[6, 9, 9, 9, 9, 6],
        'P' => &[14, 9, 9, 14, 8, 8],
        'Q' => &[6, 9, 9, 9, 11, 7],
        'R' => &[14, 9, 9, 14, 10, 9],
        'S' => &[7, 8, 6, 1, 1, 14],
        'T' => &[15, 2, 2, 2, 2, 2],
        'U' => &[9, 9, 9, 9, 9, 6],
        'V' => &[9, 9, 9, 9, 10, 4],
        'W' => &[9, 9, 9, 15, 15, 9],
        'X' => &[9, 9, 6, 6, 9, 9],
        'Y' => &[9, 9, 6, 4, 4, 4],
        'Z' => &[15, 1, 2, 4, 8, 15],
        'a' => &[0, 0, 6, 9, 7, 11],
        'b' => &[8, 8, 14, 9, 9, 14],
        'c' => &[0, 0, 7, 8, 8, 7],
        'd' => &[1, 1, 7, 9, 9, 7],
        'e' => &[0, 0, 6, 11, 12, 7],
        'f' => &[3, 4, 14, 4, 4, 4],
        'g' => &[0, 0, 7, 9, 7, 1, 14],
        'h' => &[8, 8, 14, 9, 9, 9],
        'i' => &[4, 0, 4, 4, 4, 14],
        'j' => &[2, 0, 2, 2, 2, 12],
        'k' => &[8, 8, 9, 10, 12, 11],
        'l' => &[12, 4, 4, 4, 4, 14],
        'm' => &[0, 0, 14, 15, 15, 9],
        'n' => &[0, 0, 14, 9, 9, 9],
        'o' => &[0, 0, 6, 9, 9, 6],
        'p' => &[0, 0, 14, 9, 9, 14, 8],
        'q' => &[0, 0, 7, 9, 9, 7, 1],
        'r' => &[0, 0, 11, 12, 8, 8],
        's' => &[0, 0, 7, 12, 3, 14],
        't' => &[0, 4, 14, 4, 4, 3],
        'u' => &[0, 0, 9, 9, 9, 7],
        'v' => &[0, 0, 10, 10, 10, 4],
        'w' => &[0, 0, 9, 15, 15, 6],
        'x' => &[0, 0, 9, 6, 6, 9],
        'y' => &[0, 0, 9, 9, 7, 1, 14],
        'z' => &[0, 0, 15, 2, 4, 15],
        '0' => &[6, 9, 9, 9, 9, 6],
        '1' => &[4, 12, 4, 4, 4, 14],
        '2' => &[6, 9, 1, 2, 4, 15],
        '3' => &[14, 1, 6, 1, 1, 14],
        '4' => &[9, 9, 15, 1, 1, 1],
        '5' => &[15, 8, 14, 1, 1, 14],
        '6' => &[6, 8, 14, 9, 9, 6],
        '7' => &[15, 1, 2, 4, 4, 4],
        '8' => &[6, 9, 6, 9, 9, 6],
        '9' => &[6, 9, 9, 7, 1, 6],
        '_' => &[0, 0, 0, 0, 0, 15],
        _ => &[6, 9, 2, 4, 0, 4],
    }
}
pub(super) fn sign(out: &mut Vec<WorldQuad>, s: Scene, t: f64, name: &str) {
    let n = name.chars().take(16).count();
    let reach = extension(t);
    if reach < 0.064 || n == 0 {
        return;
    }
    let step = 0.56 / (5 * n - 1) as f64;
    let dx = step.min(0.026);
    let at = |x: usize, v: f64| {
        offset(
            s.at,
            s.normal,
            v,
            ((5 * n - 1) as f64 / 2. - x as f64) * dx,
            0.013,
        )
    };
    for (i, c) in name.chars().take(n).enumerate() {
        for (row, bits) in glyph(c).iter().enumerate() {
            let near = reach - 0.065 - (6 - row) as f64 * 0.05;
            if near <= 0. {
                continue;
            }
            let far = (near - 0.05).max(0.);
            let mut x = 0;
            while x < 4 {
                if bits & (8 >> x) == 0 {
                    x += 1;
                    continue;
                }
                let left = 5 * i + x;
                x += 1;
                while x < 4 && bits & (8 >> x) != 0 {
                    x += 1;
                }
                let right = 5 * i + x;
                quad(
                    out,
                    [
                        at(left, far),
                        at(right, far),
                        at(right, near),
                        at(left, near),
                    ],
                    0xff4c090d,
                );
            }
        }
    }
}
