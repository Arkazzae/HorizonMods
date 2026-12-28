const fs = require('fs');
const biome = JSON.parse(fs.readFileSync(process.env.MC + '/worldgen/biome/lush_caves.json'));
biome.temperature = 0.72;
biome.downfall = 0.93;
biome.effects = {
  water_color: '#298a8d',
  foliage_color: '#629355',
  grass_color: '#79a558',
  dry_foliage_color: '#a59f5f',
};
delete biome.attributes['minecraft:audio/background_music'];
biome.attributes['minecraft:visual/water_fog_color'] = '#07494c';
biome.attributes['minecraft:visual/fog_color'] = '#719f9d';
biome.features[9] = [
  'minecraft:glow_lichen',
  'minecraft:cave_vines',
  'minecraft:spore_blossom',
  'deepwild:fern_gardens',
];
biome.features[3] = [];
const json = (name, o) => {
  fs.mkdirSync(require('path').dirname(name), { recursive: true });
  fs.writeFileSync(name, JSON.stringify(o, null, 2) + '\n');
};
json('dist/fern-gardens/scene/deepwild/data/deepwild/worldgen/biome/fern_gardens.json', biome);
json('dist/fern-gardens/scene/deepwild/data/minecraft/tags/worldgen/biome/is_overworld.json', {
  replace: false,
  values: ['deepwild:fern_gardens'],
});
for (let [lang, name, fern] of [
  ['en_us', 'Fern Gardens', 'River Fern'],
  ['pl_pl', 'Ogrody Paproci', 'Paproć rzeczna'],
]) {
  let file = 'dist/fern-gardens/scene/deepwild/assets/deepwild/lang/' + lang + '.json',
    o = JSON.parse(fs.readFileSync(file));
  o['biome.deepwild.fern_gardens'] = name;
  for (let n of [2, 3]) for (let i = 0; i < n; i++) o['block.deepwild.river_fern_' + n + '_' + i] = fern;
  for (let [k, en, pl] of [
    ['lamp_plant', 'Lamp Plant', 'Lampka leśna'],
    ['glowcaps', 'Glowcaps', 'Świecące grzybki'],
    ['glowing_vines', 'Glowing Vines', 'Świetliste pnącza'],
    ['willow_fronds', 'Willow Fronds', 'Liście wierzby'],
  ])
    o['block.deepwild.' + k] = lang === 'en_us' ? en : pl;
  json(file, o);
}
