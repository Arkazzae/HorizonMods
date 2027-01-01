import {readFileSync,writeFileSync,mkdirSync,rmSync} from 'node:fs';
import {registerSpecies} from './species.mjs';
import {dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {crc32,deflateSync} from 'node:zlib';
// Remove the generated egg definitions of the mobs that Deepwild has now.
for (const path of ['data/friendsandfoes/horizon/item', 'assets/friendsandfoes/items', 'assets/friendsandfoes/models/item']) {
  for (const gone of ['icicle_lurker', 'giant_centipede']) rmSync(new URL('../mod/'+path+'/'+gone+'_spawn_egg.json',import.meta.url),{force:true});
}
const root=fileURLToPath(new URL('../mod/',import.meta.url));
const ns='friendsandfoes',a='assets/'+ns+'/',d='data/'+ns+'/';
const art=JSON.parse(readFileSync(new URL('sprites.json',import.meta.url)));
const custom=id=>ns+':'+id;
const kit={
  whistle:['keeper_whistle','Keeper’s Whistle','bone copper_ingot string'],
  egg:['raptor_egg','Raptor Egg'],
  saddle:['raptor_saddle','Raptor Saddle','saddle feather feather copper_ingot copper_ingot'],
  pack:['muskox_pack','Muskox Panniers','chest leather leather leather leather string string'],
  horn:['echo_horn','Echo Horn','goat_horn phantom_membrane amethyst_shard'],
  rope:['vine_rope','Vine Rope','vine vine string',8],
  plate:['chitin_plate','Chitin Plate'],
  boots:['centipede_boots','Centipede Boots','leather_boots :chitin_plate :chitin_plate slime_ball'],
  wrap:['silent_wraps','Silent Wraps','#wool #wool sculk string'],
  sting:['scorpion_sting','Scorpion Stinger'],
  arrow:['poison_arrow','Poison Arrow',':scorpion_sting'+' arrow'.repeat(8),8],
  ice:['frost_charge','Frost Charge','ice snowball snowball snowball snowball',4],
  bucket:['jellyfish_bucket','Bucket of Jellyfish']
};
function put(path,data){
  const file=root+path;
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(file,Buffer.isBuffer(data)?data:JSON.stringify(data,null,2)+'\n');
}
function chunk(type,data){
  const out=Buffer.alloc(data.length+12);
  out.writeUInt32BE(data.length); out.write(type,4); data.copy(out,8);
  out.writeUInt32BE(crc32(out.subarray(4,-4)),out.length-4);
  return out;
}
function png(pixels){
  const info=Buffer.alloc(13),raw=Buffer.alloc(65*16);
  info.writeUInt32BE(16); info.writeUInt32BE(16,4); info.set([8,6],8);
  pixels.forEach((v,i)=>{if(v)raw.writeUInt32BE(parseInt(v+'ff',16),1+65*(i>>4)+4*(i%16))});
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',info),chunk('IDAT',deflateSync(raw)),chunk('IEND',Buffer.alloc(0))]);
}
function model(key,id,rows){
  const colors={c:'eca25b',C:'874422',r:'b35430',R:'65312d',w:'fff8cb',W:'bdaf91',b:'6092be',B:'304970',g:'40b799',G:'12545a',Y:'ffda66',a:'9bf9f5',v:'735481',V:'38243f',p:'af86da',P:'efdfff'};
  if(key==='sting')Object.assign(colors,{V:'482334',v:'a84d24',p:'fcab3e'});
  if(key==='rope')Object.assign(colors,{G:'305639',g:'6c9639',Y:'c6d45f'});
  const w=Math.max(...rows.map(r=>r.length)),h=rows.length,x0=8-Math.ceil(w/2),y0=8-Math.ceil(h/2);
  if(w>14||h>14)throw Error(id);
  const pixels=Array(256).fill(null),elements=[];
  const base={egg:4,ice:4,boots:3,pack:4,saddle:3,bucket:4,arrow:1,rope:2}[key]??2;
  for(const [y,row] of rows.entries())for(const [x,c] of [...row].entries()){
    if(c==='.')continue;
    if(!colors[c])throw Error(id+' '+c);
    const u=x+x0,v=y+y0,i=v*16+u;
    pixels[i]=colors[c];
    for(const t of [-1,1,-16,16])pixels[i+t]??='291e2a';
    // Round the silhouette and recess the seams. UVs stay on the original pixel.
    const z=Math.max(.5,Math.round(base*Math.sqrt(Math.max(.12,1-((x+.5-w/2)/(.61*w))**2-((y+.5-h/2)/(.63*h))**2))*2)/2);
    const faces={};
    for(const side of ['north','south','east','west','up','down'])faces[side]={texture:'#skin',uv:[u,v,u+1,v+1]};
    elements.push({from:[u,15-v,8-z],to:[u+1,16-v,8+z],faces});
  }
  const path=ns+':item/'+id;
  put(a+'textures/item/'+id+'.png',png(pixels));
  put(a+'models/item/'+id+'.json',{parent:'minecraft:item/generated',textures:{layer0:path}});
  const display={};
  for(const hand of ['lefthand','righthand']){
    display['firstperson_'+hand]={rotation:[0,hand==='lefthand'?-30:30,0],translation:[1,2,0],scale:[.65,.65,.65]};
    display['thirdperson_'+hand]={rotation:[0,0,0],translation:[0,2,0],scale:[.5,.5,.5]};
  }
  put(a+'models/item/'+id+'_held.json',{textures:{skin:path,particle:path},elements,display});
  const ref=model=>({type:'minecraft:model',model});
  put(a+'items/'+id+'.json',{model:{type:'minecraft:select',property:'minecraft:display_context',cases:[{when:'gui',model:ref(path)}],fallback:ref(path+'_held')}});
}
const names={};
for(const lang of ['en_us','pl_pl']){
  names[lang]=JSON.parse(readFileSync(new URL('lang/'+lang+'.json',import.meta.url)));
}
const tab=d+'horizon/creative_tab/animals.json';
const group={
  title:'itemGroup.'+ns,
  icon:custom('penguin_spawn_egg'),
  items:registerSpecies(root,ns,put),
};

for(const [key,[id,name,ingredients,count=1]] of Object.entries(kit)){
  if(group.items.includes(custom(id)))throw Error('Duplicate item '+id);
  model(key,id,art[key].rows);
  names.en_us['item.'+ns+'.'+id]=name;
  names.pl_pl['item.'+ns+'.'+id]=art[key].name;
  group.items.push(custom(id));
  const item={template:'minecraft:feather',max_stack_size:['whistle','saddle','pack','horn','boots','bucket'].includes(key)?1:64};
  if(key==='boots')item.components={'minecraft:enchantable':{value:9},'minecraft:equippable':{slot:'feet',equip_sound:'minecraft:item.armor.equip_leather'},'minecraft:max_damage':256,'minecraft:damage':0,'minecraft:attribute_modifiers':[{id:custom('chitin'),type:'minecraft:armor',amount:2,operation:'add_value',slot:'feet'}]};
  // Not foot_armor: that would also let a smithing table use up a trim the boots cannot show.
  if(key==='boots')for(const tag of ['foot_armor','durability','equippable'])
    put('data/minecraft/tags/item/enchantable/'+tag+'.json',{replace:false,values:[custom(id)]});
  if(key==='arrow'){
    item.template='minecraft:arrow';
    put('data/minecraft/tags/item/arrows.json',{replace:false,values:[custom(id)]});
  }
  if(key!=='rope')put(d+'horizon/item/'+id+'.json',item);
  if(ingredients)put(d+'recipe/'+id+'.json',{type:'minecraft:crafting_shapeless',category:'misc',ingredients:ingredients.split(' ').map(s=>s.startsWith(':')?ns+s:s.startsWith('#')?'#minecraft:'+s.slice(1):'minecraft:'+s),result:{id:custom(id),count}});
}
names.en_us['block.'+ns+'.raptor_nest']='Raptor Nest';
names.pl_pl['block.'+ns+'.raptor_nest']='Gniazdo raptora';
names.en_us['block.'+ns+'.vine_rope']='Vine Rope';
names.pl_pl['block.'+ns+'.vine_rope']='Lina z pnączy';
names.en_us['block.'+ns+'.centipede_molt']='Centipede Molt';
names.pl_pl['block.'+ns+'.centipede_molt']='Wylinka skolopendry';
put(tab,group);
for(const [lang,data] of Object.entries(names))put(a+'lang/'+lang+'.json',data);
const cord='vine_rope';
const strands=[[7,0,7,9,16,9],[6.5,2,6.5,9.5,4,9.5],[6.5,10,6.5,9.5,12,9.5]];
const texture='minecraft:block/moss_block';
put(d+'horizon/block/'+cord+'.json',{template:'minecraft:white_wool',properties:{hardness:.3,explosion_resistance:.3,requires_tool:false,sounds:'minecraft:white_wool',occludes:false,push_reaction:'POPPED'},shapes:{properties:[],values:{},default:[[.375,0,.375,.625,1,.625]]},collision_shapes:{properties:[],values:{},default:[]}});
put(a+'blockstates/'+cord+'.json',{variants:{'':{model:ns+':block/'+cord}}});
put(a+'models/block/'+cord+'.json',{textures:{particle:texture,rope:texture,knot:'minecraft:block/oak_log'},elements:strands.map((s,i)=>({
 from:s.slice(0,3),to:s.slice(3),faces:Object.fromEntries(['north','south','west','east','up','down'].map(side=>[side,{texture:i?'#knot':'#rope'}]))
}))});
put('data/minecraft/tags/block/climbable.json',{replace:false,values:[custom(cord)]});
put(d+'loot_table/blocks/'+cord+'.json',{type:'minecraft:block',pools:[{rolls:1,entries:[{type:'minecraft:item',name:custom(cord)}]}]});
const molt='centipede_molt';
put(d+'horizon/block/'+molt+'.json',{template:'minecraft:white_wool',properties:{hardness:.2,explosion_resistance:.2,requires_tool:false,sounds:'minecraft:white_wool',occludes:false,push_reaction:'POPPED'},shapes:{default:[[.125,.75,.2,.875,1,.8]]},collision_shapes:{default:[]}});
put(a+'blockstates/'+molt+'.json',{variants:{'':{model:ns+':block/'+molt}}});
put(a+'models/block/'+molt+'.json',{textures:{particle:'minecraft:block/purpur_block',plate:'minecraft:block/purpur_block',rim:'minecraft:block/blackstone'},elements:[3,7,11].map(x=>({
 from:[x,12,4],to:[x+3,16,12],faces:Object.fromEntries(['north','south','west','east','up','down'].map(side=>[side,{texture:side==='down'?'#plate':'#rim'}]))
}))});

// Worn chitin plates overlap the trouser hem. Take each material from the
// inventory sprite so resource packs can recolour both views together.
const boot=[];
function plate(c,from,to){
  const rows=art.boots.rows;
  const y=rows.findIndex(row=>row.includes(c));
  const x=rows[y].indexOf(c)+8-Math.ceil(Math.max(...rows.map(r=>r.length))/2);
  const v=y+8-Math.ceil(rows.length/2);
  const face={texture:'#boot',uv:[x,v,x+1,v+1]};
  boot.push({from,to,faces:Object.fromEntries(['north','south','east','west','up','down'].map(k=>[k,face]))});
}
plate('V',[5.64,0,5.62],[10.36,.72,11.44]);
plate('R',[5.73,.72,5.73],[10.27,5.65,10.27]);
plate('r',[5.61,4.35,5.61],[10.39,5.35,10.39]);
plate('c',[7.45,4.35,10.39],[8.55,5.35,10.6]);
plate('v',[5.64,.72,5.65],[10.36,2.1,11.36]);
plate('V',[5.68,2.1,5.68],[10.32,2.58,10.85]);
plate('v',[5.67,2.58,5.67],[10.33,3.54,10.51]);
for(const x of [6.25,8.75])plate('W',[x,.72,11.36],[x+1,1.56,11.92]);
put(a+'models/gear/centipede_boot.json',{textures:{boot:ns+':item/centipede_boots'},elements:boot});
