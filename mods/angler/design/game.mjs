import { fishDrawings } from '../../../shared/fish-art.mjs';
import { artPalette } from '../../../shared/food-palette.mjs';
import { drawing } from './wild-tools.mjs';
import { fishSolid } from './sections.mjs';
import { bobber } from './bobber.mjs';
import { heldItem } from './held.mjs';
import { broodFish } from './brood.mjs';
import { cpSync, readFileSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  parts,
  gear,
  fish,
  waters,
  lists,
  itemArt,
  materialTiles,
  planFor,
  starterRod,
  chitinRod,
  starterForms,
  benchBlock,
  boardBoxes,
  benchPanel,
  fishingHud,
  fishingLamps,
  encodePng,
  encodeTiles,
  stages,
} from './assets.mjs';
process.chdir(fileURLToPath(new URL('../mod/', import.meta.url)));
const data = 'data/angler/',
  assets = 'assets/angler/';
for (const dir of [data, assets]) rmSync(dir, { recursive: true, force: true });
function write(path, bytes) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, bytes);
}
const json = (path, v) => write(path + '.json', JSON.stringify(v, null, 2) + '\n');
const png = (path, tile) => write(assets + 'textures/' + path + '.png', encodeTiles([tile]));
const names = [{}, {}],
  items = [];
function label(key, en, pl) {
  names[0][key] = en;
  names[1][key] = pl;
}
const model = (id) => ({ type: 'minecraft:model', model: 'angler:' + id });
function body(o, id, geometry) {
  const body = heldItem(o, id, geometry);
  write(assets + 'textures/item/' + id + '_body.png', encodePng(body.samples, 64, 64));
  json(assets + 'models/item/' + id + '_body', body.json);
  return model('item/' + id + '_body');
}
function item(id, en, pl, icon, definition = {}, held = null) {
  const block = definition === null;
  label((block ? 'block' : 'item') + '.angler.' + id, en, pl);
  if (!block) json(data + 'horizon/item/' + id, { template: 'minecraft:feather', ...definition });
  items.push('angler:' + id);
  png('item/' + id, Array.isArray(icon) ? icon : itemArt[icon]);
  json(assets + 'models/item/' + id, {
    parent: 'minecraft:item/generated',
    textures: { layer0: 'angler:item/' + id },
  });
  const gui = model('item/' + id);
  json(assets + 'items/' + id, {
    model: held
      ? {
          type: 'minecraft:select',
          property: 'minecraft:display_context',
          cases: [{ when: 'gui', model: gui }],
          fallback: held,
        }
      : gui,
  });
}
// `needs` names the mod the ingredients come from. Without it the recipe stays out.
function ingredientsFor(spec) {
  return spec.split(' ').flatMap((raw) => {
    const [key, n] = raw.split('*');
    return Array(Number(n ?? 1)).fill((key.includes(':') ? '' : 'minecraft:') + key);
  });
}
function craft(id, spec, count = 1, needs) {
  const ingredients = ingredientsFor(spec);
  if (ingredients.length > 9) throw Error(id);
  json(data + 'recipe/' + id, {
    ...(needs && { 'neoforge:conditions': [{ type: 'neoforge:mod_loaded', modid: needs }] }),
    type: 'minecraft:crafting_shapeless',
    category: 'misc',
    ingredients,
    result: { id: 'angler:' + id, count },
  });
}
const tileSet = (o, dir) => {
  const tex = {};
  for (const [k, t] of Object.entries(materialTiles(o))) {
    png(dir + k, t);
    tex[k] = 'angler:' + dir + k;
  }
  return tex;
};
const faces = ['east', 'west', 'up', 'down', 'south', 'north'];
function boxes(name, dy = 0, rod = false) {
  return parts[name].map(([a, b, uv]) => {
    const pose = ([x, y, z]) => (rod ? [x, (y + dy) * 0.8 - 4, z] : [x, y + dy, z]);
    const box = { from: pose(a), to: pose(b), faces: {} };
    if (rod) box.rotation = { origin: [8, 8, 8], axis: 'z', angle: -45 };
    uv.forEach((v, i) => {
      if (v) box.faces[faces[i]] = { texture: '#' + v[0], uv: v.slice(1, 5), rotation: v[5] || 0 };
    });
    return box;
  });
}
function box(from, to, tex) {
  return {
    from,
    to,
    faces: Object.fromEntries(faces.map((d) => [d, { texture: '#' + tex, uv: [0, 0, 16, 16] }])),
  };
}
// Display-space pixels before ItemInHandLayer applies the player's arm pose.
const thirdPersonTip = [1.08, 18.75, 2.1];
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
function rodModel(o, id, index) {
  const tex = tileSet(o, 'item/' + id + '/');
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
  json(assets + 'models/item/' + id + '_hand', {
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
  json(assets + 'models/gear/float_' + index, { textures: { ...textures, particle: Object.values(textures)[0] }, elements });
}
// The parts of a rod that bend and turn in first person, one block pixel each:
// the reel sits on the south side, and every link starts at the bottom of its block.
function gearModel(name, textures, elements) {
  json(assets + 'models/gear/' + name, { textures: { ...textures, particle: Object.values(textures)[0] }, elements });
}
function mirrored(elements) {
  return elements.map(({ from, to, faces }) => ({
    from: [16 - to[0], from[1], from[2]],
    to: [16 - from[0], to[1], to[2]],
    faces: { ...faces, east: faces.west, west: faces.east },
  }));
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
// Append only: rods are known by their index in the album, on the wire and to the models.
const rods = [...lists.flatMap((g) => g[1]), chitinRod];
const ids = [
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
const english = [
  'Bamboo',
  'Reinforced',
  'Cork',
  'Gilded',
  'Abyssal',
  'Ice',
  'Basic',
  'Crimson',
  'Warped',
  'Netherite',
  'Void',
  'Pearl',
  'Chitin',
];
const recipes = [
  'bamboo*3 string*2',
  'copper_ingot*2 iron_ingot',
  'leather iron_ingot',
  'gold_ingot*2 lapis_lazuli*3',
  'prismarine_shard*4 iron_ingot*2',
  'packed_ice*2 iron_ingot*2',
  '',
  'crimson_stem*2 gold_ingot basalt*2',
  'warped_stem*2 gold_ingot basalt*2',
  'netherite_scrap basalt*2 gold_ingot',
  'purpur_block*2 ender_pearl*2 end_rod',
  'end_stone*2 ender_pearl quartz*4',
  'deepwild:chitin_plate*2 deepwild:burrower_claw deepwild:acid_gland',
];
const durability = [72, 160, 128, 96, 220, 192, 64, 256, 256, 512, 384, 320, 288];
let code =
  '// Generated by design/game.mjs\nuse super::rules::{Species,Pole};\nuse super::fish::Style;\npub const POLES: [Pole;13] = [\n';
for (const [i, o] of rods.entries()) {
  const id = ids[i],
    plan = o === chitinRod ? { d: 3, stage: 1, bonus: { hook: 0.12, wait: -0.06 } } : planFor(o),
    b = plan.bonus;
  const scope = b.where?.reduce((m, v) => m | (1 << v), 0) ?? 65535;
  const pct = (k) => Math.round((b[k] ?? 0) * 100);
  const spec = (i === 0 || o === starterRod ? '' : 'fishing_rod ') + recipes[i];
  const bill = spec ? Object.entries(Object.groupBy(ingredientsFor(spec), (id) => id)) : [];
  code +=
    'Pole{id:"' +
    (i === 6 ? 'minecraft:' : 'angler:') +
    id +
    '",stage:' +
    plan.stage +
    ',scene:' +
    ([0, 1, 2, 4][plan.d] + (i === 11 ? 1 : 0)) +
    ',scope:' +
    scope +
    ',bonus:[' +
    ['line', 'hook', 'reel'].map(pct) +
    '],wait:' +
    pct('wait') +
    ',strike:' +
    Math.round((b.strike ?? 0) * 20) +
    ',durability:' + durability[i] +
    ',recipe:&[' + bill.map(([id, items]) => `("${id}",${items.length})`) + ']' +
    '},\n';
  if (o === starterRod) continue;
  item(
    id,
    english[i] + ' Fishing Rod',
    i === 2 ? 'Wędka korkowa' : 'Wędka ' + o.name.toLowerCase().replace(/^wędka /, ''),
    o.id,
    {
      template: 'minecraft:fishing_rod',
      max_stack_size: 1,
      components: {
        'minecraft:max_damage': durability[i],
        'minecraft:damage': 0,
        'minecraft:enchantable': { value: 12 },
      },
    },
    rodModel(o, id, i),
  );
  craft(id, spec, 1, o === chitinRod ? 'deepwild' : undefined);
}
code += '];\npub const THIRD_PERSON_TIP: [f32;3] = ' + JSON.stringify(thirdPersonTip) + ';\n';
code += 'pub const FISH: [Species;24] = [\n';
const album = gear[0];
json(assets + 'models/item/album_hand', {
  textures: { ...tileSet(album, 'item/album/'), particle: '#paper' },
  elements: boxes('fish_album_model'),
  // In first person the mod draws the album itself, with the hand on it.
  display: {
    thirdperson_righthand: { rotation: [72, 0, 0], translation: [-0.28, 1.45, 2.53], scale: [0.55, 0.55, 0.55] },
    firstperson_righthand: { translation: [1, 2, -1], scale: [0.5, 0.5, 0.5] },
    ground: { translation: [0, 2, 0], scale: [0.45, 0.45, 0.45] },
    fixed: { rotation: [0, 180, 0], scale: [0.7, 0.7, 0.7] },
  },
});
// The parts of the album that move when it opens in the hand.
for (const id of ['album_body', 'album_cover', 'album_leaf', 'album_line', 'album_bobber'])
  json(assets + 'models/gear/' + id, {
    textures: { ...tileSet(album, 'item/album/'), particle: '#paper' },
    elements: boxes(id),
  });
item('album', 'Fishing Album', album.name, 'album', { max_stack_size: 1 }, model('item/album_hand'));
craft('album', 'book string');
item('bait', 'Worm Tin', 'Przynęta rybaka', 'bait', {}, body(lists[0][3][0], 'bait'));
craft('bait', 'wheat rotten_flesh', 6);
for (const [i, id] of ['line', 'hook', 'reel'].entries()) {
  item(id, ['Braided Line', 'Barbed Hook', 'Brass Reel'][i], gear[3 + i].name, id, {}, body(gear[3 + i], id));
  craft(id, ['string*3 copper_ingot', 'iron_ingot*2', 'copper_ingot*3 iron_ingot'][i]);
}
const style = [
  'Jerky',
  'Shamming',
  'Jerky',
  'Jerky',
  'Diving',
  'Shamming',
  'Diving',
  'Jerky',
  'Diving',
  'Jerky',
  'Shamming',
  'Jerky',
  'Shamming',
  'Diving',
  'Jerky',
  'Diving',
  'Jerky',
  'Jerky',
  'DeadWeight',
  'Diving',
  'Shamming',
  'Diving',
  'Shamming',
  'Shamming',
];
for (const [i, f] of fish.flat().entries()) {
  const dim = fish.findIndex((a) => a.includes(f)),
    [lo, hi = lo] = f.len.split('–').map(Number);
  const habitats = f.locations.reduce((m, v) => m | (1 << v), 0);
  if (!lo || !hi) throw Error(f.id);
  code +=
    'Species{id:"angler:' +
    f.id +
    '",dim:' +
    dim +
    ',habitats:' +
    habitats +
    ',weight:' +
    [48, 24, 8, 1][f.r] +
    ',bait:' +
    f.b +
    ',mm:(' +
    lo * 10 +
    ',' +
    hi * 10 +
    '),style:Style::' +
    style[i] +
    '},\n';
  const en = f.id
    .split('_')
    .map((s) => s[0].toUpperCase() + s.slice(1))
    .join(' ');
  item(
    f.id,
    en,
    f.name,
    f.id,
    {
      rarity: ['common', 'uncommon', 'rare', 'epic'][f.r],
      components: {
        'minecraft:consumable': { consume_seconds: 1.6 },
        'minecraft:food': { nutrition: 2 + f.r, saturation: 2, can_always_eat: false },
      },
    },
    body(f, f.id),
  );
}
code +=
  '];\npub const STAGES: [([u8;3],u8,u8);5] = [' +
  stages.map((s) => '([' + s.requires + '],' + s.cap + ',' + s.max + ')') +
  '];\n';
code += 'pub const FLOATS: [&[crate::bobber::Piece];13]=[\n';
for (const index of rods.keys()) {
  const { palette, boxes } = bobber(index);
  const vector = (arr) => '[' + arr.map((n) => n.toFixed(3)).join(',') + ']';
  code +=
    '&[' +
    boxes.map(([a, b, slot]) => '(' + vector(a) + ',' + vector(b) + ',0xff' + palette[slot] + ')').join(',') +
    '],\n';
}
code += '];\n';
write('src/catalog.rs', code);
function block(id, en, pl, definition, shapes, template = 'white_glazed_terracotta') {
  item(id, en, pl, id, null, model('block/' + id));
  json(data + 'horizon/block/' + id, {
    template: 'minecraft:' + template,
    properties: {
      hardness: 1.5,
      explosion_resistance: 2,
      sounds: 'minecraft:spruce_planks',
      occludes: false,
      requires_tool: false,
      push_reaction: 'POPPED',
    },
    shapes,
    collision_shapes: shapes,
  });
  json(assets + 'blockstates/' + id, {
    variants: Object.fromEntries(
      ['south', 'west', 'north', 'east'].map((d, i) => [
        'facing=' + d,
        { model: 'angler:block/' + id, y: i * 90 },
      ]),
    ),
  });
  json(assets + 'models/block/' + id, definition);
  json(data + 'loot_table/blocks/' + id, {
    type: 'minecraft:block',
    pools: [
      {
        rolls: 1,
        entries: [{ type: 'minecraft:item', name: 'angler:' + id }],
        conditions: [{ condition: 'minecraft:survives_explosion' }],
      },
    ],
  });
}
tileSet(gear[6], 'block/');
block('bench', 'Fishing Workbench', gear[6].name, benchBlock, { default: [[0, 0, 0, 1, 1, 1]] });
craft('bench', 'spruce_planks*4 copper_ingot*2 iron_ingot');
// Vanilla wood, with each face showing the part of the plank it covers.
block(
  'board',
  'Fishing Records',
  gear[2].name,
  {
    parent: 'minecraft:block/block',
    textures: {
      board_spruce: 'minecraft:block/spruce_planks',
      board_dark_oak: 'minecraft:block/stripped_dark_oak_log',
      board_oak: 'minecraft:block/oak_planks',
      particle: '#board_spruce',
    },
    elements: boardBoxes.map(([from, to, wood]) => ({
      from,
      to,
      faces: Object.fromEntries(faces.map((d) => [d, { texture: '#' + wood }])),
    })),
  },
  {
    properties: ['facing'],
    values: {
      south: [[0, 0, 0, 1, 1, 0.125]],
      west: [[0.875, 0, 0, 1, 1, 1]],
      north: [[0, 0, 0.875, 1, 1, 1]],
      east: [[0, 0, 0, 0.125, 1, 1]],
    },
    default: [[0, 0, 0, 1, 1, 0.125]],
  },
  // A ladder hangs on a solid wall face and drops without it.
  'ladder',
);
craft('board', 'spruce_planks*4 oak_sign*3 iron_ingot');
for (let i = 0; i < 5; i++) {
  const { border, background } = fishingHud(i);
  write(assets + 'textures/gui/sprites/fight_' + i + '.png', encodePng(background, 300, 94));
  write(assets + 'textures/gui/sprites/fight_frame_' + i + '.png', encodePng(border, 300, 94));
  const o = lists.flatMap((g) => g[2])[i];
  png('gui/sprites/float_' + i, itemArt[o?.id ?? 'brood_float']);
  if (i < 4) write(assets + 'textures/gui/sprites/bench_' + i + '.png', encodePng(benchPanel(i), 176, 200));
}
// One row with all bulbs.
write(
  assets + 'textures/gui/sprites/fight_lamps.png',
  encodePng(
    Array.from({ length: 48 * 7 }, (_, i) => fishingLamps[Math.floor((i % 48) / 6)][Math.floor(i / 48) * 6 + (i % 6)]),
    48,
    7,
  ),
);
label('itemGroup.angler.tackle', 'Angler', 'Angler');
// Keep animated wildlife source outside the generated asset tree.
const wildlife = '../design/wildlife/';
cpSync(wildlife + data, data, {recursive:true});
cpSync(wildlife + assets, assets, {recursive:true});
const read = path => JSON.parse(readFileSync(path, 'utf8'));
for (const [i, lang] of ['en_us','pl_pl'].entries()) {
  Object.assign(names[i], read(wildlife + assets + 'lang/' + lang + '.json'));
}
function fishModel(ns,id,geometry) {
  const gui = ns === 'angler' ? model('item/' + id) : { type:'minecraft:model', model:'minecraft:item/' + id };
  json('assets/'+ns+'/items/'+id, {model:{
    type:'minecraft:select', property:'minecraft:display_context',
    cases:[{when:'gui',model:gui}], fallback:body({},id,geometry)
  }});
}
for (const [id, en, pl, definition, radius] of [
  ['shark_tooth', 'Shark Tooth', 'Ząb rekina', {}, 3],
  ['diver_pickaxe', "Diver's Pickaxe", 'Kilof nurka', {
    template: 'minecraft:iron_pickaxe',
    components: { 'minecraft:repairable': { items: 'angler:shark_tooth' } },
  }, 2],
  ['glowing_lure', 'Glowing Lure', 'Świetlny wabik', {}, 3],
  ['glow_fish_bucket', 'Bucket of Glowing Fish', 'Wiadro ze świecącą rybką', {
    max_stack_size: 1,
  }, 5],
]) {
  const {rows, palette, icon} = drawing(id);
  item(id, en, pl, icon, definition, body({}, id, fishSolid(rows, palette, radius)));
}
craft('diver_pickaxe', 'iron_pickaxe angler:shark_tooth*2 prismarine_shard');
// The acid of Deepwild's Brood Warrens. `waters.rs` says where each of them bites.
for (const [id, en, pl, where, rarity, nutrition, effect] of [
  ['pickled_carp', 'Pickled Carp', 'Kiszony karp', ['Acid of the Brood Warrens', 'Kwas w Wylęgarni'], 'uncommon', 6],
  ['spinefish', 'Spinefish', 'Ościak', ['Acid of the Brood Warrens', 'Kwas w Wylęgarni'], 'rare', 3],
  ['mothers_leech', "Mother's Leech", 'Pijawa Matki', ['Lakes at the Brood Mother', 'Jeziora w sali Matki'], 'epic', 2, { id: 'minecraft:regeneration', duration: 200, amplifier: 1 }],
]) {
  const { rows, palette, icon } = broodFish[id];
  const consumable = { consume_seconds: 1.6 };
  if (effect) consumable.on_consume_effects = [{ type: 'minecraft:apply_effects', effects: [effect] }];
  item(id, en, pl, icon, {
    rarity,
    components: {
      'minecraft:consumable': consumable,
      'minecraft:food': { nutrition, saturation: 2, can_always_eat: Boolean(effect) },
    },
  }, body({}, id, fishSolid(rows, palette, 3)));
  label('gui.angler.fishing.' + id, ...where);
}

const animals=read(wildlife+'items.json');
const swimmers = ['greenland_shark', 'wolffish', 'anglerfish', 'glow_fish', 'blind_fish'];
for (const id of swimmers) {
  items.push('angler:' + id, 'angler:' + id + '_spawn_egg');
  const {rows,palette}=animals[id];
  png('item/'+id,rows.flatMap(row=>[...row].map(c=>palette[c])));
  fishModel('angler',id,fishSolid(rows,palette,3));
}
fishDrawings((id,radius,inside,rows)=>fishModel('minecraft',id,fishSolid(rows,artPalette,radius)),
  (rows,key)=>rows.map(row=>[...row].map(c=>key[c]??c).join('')));
for(const [id,en,pl] of [
  ['cod','Cold seas and oceans','Zimne morza i oceany'],
  ['salmon','Rivers and frozen seas','Rzeki i zamarznięte morza'],
  ['tropical_fish','Warm waters','Ciepłe wody'],
  ['pufferfish','Warm waters and oceans','Ciepłe wody i oceany']
])label('gui.angler.fishing.'+id,en,pl);
// A template's tags do not carry over, so the items and blocks join vanilla's here.
function tag(path, values) {
  json('data/minecraft/tags/' + path, { replace: false, values: values.map((id) => 'angler:' + id) });
}
tag('item/fishes', [...fish.flat().map((f) => f.id), ...swimmers, ...Object.keys(broodFish)]);
tag('item/pickaxes', ['diver_pickaxe']);
tag('block/mineable/axe', ['bench', 'board']);
json(data + 'horizon/creative_tab/tackle', { title: 'itemGroup.angler.tackle', icon: 'angler:cork_rod', items });
for (const [k, en, pl] of [
  ['bite', 'Strike now!', 'Zatnij teraz!'],
  ['wait', 'Wait for the bite', 'Czekaj na branie'],
  ['reel', 'Hold Use to reel in', 'Przytrzymaj PPM, aby zwijać'],
  ['release', 'Release!', 'Puść!'],
  ['slack', 'Too slack! Reel in', 'Za luźno! Zwijaj'],
  ['lost', 'It got away', 'Ryba uciekła'],
  ['snap', 'The line snapped', 'Żyłka pękła'],
  ['locked', 'Discover more species in your album', 'Odkryj więcej gatunków w albumie'],
  ['wrong', 'This rod needs a different fishing spot', 'Ta wędka wymaga innego łowiska'],
  ['saved', 'Rig fitted', 'Zamontowano części'],
  ['invalid', 'Check the parts and capacity', 'Sprawdź części i limit'],
  ['choose', 'Select a rod or a part', 'Wybierz wędkę lub część'],
  ['upgrade', 'Upgrade', 'Ulepsz'],
  ['craft', 'Craft', 'Wytwórz'],
  ['built', 'Rod crafted', 'Wytworzono wędkę'],
  ['no_rods', 'No rods in inventory', 'Brak wędek w ekwipunku'],
  ['pick_base', 'Select a fishing rod to use up', 'Wybierz wędkę do zużycia'],
  ['craft_now', 'Click the result to craft', 'Kliknij wynik, aby wytworzyć'],
  ['short', 'Missing ingredients', 'Brakuje składników'],
  ['full', 'No room for the rod', 'Brak miejsca na wędkę'],
  ['wear', 'Durability', 'Trwałość'],
  ['local', 'Local bonus', 'Premia lokalna'],
  ['reaction', 'Strike', 'Zacięcie'],
  ['delay', 'Wait', 'Czekanie'],
  ['changed', 'Inventory changed. Select again', 'Ekwipunek się zmienił. Wybierz ponownie'],
  ['album_error', 'Could not load or save your album. Check the server log.', 'Nie udało się odczytać lub zapisać albumu. Sprawdź dziennik serwera.'],
  ['apply', 'Click the result to fit', 'Kliknij wynik, aby zamontować'],
  ['inventory', 'Inventory', 'Ekwipunek'],
  ['book', 'Angling manual', 'Poradnik wędkarski'],
  ['stage0', 'First cast', 'Pierwszy rzut'],
  ['stage1', 'Workshop', 'Warsztat'],
  ['stage2', 'Nether', 'Nether'],
  ['stage3', 'End water', 'Woda Endu'],
  ['stage4', 'Void', 'Pustka'],
  ['new', 'New species!', 'Nowy gatunek!'],
  ['record', 'World record!', 'Rekord świata!'],
  ['hint', 'Bait goes in the off hand', 'Przynęta do drugiej ręki'],
  ['missing', 'Undiscovered', 'Nieodkryty'],
  ['empty', 'No records yet', 'Brak rekordów'],
  ['catch', 'Caught', 'Złowiono'],
  ['mount', 'Fit a rod at the bench', 'Wybierz wędkę przy stole'],
])
  label('gui.angler.' + k, en, pl);
const rodIds = ids.map((id, i) => (i === 6 ? 'minecraft:' : 'angler:') + id);
for (const [id, en, pl, other] of [
  ['collector', 'Collector', 'Wyławianie', 'trophy'],
  ['trophy', 'Trophy Hunter', 'Trofeista', 'collector'],
]) {
  const key = 'enchantment.angler.' + id;
  label(key, en, pl);
  json(data + 'enchantment/' + id, {
    description: { translate: key },
    supported_items: rodIds,
    exclusive_set: ['angler:' + other],
    weight: 2,
    max_level: 1,
    min_cost: { base: 15, per_level_above_first: 0 },
    max_cost: { base: 45, per_level_above_first: 0 },
    anvil_cost: 4,
    slots: ['mainhand'],
    effects: {},
  });
}

label('gui.angler.unlocked', 'All fishing grounds unlocked', 'Wszystkie łowiska dostępne');

const hints = ['3 Overworld species', '7 Overworld species', '3 Nether species', 'Koi and eel in End water'];
for (const [i, en] of hints.entries())
  label(
    'gui.angler.gate' + (i + 1),
    en,
    ['3 gatunki z Overworldu', '7 gatunków z Overworldu', '3 gatunki z Netheru', 'Koi i węgorz w wodzie Endu'][i],
  );
const habitats = [
  'River',
  'Taiga',
  'Frozen River',
  'Frozen Ocean',
  'Swamp',
  'Lush Caves',
  'Deep Dark',
  'Mangrove Swamp',
  'Warm Ocean',
  'Cherry Grove',
  'Ocean',
  'Deep Ocean',
  'Nether Wastes',
  'Basalt Deltas',
  'Soul Sand Valley',
  'Crimson Forest',
  'Warped Forest',
  'Main Island',
  'End Highlands',
  'Small End Islands',
  'End Barrens',
  'End Midlands',
];
for (const [i, o] of fish.flat().entries()) {
  const dim = fish.findIndex((a) => a.includes(o)),
    j = o.id === 'void_koi' ? 1 : o.locations[0];
  label('gui.angler.spot' + i, habitats[[0, 12, 17][dim] + j], waters[dim][j]);
}
const willow = materialTiles(starterRod).willow;
png('item/willow', willow);
png('item/fishing_rod', itemArt.fishing_rod);
json(assets + 'models/item/fishing_rod', {
  parent: 'minecraft:item/generated',
  textures: { layer0: 'angler:item/fishing_rod' },
});
for (const [i, name] of ['basic', 'cast'].entries())
  json(assets + 'models/item/' + name, {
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
json('assets/minecraft/items/fishing_rod', {
  model: {
    type: 'minecraft:select',
    property: 'minecraft:display_context',
    cases: [
      { when: 'gui', model: model('item/fishing_rod') },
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

for (const [i, lang] of ['en_us', 'pl_pl'].entries()) json(assets + 'lang/' + lang, names[i]);
console.log(items.length + ' Angler items and blocks');
