import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {strands} from './string-lights.mjs';
import {openStorage} from './lib/open-storage.mjs';
import {footprint,layouts,segmentShapes,soft} from './lib/footprint.mjs';
import {chairShapes,slides} from './lib/chair.mjs';
import {mounts,messages,maxSpan} from './lib/hooks.mjs';
import {catalog} from './catalog.mjs';
import {decodePng,texturePng} from './lib/png.mjs';
import {strandSprite,curtainSprite} from './lib/item-sprites.mjs';
import {wreathSprite} from './lib/advent-models.mjs';
import {solids} from './lib/tree-models.mjs';
import {shapesOf,states} from './lib/states.mjs';
import {exhibits,placesOf,slotsOf} from './exhibits.mjs';
import {opening} from './lib/festive-models.mjs';
import {nameplate,platter} from './lib/household-models.mjs';
import {inventoryModel} from './lib/icons.mjs';
import {bounds,facingShapes,turn} from './lib/model.mjs';
import {clocks,skies} from './lib/clock-models.mjs';
import {tabs,table,labels,time,advent} from './recipes.mjs';
import {bodies,others,pieces} from './moving.mjs';
import {tap} from './lib/kitchen-models.mjs';
import {rust} from './lib/moving.mjs';
import {pantry} from './pantry/pantry.mjs';
import {buildPantry} from './pantry/build.mjs';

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
  const own=shapesOf(item.id);
  if(own.shapes&&soft(item.id))return {...own,collision_shapes:facingShapes([])};
  const boxes=solids[item.id]??model(item.id).elements.filter(e=>!e.light_emission)
    .map(e=>[...e.from,...e.to]);
  const clip=box=>box.map(x=>Math.max(0,Math.min(16,x)));
  const positive=b=>[0,1,2].every(i=>b[i]<b[i+3]);
  const outline=item.id.startsWith('strand_')?[0,0,6,16,16,10]:clip(bounds(boxes));
  if(!positive(outline))throw Error(item.id+' has no anchor');
  const solid=soft(item.id)?[]:boxes.map(clip).filter(positive);
  return {shapes:facingShapes([outline]),collision_shapes:facingShapes(solid),...own};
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
write(segment+'hook.json',{textures:{skin:ns+':block/gilding'},elements:[clasp]});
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
for(const menu of ['single','carpentry_table'])write(data+'/horizon/menu/'+menu+'.json',{slots:1});
write(data+'/recipe/carpentry_table.json',table);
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
// What hides in the calendar. The sweets of Food & Festivities join in when that mod is there.
const optional=ids=>ids.map(id=>({id,required:false}));
write(data+'/tags/item/advent_treats.json',{replace:false,values:['minecraft:cookie','minecraft:sugar','minecraft:honey_bottle','minecraft:sweet_berries',
  ...optional(['gingerbread_cookie','frost_bun','honeyberry_bun','hot_cocoa','poppy_seed_roll'].map(id=>'foodandfestivities:'+id))]});
write(data+'/loot_table/advent.json',{type:'minecraft:gift',pools:[{rolls:1,entries:[
  {type:'minecraft:tag',expand:true,items:'#'+ns+':advent_treats',weight:3},
  ...['gold_nugget','emerald','amethyst_shard','lapis_lazuli','glow_berries','firework_rocket','candle','snowball']
    .map(name=>({type:'minecraft:item',name:'minecraft:'+name,weight:2})),
]}]});
write(data+'/loot_table/advent_last.json',{type:'minecraft:gift',pools:[{rolls:1,entries:
  ['diamond','golden_apple','music_disc_cat'].map(name=>({type:'minecraft:item',name:'minecraft:'+name}))}]});
write(data+'/tags/item/window_plants.json',{replace:false,values:['#minecraft:small_flowers','#minecraft:mushrooms','#minecraft:saplings',
  ...['short_grass','fern','dead_bush','crimson_fungus','warped_fungus','crimson_roots','warped_roots'].map(id=>'minecraft:'+id)]});
write(data+'/tags/item/trophies.json',{replace:false,values:['#minecraft:fishes','minecraft:nautilus_shell','minecraft:goat_horn','minecraft:turtle_scute',
  ...optional(['angler:shark_tooth'])]});
// Tools that take over the clicks let these blocks have theirs.
write('data/c/tags/block/item_displays.json',{replace:false,values:[ns+':weapon_rack',ns+':display_stand',{id:'#minecraft:wooden_shelves',required:false}]});
// Pictures of these items run from corner to corner. The rods of Angler lean to the other side.
write(data+'/tags/item/lies_diagonally.json',{replace:false,values:[...['swords','axes','pickaxes','shovels','hoes','spears'].map(tag=>'#minecraft:'+tag),
  ...['bow','crossbow','trident','mace','fishing_rod','carrot_on_a_stick','warped_fungus_on_a_stick','brush','stick','blaze_rod','breeze_rod','bone','arrow','spectral_arrow','tipped_arrow','spyglass']
    .map(id=>'minecraft:'+id),...optional(['angler:diver_pickaxe'])]});
write(data+'/tags/item/leans_left.json',{replace:false,values:optional(
  ['abyssal','bamboo','cork','crimson','gilded','ice','netherite','pearl','phantom','reinforced','void','warped'].map(id=>'angler:'+id+'_rod'))});
// The kitchen of Food & Festivities cooks from these. Any mod may add its own storage.
write('data/c/tags/block/kitchen_storage.json',{replace:false,values:[...catalog.filter(item=>item.larder),...pantry].map(({id})=>ns+':'+id)});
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
  if(storage&&!item.larder)write(assets+'/models/block/'+alt+'.json',openStorage(id,model(id)));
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
  const metal=/^(bell_|candelabra|wall_sconce)/.test(id),leaves=/^(fir_garland|mistletoe)$/.test(id);
  const sounds=glass||/^(bauble_|mirror|snow_globe)/.test(id)?'glass':cloth?'white_wool':leaves?'spruce_leaves':
    id.startsWith('brick_')||id==='kitchen_sink'?'stone':metal?'copper_block':id==='folk_vase'?'decorated_pot':'spruce_planks';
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
  // The renderer adds the sky and moving parts to the case of a clock.
  const clock=clocks[id];
  // Doors and drawers move, so the world shows the rest of the piece and the renderer adds them.
  const body=bodies[id]&&ns+':hanging/'+bodies[id];
  const placed=clock?ns+':hanging/'+id+'_case':body??ref;
  if(clock?.cuckoo){
    // The two notes of its call.
    block.state_properties={call:{type:'enum',values:['none','high','low']}};
    block.default_state={call:'none'};
  }
  if(!fire&&(alt||strand||item.moves)){
    if(!storage&&!item.moves&&!gift&&!/^(stocking_|fir_garland|china_cabinet)/.test(id))toggle.push(id);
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
  const own=states[id];
  if(own){
    block.state_properties={...block.state_properties,...own.properties};
    block.default_state={...block.default_state,...own.start};
  }
  if(strand)mounts(block,directions);
  if(bauble)block.state_light={properties:['alternate'],values:{false:0,true:9},default:0};
  else if(fire)block.state_light={properties:['lit'],values:{false:0,true:light},default:light};
  else if(light&&(alt||strand))block.state_light={properties:['alternate'],values:{false:light,true:0},default:light};
  else if(light)block.properties.light=light;
  else if(own?.light)block.state_light=own.light;
  const parts=footprint(id);
  if(parts){
    block.state_properties??={};
    block.default_state??={};
    block.state_properties.segment={type:'enum',values:Object.keys(parts)};
    block.default_state.segment='center';
    const {textures}=model(id);
    const particle=textures[textures.particle.slice(1)];
    write(segment+id+'.json',{textures:{particle},elements:[]});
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
    if(own){
      for(const [state,name] of own.looks)variants[facing+','+state]={model:ns+':block/'+name,...rotation};
      continue;
    }
    variants[facing+(alt||item.moves?',alternate=false':'')]={model:placed,...rotation};
    if(alt||item.moves)variants[facing+',alternate=true']={model:body??ns+':block/'+alt,...rotation};
  }
  write(assets+'/blockstates/'+id+'.json',{variants});
  const itemRef=ns+':item/'+id;
  const itemModel=inventoryModel(id,model);
  if(itemModel.textures?.layer0===itemRef){
    const pixels=strand?strandSprite(id.slice(7)):id==='simple_wreath'?wreathSprite():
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
  const one=bed?{part:'head'}:gift?{alternate:'false'}:null;
  const condition=one?{type:'minecraft:match_block',blocks:key,state:one}:{type:'minecraft:survives_explosion'};
  // A calendar keeps its open windows, so nobody can open them twice.
  const kept=id==='advent_calendar'?{modifier:[{type:'minecraft:copy_state',block:key,properties:['opened']}]}:{};
  write(data+'/loot_table/blocks/'+id+'.json',{
    type:'minecraft:block',random_sequence:ns+':blocks/'+id,
    pools:[{condition,rolls:1,entries:[{type:'minecraft:item',...kept,name:key}]}],
  });
}
const pantryCode=buildPantry({ns,assets,data,write,
  skin:(id,pixels)=>writeFileSync(root+assets+'/textures/block/'+id+'.png',texturePng([pixels])),
  text:(key,english,polish)=>{en[key]=english;pl[key]=polish;}});
writeFileSync(root+'src/pantry_parts.rs',pantryCode);
for(const {id,sounds} of pantry)if(sounds==='spruce_planks')mineable.axe.push(ns+':'+id);
// The stores come after the last cupboard.
const shown=catalog.map(({id})=>id);
shown.splice(shown.indexOf('wall_cupboard')+1,0,...pantry.map(({id})=>id));
for(const [tool,values] of Object.entries(mineable))write('data/minecraft/tags/block/mineable/'+tool+'.json',{replace:false,values});
write(data+'/horizon/creative_tab/furniture.json',{title,icon:ns+':spruce_chair',items:shown.map(id=>ns+':'+id)});
for(const [id,[english,polish]] of Object.entries(messages)){
  en[ns+'.strand.'+id]=english;
  pl[ns+'.strand.'+id]=polish;
}
for(const [id,[english,polish]] of [...Object.entries(labels),['time',time],...tabs.map(tab=>[tab.id,[tab.en,tab.pl]])]){
  const key=ns+(id==='time'?'.clock.':'.carpentry.')+id;
  en[key]=english;
  pl[key]=polish;
}
for(const [id,[english,polish]] of Object.entries(advent)){
  en[ns+'.advent.'+id]=english;
  pl[ns+'.advent.'+id]=polish;
}
write(assets+'/lang/en_us.json',en);
write(assets+'/lang/pl_pl.json',pl);
// Rust registers behavior from the same rows that produced the blocks.
const switches=toggle.filter(id=>!footprint(id)&&!id.startsWith('strand_'));
writeFileSync(root+'src/interactive.rs',
  'use crate::exhibits::{Exhibit, Place, Pose};\nuse crate::household::{Leaf, Piece, Spot};\n\npub const SEATS: &[(&str, f64)] = &['+seats.join(', ')+'];\n'+
  'pub const CONTAINERS: &[(&str, usize)] = &['+containers.join(', ')+'];\n'+
  'pub const TABLES: &[&str] = &'+JSON.stringify(catalog.filter(item=>item.serves).map(({id})=>id))+';\n'+
  'pub const BELLS: &[(&str, f32)] = &['+bells.join(', ')+'];\n'+
  'pub const PAPERS: &[&str] = &'+JSON.stringify(papers)+';\n'+
  'pub const TOGGLES: &[&str] = &'+JSON.stringify(switches)+';\n'+
  'pub const MAX_SPAN: f32 = '+maxSpan+'.0;\n'+
  'pub const STRANDS: &[(&str, usize)] = &[\n'+strands.map(({id,starts})=>'    ("'+id+'", '+starts.length+'),').join('\n')+'\n];\n');
// The flames burn above the wicks of each placement, as on the candles of the game.
const wicks=catalog.filter(({id})=>/^(advent_candles|candelabra|wall_sconce)$/.test(id)).map(({id})=>{
  const lit=model(id).elements.filter(e=>e.light_emission===15).map(e=>[...e.from,...e.to]);
  return '    ("'+ns+':'+id+'", ['+directions.map((_,i)=>{
    const tips=turn(lit,i).map(([x,,z,X,Y,Z])=>'['+[(x+X)/32,(Y+1)/16,(z+Z)/32].map(v=>Number.isInteger(v)?v+'.0':v).join(', ')+']');
    return '&['+[...new Set(tips)].join(', ')+']';
  }).join(', ')+']),';
});
const numbers=list=>'['+list.map(v=>v.toFixed(1)).join(', ')+']';
const strings=list=>'&['+list.map(v=>'"'+v+'"').join(', ')+']';
writeFileSync(root+'src/interactive.rs',
  'pub const WICKS: &[(&str, [&[[f64; 3]]; 4])] = &[\n'+wicks.join('\n')+'\n];\n'+
  'pub const WALL_PIECES: &[&str] = '+strings(catalog.map(({id})=>id)
    .filter(id=>/^(painting_|mirror|wall_|cuckoo_|advent_calendar|coat_rack|weapon_rack|trophy_)/.test(id)).map(id=>ns+':'+id))+';\n'+
  'pub const SKIES: usize = '+skies+';\n'+
  '/// A clock with the corner of its sky and the joint of its pendulum, in sixteenths of a block.\n'+
  'pub const CLOCKS: &[(&str, [f32; 3], Option<[f32; 3]>)] = &[\n'+Object.entries(clocks).map(([id,{sky,pendulum}])=>
    '    ("'+id+'", '+numbers(sky)+', '+(pendulum?'Some('+numbers(pendulum)+')':'None')+'),').join('\n')+'\n];\n'+
  '/// The name and the picture of each tab of the carpentry table.\n'+
  'pub const TABS: &[(&str, &str)] = &['+tabs.map(({id,icon})=>'("'+id+'", "'+ns+':'+icon+'")').join(', ')+'];\n'+
  'pub struct Recipe {\n    pub tab: usize,\n    pub output: &\'static str,\n    pub count: u32,\n'+
  '    pub slots: [&\'static [&\'static str]; 9],\n}\n'+
  'pub const RECIPES: &[Recipe] = &[\n'+tabs.flatMap(({recipes},tab)=>recipes.map(({id,slots,count})=>
    '    Recipe { tab: '+tab+', output: "'+ns+':'+id+'", count: '+count+', slots: ['+slots.map(strings).join(', ')+'] },')).join('\n')+'\n];\n',
  {flag:'a'});
const wide=catalog.filter(({id})=>footprint(id));
const layoutName=id=>Object.keys(layouts).find(name=>layouts[name]===footprint(id));
const layoutCode=Object.entries(layouts).map(([name,parts])=>'const '+name+': &[(&str, [i32; 3])] = &[\n'+
  Object.entries(parts).map(([name,off])=>'    ("'+name+'", ['+off.join(', ')+']),').join('\n')+'\n];\n').join('');
writeFileSync(root+'src/interactive.rs',layoutCode+'pub const WIDE: &[(&str, &[(&str, [i32; 3])])] = &[\n'+
  wide.map(({id})=>'    ("'+ns+':'+id+'", '+layoutName(id)+'),').join('\n')+'\n];\n',{flag:'a'});
writeFileSync(root+'src/interactive.rs',rust(ns,pieces,others),{flag:'a'});
const point=list=>'['+list.map(v=>(v/16).toFixed(5)).join(', ')+']',pascal=word=>word[0].toUpperCase()+word.slice(1);
writeFileSync(root+'src/interactive.rs',
  '/// The middle of each window of the Advent calendar, in the order in which they open.\n'+
  'pub const WINDOWS: &[[f32; 2]] = &['+opening.map(([x,y,w,h])=>'['+[x+w/2,y+h/2].map(v=>(v/16).toFixed(5)).join(', ')+']').join(', ')+'];\n'+
  '/// The middle of the turntable of the gramophone.\n'+
  'pub const PLATTER: [f32; 3] = '+point(platter)+';\n'+
  '/// The end of the tap, the way from there to the bottom of the trough, and its lowest and highest water.\n'+
  'pub const SPOUT: f32 = '+tap.spout/16+';\n'+
  'pub const FALL: f32 = '+(tap.fall/16).toFixed(5)+';\n'+
  'pub const BASIN: [f32; 2] = '+point(tap.basin)+';\n'+
  '/// The middle of the plate under a trophy, its width and its height.\n'+
  'pub const NAMEPLATE: ([f32; 3], [f32; 2]) = ('+point(nameplate.at)+', '+point(nameplate.size)+');\n'+
  '/// The storage of each piece that shows what it holds.\n'+
  'pub const DISPLAYS: &[(&str, usize)] = &['+[...new Set(exhibits.map(({id})=>id))].map(id=>'("'+id+'", '+slotsOf(id)+')').join(', ')+'];\n'+
  'pub const EXHIBITS: &[Exhibit] = &[\n'+exhibits.map(e=>{
    const [[key,value]=['','']]=Object.entries(e.state??{});
    return '    Exhibit { block: "'+e.id+'", state: "'+(key&&key+'='+value)+'", places: &['+placesOf(e).map(([pose,at,scale])=>
      'Place { pose: Pose::'+pascal(pose)+', at: '+point(at)+', scale: '+scale.toFixed(2)+' }').join(', ')+'] },';
  }).join('\n')+'\n];\n',{flag:'a'});
console.log(shown.length+' creative blocks, '+(toggle.length+2)+' switchable designs');
