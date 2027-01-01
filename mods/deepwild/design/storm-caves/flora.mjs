// What grows in the Storm Caves, and the lights that come out of them.
import { fromRows, ink } from '../../../../shared/mobs/rig.mjs';
import { around, box, card, on, painter } from '../kit.mjs';
import { FLORA, key, PIXELS, shape, tile } from './fulgurite.mjs';
import { COMMON } from './palette.mjs';

export { FLORA, PIXELS };
const art = (keys, ...rows) => fromRows(rows, keys);

/* ------------------------------------------------- the storm flower */

// Dry leaves on the ground, and a bud that hangs its head until it rains.
const STEM = art(key('stem'), '...23...', '...23...', '...12...', '...23...', '4..12...', '34.23..4', '.3412.43', '..31234.', '3..123..', '4341234.', '.3312334', '..1121..');
const BUD = art(key('petal', { h: ink('husk', 1), H: ink('husk', 2), j: ink('husk', 3) }), '1221', '2331', '1232', '2321', 'hjHh', 'hHhh');
const PETAL = art(key('petal'), '..5..', '.454.', '34543', '23432', '12321', '.121.');
const SPARKS = art(key('bolt'), '3...3', '21.12', '.121.', '..1..', '..0..', '..0..');
tile('storm_flower', on([[0, 0, 8, 12, STEM], [8, 0, 4, 6, BUD], [12, 0, 4, 4, (u, v) => ink('petal', 1 + ((u + v) % 3 ? 1 : 0))], [8, 6, 5, 6, PETAL], [0, 12, 4, 4, (u, v) => ink('husk', 1 + (v < 2 ? 1 : 0))], [5, 12, 5, 4, SPARKS], [11, 12, 5, 4, SPARKS]]));
tile('storm_sparks', on([[0, 0, 5, 6, SPARKS]]));
const stems = [0, 90].map((y) => card([8, 0, 8], [0, 0, 8, 12], { y: y + 45 }));
FLORA.storm_flower_shut = shape('storm_flower_shut', 'storm_flower', [
  ...stems,
  box([7.4, 11, 7.4], [8.6, 13, 8.6], { side: [0, 12, 1, 2], up: [0, 12, 1, 1] }),
  box([6, 7, 9], [10, 13, 13], { side: [8, 0, 4, 6], up: [0, 12, 4, 4], down: [12, 0, 4, 4] }, { turn: [[8, 12, 9], { x: -18 }] }),
]);
FLORA.storm_flower_open = shape('storm_flower_open', 'storm_flower', [
  ...stems,
  box([7, 11, 7], [9, 13, 9], { side: [0, 12, 2, 2], up: [0, 12, 2, 2] }),
  ...around(5, (y) => card([8 + Math.sin((y * Math.PI) / 180), 12, 8 + Math.cos((y * Math.PI) / 180)], [8, 6, 5, 6], { x: 58, y })),
  ...around(4, (y) => card([8 + Math.sin((y * Math.PI) / 180) * 0.6, 12.4, 8 + Math.cos((y * Math.PI) / 180) * 0.6], [8, 6, 5, 6], { x: 26, y }), 36),
  ...[45, 135].map((y) => card([8, 13, 8], [0, 0, 5, 6], { y }, 0, 'storm_sparks')),
]);

/* ----------------------------------------------- the living stones */

// Two halves that look like a split pebble. After rain a daisy comes out of the crack.
const TOPS = (ramp) => [art(key(ramp), '34543', '45154', '35213'), art(key(ramp), '35253', '41554', '34543')];
const FOOT = (ramp) => art(key(ramp), '34443', '23332', '12221');
const DAISY = art({ w: ink('daisy', 3), W: ink('daisy', 2), y: ink('daisy', 1), o: ink('daisy', 0) }, '.w.w.w.', 'wwWwWww', '.WWyWW.', 'wwyoyww', '.WWyWW.', 'wwWwWww', '.w.w.w.');
tile('living_stones', on([
  ...['pebble', 'rose'].flatMap((ramp, i) => [[i * 5, 0, 5, 3, TOPS(ramp)[0]], [i * 5, 3, 5, 3, TOPS(ramp)[1]], [i * 5, 6, 5, 3, FOOT(ramp)]]),
  [0, 9, 7, 7, DAISY], [7, 9, 3, 3, (u, v) => ink('daisy', u === 1 && v === 1 ? 1 : 0)], [10, 0, 5, 2, () => ink('slit', 0)],
]));
/** One plant: where, how big, how it is turned, which of the two colours, and whether it blooms. */
const stone = ([x, z], s, y, kind, bloom) => {
  const turn = { turn: [[x, 0, z], { y }] };
  const half = (from, to, top) => box([x - 2.5 * s, 0, z + from * s], [x + 2.5 * s, 3 * s, z + to * s], { side: [kind * 5, 6, 5, 3], up: [kind * 5, top, 5, 3] }, turn);
  return [
    half(-2.9, -0.35, 0), half(0.35, 2.9, 3),
    box([x - 2.2 * s, 0, z - 0.4 * s], [x + 2.2 * s, 2.2 * s, z + 0.4 * s], { side: [10, 0, 4, 2], up: [10, 0, 4, 1] }, turn),
    ...(bloom ? [
      { from: [x - 3.5, 3 * s + 0.8, z - 3.5], to: [x + 3.5, 3 * s + 0.8, z + 3.5], rotation: { origin: [x, 3 * s, z], x: 0, z: 0, y: y + 20 }, shade_direction_override: 'up', faces: { up: { uv: [0, 9, 7, 16], texture: '#all' }, down: { uv: [0, 9, 7, 16], texture: '#all' } } },
      box([x - 1, 3 * s, z - 1], [x + 1, 3 * s + 1.5, z + 1], { side: [7, 9, 2, 2], up: [7, 9, 3, 3] }, { turn: [[x, 0, z], { y: y + 20 }] }),
    ] : []),
  ];
};
const STONES = [[[4.5, 5], 1.15, 12, 0, 1], [[11, 4.5], 0.85, -30, 1, 0], [[10, 11], 1.1, 40, 1, 1], [[4, 11.5], 0.75, -15, 0, 0], [[13.8, 8.2], 0.6, 70, 0, 1]];
for (const [name, open] of [['shut', 0], ['open', 1]]) FLORA['living_stones_' + name] = shape('living_stones_' + name, 'living_stones', STONES.flatMap(([at, s, y, kind, bloom]) => stone(at, s, y, kind, open && bloom)));

/* -------------------------------------------------------- the lights */

// The day lamp: static fluff in a cage of copper. It fills up under fulgurite and gives the light back at night.
const PLATE = art(key('copper'), '3444444443', '4333333334', '4322222234', '4323333234', '4323443234', '4323443234', '4323333234', '4322222234', '4333333334', '2333333332');
const RIM = art(key('copper'), '4443444344', '1121112112');
const POST = (u, v) => ink('copper', v % 4 === 1 ? 4 : v % 4 === 3 ? 1 : 2);
tile('day_lamp', on([[0, 0, 10, 10, PLATE], [0, 10, 10, 2, RIM], [10, 0, 2, 8, POST], [0, 12, 4, 4, (u, v) => ink('copper', 3 - v + (u ? 0 : 1))]]));
const FLUFF = ['...3...3..', '.3.33.33..', '..3233233.', '3322222233', '.32222223.', '.322222233', '3322222223', '.332223323', '..33.33...', '.3...3....'];
for (const [name, ramp] of [['fluff', 'crust'], ['fluff_full', 'warm']]) tile(name, on([[0, 0, 10, 10, art(key(ramp), ...FLUFF)], [10, 0, 6, 6, art(key(ramp), '233232', '322323', '232233', '322322', '223232', '122121')]]));
for (const [name, fluff] of [['day_lamp', 'fluff'], ['day_lamp_full', 'fluff_full']])
  FLORA[name] = shape(name, 'day_lamp', [
    box([3, 0, 3], [13, 2, 13], { side: [0, 10, 10, 2], up: [0, 0, 10, 10], down: [0, 0, 10, 10] }),
    box([3, 10, 3], [13, 12, 13], { side: [0, 10, 10, 2], up: [0, 0, 10, 10], down: [0, 0, 10, 10] }),
    box([6, 12, 6], [10, 14, 10], { side: [0, 12, 4, 2], up: [3, 3, 4, 4] }),
    ...[[3.5, 3.5], [11.5, 3.5], [3.5, 11.5], [11.5, 11.5]].map(([x, z]) => box([x, 2, z], [x + 1, 10, z + 1], { side: [10, 0, 1, 8] })),
    box([5, 3, 5], [11, 9, 11], { side: [10, 0, 6, 6], up: [10, 0, 6, 6], down: [10, 0, 6, 6] }, { tile: fluff }),
    ...[45, 135].map((y) => card([8, 1.5, 8], [0, 0, 10, 10], { y }, 0, fluff)),
  ]);
// A shard in a bracket on the wall, which is at z = 0.
FLORA.shard_sconce = shape('shard_sconce', 'day_lamp', [
  box([6, 4, 0], [10, 10, 1], { side: [0, 0, 4, 6], up: [0, 10, 4, 1], down: [0, 10, 4, 1] }),
  box([7, 5, 1], [9, 7, 4], { side: [10, 0, 2, 2], up: [10, 0, 2, 3], down: [10, 0, 2, 3] }),
  box([6, 6, 3], [10, 8, 7], { side: [0, 12, 4, 2], up: [3, 3, 4, 4], down: [3, 3, 4, 4] }),
  box([7, 8, 4], [9, 15, 6], { side: [4, 1, 2, 7], up: [9, 9, 2, 2] }, { turn: [[8, 8, 5], { x: 12 }], tile: 'fulgurite_glass' }),
  box([8.6, 8, 4.2], [9.8, 12, 5.4], { side: [9, 1, 1, 4], up: [9, 9, 1, 1] }, { turn: [[9, 8, 5], { z: -22 }], tile: 'fulgurite_glass' }),
]);

/* --------------------------------------------------------- the items */

const shades = (letters, colours) => Object.fromEntries([...letters].map((letter, i) => [letter, colours.split(' ')[i]]));
const draw = painter({
  ...shades('abcde', COMMON.glass), ...shades('12345', COMMON.crust), ...shades('oyYw', COMMON.bolt), ...shades('uvst', '6b4a2e 9a6f45 c4965f e6c08a'),
  g: '4e6b7a', G: '8fb8c6', H: 'c4e4ea', q: '2f486a66', Q: '6f9fc055',
});
export const ICONS = {
  bottled_lightning: draw(`
................
......uvvu......
......vssv......
.....gGHHGg.....
......gHGg......
......gqGg......
.....gqqqGg.....
....gHqqyYGg....
...gHqqyYyqGg...
...gHqyYyqqGg...
...gqqYwwYyGg...
...gqqqqYyqGg...
...gGqqYyqqGg...
....gGyYqGGg....
.....gggggg.....
................`),
  fulgurite_shard: draw(`
................
...........ddc..
..........deec..
.........ddeb...
...54...ddcb1...
...343.4dcb1....
....2344cb21....
.....23dcb1.....
.....34cb21.....
....34dcb1......
...34dcb21......
...3dcb21.......
..34cb21........
..3cb21.........
..2221..........
................`),
  static_fluff: draw(`
................
.......t....t...
...t...ts..t....
....ts.sst.s.t..
..t..sstssss....
...ssstttsssst..
....sttwttssv...
.tsssttttsssst..
...svttttssv....
...vsssttsssst..
..t.vssssssv....
....svvssvvs.t..
...t.uvvvvu.....
.....t.uu.t.....
....t.....t.....
................`),
};
