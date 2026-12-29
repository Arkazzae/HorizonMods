import { readFile } from 'node:fs/promises';
import { runInNewContext } from 'node:vm';

// These model definitions share a scope and initialize in dependency order.
const files = [
  'catalog.js',
  'mcc.js',
  'native.js',
  'models.js',
  'fish.js',
  'extras.js',
  'item-art.js',
  'bench.js',
  'starter.js',
  'progression.js',
  'png.js',
  'hud.js',
  'gui.js',
  'export.js',
];
const sources = await Promise.all(files.map((name) => readFile(new URL(name, import.meta.url), 'utf8')));
export const {
  parts,
  fish,
  gear,
  waters,
  lists,
  rodFor,
  model,
  glb,
  pixels,
  itemArt,
  materialTiles,
  encodeTiles,
  encodePng,
  fishingHud,
  fishingScenes,
  fishingLamps,
  benchPanel,
  slotPos,
  stages,
  albumStage,
  upgrades,
  planFor,
  buildCost,
  rodStats,
  catchTable,
  validBuild,
  treasureTable,
  starterRod,
  chitinRod,
  starterForms,
  benchBlock,
  boardBoxes,
} = runInNewContext(
  sources.join('\n') +
    '\n;({parts,fish,gear,waters,lists,rodFor,model,glb,pixels,itemArt,materialTiles,encodeTiles,encodePng,fishingHud,fishingScenes,fishingLamps,benchPanel,slotPos,stages,albumStage,upgrades,planFor,buildCost,rodStats,catchTable,validBuild,treasureTable,starterRod,chitinRod,starterForms,benchBlock,boardBoxes})',
  { TextEncoder },
);
export const models = [...new Set(lists.flat(2)), starterRod.cast, ...fish.flat().map((o) => o.item)];
