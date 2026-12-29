// Writes the shapes of the willow and the azalea for mod/src/garden/layout.rs.
import { readFileSync } from 'node:fs';
import { put } from '../../../../shared/mobs/rig.mjs';

const [, willow, azalea] = JSON.parse(readFileSync(new URL('trees.json', import.meta.url)));
const kinds = [
  [/_log$/, 'Log'],
  [/_leaves$/, 'Leaves'],
  [/^pale_hanging_moss/, 'Strand'],
  [/^cave_vines/, 'Vine'],
];
// The azalea has three kinds of leaves, the willow only its own.
const azaleaKinds = [[/_log$/, 'Log'], [/^cherry/, 'Blooming'], [/^flowering/, 'Flowering'], [/^azalea/, 'Leaves']];
const tree = (name, blocks, table) => {
  const rows = blocks.map(([x, y, z, id]) => `(${x}, ${y}, ${z}, ${table.find(([test]) => test.test(id))[1]})`);
  const lines = [];
  for (const row of rows) {
    const last = lines.at(-1);
    if (last && last.length + row.length < 110) lines[lines.length - 1] = last + ', ' + row;
    else lines.push(row);
  }
  return `#[rustfmt::skip]\npub const ${name}: [(i32, i32, i32, Part); ${rows.length}] = [\n${lines.map((line) => `    ${line},\n`).join('')}];\n`;
};
put(
  new URL('../../mod/src/garden/', import.meta.url),
  'trees.rs',
  `// Written by design/fern-gardens/trees.mjs.
//! The two trees of a Fern Garden, block by block from the foot of the trunk.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Log,
    Leaves,
    Flowering,
    Blooming,
    Strand,
    Vine,
}
use Part::*;

${tree('WILLOW', willow, kinds)}
${tree('AZALEA', azalea, azaleaKinds)}`,
);
