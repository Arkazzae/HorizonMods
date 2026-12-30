import { writeFileSync, mkdirSync, readFileSync, rmSync } from 'node:fs';
import { dirname } from 'node:path';
import { boot, pair } from './boots.mjs';
import { png } from './png.mjs';
import { items, footwear } from './items.mjs';
import * as glider from './glider.mjs';
import imported from './assets/models.json' with { type: 'json' };
import palette from './assets/textures.json' with { type: 'json' };
const models = { ...imported, ...glider.models },
  textures = { ...palette, ...glider.textures };
const ns = 'toysandgadgets',
  a = 'mod/assets/' + ns,
  d = 'mod/data/' + ns;
const save = (path, value) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, Buffer.isBuffer(value) ? value : JSON.stringify(value, null, 2) + '\n');
};
for (const root of [a, d]) rmSync(root, { recursive: true, force: true });
for (const [id, b64] of Object.entries(textures))
  save(a + '/textures/' + id + '.png', Buffer.from(b64, 'base64'));
function model(id, boxes, display) {
  const sides = ['east', 'west', 'up', 'down', 'south', 'north'],
    tex = {};
  const elements = boxes.map(([from, to, r, f]) => {
    const faces = {};
    f.forEach((face, i) => {
      if (!face) return;
      const [key, uv, turn] = face,
        k = key.split('/').pop();
      tex[k] = ns + ':' + key;
      // The mod gives what is plain its colour.
      const tintindex = k === 'gear_plain' ? 0 : undefined;
      faces[sides[i]] = { texture: '#' + k, uv, rotation: turn || undefined, tintindex };
    });
    return { from, to, rotation: r || undefined, faces };
  });
  save(a + '/models/' + id + '.json', {
    textures: { particle: Object.values(tex)[0], ...tex },
    elements,
    display,
  });
}
// A folded wing on the empty survival back slot.
save(a + '/textures/gui/sprites/slot/glider.png', png((x, y) => {
  const diagonal = x + y;
  if (x < 1 || x > 14 || y < 1 || y > 14 || Math.abs(diagonal - 15) > 2) return null;
  if (x === 4 || x === 11 || diagonal === 17) return '656565';
  return diagonal === 13 ? 'dddddd' : '949494';
}));
const recipes = {
  grappling_hook: [[' II', ' SI', 'RS '], { I: 'iron_ingot', S: 'stick', R: 'lead' }],
  chain_grappling_hook: [[' C ', 'CHC', ' C '], { C: 'iron_chain', H: ns + ':grappling_hook' }],
  snow_launcher: [['SSS', 'IDI', ' W '], { S: 'snow_block', I: 'iron_ingot', D: 'dispenser', W: 'stick' }],
  glider: [['WWW', 'SLS', ' S '], { W: 'white_wool', L: 'leather', S: 'stick' }],
  hand_sonar: [[' A ', 'CRC', ' S '], { A: 'amethyst_shard', C: 'copper_ingot', R: 'redstone', S: 'stick' }],
  ice_skates: [['L L', 'B B', 'I I'], { L: 'leather', B: 'red_wool', I: 'iron_ingot' }],
  slime_boots: [['S S', 'LBL'], { L: 'leather', S: 'slime_ball', B: 'slime_block' }],
  musket: [['  I', ' IF', 'WR '], { W: 'oak_planks', I: 'iron_ingot', F: 'flint', R: 'redstone' }],
};
const tab = 'itemGroup.' + ns;
const en = { [tab]: 'Toys & Gadgets' },
  pl = { [tab]: 'Toys & Gadgets' };
const describe = (id, english, polish) => {
  en[id] = english;
  pl[id] = polish;
};
describe(
  'message.' + ns + '.hook.hint',
  'Use to reel in · Sneak to pay out · Jump or attack to release',
  'PPM zwija · Shift wydłuża · Spacja lub LPM puszcza',
);
describe('message.' + ns + '.snow', 'You need a snowball', 'Potrzebujesz śnieżki');
describe(
  'message.' + ns + '.ammo',
  'You need gunpowder and an iron nugget',
  'Potrzebujesz prochu i samorodka żelaza',
);
const itemModel = (id) => ({ type: 'minecraft:model', model: ns + ':item/' + id });
for (const item of items) {
  const { id, name, tip, tipEn } = item,
    path = 'item.' + ns + '.' + id;
  describe(path, item.en, name);
  describe(path + '.tip', tipEn, tip);
  const parts = { 'minecraft:lore': [{ translate: path + '.tip', color: 'gray', italic: false }] };
  const def = { template: 'minecraft:feather', max_stack_size: 1, components: parts };
  if (['musket', 'snow_launcher'].includes(id)) def.arm_pose = 'crossbow_hold';
  if (footwear.includes(id)) {
    const slime = id === 'slime_boots';
    const attr = (type, amount, operation = 'add_value') => ({
      type: 'minecraft:' + type,
      id: ns + ':' + type,
      operation,
      amount,
      slot: 'feet',
    });
    parts['minecraft:equippable'] = { slot: 'feet', equip_sound: 'minecraft:item.armor.equip_leather' };
    parts['minecraft:attribute_modifiers'] = [
      attr('armor', 1),
      ...(slime ? [attr('fall_damage_multiplier', -1, 'add_multiplied_total')] : []),
    ];
    model('gear/' + (slime ? 'slime_boot' : 'skate'), boot(slime));
    const held = { rotation: [10, 145, 0], translation: [1, 1, 1], scale: [0.78, 0.78, 0.78] };
    const third = { rotation: [60, 180, 0], translation: [0, 1, 1], scale: [0.48, 0.48, 0.48] };
    model('item/' + id, pair(slime), {
      gui: { rotation: [25, 145, 0], translation: [0, 0, 0], scale: [1.03, 1.03, 1.03] },
      firstperson_righthand: held,
      firstperson_lefthand: held,
      thirdperson_righthand: third,
      thirdperson_lefthand: third,
      ground: third,
    });
    save(a + '/items/' + id + '.json', { model: itemModel(id) });
  } else {
    const { boxes, display } = models[id];
    model('item/' + id + '_model', boxes, display);
    save(a + '/models/item/' + id + '.json', {
      parent: 'minecraft:item/handheld',
      textures: { layer0: ns + ':item/' + id },
    });
    save(a + '/items/' + id + '.json', {
      model: {
        type: 'minecraft:select',
        property: 'minecraft:display_context',
        cases: [{ when: 'gui', model: itemModel(id) }],
        fallback:
          id === 'glider'
            ? { type: ns + ':folded', models: { folded: itemModel('glider_model') } }
            : id === 'hand_sonar'
              ? itemModel(id + '_model')
              : { type: ns + ':held', models: { tool: itemModel(id + '_model') } },
      },
    });
  }
  save(d + '/horizon/item/' + id + '.json', def);
  const [pattern, materials] = recipes[id];
  const key = Object.fromEntries(
    Object.entries(materials).map(([k, v]) => [k, v.includes(':') ? v : 'minecraft:' + v]),
  );
  save(d + '/recipe/' + id + '.json', {
    type: 'minecraft:crafting_shaped',
    category: 'equipment',
    pattern,
    key,
    result: { id: ns + ':' + id },
  });
}
for (const [id, { boxes }] of Object.entries(models))
  if (!items.some((i) => i.id === id)) model('gear/' + id, boxes);
save(d + '/horizon/creative_tab/gadgets.json', {
  title: tab,
  icon: ns + ':grappling_hook',
  items: items.map((i) => ns + ':' + i.id),
});
save(a + '/lang/en_us.json', en);
save(a + '/lang/pl_pl.json', pl);
const sounds = {};
for (const [id, file] of Object.entries({
  'hook.fly': 'fly1',
  'hook.slip': 'slip1',
  'hook.winch': 'winch',
  'hook.bite': 'bite1',
  'gun.snow': 'snow1',
  'gun.musket': 'musket1',
  'glider.open': 'open',
})) {
  save(a + '/sounds/' + file + '.ogg', readFileSync('design/assets/' + file + '.ogg'));
  sounds[id] = { sounds: [ns + ':' + file] };
}
save(a + '/sounds.json', sounds);
