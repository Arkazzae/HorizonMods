import {writeVanilla,writeHarvest} from './food/export-vanilla.mjs';
import {readFileSync as read,writeFileSync,mkdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {swatch} from './food/swatches.mjs';
import {shapes} from './food/shapes.mjs';
import {blocks,tiles} from './blocks.mjs';
import {stove,table,tiles as stationTiles} from './stations.mjs';
import {book,names,batchSize,heatedStations} from './crafting.mjs';
process.chdir(fileURLToPath(new URL('../',import.meta.url)));
const images={};
for(const mat of new Set(Object.values(shapes).flat().map(row=>row[6]))){
  const pixels=swatch(mat);
  images['gear_'+mat]=pixels?texturePng([pixels]):
    read('design/food/gear_'+mat+'.png');
}
writeVanilla('../../dist/foodandfestivities-vanilla',images);
const source='../../dist/foodandfestivities-models';
writeHarvest(source,images);
const pack=source+'/assets/foodandfestivities/';
for(const dir of ['models','textures'])mkdirSync(pack+dir+'/block',{recursive:true});
for(const [id,pixels] of Object.entries({...tiles,...stationTiles})){
  const data=texturePng([pixels]);
  writeFileSync(pack+'textures/block/'+id+'.png',data);
}
for(const [id,model] of Object.entries({...blocks,table,stove:stove('borscht')})){
  writeFileSync(pack+'models/block/'+id+'.json',JSON.stringify(model,null,2)+'\n');
}
mkdirSync('../../dist',{recursive:true});
writeFileSync('../../dist/foodandfestivities-recipes.json',JSON.stringify({
  names,heat:{stations:heatedStations,fuel:'coal',uses:batchSize},recipes:book,
},null,2)+'\n');
console.log('Exported models, textures and recipes to dist/');
