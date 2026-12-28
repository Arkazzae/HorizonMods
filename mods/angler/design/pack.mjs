import { fileURLToPath } from 'node:url';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import {
  models,
  itemArt,
  glb,
  materialTiles,
  encodeTiles,
  encodePng,
  fishingHud,
  fishingScenes,
  benchPanel,
  benchBlock,
  starterForms,
  starterRod,
} from './assets.mjs';
const dest = new URL('../../../dist/', import.meta.url);
await mkdir(dest, { recursive: true });
const dir = await mkdtemp(join(tmpdir(), 'angler-'));
const archive = fileURLToPath(new URL('angler-models.zip', dest));
try {
  await mkdir(join(dir, 'models'));
  await mkdir(join(dir, 'textures', 'hud'), { recursive: true });
  await mkdir(join(dir, 'textures', 'icons'));
  for (const [key, tile] of Object.entries(itemArt))
    await writeFile(join(dir, 'textures', 'icons', key + '.png'), encodeTiles([tile]));
  const icons = fileURLToPath(new URL('angler-icons.zip', dest));
  execFileSync('python3', ['-m', 'zipfile', '-c', icons, 'icons'], { cwd: join(dir, 'textures') });
  console.log(icons);
  for (const [d, [id]] of fishingScenes.entries())
    for (const [key, colors] of Object.entries(fishingHud(d)))
      await writeFile(join(dir, 'textures', 'hud', id + '_' + key + '.png'), encodePng(colors, 300, 94));
  for (const [d, world] of ['overworld', 'nether', 'end'].entries())
    await writeFile(
      join(dir, 'textures', 'hud', 'bench_' + world + '.png'),
      encodePng(benchPanel(d), 176, 200),
    );
  const resource = join(dir, 'assets', 'angler');
  // The existing fishing_rod/cast condition in 26.4.1 selects these filenames.
  const vanilla = join(dir, 'assets', 'minecraft', 'models', 'item');
  await mkdir(vanilla, { recursive: true });
  await mkdir(join(resource, 'textures', 'item'), { recursive: true });
  const { willow } = materialTiles(starterRod);
  await writeFile(join(resource, 'textures', 'item', 'willow.png'), encodeTiles([willow]));
  for (const [index, entry] of [starterRod, starterRod.cast].entries())
    await writeFile(join(vanilla, entry.id + '.json'), JSON.stringify(starterForms[index], null, 2));
  await writeFile(
    join(dir, 'pack.mcmeta'),
    JSON.stringify({
      pack: { description: 'Angler • Wędka 3D / Fishing rod', min_format: [104, 0], max_format: [104, 0] },
    }),
  );
  const replacement = fileURLToPath(new URL('angler-rod-26.4.1.zip', dest));
  execFileSync('python3', ['-m', 'zipfile', '-c', replacement, 'pack.mcmeta', 'assets'], { cwd: dir });
  console.log(replacement);
  await mkdir(join(resource, 'models', 'block'), { recursive: true });
  await mkdir(join(resource, 'textures', 'block'), { recursive: true });
  await writeFile(join(resource, 'models', 'block', 'fishing_bench.json'), JSON.stringify(benchBlock, null, 2));
  for (const o of models) {
    await writeFile(join(dir, 'models', o.id + '.glb'), glb(o));
    const tiles = Object.entries(materialTiles(o));
    if (!tiles.length || o.itemOf) continue;
    if (o.shape === 'bench')
      for (const [key, tile] of tiles)
        await writeFile(join(resource, 'textures', 'block', key + '.png'), encodeTiles([tile]));
    const folder = join(dir, 'textures', o.id);
    await mkdir(folder, { recursive: true });
    for (const [key, tile] of tiles) await writeFile(join(folder, key + '.png'), encodeTiles([tile]));
  }
  execFileSync('python3', ['-m', 'zipfile', '-c', archive, 'models', 'textures', 'assets'], {
    cwd: dir,
  });
  console.log(archive);
} finally {
  await rm(dir, { recursive: true, force: true });
}
