// What Hot Springs give besides blocks: a bottle of hot water, an egg cooked in a spring, the effect of a warm bath and
// the steam. Every picture is drawn here.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { hash } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const shades = (letters, ramp) => Object.fromEntries([...letters].map((letter, i) => [letter, COMMON[ramp].split(' ')[i]]));
const INK = {
  ...shades('012345', 'water'),
  ...shades('abcdef', 'ochre'),
  ...shades('uvwxyz', 'sinter'),
  ...shades('RSTUVW', 'rust'),
  ...shades('hijklm', 'crust'),
};
/** A picture from rows of letters. A dot is empty. */
function draw(art) {
  const rows = art.trim().split('\n');
  const size = rows.length;
  const px = Buffer.alloc(size * size * 4);
  rows.forEach((row, y) => {
    if (row.length !== size) throw new Error(`row ${y} has ${row.length} of ${size} pixels: ${row}`);
    [...row].forEach((letter, x) => {
      if (letter === '.') return;
      if (!INK[letter]) throw new Error('no ink ' + letter);
      px.writeUInt32BE(parseInt(INK[letter], 16) * 256 + 255, (y * size + x) * 4);
    });
  });
  return encodePng(size, size, px);
}

export const ITEMS = {
  hot_water_bottle: draw(`
.......y..x.....
......x..y......
.......y..x.....
......hiih......
......hjjh......
......uwyu......
.......uw.......
......uwyu......
.....u4554u.....
....u344554u....
....u334444u....
....u233443u....
....u122333u....
.....u1122u.....
......uuuu......
................`),
  spring_egg: draw(`
................
................
......vwww......
.....wyzzyx.....
....wzzzzzyx....
...wyzzeeezyw...
...wzzeffedyw...
..vyzzefeddyxv..
..vyzzeedddyxv..
..vyzzyddcyyxv..
..vxyzzyyyyxwv..
...vxyyyyyxwv...
...vwxxyxxwvv...
....vvwwwwvv....
......vvvv......
................`),
};
export const EFFECT = draw(`
..................
.....V.....V......
....V.....V....V..
....VU....VU...V..
.....VU....VU..VU.
......VU....VU..VU
......VU....VU..VU
.....VU....VU..VU.
....VU....VU..VU..
....V.....V...V...
.....V.....V...V..
..................
..4455....4455....
.334444433444444..
22333333333333333.
.122222333332222..
...11222222211....
..................`);

/** The steam, from a thick puff to a thin one. */
export const PUFFS = [0, 1, 2, 3].map((age) => {
  const px = Buffer.alloc(16 * 16 * 4);
  for (let y = 0; y < 16; y++)
    for (let x = 0; x < 16; x++) {
      const lobes = [[6.5, 8.5, 4.8], [10, 7, 3.8], [8.5, 10.5, 3.6]];
      const inside = Math.max(...lobes.map(([a, b, r]) => 1 - Math.hypot(x + 0.5 - a, y + 0.5 - b) / (r + 0.35 * age)));
      const torn = 0.34 * age * hash(x >> 1, y >> 1, 80 + age);
      const thick = Math.min(1, Math.max(0, inside * 2.2 - torn));
      // Three steps, as pixels should have.
      const alpha = [0, 90, 170, 235][Math.ceil(thick * 3)];
      px.writeUInt32BE((y < 7 - age / 2 ? 0xffffff : 0xe6f4f2) * 256 + alpha, (y * 16 + x) * 4);
    }
  return encodePng(16, 16, px);
});

/** Water of a geyser on its way up: ragged streaks, whitest in the middle. */
export const SPOUTS = [0, 1, 2].map((kind) => {
  const px = Buffer.alloc(16 * 16 * 4);
  for (let y = 0; y < 16; y++)
    for (let x = 0; x < 16; x++) {
      const across = Math.abs(x - 7.5) / 7.5;
      const ends = Math.min(y, 15 - y) / 6;
      const streak = hash(x, 0, 120 + kind) * 0.7 + hash(x >> 1, y >> 2, 130 + kind) * 0.6;
      const thick = Math.min(1, ends) * (1.25 - across) - streak * 0.75;
      if (thick <= 0) continue;
      const ink = COMMON.water.split(' ')[thick > 0.4 ? 5 : thick > 0.15 ? 4 : 3];
      px.writeUInt32BE(parseInt(ink, 16) * 256 + (thick > 0.4 ? 240 : 185), (y * 16 + x) * 4);
    }
  return encodePng(16, 16, px);
});
