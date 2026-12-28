import {writeVanilla,writeHarvest} from './food/export-vanilla.mjs';
import {readFileSync as read,writeFileSync,mkdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {texturePng} from '../../christmasdecor/design/lib/png.mjs';
import {swatch} from './food/swatches.mjs';
import {shapes} from './food/shapes.mjs';
import {blocks,tiles,servedPot,liquids} from './blocks.mjs';
import {book,names,batchSize,heatedStations} from './crafting.mjs';
process.chdir(fileURLToPath(new URL('../',import.meta.url)));
const images={};
for(const mat of new Set(Object.values(shapes).flat().map(row=>row[6]))){
  const pixels=swatch(mat);
  images['gear_'+mat]=pixels?texturePng([pixels]):
    read('design/food/gear_'+mat+'.png');
}
writeVanilla('../../dist/christmasfestivities-vanilla',images);
const source='../../dist/christmasfestivities-models';
writeHarvest(source,images);
const pack=source+'/assets/christmasfestivities/';
for(const dir of ['models','textures'])mkdirSync(pack+dir+'/block',{recursive:true});
for(const [id,pixels] of Object.entries(tiles)){
  const data=texturePng([pixels]);
  writeFileSync(pack+'textures/block/'+id+'.png',data);
}
writeFileSync(pack+'textures/block/'+liquids.borscht+'.png',read('design/food/gear_'+liquids.borscht+'.png'));
for(const [id,model] of Object.entries({...blocks,stove:servedPot('borscht')})){
  writeFileSync(pack+'models/block/'+id+'.json',JSON.stringify(model,null,2)+'\n');
}
mkdirSync('../../dist',{recursive:true});
writeFileSync('../../dist/christmasfestivities-recipes.json',JSON.stringify({
  names,heat:{stations:heatedStations,fuel:'coal',uses:batchSize},recipes:book,
},null,2)+'\n');
console.log('Exported models, textures and recipes to dist/');
