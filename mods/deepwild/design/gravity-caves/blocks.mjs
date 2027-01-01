// The blocks of the Gravity Caves. Every picture is drawn by hand: a digit for rock, a letter for what lies in it.
import { encodePng } from '../../../furnitureanddecor/design/lib/png.mjs';
import { fromRows, ink, ramps } from '../../../../shared/mobs/rig.mjs';
import { kit, painter } from '../kit.mjs';
import { COMMON } from './palette.mjs';

export const out = new URL('../../../../dist/gravity-caves/', import.meta.url);
/** Where the models of the mobs go: to the preview and into the mod. */
export const places = [out, new URL('../../mod/', import.meta.url)].map((to) => ({ code: new URL('src/models/', to), assets: new URL('assets/deepwild/', to) }));
const { PIXELS, tile } = kit(new URL('assets/deepwild/', out), ramps(COMMON));
const digits = (ramp) => Object.fromEntries([...'0123456'].map((d) => [d, ink(ramp, +d)]));
const letters = (ramp) => Object.fromEntries([...'abcde'].map((d, i) => [d, ink(ramp, i)]));
const art = (rows, ...keys) => {
  rows.forEach((row, i) => { if (row.length !== 16) throw Error(`row ${i} has ${row.length} pixels: ${row}`); });
  if (rows.length !== 16) throw Error(rows.length + ' rows');
  return fromRows(rows, Object.assign({}, ...keys));
};
/** The first picture that has a pixel here. */
const over = (...all) => (u, v) => { for (const f of all) { const c = f(u, v); if (c) return c; } return null; };

/* ---------------------------------------------------------- noctite */

// Rocks of the game change their tone every pixel or two, in sharp steps, and so does this one. Long soft runs look like plastic.
const ROCK = [
  '2333212223443212', '1222122233332122', '2211233212221123', '1123344321112333', '2223332212233432', '3321221123322211', '2212111233211122', '1122234332122332',
  '3312223221234433', '4432112211223321', '3321233212112212', '2112344321221122', '1223333212332211', '2332211123443322', '3221122212332112', '1122331122211233',
];
const FOLDS = [
  '1122233321122211', '2334432212233321', '3332211123443212', '2211122233321122', '1122332122211233', '2344321112233443', '1233212223332221', '2112122334321112',
  '3321223322112233', '4332211211223344', '2221123321233221', '1112334432112112', '2232233321221223', '3443212212334432', '2332111122333211', '1221222332211122',
];
tile('noctite', art(ROCK, digits('rock')));
// Silver dust that settled in the folds: a thin veil, not grains, so that nobody takes it for an ore.
const DUST = [
  'a.zaz......z.a..', '.zabaz...zabaz..', 'zab.baz.z.zabcza', '..zaz.....z.az..', 'z....z.az.....z.', 'az.z..zabaz..zaz', 'baz..zabcbaz..za', 'z.......zaz.z...',
  '..zaz..z....zaz.', '.zabaz...z.zabaz', 'z.zcbaz.zaz.zab.', '..zaz..zabaz..z.', 'az....z.zabcz...', 'baz.z....zaz..za', 'z..zabz.z....zab', '.z.zaz.zaz.z..za',
];
tile('noctite_dust', over(art(DUST, { z: ink('rock', 4), a: ink('rock', 5), b: ink('dust', 0), c: ink('dust', 1) }), art(ROCK, digits('rock'))));
// Where it meets the deepslate the two lie in each other.
const EDGE = [
  '............ssst', '..sst......sstts', '.ssttts......sss', '..sss...........', '.........sst....', '........ssttts..', 'st.......ssss...', 'tts.............',
  'ss......st......', '.......sstts....', '........sss..sst', '...sst......sstt', '..ssttts.....sss', '...ssss.........', '............sst.', '.ss........sstts',
];
tile('noctite_edge', over(art(EDGE, { s: ink('slate', 0), t: ink('slate', 1) }), art(FOLDS, digits('rock'))));

/* ---------------------------------------------------------- loftite */

// Lumps that hang free in their hollows: each has a dark gap below it.
const LUMPS = [
  '................', '...abcd.........', '..abdeec....bc..', '..0acdca...bdec.', '...00a00...0acb.', '.......bc...000.', '..bc..bdec......', '.bdec.0acb..bcd.',
  '.0acb..00..bdeec', '..000......0acdb', '....bcdd....0000', '...bdeeec.......', '...0accdb...bc..', '....00000..bdec.', '..bc.......0acb.', '.0b0........000.',
];
tile('loftite_ore', over(art(LUMPS, letters('loft'), { 0: ink('core', 1) }), art(ROCK, digits('rock'))));
// The same lumps for deepslate. The page puts them on the rock of the game.
tile('loftite_lumps', art(LUMPS, letters('loft'), { 0: ink('umbra', 0) }));
// Raw lumps pressed together, as the game stores its raw ores.
const CHIPS = [
  '1343210123321012', '3444321234432123', '2343210344321134', '1232102333210244', '0121013232101343', '1000122121012332', '2321001010123221', '4432112100122110',
  '3443223321011001', '2332134432100123', '1221033443210234', '0110123332101344', '1012112221013443', '0123401110123332', '1234320012332221', '0234321012221101',
];
tile('loftite_block', art(CHIPS, Object.fromEntries([...'01234'].map((d) => [d, ink('loft', +d)]))));

/* ------------------------------------------------------------- wood */

// Wood that lies in the cave slowly turns, as copper does: first it fades, then noctite creeps in from the joints, and in the
// end only the grain tells that it was wood.
const BOARDS = [
  '3444333344443333', '3333444433333444', '3223333322223333', '1111001111111111', '4433333444413344', '3344443333313444', '3332222333312333', '1110111111110011',
  '4413333444433334', '3314444333344433', '3312333322233333', '1111111000111111', '3333444443331333', '4443333334441444', '2333332222331223', '0111111111110111',
];
const BARK = [
  '1234321123443211', '1234321123443212', '1233321122443212', '1223321012433212', '1123431012333211', '2123431112334211', '2123442112344211', '2113442102344321',
  '1113342102343321', '1213332112343321', '1223321112333221', '1234321012233211', '1234331012343211', '1233431112343211', '1123431122343212', '1123321123443212',
];
const RINGS = [
  '1121122112211211', '1333333333333331', '2344444434444432', '1343333333333431', '1343444433443432', '2343433333343431', '1343434444343431', '1343424224343432',
  '2343434214343431', '1343434434343431', '1343433333344432', '2343444344443431', '1343333333333431', '1344444444434432', '1333333333333331', '1211211221121121',
];
// `#` has turned and `+` is where it is turning.
const LITTLE = [
  '.+##+...........', '..+##+......++..', '...++......+##+.', '..........+####+', '+..........+##++', '.....++.....++..', '....+##+........', '...+####++......',
  '....+####+......', '.....+##+.......', '......++.....+..', '............+#+.', '.++.........+##+', '+##+.........++.', '.+##+...........', '.+###+..........',
];
const MOST = [
  '#######+....+###', '########+..+####', '#########++#####', '################', '##+..+##########', '#+....+#########', '##+...+######++#', '###+++######+..+',
  '+##########+...+', '############+..+', '######+++####++#', '#####+...+######', '####+.....+#####', '#####+...+######', '######+++#######', '#######++#######',
];
const HEART = [
  '################', '################', '################', '####++###+######', '###+..+++.++####', '###+........+###', '####+......+####', '###+........+###',
  '###+.......+####', '####+.......+###', '###+........+###', '####+.++...+####', '#####+##+++#####', '################', '################', '################',
];
const all = (sign) => Array(16).fill(sign.repeat(16));
/** Draws the same wood in two sets of colours. Dust settles in the seams of what has turned. */
const turning = (rows, mask) => (u, v) => {
  const [tone, sign] = [+rows[v][u], mask[v][u]];
  if (sign === '.') return ink('fade', tone);
  if (sign === '+') return tone > 3 ? ink('dust', 1) : tone > 2 ? ink('dust', 0) : ink('turned', tone);
  return rows === BOARDS && v % 4 === 3 && tone === 0 ? ink('dust', 0) : ink('turned', tone);
};
for (const [name, rows, most] of [['planks', BOARDS, MOST], ['log', BARK, MOST], ['log_top', RINGS, HEART]]) {
  for (const list of [rows, most]) art(list.map((r) => r.replace(/[#+]/g, '.')), digits('fade'));
  tile('fading_' + name, turning(rows, LITTLE));
  tile('turning_' + name, turning(rows, most));
  tile('turned_' + name, turning(rows, all('#')));
}

/* ------------------------------------------------ rock of the Ring */

// Umbrite: rock from somewhere else. No lines on it: a line on a block looks like a sticker.
const umbra = digits('umbra');
/** Plain chips, the ground around holes. */
export const UMBRITE = [
  '1223210122221021', '1222210122221012', '0122100222211001', '0011001121110122', '1101121001001123', '2321122210112222', '2222012321122221', '2121011210122110',
  '1110001100011001', '0122210122221012', '1223221222222101', '1222210122222100', '0122101011210011', '1011012200100122', '2220122221012222', '2210012222101121',
];
const mark = (key) => Object.fromEntries(Object.entries(key).map(([c, [ramp, step]]) => [c, ink(ramp, step)]));
const WAYS = [['down', 'sink'], ['still', 'silver'], ['up', 'lift']];
const _ = '................';
const fill = (rows) => Array.from({ length: 16 }, (_x, v) => rows[v] ?? _);

// A meteorite: dents as thumbs leave them in clay, dark above and with a light lower rim. Broken, it is grey metal.
export const DENTS = [[
  '2233221123322122', '2310012233211233', '2100001332100123', '3100011432000012', '3210114321000113', '2344443221101134', '1223322123344432', '2211233211223321',
  '3321110012332211', '2310000001321001', '2100000011320001', '3200000114321013', '3310001143234442', '2344444432122321', '1223332211233210', '1112233221223321',
], [
  '1223322332211233', '2332211000123321', '3321100000012332', '2332000000011322', '1223100000114211', '2112311011443322', '3321234444322113', '2100122332211001',
  '1000013221100000', '2100114322100001', '3344443211310011', '2322332112344443', '1221100123322332', '2310000011233221', '2210000114322112', '1234444432211222',
]];
const METAL = Object.fromEntries([['umbra', 1], ['umbra', 2], ['umbra', 4], ['silver', 0], ['silver', 1]].map(([ramp, step], d) => [d, ink(ramp, step)]));

const plain = art(UMBRITE, umbra);
const HOLE = mark({ 0: ['core', 0], 1: ['core', 2], 4: ['umbra', 4], 5: ['umbra', 5] });
const NICHE = fill({ 3: '...00000000.....', 4: '..0000000000....', 5: '..00010000000...', 6: '.000000001000...', 7: '.0000000000004..', 8: '.0010000000004..', 9: '.000000010000...', 10: '..00000000005...', 11: '..50000000054...', 12: '...4554445.4....' });
// The lift: a shaft in which lumps of loftite hang. They crowd at the end to which it carries.
const SHAFT = [
  '....50000000....', '.....000000.....', '.....0000004....', '....50010000....', '....00000000....', '....00000000....', '.....0000105....', '.....000000.....',
  '....4000000.....', '....00000000....', '....00100000....', '....00000004....', '.....0000000....', '.....0000100....', '....5000000.....', '....40000000....',
];
const LUMP = fill({ 4: '.......b........', 5: '...b..bccb......', 6: '.....bcddcb.....', 7: '.....ccddcb.b...', 8: '..b..bcccbb.....', 9: '......bbb.......', 10: '....b.....b.....' });
/** What lies in the holes: dust at the bottom, hanging, or at the top. The colour follows the way things fall. */
const FILLED = {
  umbrite_hollow: [NICHE, {
    down: fill({ 6: '........a.......', 8: '....a...........', 9: '.....ab...b.....', 10: '..abbcabbcbb....', 11: '...bccbccb......' }),
    still: fill({ 4: '.......a........', 5: '......b....a....', 6: '...ab..cb.......', 7: '...b...bc..b....', 8: '.....a....cb....', 9: '..b....b...a....', 10: '.....b..........' }),
    up: fill({ 3: '...bccbccbb.....', 4: '..abbcabbcb.....', 5: '.....ab...b.....', 7: '....a...........', 8: '........a.......' }),
  }],
  umbrite_rift: [Array(16).fill(_), {
    down: fill({ 2: '..........a.....', 3: '.........bca....', 7: '...a............', 8: '..acb...........', 13: '...........ab...', 14: '..........bcba..' }),
    still: fill({ 1: '...b............', 2: '...ab.......b...', 3: '...........bc...', 8: '.......b........', 9: '......cb....a...', 13: '..b.............', 14: '..ba......b.....' }),
    up: fill({ 1: '..........bcba..', 2: '...........ab...', 7: '..acb...........', 8: '...a............', 12: '.........bca....', 13: '..........a.....' }),
  }],
  lift_side: [SHAFT, {
    down: fill({ 2: '.......a........', 4: '.........b......', 5: '.........a......', 7: '......b.........', 8: '......ab........', 9: '.........b......', 10: '.....bc..a......', 11: '.....abcb.......', 12: '......bcdcb.....', 13: '......cddcb.....', 14: '.....bcdcbb.....', 15: '.....bbccb......' }),
    still: fill({ 1: '.......b........', 3: '.....bc.........', 4: '.....abb..b.....', 6: '.......bcb......', 7: '.......cdcb.....', 8: '.......bbb......', 10: '.....bc.........', 11: '.....bb...b.....', 13: '........cb......', 14: '.......abb......' }),
    up: fill({ 0: '.....bbccb......', 1: '.....bcdcbb.....', 2: '......cddcb.....', 3: '......bcdcb.....', 4: '.....abcb.......', 5: '.....bc..a......', 6: '.........b......', 7: '......ab........', 8: '......b.........', 10: '.........a......', 11: '.........b......', 13: '.......a........' }),
  }],
  lift_top: [NICHE, { down: LUMP, still: LUMP, up: LUMP }],
};
tile('umbrite', art(DENTS[0], umbra));
tile('umbrite_other', art(DENTS[1], umbra));
tile('umbrite_fresh', art(DENTS[0], METAL));
// Holes lie in the plain rock, so that they stay easy to read.
for (const [name, [hole, grains]] of Object.entries(FILLED)) for (const [way, ramp] of WAYS) tile(`${name}_${way}`, over(art(grains[way], letters(ramp)), art(hole, HOLE), name === 'umbrite_rift' ? art(DENTS[0], umbra) : plain));
// The Heart of the Ring is open to the night: black, with grains of dust like stars.
tile('ring_heart_core', art([
  '0000100000001000', '0100000s00000000', '00000000000o0000', '000o000000000000', '00000000S0000100', '0100000000000000', '00000o0000000s00', '0s00000001000000',
  '0000000000000000', '000010000o000000', '00000000000000S0', '00o0000s00000000', '0000000000010000', '0000S00000000000', '0100000000o00000', '0000000100000000',
], { ...mark({ 0: ['core', 0], 1: ['core', 1], o: ['core', 3], s: ['silver', 0], S: ['silver', 2] }) }));
tile('noctite_folds', art(FOLDS, digits('rock')));
export const TILES = Object.fromEntries(Object.entries(PIXELS).map(([name, px]) => [name, encodePng(16, 16, px)]));

/* ------------------------------------------------------------ items */

const shades = (from, colours) => Object.fromEntries(colours.split(' ').map((c, i) => [from[i], c]));
const draw = painter(shades('abcde', COMMON.loft));
export const ICONS = {
  loftite: draw(`
................
................
.........bc.....
........bdec....
.......bdeec....
......bcdedb....
...bc.bcddcb....
..bdecbbcdcb....
..bdedcbccba....
..bcddcabcba....
...bcdcba.a.....
...abccba.......
....abba........
......a.........
................
................
`),
};
