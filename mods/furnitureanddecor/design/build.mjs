import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {strands} from './string-lights.mjs';
import {openStorage} from './lib/open-storage.mjs';
import {footprint,layouts,segmentShapes} from './lib/footprint.mjs';
import {chairShapes,slides} from './lib/chair.mjs';
import {mounts,messages,maxSpan} from './lib/hooks.mjs';
import {catalog} from './catalog.mjs';
import {decodePng,texturePng} from './lib/png.mjs';
import {strandSprite,curtainSprite} from './lib/item-sprites.mjs';
import {inventoryModel} from './lib/icons.mjs';
import {bounds,facingShapes,turn} from './lib/model.mjs';

const root=fileURLToPath(new URL('../mod/',import.meta.url));
const ns='furnitureanddecor';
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
  const parts=footprint(item.id);
  if(parts)return segmentShapes(item.id,parts,model(item.id));
  const boxes=model(item.id).elements.filter(e=>!e.light_emission)
    .map(e=>[...e.from,...e.to]);
  const clip=box=>box.map(x=>Math.max(0,Math.min(16,x)));
  const positive=b=>[0,1,2].every(i=>b[i]<b[i+3]);
  const outline=item.id.startsWith('strand_')?[0,0,6,16,16,10]:clip(bounds(boxes));
  if(!positive(outline))throw Error(item.id+' has no anchor');
  const soft=/^(bauble_|stocking_|strand_|curtain_|simple_wreath|bell_)/.test(item.id);
  const solid=soft?[]:boxes.map(clip).filter(positive);
  return {shapes:facingShapes([outline]),collision_shapes:facingShapes(solid)};
}

for(const dir of [assets,data])rmSync(root+dir,{force:true,recursive:true});
await import('./furniture.mjs');
const title='itemGroup.'+ns+'.furniture';
const en={[title]:'Furniture & Decor'}, pl={[title]:'Meble i dekoracje'};
// Standalone models use local coordinates. The renderer pins each pendant
// at its top centre, and stretches just the cable between simulated points.
const segment=assets+'/models/hanging/';
const clasp={from:[-1.5,-1.5,-1.5],to:[1.5,1.5,1.5],faces:Object.fromEntries(
  ['up','down','north','south','east','west'].map(side=>[side,{texture:'#skin',uv:[1,1,6,6]}]))};
write(segment+'hook.json',{textures:{skin:ns+':block/brass_trim'},elements:[clasp]});
write(segment+'empty.json',{textures:{particle:ns+':block/strand_bulbs'},elements:[]});
write(segment+'wire.json',{textures:{skin:ns+':block/strand_bulbs'},elements:[strands[0].parts[0]]});
for(const {id,parts,starts} of strands){
  for(const [i,start] of starts.entries()){
    const x=8*(2*i+1)/starts.length;
    const elements=parts.slice(start,starts[i+1]).map(e=>({
      ...e,from:[e.from[0]-x,...e.from.slice(1)],to:[e.to[0]-x,...e.to.slice(1)],
    }));
    write(segment+id+'_'+i+'.json',{textures:{skin:ns+':block/'+id},elements});
  }
}
write(data+'/horizon/menu/single.json',{slots:1});
// A template's tags do not carry over, so each block names the tool that breaks it.
const mineable={axe:[],pickaxe:[]};
write(data+'/loot_table/treasure.json',{
  type:'minecraft:gift',
  pools:[{rolls:1,entries:['iron_ingot','gold_ingot','emerald','amethyst_shard','quartz','golden_carrot','experience_bottle','name_tag','golden_apple']
    .map(name=>({type:'minecraft:item',name:'minecraft:'+name}))}],
});
write(data+'/loot_table/present.json',{
  type:'minecraft:gift',
  pools:[{rolls:1,entries:['cookie','pumpkin_pie','sweet_berries','honey_bottle','golden_carrot','snowball','emerald']
    .map(name=>({type:'minecraft:item',name:'minecraft:'+name}))}],
});
mkdirSync(root+assets+'/textures/item',{recursive:true});
const toggle=[];
const seats=[],containers=[],bells=[],papers=[];
for(const item of catalog){
  const {id,alt,light}=item, key=ns+':'+id, ref=ns+':block/'+id;
  if(item.seat!=null)seats.push('("'+key+'", '+Number(item.seat).toFixed(1)+')');
  if(item.slots){
    if(![1,9,27].includes(item.slots))throw Error('Unsupported menu size for '+key);
    containers.push('("'+id+'", '+item.slots+')');
  }
  if(item.pitch!=null)bells.push('("'+key+'", '+item.pitch.toFixed(2)+')');
  if(id.startsWith('gift_'))papers.push(id.slice(5));
  en['block.'+ns+'.'+id]=item.en;
  pl['block.'+ns+'.'+id]=item.pl;
  const bed=id==='spruce_bed',desk=id==='spruce_desk',bauble=id.startsWith('bauble_');
  if(bed){
    const foot=model(id);
    write(assets+'/models/hanging/pillow.json',{textures:foot.textures,elements:[]});
  }
  const storage=item.slots>1;
  if(storage)write(assets+'/models/block/'+alt+'.json',openStorage(id,model(id)));
  if(bauble||id==='spruce_floor_lamp'||id.startsWith('tree_')){
    const m=model(id);
    if(bauble){
      for(const e of m.elements)if(e.from[1]<12)e.light_emission=12;
    }else{
      for(const e of m.elements){delete e.light_emission;delete e.shade;}
    }
    write(assets+'/models/block/'+alt+'.json',m);
  }
  const glass=id.startsWith('glass_');
  const cloth=id.endsWith('_floor_cushion')||id.startsWith('winter_rug')||/^(curtain_|stocking_|gift_)/.test(id);
  const sounds=glass||id.startsWith('bauble_')?'glass':cloth?'white_wool':
    id.startsWith('brick_')?'stone':id.startsWith('bell_')?'copper_block':'spruce_planks';
  const block={
    template:'minecraft:white_glazed_terracotta',
    properties:{hardness:glass ? .3 : 1,explosion_resistance:2,requires_tool:false,
      sounds:'minecraft:'+sounds,occludes:false,push_reaction:'POPPED'},
    ...shapes(item),
  };
  if(bed){
    block.template='minecraft:white_bed';
    block.properties.render_shape='MODEL';
    const flat=[[0,0,0,1,11/16,1]];
    block.shapes=block.collision_shapes={properties:['part'],values:{head:flat,foot:flat},default:flat};
  }
  if(desk){
    block.template='minecraft:crafting_table';
    block.state_properties={facing:{type:'enum',values:directions}};
    block.default_state={facing:'south'};
  }
  const strand=id.startsWith('strand_'),gift=id.startsWith('gift_');
  const fire=id==='brick_fireplace'||id==='brick_hearth';
  if(fire)block.template='minecraft:campfire';
  if(!fire&&(alt||strand)){
    if(!storage&&!gift&&!id.startsWith('stocking_'))toggle.push(id);
    block.state_properties={alternate:{type:'boolean'}};
    block.default_state={alternate:'false'};
  }
  if(gift){
    // Only the terrain pass sets this. Breaking and placing uses the safe default.
    block.state_properties.wild={type:'boolean'};
    block.default_state.wild='false';
    const open=facingShapes(model(alt).elements.map(e=>[...e.from,...e.to]));
    const values={};
    for(const dir of directions){
      values[dir+',false']=block.shapes.values[dir];
      values[dir+',true']=open.values[dir];
    }
    block.shapes=block.collision_shapes={properties:['facing','alternate'],values};
  }
  if(strand)mounts(block,directions);
  if(bauble)block.state_light={properties:['alternate'],values:{false:0,true:9},default:0};
  else if(fire)block.state_light={properties:['lit'],values:{false:0,true:light},default:light};
  else if(light&&(alt||strand))block.state_light={properties:['alternate'],values:{false:light,true:0},default:light};
  else if(light)block.properties.light=light;
  const parts=footprint(id);
  if(parts){
    block.state_properties??={};
    block.default_state??={};
    block.state_properties.segment={type:'enum',values:Object.keys(parts)};
    block.default_state.segment='center';
    const textures=model(id).textures;
    write(segment+id+'.json',{textures:{particle:textures.skin??textures.winter_red_fabric},elements:[]});
  }
  if(id==='spruce_chair')chairShapes(block,model(id));
  const variants={};
  for(const [i,dir] of directions.entries()){
    if(parts)for(const part of Object.keys(parts)){
      if(part!=='center')variants['facing='+dir+',segment='+part]={model:ns+':hanging/'+id};
    }
    const facing='facing='+dir+(parts?',segment=center':''), rotation=i?{y:90*i}:{};
    if(id==='spruce_chair'){
      for(const pose of Object.keys(slides)){
        variants[facing+',slide='+pose]={model:pose==='out'?ref:ref+'_'+pose,...rotation};
      }
      continue;
    }
    if(bed){
      for(const occupied of [true,false]){
        const key=facing+',occupied='+occupied+',part=';
        variants[key+'foot']={model:ref,y:(180+i*90)%360};
        variants[key+'head']={model:ns+':hanging/pillow'};
      }
      continue;
    }
    if(fire){
      variants[facing+',lit=true']={model:ref,...rotation};
      variants[facing+',lit=false']={model:ns+':block/'+alt,...rotation};
      continue;
    }
    if(strand){
      variants[facing]={model:ns+':hanging/empty'};
      continue;
    }
    variants[facing+(alt?',alternate=false':'')]={model:ref,...rotation};
    if(alt)variants[facing+',alternate=true']={model:ns+':block/'+alt,...rotation};
  }
  write(assets+'/blockstates/'+id+'.json',{variants});
  const itemRef=ns+':item/'+id;
  const itemModel=inventoryModel(id,model);
  if(itemModel.textures?.layer0===itemRef){
    const pixels=strand?strandSprite(id.slice(7)):
      curtainSprite(decodePng(readFileSync(root+assets+'/textures/block/'+id+'.png'),id));
    writeFileSync(root+assets+'/textures/item/'+id+'.png',texturePng([pixels]));
  }
  write(assets+'/models/item/'+id+'.json',itemModel);
  write(assets+'/items/'+id+'.json',{model:{
    type:'minecraft:select',property:'minecraft:display_context',
    cases:[{when:'gui',model:{type:'minecraft:model',model:itemRef}}],
    fallback:{type:'minecraft:model',model:ref},
  }});
  write(data+'/horizon/block/'+id+'.json',block);
  const tool={spruce_planks:'axe',stone:'pickaxe',copper_block:'pickaxe'}[sounds];
  if(tool&&!strand)mineable[tool].push(key);
  const condition=bed||gift
    ? {type:'minecraft:match_block',blocks:key,state:bed?{part:'head'}:{alternate:'false'}}
    : {type:'minecraft:survives_explosion'};
  write(data+'/loot_table/blocks/'+id+'.json',{
    type:'minecraft:block',random_sequence:ns+':blocks/'+id,
    pools:[{condition,rolls:1,entries:[{type:'minecraft:item',name:key}]}],
  });
}
for(const [tool,values] of Object.entries(mineable))write('data/minecraft/tags/block/mineable/'+tool+'.json',{replace:false,values});
write(data+'/horizon/creative_tab/furniture.json',{title,icon:ns+':spruce_chair',items:catalog.map(item=>ns+':'+item.id)});
for(const [id,[english,polish]] of Object.entries(messages)){
  en[ns+'.strand.'+id]=english;
  pl[ns+'.strand.'+id]=polish;
}
write(assets+'/lang/en_us.json',en);
write(assets+'/lang/pl_pl.json',pl);
// Rust registers behavior from the same rows that produced the blocks.
const switches=toggle.filter(id=>!footprint(id)&&!id.startsWith('strand_'));
writeFileSync(root+'src/interactive.rs',
  'pub const SEATS: &[(&str, f64)] = &['+seats.join(', ')+'];\n'+
  'pub const CONTAINERS: &[(&str, usize)] = &['+containers.join(', ')+'];\n'+
  'pub const BELLS: &[(&str, f32)] = &['+bells.join(', ')+'];\n'+
  'pub const PAPERS: &[&str] = &'+JSON.stringify(papers)+';\n'+
  'pub const TOGGLES: &[&str] = &'+JSON.stringify(switches)+';\n'+
  'pub const MAX_SPAN: f32 = '+maxSpan+'.0;\n'+
  'pub const STRANDS: &[(&str, usize)] = &[\n'+strands.map(({id,starts})=>'    ("'+id+'", '+starts.length+'),').join('\n')+'\n];\n');
// The flame origins follow the actual ember geometry for each placement.
const embers=model('advent_candles').elements.filter(e=>e.light_emission).map(e=>[...e.from,...e.to]);
const wicks=directions.map((_,i)=>turn(embers,i).map(([x,,z,X,Y,Z])=>
  [(x+X)/32,Y/16,(z+Z)/32]));
writeFileSync(root+'src/interactive.rs','pub const WICKS: [[[f64; 3]; 4]; 4] = '+
  JSON.stringify(wicks)+';\n',{flag:'a'});
const wide=catalog.filter(({id})=>footprint(id));
const layoutName=id=>Object.keys(layouts).find(name=>layouts[name]===footprint(id));
const layoutCode=Object.entries(layouts).map(([name,parts])=>'const '+name+': &[(&str, [i32; 3])] = &[\n'+
  Object.entries(parts).map(([name,off])=>'    ("'+name+'", ['+off.join(', ')+']),').join('\n')+'\n];\n').join('');
writeFileSync(root+'src/interactive.rs',layoutCode+'pub const WIDE: &[(&str, &[(&str, [i32; 3])])] = &[\n'+
  wide.map(({id})=>'    ("'+ns+':'+id+'", '+layoutName(id)+'),').join('\n')+'\n];\n',{flag:'a'});
console.log(catalog.length+' creative blocks, '+(toggle.length+2)+' switchable designs');
