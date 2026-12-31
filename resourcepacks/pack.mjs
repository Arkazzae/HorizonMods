import {mkdirSync, rmSync, writeFileSync} from 'node:fs';
import {dirname} from 'node:path';
import {fileURLToPath} from 'node:url';

export function pack(name, description) {
  const root = fileURLToPath(new URL('../target/resourcepacks/' + name.toLowerCase() + '/', import.meta.url));
  rmSync(root, {recursive: true, force: true});
  function put(path, bytes) {
    mkdirSync(dirname(root + path), {recursive: true});
    writeFileSync(root + path, bytes);
  }
  const json = (path, value) => put(path, JSON.stringify(value) + '\n');
  json('pack.mcmeta', {pack: {description: name + ' • ' + description, min_format: [104, 0], max_format: [104, 0]}});
  return {put, json};
}

export const modelFor = model => ({type: 'minecraft:model', model});

// A dropped item, an inventory slot and an item frame keep their original sprite.
export function heldItem(held, fallback) {
  const when = ['firstperson_righthand', 'firstperson_lefthand', 'thirdperson_righthand', 'thirdperson_lefthand'];
  return {model: {
    type: 'minecraft:select', property: 'minecraft:display_context',
    cases: [{when, model: modelFor(held)}], fallback: modelFor(fallback),
  }};
}

export function display(first, third) {
  return {
    firstperson_righthand: first, firstperson_lefthand: first,
    thirdperson_righthand: third, thirdperson_lefthand: third,
  };
}
