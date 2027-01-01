// The ferns of the zoned gardens: a tree fern from whole blocks, young fronds that are still rolled up, and a fern that
// grows out of rock. They share the colours of the river fern.
import { fromRows, ink } from '../../../../shared/mobs/rig.mjs';
import { bent, block, canvas, cube, drawn, every, frond, go, leaning, model, plain, Shape, Sheet, turnY } from './plants.mjs';

const tile = (name, draw) => { const sheet = new Sheet(name); const pic = sheet.add(16, 16, draw); sheet.save(); return pic; };

/* ------------------------------------------------ the tree, in whole blocks */

// Old fronds leave low steps on the trunk, as on a palm: a pale edge with a shadow under it, in staggered rows.
tile('tree_fern_log', drawn('bark', [
  '2233222112332221', '3444332123444332', '2333221112333211', '1122111211221112', '2112212221121122', '1221223321122233', '2212334432123344', '1111233321111233',
  '2211122211211122', '1221211212212112', '2344322112344321', '3455433223445332', '2333321112333221', '1211111221211122', '2122123321221233', '1211234431121234',
]));
tile('tree_fern_log_top', drawn('bark', [
  '2212211221122122', '1333433334433331', '2344444344444332', '2444333443334441', '1443344444433342', '1434443333444341', '2344433223344432', '2344321112344431',
  '1443321001233441', '2443321001234442', '2344432112334431', '1344443223444341', '1434344444433342', '2344333443334432', '1333443333443331', '2122112211221122',
]));
/** Leaflets on both sides of a rib that hangs from (x, y). They are two pixels thick and droop, and none is like the next. */
const plume = (set, x, y, long, tone, turns) => {
  for (let k = 0, v = 0; v < long - 1; k++) {
    for (const side of [-1, 1]) {
      const reach = v > long - 4 ? 1 : Math.min(turns[(k * 2 + (side > 0 ? 1 : 0)) % turns.length], 2 + k);
      for (let i = 1; i <= reach; i++) {
        const at = y + v + Math.floor(i / 2) + (side > 0 ? 1 : 0);
        set(x + side * i, at + 1, 'fern', tone - 2 - (side > 0 ? 1 : 0));
        set(x + side * i, at, 'fern', tone - (side > 0 ? 1 : 0) + (i === reach ? 1 : 0));
      }
    }
    v += k % 3 === 2 ? 4 : 3;
  }
  for (let v = 0; v < long; v++) set(x, y + v, 'fern', v > long - 3 ? tone + 1 : tone - 1);
};
// The crown: fronds hang over each other in two layers, with a few holes between them.
tile('tree_fern_leaves', canvas(16, 16, (set) => {
  for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) set(x, y, 'fern', [1, 2, 2, 1, 1, 2, 1, 0][(x + (y >> 2) * 3) % 8]);
  plume(set, 7, 4, 15, 3, [4, 3, 3, 4]);
  plume(set, 15, 9, 15, 3, [3, 4, 4, 3]);
  plume(set, 3, -3, 14, 4, [3, 4, 4, 3, 3]);
  plume(set, 11, 0, 13, 4, [4, 4, 3, 4, 3]);
  for (const [x, y] of [[0, 2], [7, 1], [7, 2], [15, 7], [8, 13], [0, 12], [1, 13], [13, 14], [14, 14], [5, 11]]) set(x, y);
}, true));
// Two ends of fronds, hanging.
const ends = canvas(16, 16, (set) => {
  plume(set, 4, 0, 14, 4, [3, 4, 4, 3, 2, 2]);
  plume(set, 11, -1, 12, 4, [4, 3, 3, 2, 2]);
});
const TIPS = tile('tree_fern_fronds', ends);

// Without its bark: pale fibres, the shallow scars of fronds that fell off and the dark ring around the pith.
tile('stripped_tree_fern_log', drawn('heart', [
  '3343233433234332', '3343233433334332', '3342112433234332', '3321331333234332', '3323443333234332', '3343333433234333', '3343233433234333', '3343233432112332',
  '3333233421331332', '3343233423443332', '2343233433333342', '2343333433234332', '3343231123234332', '3343213312334332', '3333234432234332', '3343233433234332',
]));
tile('stripped_tree_fern_log_top', drawn('heart', [
  '3433343343334333', '3322232222322233', '4233333333333324', '3233444334443323', '3234433333344323', '3234332222334323', '3233321111233324', '4233211331123323',
  '3233213443123324', '3234211331123323', '3234321111233323', '4233332222333323', '3233443333444323', '3233344444333324', '3322222322222233', '3343334333433343',
]));

for (const name of ['tree_fern_log', 'stripped_tree_fern_log']) {
  const pillar = { end: name + '_top', side: name };
  plain(name, 'cube_column', pillar);
  plain(name + '_horizontal', 'cube_column_horizontal', pillar);
  block(name, 'log', {
    variants: {
      'axis=x': { model: `deepwild:block/${name}_horizontal`, x: 90, y: 90 },
      'axis=y': { model: 'deepwild:block/' + name },
      'axis=z': { model: `deepwild:block/${name}_horizontal`, x: 90 },
    },
  });
}
cube('tree_fern_leaves');
block('tree_fern_leaves', 'leaves', { young: 'fiddleheads', variants: { '': { model: 'deepwild:block/tree_fern_leaves' } } });
const hanging = new Shape();
[45, 135].forEach((yaw) => hanging.card([8, 0, 8], turnY(yaw), TIPS));
model('tree_fern_fronds', hanging, 'tree_fern_fronds');
block('tree_fern_fronds', 'hanging', { box: [2, 2, 2, 14, 16, 14], variants: { '': every(['tree_fern_fronds']) }, icon: ends });

/* ---------------------------------------------------- the small ferns */

const sheet = new Sheet('small_ferns', 48);
const SMALL = sheet.add(9, 20, frond(9, 20, [[4, 3, 1], [8, 4, 2], [12, 4, 2], [16, 2, 1]], [[6, 4, 1], [10, 4, 2], [14, 3, 1], [17, 1, 1]]));
// A rolled frond wears brown scales on its back.
const STALK = sheet.add(2, 5, drawn('fern', ['43', '43', '42', '32', '32']));
const ROLL = sheet.add(2, 3, drawn('fern', ['54', '54', '43']));
const SCALES = sheet.add(2, 3, fromRows(['43', '43', '32'], Object.fromEntries([...'012345'].map((k, i) => [k, ink('bark', i)]))));
sheet.save();

/** A frond that is still rolled up: a stalk, and a spiral of ever shorter pieces. */
function roll(shape, at, yaw, size, lean = 0) {
  const path = [[4.5, 4, 2], [4.5, 1, 2], [3.5, -5, 2], [2.5, 14, 1.9], [2.5, 50, 1.9], [2.4, 92, 1.8], [2.2, 136, 1.7], [1.9, 182, 1.6], [1.6, 232, 1.4], [1.3, 290, 1.2]];
  path.forEach(([long, tilt, thick], i) => {
    const m = leaning(yaw, tilt + lean);
    const t = (thick * size ** 0.5) / 2;
    shape.box(at, m, [-t, 0, -t], [t, long * size + 0.3, t], { side: i < 3 ? STALK : ROLL, up: i < 3 ? STALK : SCALES, down: SCALES });
    at = go(at, m, [0, long * size, 0]);
  });
}
const foot = (yaw, out, y) => go([8, y, 8], turnY(yaw), [0, 0, out]);
const young = new Shape();
[[20, 3, 0.95], [150, 3.5, 0.72], [265, 3, 0.55]].forEach(([yaw, out, size]) => roll(young, foot(yaw, out, 0), yaw + 40, size, 3));
[75, 205, 320].forEach((yaw) => bent(young, foot(yaw, 1.5, 0), yaw, [52, 78, 104], SMALL, { fold: 20, length: 15, skip: 5 }));
model('fiddleheads', young, 'small_ferns');
block('fiddleheads', 'standing', {
  box: [2, 0, 2, 14, 13, 14],
  pieces: 'fern_shoot',
  most: 2,
  states: { turn: ['0', '1', '2', '3'] },
  variants: Object.fromEntries([0, 90, 180, 270].map((y, i) => ['turn=' + i, { model: 'deepwild:block/fiddleheads', ...(y && { y }) }])),
  icon: drawn('fern', [
    '................', '....3445........', '...34..54.......', '...33.3.54......', '...32.44.5..345.', '...322..45.33.54', '....2334.5.32.45', '.........4..2344', '.........4....4.', '........43....3.', '........43...33.', '.......43....32.', '.3.....43...32..', '34.43..32...32..', '.3343.332..332..', '...2332222322...',
  ]),
});
// The wall is on the north side.
const rock = new Shape();
[-74, -44, -14, 20, 50, 78].forEach((yaw, i) => bent(rock, [8 + yaw / 40, 9 + (i % 2), 0.4], yaw, [48, 74, 104, 132].map((v) => v + (i % 2) * 14), SMALL, { fold: 20 }));
roll(rock, [6.5, 9, 0.8], 10, 0.5, 20);
model('rock_fern', rock, 'small_ferns');
const WAYS = ['south', 'west', 'north', 'east'];
const quarter = ([x, y, z, a, b, c]) => [16 - c, y, x, 16 - z, b, a];
let box = [2, 4, 0, 14, 15, 9];
const shapes = { properties: ['facing'], values: {} };
for (const way of WAYS) {
  shapes.values[way] = [box.map((v) => v / 16)];
  box = quarter(box);
}
block('rock_fern', 'hanging', {
  shapes,
  states: { facing: WAYS },
  variants: Object.fromEntries(WAYS.map((way, i) => ['facing=' + way, { model: 'deepwild:block/rock_fern', ...(i && { y: 90 * i }) }])),
  icon: canvas(16, 16, (set) => {
    // Two fronds that grow out of the left edge and hang down at their ends.
    const lay = (pic, w, h, top, droop) => {
      for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) if (pic(u, v)) set(h - 1 - v, top + u + Math.round(((h - 1 - v) / h) ** 2 * droop), 'fern', pic(u, v).step);
    };
    lay(frond(7, 11, [[3, 3, 1], [7, 2, 1]], [[5, 3, 1], [9, 1, 1]]), 7, 11, 6, 5);
    lay(frond(9, 16, [[3, 3, 1], [7, 4, 2], [11, 3, 1]], [[5, 4, 1], [9, 3, 2], [13, 2, 1]]), 9, 16, 0, 5);
  }),
});
