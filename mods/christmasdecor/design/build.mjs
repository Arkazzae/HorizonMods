import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {catalog} from './catalog.mjs';
import {bounds,facingShapes} from './lib/model.mjs';

const root=fileURLToPath(new URL('../mod/',import.meta.url));
const ns='christmasdecor';
const assets='assets/'+ns, data='data/'+ns;
const directions=['south','west','north','east'];
function write(path,value){
  mkdirSync(dirname(root+path),{recursive:true});
  writeFileSync(root+path,JSON.stringify(value,null,2)+'\n');
}
function model(id){
  return JSON.parse(readFileSync(root+assets+'/models/block/'+id+'.json'));
}

// Outline the solid pieces in the anchor cell. Tall models can extend one
// block above and below it. A thin curtain needs a target even when open.
function shapes(item){
  const boxes=model(item.id).elements.filter(e=>!e.light_emission)
    .map(e=>[...e.from,...e.to]);
  const clip=box=>box.map(x=>Math.max(0,Math.min(16,x)));
  const positive=b=>[0,1,2].every(i=>b[i]<b[i+3]);
  const outline=clip(bounds(boxes));
  if(!positive(outline))throw Error(item.id+' has no anchor');
  const soft=/^(bauble_|stocking_|strand_|curtain_|simple_wreath|bell_)/.test(item.id);
  const solid=soft?[]:boxes.map(clip).filter(positive);
  return {shapes:facingShapes([outline]),collision_shapes:facingShapes(solid)};
}

for(const dir of [assets,data])rmSync(root+dir,{force:true,recursive:true});
await import('./furniture.mjs');
const title='itemGroup.christmasdecor.holiday';
const en={[title]:'Christmas Furniture & Decor'}, pl={[title]:'Świąteczne meble i ozdoby'};
const toggle=[];
for(const item of catalog){
  const {id,alt,light}=item, key=ns+':'+id, ref=ns+':block/'+id;
  en['block.'+ns+'.'+id]=item.en;
  pl['block.'+ns+'.'+id]=item.pl;
  const glass=id.startsWith('glass_');
  const cloth=/^(curtain_|stocking_|gift_)/.test(id);
  const sounds=glass||id.startsWith('bauble_')?'glass':cloth?'white_wool':
    id.startsWith('brick_')?'stone':id.startsWith('bell_')?'copper_block':'spruce_planks';
  const block={
    template:'minecraft:white_glazed_terracotta',
    properties:{hardness:glass ? .3 : 1,explosion_resistance:2,requires_tool:false,
      sounds:'minecraft:'+sounds,occludes:false,push_reaction:'POPPED'},
    ...shapes(item),
  };
  if(alt){
    toggle.push(id);
    block.state_properties={alternate:{type:'boolean'}};
    block.default_state={alternate:'false'};
  }
  if(light&&alt)block.state_light={properties:['alternate'],values:{false:light,true:0},default:light};
  else if(light)block.properties.light=light;
  const variants={};
  for(const [i,dir] of directions.entries()){
    const facing='facing='+dir, rotation=i?{y:90*i}:{};
    variants[facing+(alt?',alternate=false':'')]={model:ref,...rotation};
    if(alt)variants[facing+',alternate=true']={model:ns+':block/'+alt,...rotation};
  }
  write(assets+'/blockstates/'+id+'.json',{variants});
  write(assets+'/items/'+id+'.json',{model:{type:'minecraft:model',model:ref}});
  write(data+'/horizon/block/'+id+'.json',block);
  write(data+'/loot_table/blocks/'+id+'.json',{
    type:'minecraft:block',random_sequence:ns+':blocks/'+id,
    pools:[{condition:{type:'minecraft:survives_explosion'},rolls:1,entries:[{type:'minecraft:item',name:key}]}],
  });
}
write(data+'/horizon/creative_tab/holiday.json',{title,icon:ns+':tree_small',items:catalog.map(item=>ns+':'+item.id)});
write(assets+'/lang/en_us.json',en);
write(assets+'/lang/pl_pl.json',pl);
writeFileSync(root+'src/interactive.rs','pub const TOGGLES: &[&str] = &[\n'+toggle.map(id=>'    "'+id+'",\n').join('')+'];\n');
console.log(catalog.length+' creative blocks, '+toggle.length+' switchable designs');
