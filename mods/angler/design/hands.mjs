// The rods, the tackle and the fish as models. The mod itself shows flat pictures, as the game does. The Handcrafted
// resource pack puts these in the hands, and with them comes a rod that bends and a reel that turns.
import { readFileSync } from 'node:fs';
import { fishDrawings } from '../../../shared/fish-art.mjs';
import { artPalette } from '../../../shared/food-palette.mjs';
import { chitinRod, encodePng, encodeTiles, fish, gear, lists, materialTiles, starterForms, starterRod } from './assets.mjs';
import { bobber } from './bobber.mjs';
import { box, boxes, faces, tileSet } from './boxes.mjs';
import { broodFish } from './brood.mjs';
import { heldItem } from './held.mjs';
import { fishSolid } from './sections.mjs';
import { drawing } from './wild-tools.mjs';

const assets = 'assets/angler/';
// Append only: rods are known by their index in the album, on the wire and to the models.
export const rods = [...lists.flatMap((g) => g[1]), chitinRod];
export const rodIds = [
  'bamboo_rod',
  'reinforced_rod',
  'cork_rod',
  'gilded_rod',
  'abyssal_rod',
  'ice_rod',
  'fishing_rod',
  'crimson_rod',
  'warped_rod',
  'netherite_rod',
  'void_rod',
  'pearl_rod',
  'chitin_rod',
];
// Display-space pixels before ItemInHandLayer applies the player's arm pose.
export const thirdPersonTip = [1.08, 18.75, 2.1];
function rodDisplay(guide, cord) {
  const { origin, angle } = guide.rotation;
  const tilt = (angle * Math.PI) / 180;
  function hands(rotation, size, target, line = guide) {
    // In third person, meet the cord where it passes through the last guide.
    const [x, y, out] = [line, guide, line].map((el, i) => (el.from[i] + el.to[i]) / 2 - origin[i]);
    const dx = origin[0] + x * Math.cos(tilt) - y * Math.sin(tilt) - 8;
    const dy = origin[1] + x * Math.sin(tilt) + y * Math.cos(tilt) - 8;
    const [, yaw, roll] = rotation.map((d) => (d * Math.PI) / 180);
    const across = dx * Math.cos(roll) - dy * Math.sin(roll);
    const offset = [
      across * Math.cos(yaw) + out * Math.sin(yaw),
      dy * Math.cos(roll) + dx * Math.sin(roll),
      out * Math.cos(yaw) - across * Math.sin(yaw),
    ];
    const right = {
      rotation,
      translation: offset.map((v, i) => target[i] - size * v),
      scale: [size, size, size],
    };
    // Minecraft reverses the yaw and roll of the left display, but does not
    // reflect the mesh. Mirror across the starter's flat side or the diagonal
    // shaft of a 3D rod to keep its reel toward the player.
    const left = {
      ...right,
      rotation: out === 0 ? [0, rotation[1] - 180, -rotation[2]] : [0, rotation[1], rotation[2] - 90],
    };
    return [right, left];
  }
  const [firstperson_righthand, firstperson_lefthand] = hands([0, 76, -14], 0.51, [0, 7, -7]);
  const [thirdperson_righthand, thirdperson_lefthand] = hands([0, -90, 40], 0.8, thirdPersonTip, cord);
  return {
    ...starterForms[0].display,
    firstperson_righthand,
    firstperson_lefthand,
    thirdperson_righthand,
    thirdperson_lefthand,
  };
}
function mirrored(elements) {
  return elements.map(({ from, to, faces }) => ({
    from: [16 - to[0], from[1], from[2]],
    to: [16 - from[0], to[1], to[2]],
    faces: { ...faces, east: faces.west, west: faces.east },
  }));
}
const modelFor = (model) => ({ type: 'minecraft:model', model });
const model = (id) => modelFor('angler:' + id);

/** Writes the models with `put`, which takes a path and bytes, and `json`. */
export function heldTackle({ put, json }) {
  const png = (path, tile) => put(assets + 'textures/' + path + '.png', encodeTiles([tile]));
  // A slot keeps the flat picture.
  function use(id, held, ns = 'angler') {
    json('assets/' + ns + '/items/' + id + '.json', {
      model: {
        type: 'minecraft:select',
        property: 'minecraft:display_context',
        cases: [{ when: 'gui', model: modelFor(ns + ':item/' + id) }],
        fallback: held,
      },
    });
  }
  function body(o, id, geometry) {
    const body = heldItem(o, id, geometry);
    put(assets + 'textures/item/' + id + '_body.png', encodePng(body.samples, 64, 64));
    json(assets + 'models/item/' + id + '_body.json', body.json);
    return model('item/' + id + '_body');
  }
  function rodModel(o, id, index) {
    const tex = tileSet(o, 'item/' + id + '/', png);
    const elements = ['butt', 'reel', 'spool', 'crank'].flatMap((n) => boxes('rod_' + n, 0, true));
    ['thick_eye', 'thick', 'thin_eye', 'thin', 'thin_eye', 'thin', 'thin_eye', 'tip'].forEach((n, i) =>
      elements.push(...boxes('rod_' + n, 11 + i * 3, true)),
    );
    const cord = box([7.91, 1.1, 9.26], [8.09, 24.05, 9.44], 'iron');
    const guide = box([7.62, 23.72, 8.48], [8.38, 24.22, 9.55], 'steel');
    cord.rotation = { origin: [8, 8, 8], axis: 'z', angle: -45 };
    guide.rotation = cord.rotation;
    elements.push(cord, guide);
    // Face the reel and guides inwards, toward the line, in the main hand.
    for (const { from, to, faces } of elements) {
      for (const i of [0, 2]) [from[i], to[i]] = [16 - to[i], 16 - from[i]];
      for (const [a, b] of [
        ['west', 'east'],
        ['north', 'south'],
      ]) {
        [faces[a], faces[b]] = [faces[b], faces[a]];
      }
    }
    json(assets + 'models/item/' + id + '_hand.json', {
      textures: { ...tex, particle: '#rod_wood' },
      display: rodDisplay(guide, cord),
      elements,
    });
    const { palette, boxes: pieces } = bobber(index);
    const texture = 'item/' + id + '/float';
    png(
      texture,
      Array.from({ length: 256 }, (_, i) => '#' + palette[Math.floor(i / 16) % palette.length]),
    );
    const hanging = [];
    function add(a, b, slot) {
      const element = box(a, b, 'float');
      for (const f of Object.values(element.faces)) f.uv = [1, slot, 2, slot + 1];
      hanging.push(element);
    }
    add([7.91, 10.9, 7.91], [8.09, 16, 8.09], 5);
    const place = (v) => v.map((x, j) => [8, 8.4, 8][j] + x * 0.84);
    for (const [a, b, slot] of pieces) add(place(a), place(b), slot);
    hang(index, { float: 'angler:' + texture }, hanging);
    movingRod(index, tex);
    return model('item/' + id + '_hand');
  }
  // The mod hangs these from the rod tip in first person and lets them swing.
  // Each hangs from the middle of the top of its block.
  function hang(index, textures, elements) {
    json(assets + 'models/gear/float_' + index + '.json', { textures: { ...textures, particle: Object.values(textures)[0] }, elements });
  }
  // The parts of a rod that bend and turn in first person, one block pixel each:
  // the reel sits on the south side, and every link starts at the bottom of its block.
  function gearModel(name, textures, elements) {
    json(assets + 'models/gear/' + name + '.json', { textures: { ...textures, particle: Object.values(textures)[0] }, elements });
  }
  function movingRod(index, textures) {
    const parts = ['butt', 'reel', 'spool', 'crank', 'thick_eye', 'thick', 'thin_eye', 'thin', 'tip'];
    for (const name of parts) gearModel('rod_' + index + '_' + name, textures, boxes('rod_' + name));
    gearModel('rod_' + index + '_crank_left', textures, mirrored(boxes('rod_crank')));
  }
  // The starter is one stiff shaft. Cut it where the links of the other rods meet.
  function movingStarter(index) {
    const textures = { willow: 'angler:item/willow' };
    const cube = (from, to, uv) => ({
      from,
      to,
      faces: Object.fromEntries(faces.map((d) => [d, { texture: '#willow', uv }])),
    });
    const steel = [8, 12, 9, 13],
      red = [0, 13, 1, 14],
      wood = [1, 0, 2, 1];
    // Its 26 pixels are stretched over the 35 of a jointed rod.
    const stretch = 35 / 26;
    const shaft = starterForms[1].elements
      .filter(({ from, to }) => Math.abs(from[0] + to[0] + 2) < 1e-6)
      .map(({ from, to, faces }) => ({
        low: (from[1] + 1) * stretch,
        high: (to[1] + 1) * stretch,
        half: (to[0] - from[0]) / 2,
        uv: faces.north.uv,
      }));
    // A link reaches a little into the one before it, so that a bend leaves no gap.
    function cut(start, end, overlap = 0) {
      return shaft.flatMap(({ low, high, half, uv: [u, v, r, b] }) => {
        const a = Math.max(low, start - overlap),
          z = Math.min(high, end);
        if (z - a < 1e-6) return [];
        const at = (y) => b - ((y - low) / (high - low)) * (b - v);
        return [cube([8 - half, a - start, 8 - half], [8 + half, z - start, 8 + half], [u, at(z), r, at(a)])];
      });
    }
    const name = 'rod_' + index + '_';
    gearModel(name + 'butt', textures, cut(0, 11));
    gearModel(name + 'reel', textures, [
      cube([7.4, 6, 9], [8.6, 7, 10.4], steel),
      cube([8.8, 5, 9.6], [9.4, 8, 12.4], steel),
      cube([6.6, 5, 9.6], [7.2, 8, 12.4], steel),
    ]);
    gearModel(name + 'spool', textures, [
      cube([7.2, 5.5, 10], [8.8, 7.5, 12], wood),
      cube([7.22, 5.3, 10.5], [8.78, 7.7, 11.5], [0, 8, 1, 11]),
    ]);
    const crank = [
      cube([5, 6, 10.5], [6.6, 7, 11.5], steel),
      cube([4, 6, 10.5], [5, 7, 13.5], steel),
      cube([2, 5.9, 12.4], [4, 7.1, 13.6], red),
    ];
    gearModel(name + 'crank', textures, crank);
    gearModel(name + 'crank_left', textures, mirrored(crank));
    for (let i = 0; i < 8; i++) {
      const link = cut(11 + 3 * i, i === 7 ? 35.1 : 14 + 3 * i, 0.4);
      if (i % 2 === 0) {
        const out = i ? 9.5 : 10;
        link.push(cube([7.6, 1, 8.4], [8.4, 1.8, out], [4, 12, 5, 13]));
      }
      gearModel(name + 'link_' + i, textures, link);
    }
  }
  png('item/rod_line', Array(256).fill('#ffffff'));
  gearModel('rod_line', { line: 'angler:item/rod_line' }, [
    {
      from: [7.88, 0, 7.88],
      to: [8.12, 3, 8.12],
      faces: Object.fromEntries(faces.map((d) => [d, { texture: '#line', uv: [0, 0, 1, 1], tintindex: 0 }])),
    },
  ]);

  for (const [i, o] of rods.entries()) if (o !== starterRod) use(rodIds[i], rodModel(o, rodIds[i], i));
  png('item/willow', materialTiles(starterRod).willow);
  for (const [i, name] of ['basic', 'cast'].entries())
    json(assets + 'models/item/' + name + '.json', {
      ...starterForms[i],
      display: rodDisplay(starterForms[1].elements.at(-1), starterForms[1].elements.at(-4)),
    });
  {
    // The starter's own line, bobber and hook, moved to hang from its last guide.
    const [idle, cast] = starterForms;
    const loose = structuredClone(idle.elements.slice(cast.elements.length));
    const cord = loose[0];
    const [x, , z] = cord.from.map((v, i) => (v + cord.to[i]) / 2);
    const top = 15.53;
    cord.to[1] = top;
    for (const { from, to } of loose)
      for (const v of [from, to]) {
        v[0] += 8 - x;
        v[1] += 16 - top;
        v[2] += 8 - z;
      }
    hang(6, { willow: 'angler:item/willow' }, loose);
    movingStarter(6);
  }
  json('assets/minecraft/items/fishing_rod' + '.json', {
    model: {
      type: 'minecraft:select',
      property: 'minecraft:display_context',
      cases: [
        { when: 'gui', model: modelFor('minecraft:item/fishing_rod') },
        { when: ['firstperson_righthand', 'firstperson_lefthand'], model: model('item/cast') },
      ],
      fallback: {
        type: 'minecraft:condition',
        property: 'minecraft:fishing_rod/cast',
        on_true: model('item/cast'),
        on_false: model('item/basic'),
      },
    },
  });

  use('bait', body(lists[0][3][0], 'bait'));
  for (const [i, id] of ['line', 'hook', 'reel'].entries()) use(id, body(gear[3 + i], id));
  for (const species of fish.flat()) use(species.id, body(species, species.id));
  const solid = (id, { rows, palette }, radius, ns) => use(id, body({}, id, fishSolid(rows, palette, radius)), ns);
  for (const [id, radius] of Object.entries({ shark_tooth: 3, diver_pickaxe: 2, glowing_lure: 3, glow_fish_bucket: 5 }))
    solid(id, drawing(id), radius);
  for (const [id, drawn] of Object.entries(broodFish)) solid(id, drawn, 3);
  const animals = JSON.parse(readFileSync(new URL('./wildlife/items.json', import.meta.url)));
  for (const [id, drawn] of Object.entries(animals)) solid(id, drawn, 3);
  fishDrawings(
    (id, radius, inside, rows) => solid(id, { rows, palette: artPalette }, radius, 'minecraft'),
    (rows, key) => rows.map((row) => [...row].map((c) => key[c] ?? c).join('')),
  );
}
