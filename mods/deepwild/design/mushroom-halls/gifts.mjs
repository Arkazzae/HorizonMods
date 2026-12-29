// What Mushroom Halls give besides blocks: icons of the small mushrooms, two of them roasted, the effect of the spores,
// what flies in the air, and the mold that creeps over the edges of the screen. Every picture is drawn here.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { hash } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const shades = (letters, colours) => Object.fromEntries([...letters].map((letter, i) => [letter, colours.split(' ')[i]]));
const INK = {
  ...shades('CcDdEe', COMMON.cream),
  ...shades('KkLlMm', COMMON.kurka),
  ...shades('Ssh', COMMON.scale),
  ...shades('Iij', COMMON.ink),
  ...shades('PpQqR', COMMON.coral),
  ...shades('NnOoUu', COMMON.mane),
  ...shades('0123456', COMMON.mold),
  ...shades('WwXx', COMMON.ripe),
  ...shades('YyZzTt', COMMON.oyster),
  ...shades('Aa', '6fcfc0 b9f3df'),
};
const ROAST = shades('KkLlMmYyZzTtCcDdEe', '5e2c0c 7f4113 a3601f c1812f d9a04c ecc47c 4b3626 654a34 80613f a07c50 bd9c69 d8bd8b 5c452c 7d6040 a08053 bb9a6b d3b688 e6d0a6');
/** A picture from rows of letters. A dot is empty. */
function draw(art, inks = INK) {
  const rows = art.trim().split('\n');
  const [w, h] = [rows[0].length, rows.length];
  const px = Buffer.alloc(w * h * 4);
  rows.forEach((row, y) => {
    if (row.length !== w) throw Error(`row ${y} has ${row.length} of ${w} pixels: ${row}`);
    [...row].forEach((letter, x) => {
      if (letter === '.') return;
      if (!inks[letter]) throw Error('no ink ' + letter);
      px.writeUInt32BE(parseInt(inks[letter], 16) * 256 + 255, (y * w + x) * 4);
    });
  });
  return encodePng(w, h, px);
}

const CHANTERELLE = `
................
....mMm.........
.mMMMMMMmMMm....
.MlLLkLLLlMMm...
.lMlLkkLlMMll...
..lMMMMMMMlk....
..kLlLlLlLk.mM..
...kLlLlLk.MMMM.
...kLlLlk.lMkMlk
....klLlk..klLk.
....klLk...kLlk.
.....lLk...lLk..
.....lLk...lL...
.....lLkkkklL...
......LLkkLL....
................`;
const OYSTER = `
................
..tTTTTt........
.TTtTTTTTt......
.TZTTTzTTTz.....
.zTTzzzTzzy.....
..yzyyyzyy......
...DdDdD..tTTt..
....DdD..TTTtTTt
..tTTt...zTTTzTz
.TTtTTTt..zyzzy.
.zTTzTTTz.dDdD..
.yzzTzzzy.Dd....
..yyzyyy.dD.....
...DdDdDdD......
....CDdDc.......
................`;
export const ICONS = {
  chanterelle: draw(CHANTERELLE),
  inkcap: draw(`
.....ee.........
....edDe........
....eSed........
...eshed........
...eeeSd........
..eehseeD.......
..eSeeedD..ee...
..eehseSD.eSde..
..eeeeedD.eeed..
..eSehsdD.esed..
..dDdDddC.dedD..
..IiDiDiI.iDiI..
..i.dDj.i..dD...
..I.dD.....dD...
....dD.....dD...
................`),
  coral_fungus: draw(`
................
...R....R...R...
..Rq.R.qR..Rq...
..qQ.qR.Q.R.q.R.
.R.Qq.QqQ.q.QqR.
.qQ.Q.QQ.QQ.Q.Q.
..QpQ.pQ.pQ.Qp..
R..pQp.pQp.Qp..R
qQ.PpQ.pQp.pP.Qq
.QpPppQppppPpQQ.
..pPPppppppPPp..
...PPppPPppPP...
....PPpPPpPP....
.....PPPPPP.....
......PPPP......
................`),
  lions_mane: draw(`
................
.....ouuo.......
...uuuouuuo.....
..uuouuuouuuo...
..ouuuouuuouo...
.uoOuoOuoOuouo..
.oOuoOuoOuoOuO..
.OuoOuoOuoOuoO..
.uO.oO.oOuO.oN..
.oN.On.On.oN.O..
.O..oO.oO.On.n..
.n..On.On..N....
....O..n..On....
....n..N...N....
.......n........
................`),
  oyster_mushroom: draw(OYSTER),
};
/** The same mushrooms after the fire. */
export const ROASTED = { roasted_chanterelle: draw(CHANTERELLE, ROAST), roasted_oyster_mushroom: draw(OYSTER, ROAST) };

export const EFFECT = draw(`
..................
......X...........
..x.......X..x....
.....X.w..........
...........X......
..X..xX.X...x..X..
.......X..........
....x...X..x.X....
.....XXX..........
....XxxwX..XXX....
....XxwwW.XxxwX...
....wwwWW.XxwwW...
.....WWW..wwwWW...
......3....WWW....
.11...3...3.....1.
132213323123211321
.2332123321233213.
..................`);

/** Small dots with a brighter core. They live on their own, so three of each are enough. */
export const DOTS = {
  spore: ['.xX.\nXxxw\nxXwW\n.wW.', 'xX\nXw', '.Xx\nxXw\nwW.'],
  gleam: ['.a.\naaA\n.A.', 'aA\nAA', 'a'],
  ink_drop: ['.i.\n.i.\niIi\nIII'],
};
for (const [name, arts] of Object.entries(DOTS))
  DOTS[name] = arts.map((art) => {
    const rows = art.split('\n');
    // Eight by eight, like the particles of the game.
    const left = (8 - rows[0].length) >> 1;
    const top = (8 - rows.length) >> 1;
    return draw(Array.from({ length: 8 }, (_, y) => (rows[y - top] ?? '').padStart((rows[y - top] ?? '').length + left, '.').padEnd(8, '.')).join('\n'));
  });

/* --------------------------------------------------- over the screen */

const WIDE = 256;
const HIGH = 144;
const COLONY = [
  ['...5665...', '.55444455.', '.54433445.', '5543223455', '6432112346', '5432112355', '5543223445', '.54433445.', '.55444455.', '...5665...'],
  ['..566..', '.54445.', '5433345', '6432346', '5433345', '.55445.', '..565..'],
  ['.55.', '5436', '6345', '.65.'],
  ['56', '65'],
];
const edge = Buffer.alloc(WIDE * HIGH * 4);
const dot = (x, y, colour, alpha) => {
  if (x >= 0 && y >= 0 && x < WIDE && y < HIGH) edge.writeUInt32BE(parseInt(colour, 16) * 256 + alpha, (y * WIDE + x) * 4);
};
const inside = (x, y) => Math.min(x, y, WIDE - 1 - x, HIGH - 1 - y);
// A dim green veil, and colonies that lie closer together and grow bigger towards the edge.
for (let y = 0; y < HIGH; y++)
  for (let x = 0; x < WIDE; x++) {
    const veil = Math.max(0, 1 - inside(x, y) / 46);
    if (veil) dot(x, y, '2c3a26', Math.round(190 * veil ** 2));
  }
for (let y = -4; y < HIGH; y += 5)
  for (let x = -4; x < WIDE; x += 5) {
    const deep = inside(x + 3, y + 3) + hash(x, y, 3) * 16 - 8;
    if (deep > 22 || hash(x, y, 4) > 1.1 - deep / 26) continue;
    const kind = Math.min(3, Math.max(0, Math.floor(deep / 5.5)));
    const [left, top] = [x + Math.floor(hash(x, y, 5) * 4), y + Math.floor(hash(x, y, 6) * 4)];
    COLONY[kind].forEach((row, v) => [...row].forEach((letter, u) => letter !== '.' && dot(left + u, top + v, INK[letter], 235)));
    // Here and there a ripe head.
    if (hash(x, y, 7) > 0.8) for (const [u, v, letter] of [[2, 2, 'X'], [3, 2, 'w'], [2, 3, 'w'], [3, 3, 'W']]) dot(left + u, top + v, INK[letter], 245);
  }
export const EDGE = encodePng(WIDE, HIGH, edge);
