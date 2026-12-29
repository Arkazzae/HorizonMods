// Writes the achievements of one mod for the game and for the screen in Frost UI:
//   node shared/achievements/write.mjs <mod id>
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { mods, root } from './catalog.mjs';

const ids = new Set(mods.map((mod) => mod.id));
for (const { id: branch, list } of mods) {
  const seen = new Map(), depth = new Map([['', 0]]);
  for (const it of list) {
    const fail = (why) => { throw new Error(`${branch}/${it.id} ${why}`); };
    if (seen.has(it.id)) fail('is listed twice');
    if (!['task', 'goal', 'challenge'].includes(it.frame)) fail(`has no frame ${it.frame}`);
    for (const other of it.needs ?? []) if (!ids.has(other)) fail(`needs an unknown mod ${other}`);
    if (it.parent) {
      const parent = seen.get(it.parent) ?? fail(`comes before its parent ${it.parent}`);
      // The game drops an achievement together with its parent.
      if (parent.waits && !it.waits) fail(`hangs from ${parent.id}, which is not in the build`);
      for (const other of parent.needs ?? []) if (!it.needs?.includes(other)) fail(`is lost without ${other}`);
    }
    // Frost UI has room for five in a row on the smallest window.
    depth.set(it.id, depth.get(it.parent) + 1);
    if (depth.get(it.id) > 5) fail('is too far from the trunk');
    seen.set(it.id, it);
  }
}

const branch = mods.find((mod) => mod.id === process.argv[2]);
if (!branch) throw new Error(`usage: write.mjs <${[...ids].join('|')}>`);
const { id: mod, name, zone } = branch;
const list = branch.list.filter((it) => !it.waits);

const out = new URL(`../../mods/${mod}/mod/`, import.meta.url);
if (mod === 'deepwild') {
  // Compare only the caves shipped by this mod, before other packs merge their tags.
  const caves = new URL('data/minecraft/tags/worldgen/biome/is_cave.json', out);
  const { values } = JSON.parse(readFileSync(caves, 'utf8'));
  const enter = list.find((it) => it.id === 'enter');
  const biomes = enter.when.place.conditions.player.predicate['minecraft:location'].biomes;
  for (const id of ['minecraft:ice_caves', ...values]) {
    if (!biomes.includes(id)) throw new Error(`deepwild:enter is missing ${id}`);
  }
}
const data = `data/${mod}/advancement/`, assets = `assets/${mod}_achievements/`;
for (const dir of [data, assets]) rmSync(new URL(dir, out), { recursive: true, force: true });
const save = (file, json) => {
  const url = new URL(`${file}.json`, out);
  mkdirSync(new URL('.', url), { recursive: true });
  writeFileSync(url, JSON.stringify(json));
};

const earned = { trigger: 'minecraft:impossible' };
for (const it of list) {
  const text = (part, words) => ({ translate: `advancements.${mod}.${it.id}.${part}`, fallback: words[1] });
  const steps = it.each ?? (it.n ? Array.from({ length: it.n }, (_, i) => `${i + 1}`) : ['earned']);
  save(data + it.id, {
    ...(it.needs && { 'neoforge:conditions': it.needs.map((modid) => ({ type: 'neoforge:mod_loaded', modid })) }),
    parent: it.parent ? `${mod}:${it.parent}` : 'horizonmods:root',
    display: {
      icon: { id: it.icon },
      title: text('title', it.title),
      description: text('description', it.text),
      frame: it.frame,
      ...(it.hidden && { hidden: true }),
    },
    criteria: it.when ?? Object.fromEntries(steps.map((step) => [step, earned])),
  });
}

// The client learns nothing but progress from the game, so the screen in Frost UI reads this.
save(`${assets}achievements/tree`, {
  mod, name, zone,
  list: list.map(({ id, parent, frame, icon, needs, hidden }) => ({ id, parent, frame, icon, needs, hidden })),
});
for (const [i, lang] of ['pl_pl', 'en_us'].entries()) {
  const words = { 'advancements.horizonmods.root.description': root.text[i] };
  for (const it of list) {
    words[`advancements.${mod}.${it.id}.title`] = it.title[i];
    words[`advancements.${mod}.${it.id}.description`] = it.text[i];
  }
  save(`${assets}lang/${lang}`, words);
}
console.log(`${list.length} achievements of ${name}`);
