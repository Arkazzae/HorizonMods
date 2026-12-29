// The Geode Cookie: a gingerbread ball with a hollow of sugar crystals. It is made of pixels in space, so that it can crack
// along a ragged line. Coordinates are pixels around the middle of the ball, and its two halves part along x.
import { COLOURS } from './palette.mjs';

const GINGER = ['743119', '8c4420', 'a85828', 'c46a31', 'd98a4a'];
const ICING = ['c4a68f', 'dcc4ae', 'ecdac6', 'f7ead9'];
const HUES = ['violet', 'rose', 'honey'];
const gem = (hue, step) => COLOURS[HUES[hue]].split(' ')[step];

// The top as the baker sees it: icing in a wavy line, and crumbs of violet, rose and honey sugar.
const TOP = ['............', '....33333...', '..333...33v.', '.33.r....33.', '.3....333.3.', '.33.333.3.3.', '..333.h.333.', '.v......33..', '..3333333.r.', '...33..h....', '......r.....', '............'];
const crack = [0, 1, 0, 0, -1, 0, 0, 1, 0, 0, -1, 0];
const speck = (x, y, z) => { const h = Math.imul(x * 73 + y * 179 + z * 283 + 1009, 2654435761) >>> 0; return h / 4294967296; };

/** `[x, y, z, colour, side]` for every pixel of the shell. `side` is 0 for the left half and 1 for the right one. */
function shell() {
  const out = [];
  for (let x = -6; x < 6; x++)
    for (let y = -4; y < 5; y++)
      for (let z = -6; z < 6; z++) {
        const far = ((x + 0.5) / 5.7) ** 2 + ((y + 0.2) / 4.9) ** 2 + ((z + 0.5) / 5.7) ** 2;
        if (far > 1 || far < 0.5) continue;
        // Only the crust breaks off ragged.
        const side = x < (far > 0.72 ? crack[(y * 2 + z + 24) % 12] : 0) ? 0 : 1;
        let colour;
        if (far < 0.72) colour = ICING[speck(x, y, z) > 0.75 ? 1 : 2];
        else {
          const drop = TOP[z + 6][x + 6];
          const roof = y >= 1 && ((x + 0.5) / 5.7) ** 2 + ((y + 0.8) / 4.9) ** 2 + ((z + 0.5) / 5.7) ** 2 > 1;
          const n = speck(x >> 1, y, z >> 1);
          const tone = 2 + (y > 2 ? 1 : y < -2 ? -1 : 0) + (n > 0.78 ? 1 : n < 0.2 ? -1 : 0);
          colour = roof && drop !== '.' ? (drop === '3' ? ICING[3] : gem('vrh'.indexOf(drop), 4)) : GINGER[tone];
        }
        out.push([x, y, z, colour, side]);
      }
  return out;
}
// Where the crystals stand on the wall of the hollow, as height and turn in degrees, with their length, width and hue.
const STAND = [[8, -52, 2.8, 1.5, 0], [30, -20, 3, 1.4, 0], [-14, -16, 3.3, 1.7, 1], [4, 14, 2.6, 1.3, 1], [36, 24, 2.6, 1.5, 2], [-34, 22, 2.9, 1.5, 2], [2, 52, 2.8, 1.4, 2], [-38, -36, 2.6, 1.3, 0], [62, 2, 2.5, 1.3, 1], [-64, -4, 2.2, 1.4, 1], [44, -58, 2, 1.2, 0], [-28, 58, 2, 1.2, 2]];
/** Crystals point from the wall to the middle: `{ at, way, long, wide, side, colours }`, the colours from foot to tip. */
const crystals = [0, 1].flatMap((side) =>
  STAND.map(([up, turn, long, wide, hue], i) => {
    const [a, b] = [(up * Math.PI) / 180, ((turn + (side ? 0 : 180) + (i % 2 ? 6 : -4)) * Math.PI) / 180];
    const out = [Math.cos(a) * Math.cos(b), Math.sin(a), Math.cos(a) * Math.sin(b)];
    return { at: out.map((v, k) => v * [4.1, 3.5, 4.1][k]), way: out.map((v) => -v), long, wide, side, colours: [gem(hue, 2), gem(hue, 4), gem(hue, 6)] };
  }),
);
export const COOKIE = { shell: shell(), crystals };

const ART = ['................', '.....kkkkkk.....', '...kkgGGggkkk...', '..kgGiiiiiigbk..', '..kGiivVvViigk..', '.kgiivVwwVviibk.', '.kGivVwWWwrRibk.', '.kgihHwWWwrRibk.', '.kGihHhWwrRrigk.', '.kgiihHhwRriibk.', '..kgiihhrriigk..', '..kbgiiiiiigbk..', '...kbbggggbbk...', '....kkbbbbkk....', '......kkkk......', '................'];
const LETTERS = { k: '3d1a10', b: GINGER[1], g: GINGER[2], G: GINGER[4], i: ICING[2], v: gem(0, 1), V: gem(0, 3), w: 'fecbe6', W: 'fffdf0', r: gem(1, 1), R: gem(1, 3), h: gem(2, 2), H: gem(2, 4) };
if (ART.some((row) => row.length !== 16)) throw Error('The icon of the cookie is not 16 pixels wide');
export const cookieIcon = ART.flatMap((row) => [...row].map((c) => (c === '.' ? null : '#' + LETTERS[c])));
