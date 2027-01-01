// node geodes/export.mjs: writes the crystals of the geodes into the mod. It runs after blocks.mjs.
import { encodePng } from '../../../../furnitureanddecor/design/lib/png.mjs';
import { put } from '../../../../../shared/mobs/rig.mjs';
import { GLASS, HUES, assets, block, data, finish, flat, json, shards, shining, shown, silk, some, tile } from '../parts.mjs';
import { PIXELS } from './tiles.mjs';

const texture = (name, from) => put(assets, `textures/block/${name}.png`, encodePng(16, 16, PIXELS[from]));

/* -------------------------------------------- blocks with a grain */

const LYING = { 'axis=x': { x: 90, y: 90 }, 'axis=y': {}, 'axis=z': { x: 90 } };
const SIDES = { down: '#end', up: '#end', north: '#side', south: '#side', west: '#side', east: '#side' };
/** Its sides, and every sixth time a fault across it. `glow` is how bright the faces are by themselves. */
function grain(id, from, glow, clear) {
  const model = (name, side, light) =>
    json(assets, 'models/block/' + name, {
      parent: 'minecraft:block/block',
      ...(clear && { render_type: 'minecraft:translucent' }),
      textures: { particle: tile(id), side: tile(side), end: tile(id + '_across') },
      elements: [{ from: [0, 0, 0], to: [16, 16, 16], ...(light && { light_emission: light }), faces: Object.fromEntries(Object.entries(SIDES).map(([side, texture]) => [side, { texture, cullface: side }])) }],
    });
  for (const part of ['', '_fault', '_across']) texture(id + part, from + part);
  const looks = [['', 5], ['_fault', 1]];
  for (const [look] of looks) {
    // What gives no light is still a little brighter than the rock around it.
    model(id + look, id + look, glow && 5);
    if (glow) model(`${id}${look}_lit`, id + look, glow);
  }
  const all = (lit, turn) => looks.map(([look, weight]) => ({ model: tile(id + look + lit), ...turn, weight }));
  return Object.fromEntries(
    Object.entries(LYING).flatMap(([axis, turn]) => (glow ? [[axis + ',lit=false', all('', turn)], [axis + ',lit=true', all('_lit', turn)]] : [[axis, all('', turn)]])),
  );
}

// The milky root of every crystal. Nothing shows through it.
texture('milky_crystal', 'geode_milk');
json(assets, 'models/block/milky_crystal', { parent: 'minecraft:block/block', textures: { particle: tile('milky_crystal'), all: tile('milky_crystal') }, elements: [{ from: [0, 0, 0], to: [16, 16, 16], light_emission: 3, faces: Object.fromEntries(Object.keys(SIDES).map((side) => [side, { texture: '#all', cullface: side }])) }] });
block('milky_crystal', { template: 'minecraft:calcite', properties: { hardness: 0.8, sounds: 'minecraft:amethyst_block' } }, { '': { model: tile('milky_crystal') } });

for (const hue of HUES)
  for (const [part, count, most] of [['pale', some(1, 2), 3], ['deep', some(2, 3), 4]]) {
    const id = `${part}_${hue}_crystal`;
    const light = shining(13);
    block(
      id,
      {
        template: `minecraft:${GLASS[hue]}_stained_glass`,
        properties: { hardness: 0.6, light: 13, sounds: 'minecraft:amethyst_block', requires_tool: false },
        ...light,
        state_properties: { ...light.state_properties, axis: { type: 'enum', values: ['y', 'x', 'z'] } },
      },
      grain(id, `geode_${hue}_${part}`, 13, true),
      [shards(id, hue, count, most)],
    );
  }

// It gives no light and takes none. What it takes away is colour, see grey.rs.
block('black_crystal', { template: 'minecraft:basalt', properties: { hardness: 1.5, sounds: 'minecraft:amethyst_block' } }, grain('black_crystal', 'geode_dark', 0, false));

/* ------------------------------------------------- small crystals */

const TURNS = { up: {}, down: { x: 180 }, north: { x: 90 }, east: { x: 90, y: 90 }, south: { x: 90, y: 180 }, west: { x: 90, y: 270 } };
const LOW = ['druse', 'cluster', 'bud'];
const TALL = ['tip', 'frustum', 'middle', 'base'];
/** Flat pictures on two crossed planes, like the icicles and the ice crystals of the game. */
function small(id, hue, property, looks, more) {
  for (const look of looks) {
    texture(`${id}_${look}`, `geode_${hue}_${look}`);
    const model = { parent: 'minecraft:block/cross', render_type: 'minecraft:cutout', textures: { cross: tile(`${id}_${look}`) } };
    json(assets, `models/block/${id}_${look}`, model);
  }
  const light = hue === 'dark' ? 0 : property === 'thickness' ? 12 : 8;
  const shines = light ? shining(light) : {};
  block(
    id,
    {
      template: 'minecraft:amethyst_cluster',
      properties: { light, sounds: 'minecraft:amethyst_cluster' },
      ...shines,
      state_properties: { ...shines.state_properties, [property]: { type: 'enum', values: looks } },
      ...more,
    },
    Object.fromEntries(Object.entries(TURNS).flatMap(([facing, turn]) => looks.map((look) => [`facing=${facing},${property}=${look}`, { model: tile(`${id}_${look}`), ...turn }]))),
    hue === 'dark' ? [{ rolls: 1, entries: [silk(id)] }] : [shards(id, hue, 1, 2)],
    flat(id, tile(`${id}_${looks[1]}`)),
  );
}
const WIDE = { tip: 0.3125, frustum: 0.25, middle: 0.1875, base: 0.125 };
const column = (up) => (look) => [[WIDE[look], up || look !== 'tip' ? 0 : 0.3, WIDE[look], 1 - WIDE[look], !up || look !== 'tip' ? 1 : 0.7, 1 - WIDE[look]]];
const COLUMNS = { properties: ['facing', 'thickness'], values: Object.fromEntries(['up', 'down'].flatMap((facing) => TALL.map((look) => [`${facing},${look}`, column(facing === 'up')(look)]))), default: [[0.1875, 0.1875, 0.1875, 0.8125, 0.8125, 0.8125]] };
for (const hue of [...HUES, 'dark']) {
  const name = hue === 'dark' ? 'black' : hue;
  // One walks over the low ones.
  small(name + '_druse', hue, 'look', LOW, { collision_shapes: { default: [] } });
  small(`pointed_${name}_crystal`, hue, 'thickness', TALL, { shapes: COLUMNS });
}

// What the scolopendra leaves. The shards in the colour of its cave are added in scolopendra.rs.
json(data, 'loot_table/entities/crystal_scolopendra', {
  type: 'minecraft:entity',
  pools: [{ rolls: 1, entries: [{ type: 'minecraft:item', name: 'deepwild:black_crystal', modifier: [{ type: 'minecraft:set_count', count: { type: 'minecraft:uniform', min: 1, max: 3 } }] }] }],
});

finish();
console.log(`Wrote the geodes: ${shown.length} blocks.`);
