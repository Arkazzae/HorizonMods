// The glider: two cloth panels on a wooden frame that hangs over the player's head, and the bundle it folds into.
import { png } from './png.mjs';

const [WOOD, POLE, BRASS, LEATHER, BAND, CLOTH] = [
  'gear_walnut',
  'gear_pine',
  'gear_brass',
  'gear_leather',
  'gear_sail',
  'glider_cloth',
].map((name) => 'block/' + name);

// `along` is the axis that the grain follows. No face shows more of a texture than there is.
function box(texture, [x, y, z], [X, Y, Z], along = 'x') {
  const [w, h, d] = [X - x, Y - y, Z - z].map((v) => Math.min(16, v));
  const face = (u, v, turned) => [texture, turned ? [0, 0, v, u] : [0, 0, u, v], turned ? 90 : 0];
  return [
    [x, y, z],
    [X, Y, Z],
    null,
    [
      face(d, h, along === 'y'),
      face(d, h, along === 'y'),
      face(w, d, along === 'z'),
      face(w, d, along === 'z'),
      face(w, h, along === 'y'),
      face(w, h, along === 'y'),
    ],
  ];
}

/** From the ridge to an eave, in texels. src/hands.rs has the same numbers. */
export const WIDE = 15;
export const DEEP = 8;

// Half of the wing, flat, with the ridge on the z axis through the middle. Turned round it is the other half.
const wing = [
  box(CLOTH, [8.2, 8.1, 0.2], [22.4, 8.5, 15.8]),
  box(BAND, [17.2, 8.0, 0.1], [20.2, 8.6, 15.9], 'z'),
  box(BAND, [9.6, 8.0, 0.1], [10.6, 8.6, 15.9], 'z'),
  // the beams around the cloth and the rib under it
  box(WOOD, [8, 7.5, -0.7], [22.4, 8.7, 0.5]),
  box(WOOD, [8, 7.5, 15.5], [22.4, 8.7, 16.7]),
  box(WOOD, [21.9, 7.4, -0.7], [23.2, 8.8, 16.7], 'z'),
  box(POLE, [8, 7.4, 7.6], [22, 8.1, 8.4]),
  ...[-1.2, 15].flatMap((z) => [
    box(BRASS, [21.4, 7, z], [23.7, 9.2, z + 2.2]),
    box(LEATHER, [13.6, 7.3, z + 0.3], [14.9, 8.9, z + 1.9]),
  ]),
];
const ridge = [
  box(WOOD, [7.3, 7.3, -1.8], [8.7, 8.8, 17.8], 'z'),
  box(BAND, [6.9, 8.7, 0.1], [9.1, 9.3, 15.9], 'z'),
  ...[-2.4, 16.8].map((z) => box(BRASS, [6.9, 6.9, z], [9.1, 9.2, z + 1.6])),
  ...[-0.3, 14.9].map((z) => box(LEATHER, [7, 7, z], [9, 9.4, z + 1.4])),
];
// Drawn between any two places, as long as one block.
const beam = [box(POLE, [7.5, 0, 7.5], [8.5, 16, 8.5], 'y')];
const cord = [box(LEATHER, [7.75, 0, 7.75], [8.25, 16, 8.25], 'y')];
const joint = [box(BRASS, [7, 7, 7], [9, 9, 9])];
const handle = [
  box(WOOD, [7.3, 7.3, 4.6], [8.7, 8.7, 11.4], 'z'),
  box(LEATHER, [7.1, 7.1, 6], [8.9, 8.9, 10], 'z'),
  ...[4, 11].map((z) => box(BRASS, [7.1, 7.1, z], [8.9, 8.9, z + 1])),
];

// Rolled up around the ridge, with two straps.
const roll = [
  box(WOOD, [-4, 7.4, 7.4], [20, 8.6, 8.6]),
  ...[-4.8, 19.2].map((x) => box(BRASS, [x, 7, 7], [x + 1.6, 9, 9])),
  box(CLOTH, [-2.4, 6.1, 6.7], [18.4, 9.9, 9.3]),
  box(CLOTH, [-2.4, 6.7, 6.1], [18.4, 9.3, 9.9]),
  ...[-1.2, 14.6].flatMap((x) => [
    box(BAND, [x, 6, 6.6], [x + 2.6, 10, 9.4]),
    box(BAND, [x, 6.6, 6], [x + 2.6, 9.4, 10]),
  ]),
  ...[3.6, 11.2].flatMap((x) => [
    box(LEATHER, [x, 5.8, 6.4], [x + 1.2, 10.2, 9.6]),
    box(LEATHER, [x, 6.4, 5.8], [x + 1.2, 9.6, 10.2]),
    box(BRASS, [x - 0.2, 9.9, 7.3], [x + 1.4, 10.5, 8.7]),
  ]),
];

const hand = { rotation: [0, 90, 72], translation: [0, 2, 0], scale: [0.7, 0.7, 0.7] };
const held = { rotation: [0, 0, 0], translation: [1, 2, -1], scale: [0.5, 0.5, 0.5] };
const display = {
  thirdperson_righthand: hand,
  thirdperson_lefthand: hand,
  firstperson_righthand: held,
  firstperson_lefthand: held,
  ground: { rotation: [0, 0, 0], translation: [0, 2, 0], scale: [0.45, 0.45, 0.45] },
  fixed: { rotation: [0, 180, 0], translation: [0, 0, 0], scale: [0.7, 0.7, 0.7] },
  head: { rotation: [0, 0, 0], translation: [0, 13, 0], scale: [0.8, 0.8, 0.8] },
};

export const models = {
  glider: { boxes: roll, display },
  glider_roll: { boxes: roll },
  glider_wing: { boxes: wing },
  glider_ridge: { boxes: ridge },
  glider_beam: { boxes: beam },
  glider_cord: { boxes: cord },
  glider_joint: { boxes: joint },
  glider_handle: { boxes: handle },
};

const WEAVE = ['f3e8cf', 'eadcbc', 'dfcda7', 'c9b48b'];
function cloth(x, y) {
  // two seams, and folds that run down from the ridge
  if (y % 8 === 7) return WEAVE[3];
  const k = (x * 13 + y * 29 + x * y * 5) % 17;
  return WEAVE[k < 3 ? 0 : k < 13 - (x > 11 ? 4 : 0) ? 1 : 2];
}
const COLOURS = {
  o: '4a2c1b',
  w: 'f6ecd6',
  c: 'dfcda7',
  s: 'f0823a',
  S: 'c4571f',
  b: 'e0b040',
  r: '6b4128',
  h: '8a5a34',
};
const ICON = [
  '................',
  '......oooo......',
  '....oowwccoo....',
  '..ooswwwcccSoo..',
  'oossswwwcccSSSoo',
  'bosswwoooocccSob',
  'booooo....ooooob',
  'r.r..........r.r',
  'r..r........r..r',
  '.r.r........r.r.',
  '.r..r......r..r.',
  '..r.r......r.r..',
  '..rr........rr..',
  '.ohho......ohho.',
  '..oo........oo..',
  '................',
];
export const textures = {
  'block/glider_cloth': png(cloth).toString('base64'),
  'item/glider': png((x, y) => COLOURS[ICON[y][x]] ?? null).toString('base64'),
};
