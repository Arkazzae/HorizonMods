// The example carves a fixed scene. Only patch a fresh copy under dist.
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const src = 'mods/deepwild/mod/';
const dir = 'dist/fern-gardens/scene/deepwild/';
for (const key of ['MC', 'MCC']) {
  if (!process.env[key]) throw Error('Missing input directory ' + key);
}
assert(fs.existsSync(src + 'src/models/mesh.rs'), 'Run tools/deepwild pack first.');
fs.mkdirSync(dir, { recursive: true });
for (const file of ['src', 'assets', 'data', 'Cargo.toml', 'Cargo.lock', 'horizon-mod.toml'])
  fs.cpSync(src + file, dir + file, { recursive: true });
for (const file of ['fern_preview.rs', 'garden_source.rs'])
  fs.copyFileSync(path.join(__dirname, file), dir + 'src/' + file);
const entry = dir + 'src/lib.rs';
const code = fs.readFileSync(entry, 'utf8');
assert(code.includes('mod freeze;') && code.includes('flora::register(r);'));
fs.writeFileSync(
  entry,
  code
    .replace('mod freeze;', 'mod freeze;\nmod fern_preview;\nmod garden_source;')
    .replace(
      'flora::register(r);',
      'flora::register(r);\n        fern_preview::register(r);\n        r.register_biome_mapper_type("garden_belt", garden_source::GardenSource);',
    ),
);
require('./flora.cjs');
require('./biome.cjs');
require('./mushrooms.cjs');
require('./layout.cjs');
