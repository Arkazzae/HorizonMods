import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, mkdtempSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import { items } from './items.mjs';
import { boot } from './boots.mjs';

test('The native pack matches the catalog and has a recipe and both translations per item', (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'gadgets-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  symlinkSync(resolve('design'), join(dir, 'design'), 'dir');
  execFileSync(process.execPath, ['design/game.mjs'], { cwd: dir });
  const read = (path) => JSON.parse(readFileSync(join(dir, 'mod', path + '.json'), 'utf8'));
  const boots = read('data/toysandgadgets/horizon/item/slime_boots').components;
  const modifiers = boots['minecraft:attribute_modifiers'];
  assert.equal(modifiers.some((m) => m.type === 'minecraft:bounciness'), false);
  assert.ok(modifiers.some((m) => m.type === 'minecraft:fall_damage_multiplier' && m.amount === -1));
  assert.ok(readFileSync(join(dir, 'mod/assets/toysandgadgets/textures/gui/sprites/slot/glider.png')).length);
  const ids = items.map((i) => i.id);
  for (const folder of ['horizon/item', 'recipe']) {
    assert.deepEqual(
      readdirSync(join(dir, 'mod/data/toysandgadgets', folder)).sort(),
      ids.map((id) => id + '.json').sort(),
    );
  }
  assert.deepEqual(
    read('data/toysandgadgets/horizon/creative_tab/gadgets').items,
    ids.map((id) => 'toysandgadgets:' + id),
  );
  for (const { id, name, en } of items) {
    const key = 'item.toysandgadgets.' + id;
    assert.equal(read('assets/toysandgadgets/lang/pl_pl')[key], name);
    assert.equal(read('assets/toysandgadgets/lang/en_us')[key], en);
    const recipe = read('data/toysandgadgets/recipe/' + id);
    assert.equal(recipe.result.id, 'toysandgadgets:' + id);
    assert.deepEqual(new Set(recipe.pattern.join('').replaceAll(' ', '')), new Set(Object.keys(recipe.key)));
  }
  for (const [id, piece, slime] of [
    ['slime_boots', 'slime_boot', true],
    ['ice_skates', 'skate', false],
  ]) {
    assert.equal(
      read('data/toysandgadgets/horizon/item/' + id).components['minecraft:equippable'].slot,
      'feet',
    );
    assert.equal(read('assets/toysandgadgets/models/gear/' + piece).elements.length, boot(slime).length);
  }
});
