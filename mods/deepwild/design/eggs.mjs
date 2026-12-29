// Spawn eggs: the plain egg in egg.png in the colours of a mob.
import { readFileSync } from 'node:fs';
import { decodePng, texturePng } from '../../furnitureanddecor/design/lib/png.mjs';
import { put } from '../../../shared/mobs/rig.mjs';

const assets = new URL('../mod/assets/deepwild/', import.meta.url);
const shape = decodePng(readFileSync(new URL('egg.png', import.meta.url)));
/** The colours of egg.png. In turn: rim, shell, light and spots. */
const EGG = ['#455b66', '#a5d9f2', '#d3ffff', '#2d6f9f'];

/** `colors` are for the rim, the shell, the light on it and the spots. */
export function spawnEgg(mob, colors) {
  const pixels = Array.from({ length: 256 }, (_, i) => {
    const color = shape.at(i % 16, i >> 4);
    return colors[EGG.indexOf(color)] ?? color;
  });
  put(assets, `textures/item/${mob}_spawn_egg.png`, texturePng([pixels]));
}
