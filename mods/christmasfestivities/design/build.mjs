import {writeVanilla,writeHarvest} from './food/export-vanilla.mjs';
import {build} from 'esbuild';
import {readFileSync as read,writeFileSync,mkdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {playerSkins} from '../../christmasdecor/design/lib/player-skins.mjs';
import {texturePng} from '../../christmasdecor/design/lib/png.mjs';
import {swatch} from './food/swatches.mjs';
import {shapes} from './food/shapes.mjs';
import {blocks,tiles,servedPot,liquids} from './blocks.mjs';
import {book,names,batchSize,heatedStations} from './crafting.mjs';
import {craftIcons} from './craft-icons.mjs';
import {catalog} from './catalog.mjs';
process.chdir(fileURLToPath(new URL('../',import.meta.url)));
const base='../christmasdecor/mod/assets/christmasdecor/';
const png=file=>'data:image/png;base64,'+read(file).toString('base64');
const images={}, models={};
for(const item of catalog)if(!item.rows)images[item.id]=png('design/food/'+item.id+'.png');
for(const mat of new Set(Object.values(shapes).flat().map(row=>row[6]))){
  const pixels=swatch(mat);
  images['gear_'+mat]=pixels?'data:image/png;base64,'+texturePng([pixels]).toString('base64'):
    png('design/food/gear_'+mat+'.png');
}
writeVanilla('../../dist/christmasfestivities-vanilla',images);
const source='../../dist/christmasfestivities-models';
writeHarvest(source,images);
const pack=source+'/assets/christmasfestivities/';
for(const dir of ['models','textures'])mkdirSync(pack+dir+'/block',{recursive:true});
for(const [id,pixels] of Object.entries(tiles)){
  const data=texturePng([pixels]);
  images['block_'+id]='data:image/png;base64,'+data.toString('base64');
  writeFileSync(pack+'textures/block/'+id+'.png',data);
}
writeFileSync(pack+'textures/block/'+liquids.borscht+'.png',read('design/food/gear_'+liquids.borscht+'.png'));
for(const [id,model] of Object.entries({...blocks,stove:servedPot('borscht')})){
  writeFileSync(pack+'models/block/'+id+'.json',JSON.stringify(model,null,2)+'\n');
}
for(const [id,pixels] of Object.entries(craftIcons)){
  images[id]='data:image/png;base64,'+texturePng([pixels]).toString('base64');
}
const skin=playerSkins()[0];
images.player='data:image/png;base64,'+skin.png;
for(const name of ['tree_large','brick_fireplace','winter_rug_square','simple_wreath','advent_candles',
    'gift_fir','gift_cranberry','gift_vanilla','table_dining_set','spruce_floor_lamp','stocking_fir','stocking_snowflake','bell_brass']){
  const {textures,elements}=JSON.parse(read(base+'models/block/'+name+'.json'));
  images[name]=png(base+'textures/'+textures.skin.split(':')[1]+'.png');
  models[name]=elements.map(e=>[...e.from,...e.to,e.light_emission||0,
    ['east','west','up','down','south','north'].map(dir=>e.faces[dir]?.uv),e.rotation]);
}
images.fire=png('../christmasdecor/design/materials/flame.png');
const {outputFiles:[bundle]}=await build({entryPoints:['design/view.js'],bundle:true,write:false,
  target:'es2022',minify:true,legalComments:'inline',define:{__ASSETS__:JSON.stringify({images,models,parts:skin.parts})}});
const script='/* '+read('node_modules/three/LICENSE','utf8')+' */\n'+bundle.text.replaceAll('</script','<\\/script');
const html=read('design/index.html','utf8').replace('/* CRAFTING */',read('design/crafting.css','utf8'))
  .replace('/* PREVIEW */',()=>script);
mkdirSync('../../dist',{recursive:true});
writeFileSync('../../dist/christmasfestivities.html',html);
writeFileSync('../../dist/christmasfestivities-recipes.json',JSON.stringify({
  names,heat:{stations:heatedStations,fuel:'coal',uses:batchSize},recipes:book,
},null,2)+'\n');
console.log('Wrote dist/christmasfestivities.html');
