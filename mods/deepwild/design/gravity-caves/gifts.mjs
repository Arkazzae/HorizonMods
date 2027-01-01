// Small pictures of the Gravity Caves: the item, the icon of the effect, silver threads, and dust in the air.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { ramps } from '../../../../shared/mobs/rig.mjs';
import { COMMON } from './palette.mjs';

const INK = ramps(COMMON);
/** A picture from rows of letters. `key` says which colour a letter is: `[ramp, step]`. */
const png = (rows, key) => {
  const wide = rows[0].length;
  const px = Buffer.alloc(wide * rows.length * 4);
  rows.forEach((row, v) => {
    if (row.length !== wide) throw Error(`row ${v} has ${row.length} pixels: ${row}`);
    [...row].forEach((c, u) => { if (c !== '.') px.writeUInt32BE(INK[key[c][0]][key[c][1]] * 256 + 255, (v * wide + u) * 4); });
  });
  return encodePng(wide, rows.length, px);
};
const LOFT = { 0: ['umbra', 2], a: ['loft', 0], b: ['loft', 1], c: ['loft', 2], d: ['loft', 3], e: ['loft', 4] };

/** A raw lump with two crumbs that want to rise. */
export const LOFTITE = png([
  '................', '.........aa.....', '..ab....aeda....', '..ba.....ab.....', '......aaaa......', '....aaeeddba....', '...aeedddccba...', '...aeddcbbcca...',
  '..aeddcbabdcba..', '..adccbaadeccb..', '..adcbaacddcba..', '..abcbabccbbaa..', '...abbabbbaaa...', '....aaaabaa.....', '.......aa.......', '................',
], LOFT);

/** A player's outline that drifts between two splinters. */
export const EFFECT = png([
  '..................', '.......0000.......', '......0eddb0......', '......0eddb0......', '......0dccb0......', '.......0000.......', '...00.0dccb0.00...', '..0dd00dccb00bb0..',
  '...0dddcccbbbb0...', '....00dccbba00....', '......0ccba0......', '......0cbba0......', '.....0cb00ba0.....', '....0cb0..0ba0....', '....0b0....0a0....', '.....0......0.....', '..aabbb.bbba.aa...', '..................',
], LOFT);

const SILVER = { a: ['silver', 0], b: ['silver', 0], c: ['silver', 1], d: ['silver', 2] };
/** Threads that stand on the ground, by what pulls them: back to the ground, nowhere, or away from it. */
export const THREADS = {
  slack: png([
    '................', '................', '................', '................', '................', '................', '.....cc.........', '....b..c....cb..',
    '...b....c..c..b.', '..b..cc.b.b....b', '..a.b..cb.b.cc.a', '..a.b...bb.b..ba', '..a.a...ab.b...a', '....a...ab.a....', '.......aa.ba....', '.......a..a.....',
  ], SILVER),
  loose: png([
    '................', '...d.......d....', '...c......c.....', '....c.....c..d..', '....c......b..c.', '...b...d...b..c.', '...b..c....b.b..', '....b.c...b..b..',
    '....b..c..b..b..', '....b..b..b.b...', '.....b.b.b..b...', '.....a.b.b.b....', '.....a.a.a.b....', '......aa.aa.....', '......a.aa......', '.......aa.......',
  ], SILVER),
  taut: png([
    '...d....d....d..', '...d....d....d..', '...c....c...c...', '...c....c...c...', '....c...c...c...', '....c...c...c...', '....b...b..b....', '....b...b..b....',
    '.....b..b..b....', '.....b..b..b....', '.....b..b.b.....', '.....a..b.b.....', '......a.a.a.....', '......a.a.a.....', '......a.aa......', '.......aa.......',
  ], SILVER),
};

const spot = (ramp, low, high) => [
  ['........', '........', '........', '...ab...', '...a....', '........', '........', '........'],
  ['........', '........', '...b....', '...ab...', '........', '........', '........', '........'],
  ['........', '........', '........', '....b...', '........', '........', '........', '........'],
].map((rows) => png(rows, { a: [ramp, low], b: [ramp, high] }));
/** Dust by the way it falls. */
export const DUST = { dust_down: spot('sink', 2, 3), dust_still: spot('silver', 1, 2), dust_up: spot('loft', 2, 3) };
