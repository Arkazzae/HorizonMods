// Reads a model back from the files that `save` in shared/mobs/rig.mjs writes, so a preview shows what the game gets.
import { readFileSync } from 'node:fs';

const list = (text, name) => {
  const from = text.indexOf(`    ${name}: &[`);
  return text.slice(from, text.indexOf('\n    ],', from)).split('\n').slice(1);
};
const numbers = (line, name) => JSON.parse(line.match(new RegExp(name + ': (\\[[^\\]]*\\])'))[1]);

/** `dir` is the folder with `src/models` and `assets/deepwild`. */
export function readModel(id, dir) {
  const rust = readFileSync(new URL(`src/models/${id}.rs`, dir), 'utf8');
  const paints = list(rust, 'paints').map((l) => ({
    tile: +l.match(/tile: Some\((\d+)\)/)[1],
    glow: l.match(/Glow::Shine \{ tile: (\d+), level: (\d+)/)?.slice(1).map(Number) ?? (l.includes('Glow::Full') ? [+l.match(/Glow::Full\((\d+)/)[1], 15] : null),
  }));
  const faces = list(rust, 'faces').map((l) => ({ ...paints[+l.match(/paint: (\d+)/)[1]], window: JSON.parse(l.match(/Window\((\[.*?\])\)/)[1]) }));
  const bones = [];
  for (const line of list(rust, 'bones')) {
    const name = line.match(/Bone \{ name: "([^"]+)"/)?.[1];
    if (name) {
      const parent = line.match(/parent: Some\((\d+)\)/);
      bones.push({ name, parent: parent ? +parent[1] : -1, pivot: numbers(line, 'pivot'), turn: numbers(line, 'turn'), cubes: [] });
    } else if (line.includes('Cube {')) {
      bones.at(-1).cubes.push({ from: numbers(line, 'from'), to: numbers(line, 'to'), faces: numbers(line, 'faces').map((f) => faces[f] ?? null) });
    }
  }
  const skins = JSON.parse(rust.match(/skins: &(\[.*?\])/)[1]);
  const file = (path) => readFileSync(new URL('assets/deepwild/' + path, dir));
  const clips = Object.fromEntries(
    [...rust.matchAll(/Clip \{ name: "([^"]+)"/g)].map(([, name]) => [name, JSON.parse(file(`neoforge/animations/entity/${id}/${name}.json`))]),
  );
  // A clip counts height downwards, the preview upwards.
  for (const { animations } of Object.values(clips))
    for (const { target, keyframes } of animations) if (target === 'position') for (const k of keyframes) k.target[1] = 0 - k.target[1];
  const glows = rust.match(/glow_atlas: Some\((\[.*?\])\)/);
  return {
    id,
    bones,
    clips,
    skins,
    atlas: JSON.parse(rust.match(/ atlas: (\[.*?\])/)[1]),
    glowAtlas: glows && JSON.parse(glows[1]),
    pictures: skins.map((skin, i) => ['', '_glow'].slice(0, glows ? 2 : 1).map((s) => file(`textures/entity/${id}${i ? '_' + skin : ''}${s}.png`))),
  };
}
