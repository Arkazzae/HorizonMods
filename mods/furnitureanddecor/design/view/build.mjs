// node design/view/build.mjs [out.png width height json]: writes dist/meble.html from the generated
// models, and a picture of it when asked. BEFORE=<folder with older assets> adds a comparison.
// The room is built from blocks of the game, so keep the page to yourself.
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {shoot} from '../../../deepwild/design/hot-springs/view/shoot.mjs';
import {catalog} from '../catalog.mjs';
import {clocks,skies} from '../lib/clock-models.mjs';
import {decodePng,encodePng,rgb} from '../lib/png.mjs';
import {tabs} from '../recipes.mjs';
import {exhibits,placesOf} from '../exhibits.mjs';
import {platter} from '../lib/household-models.mjs';
import {tap} from '../lib/kitchen-models.mjs';
import {pose} from '../lib/moving.mjs';
import {bodies,pieces} from '../moving.mjs';
import {pantry,pieces as stored} from '../../../foodandfestivities/design/pantry.mjs';
import {filling,glasses,hooks,lid} from '../../../foodandfestivities/design/pantry-models.mjs';
import {texture,textures,vanilla} from './vanilla.mjs';

const own='furnitureanddecor/';
const sets={'':new URL('../../mod/assets/'+own,import.meta.url)};
if(process.env.BEFORE)sets['old/']=new URL(own,pathToFileURL(process.env.BEFORE+'/'));
// The food of the other mod, once its own build has written it.
const food=new URL('../../../foodandfestivities/mod/',import.meta.url),kitchen='foodandfestivities/';
if(existsSync(new URL('assets/'+kitchen,food)))sets[kitchen]=new URL('assets/'+kitchen,food);
const dist=new URL('../../../../dist/',import.meta.url);
const text=name=>readFileSync(new URL(name,import.meta.url),'utf8');

// Every tile of the page under its name: a function from a pixel to its colour.
const tiles=new Map([['day',(x,y)=>y<5?'#7aa7f0':y<11?'#8ab3f4':'#9dc0f7']]);
// The game gives water its colour in the world. This is the one of the plains.
const wet=pixel=>'#'+[0x3f,0x76,0xe4].map((v,i)=>Math.round(v*parseInt(pixel.slice(1+i*2,3+i*2),16)/255).toString(16).padStart(2,'0')).join('');
const load=(set,path)=>{
  const {elements,textures:names}=JSON.parse(readFileSync(new URL('models/'+path+'.json',sets[set])));
  const find=ref=>{
    while(ref.startsWith('#'))ref=names[ref.slice(1)];
    const [space,file]=ref.split(':');
    if(/^block\/water_/.test(file)){
      const colour=textures.get(texture('block/water_still'));
      tiles.set('water',(x,y)=>wet(colour(x,y)));
      return 'water';
    }
    if(space==='minecraft')return texture(file);
    const key=set+file;
    if(!tiles.has(key))tiles.set(key,decodePng(readFileSync(new URL('textures/'+file+'.png',sets[set])),key).at);
    return key;
  };
  return elements.map(e=>({...e,faces:Object.fromEntries(Object.entries(e.faces).map(([side,f])=>[side,{texture:find(f.texture),uv:f.uv,turn:(f.rotation??0)/90}]))}));
};
/** What lies on the tables: [dish, x, z, laid from the far side]. */
const meals={
  spruce_table:[['pierogi',4,12],['dried_fruit_compote',12,12],['gingerbread_cookie',4,4],['honeyberry_bun',12,4]],
  table_pedestal:[['syrup_pancakes',4,12],['hot_cocoa',12,12],['frost_bun',12,4]],
  table_dining:[['borscht',4,12],['bread_with_dripping',12,12],['hot_cocoa',-4,12],['syrup_pancakes',12,4,true],['dried_fruit_compote',20,4,true],['poppy_seed_roll',4,4,true]],
  table_feast:[['borscht',-4,20],['hot_cocoa',-12,20],['pierogi',12,20],['sulfur_tea',4,20],['burbot_soup',28,20],['dried_fruit_compote',20,20],
    ['carp_feast',-4,12],['poppy_seed_roll',20,12],['honeyberry_bun',20,4],['gingerbread_cookie',28,4],['bread_with_dripping',-12,4],
    ['syrup_pancakes',-4,-4,true],['hot_cocoa',4,-4,true],['stuffed_cap',12,-4,true],['polar_sorbet',20,-4,true],['fern_rolls',28,-4,true]],
  kitchen_island:[['poppy_seed_roll',5,5],['pierogi',13,10],['honeyberry_bun',21,5],['hot_cocoa',27,11]],
};
// Turning a thing the way the mod does: a 3 × 3 matrix and a move, both in sixteenths.
const times=(m,n)=>[0,1,2].map(i=>[0,1,2].map(j=>m[i].reduce((sum,v,k)=>sum+v*n[k][j],0)));
const about=(axis,degrees)=>{
  const [s,c]=[Math.sin(degrees*Math.PI/180),Math.cos(degrees*Math.PI/180)];
  return {x:[[1,0,0],[0,c,-s],[0,s,c]],y:[[c,0,s],[0,1,0],[-s,0,c]],z:[[c,-s,0],[s,c,0],[0,0,1]]}[axis];
};
/** Lays the parts of an item around the point `at`. `display` is its transform in an item frame. */
function laid(parts,at,scale,turn,{rotation=[0,0,0],translation=[0,0,0],scale:own=[1,1,1]}={}){
  const [x,y,z]=rotation,grow=times(times(about('x',x),times(about('y',y),about('z',z))),own.map((v,i)=>[0,1,2].map(j=>i===j?v:0)));
  const map=times(turn,grow).map(row=>row.map(v=>v*scale));
  const move=turn.map((row,i)=>at[i]+row.reduce((sum,v,j)=>sum+v*translation[j],0)*scale-map[i].reduce((sum,v)=>sum+v*8,0));
  return parts.map(e=>({...e,after:[map,move]}));
}
const itemOf=(set,name)=>{
  const {display}=JSON.parse(readFileSync(new URL('models/item/'+name+'.json',sets[set])));
  return [load(set,'item/'+name),display.fixed];
};
const half=about('y',180);
/** One dish as the mod draws it: a scaled model on its base or on its back. */
const dish=([id,x,z,far],y=16,size=.6)=>{
  const list=JSON.parse(readFileSync(new URL('data/c/tags/item/stands_upright.json',food))).values;
  const stands=list.includes('foodandfestivities:'+id),k=stands?size:size/.6*.5,round=far?half:about('y',0),[parts,display]=itemOf(kitchen,id+'_held');
  return laid(parts,[x,y+(stands?5.467*k:.3),z],k,times(round,stands?half:times(half,about('x',90))),display);
};
/** The flat picture of an item, seen from both sides. */
const picture=file=>{
  const [set,name]=file.includes(':')?file.split(':'):['',file],key=set?set+'/item/'+name:null;
  if(set&&!tiles.has(key))tiles.set(key,decodePng(readFileSync(new URL('textures/item/'+name+'.png',sets[set+'/'])),key).at);
  const face=key??texture(name.includes('/')?name:'item/'+name);
  return [{from:[0,0,8],to:[16,16,8],shade:false,faces:{south:{texture:face,uv:[0,0,16,16]},north:{texture:face,uv:[16,0,0,16]}}}];
};
/** Examples for the pieces that show what players put on them, one for each place. */
const examples={
  china_cabinet:['hot_cocoa','pierogi','dried_fruit_compote','syrup_pancakes','borscht','poppy_seed_roll','sulfur_tea','honeyberry_bun'],
  coat_rack:['wardrobe:mage_sweater','wardrobe:cream_striped_scarf','wardrobe:santa_hat','wardrobe:ranger_hat'],
  weapon_rack:['diamond_sword','bow','iron_axe'],display_stand:['golden_sword'],trophy_board:['salmon'],
  flower_box:['red_tulip','oxeye_daisy','cornflower'],
};
for(const name of ['wardrobe','toysandgadgets','angler']){
  const folder=new URL('../../../'+name+'/mod/assets/'+name+'/',import.meta.url);
  if(existsSync(new URL('models/item',folder)))sets[name+'/']=folder;
}
function filled(id){
  const things=[...examples[id]],out=[];
  for(const {id:block,state,...rest} of exhibits){
    if(block!==id||state?.mount==='wall')continue;
    const shift=state?.segment?[state.segment==='upper'?0:16,16]:[0,0];
    for(const [pose,[x,y,z],scale] of placesOf(rest)){
      const thing=things.shift(),at=[x+shift[0],y+shift[1],z];
      if(pose==='grows')out.push(...laid(vanilla(thing),[at[0],at[1]+8*scale,at[2]],scale,about('y',0)));
      else if(id==='china_cabinet'){if(sets[kitchen])out.push(...dish([thing,at[0],at[2]],at[1],scale));}
      else if(thing.startsWith('wardrobe:')&&!sets['wardrobe/'])continue;
      else out.push(...laid(picture(thing),pose==='stands'?[x,y+8*scale,z]:pose==='hangs'?[x,y-7*scale,z]:at,scale,about('z',pose==='lies'?-45:0)));
    }
  }
  return out;
}
const beside=(parts,x)=>parts.map(e=>({...e,from:[e.from[0]+x,...e.from.slice(1)],to:[e.to[0]+x,...e.to.slice(1)],
  ...e.rotation?{rotation:{...e.rotation,origin:[e.rotation.origin[0]+x,...e.rotation.origin.slice(1)]}}:{}}));
const second={
  fir_garland:()=>[['_r',-16],['_l_r',0],['_l',16]].flatMap(([end,x])=>beside(load('','block/fir_garland'+end),x)),
  advent_calendar:()=>load('','block/advent_calendar_15'),
  kitchen_shelves:()=>[...load('','block/kitchen_shelves'),...pieces.kitchen_shelves.spots.flatMap((spot,i)=>thing(contents.kitchen_shelves[i],spot))],
  gramophone:()=>[...load('','block/gramophone'),...load('','hanging/record').map(e=>({...e,from:e.from.map((v,i)=>v+platter[i]),to:e.to.map((v,i)=>v+platter[i])}))],
  china_cabinet:()=>[...load('','block/china_cabinet_open'),...filled('china_cabinet')],
  ...Object.fromEntries(['coat_rack','weapon_rack','display_stand','trophy_board','flower_box'].map(id=>[id,()=>[...load('','block/'+id),...filled(id)]])),
};
const both=(item,set)=>{
  if(set&&!existsSync(new URL('models/block/'+item.id+'.json',sets[set])))return both(item,'');
  if(second[item.id])return [load('','block/'+item.id),second[item.id]()];
  const clock=clocks[item.id],model=load(set,clock?'hanging/'+item.id+'_case':'block/'+item.id);
  return [model,clock?.cuckoo?[...model,...load(set,'hanging/cuckoo')]:item.alt?load(set,'block/'+item.alt):
    item.serves&&set?existsSync(new URL('models/block/'+item.id+'_set.json',sets[set]))?load(set,'block/'+item.id+'_set'):null:
    item.serves&&sets[kitchen]?[...model,...meals[item.id].flatMap(meal=>dish(meal))]:null];
};
// ------------------------------------------------------------ the pieces that open
/** The pictures of a motion after the first one. */
const steps=12;
const flat=(name,[x,y,z],scale,turn=about('y',0))=>laid(picture(name),[x,y,z],scale,turn);
const isDish=name=>sets[kitchen]&&existsSync(new URL('models/item/'+name+'_held.json',sets[kitchen]));
/** A thing in its place, as `household::put` draws it. */
const thing=(name,{at:[x,y,z],scale,lies})=>isDish(name)?dish([name,x,z],y,scale):
  lies?flat(name,[x,y+.4,z],.7*scale,about('x',-90)):flat(name,[x,y+5.6*scale,z],.7*scale);
/** What the preview keeps in each piece, one name for each place. */
const contents={
  kitchen_counter:['potato','borscht','carrot','bread','apple'],kitchen_drawers:['carrot','apple','coal','bowl','wheat','stick'],
  kitchen_shelves:['pierogi','bread','borscht','honey_bottle','hot_cocoa','apple'],wall_cupboard:['hot_cocoa','sulfur_tea','honey_bottle','borscht','pierogi','syrup_pancakes'],
  ice_box:['beef','cod','egg','milk_bucket','borscht','pierogi','polar_sorbet'],bread_box:['bread','poppy_seed_roll','honeyberry_bun','cookie'],
};
const fillings=sets[kitchen]?Object.fromEntries(filling(()=>{},'foodandfestivities').map(({name,side,top})=>[name,{side,top}])):{};
/** Glasses with a filling: the item, and how high it stands in sixteenths. */
const filled3d=(boxes,list,inset)=>list.map(([name,high],i)=>{
  const [x,y,z,w]=boxes[i],wide=Math.round(w-2*inset),{side,top}=fillings[name];
  const face=([file,[u,v]],tall)=>{
    const key=kitchen+file.split(':')[1];
    if(!tiles.has(key))tiles.set(key,decodePng(readFileSync(new URL('textures/'+file.split(':')[1]+'.png',sets[kitchen])),key).at);
    return {texture:key,uv:[u,v,u+wide,v+tall]};
  };
  return {from:[x+inset,y,z+inset],to:[x+w-inset,y+high,z+w-inset],faces:{up:face(top,wide),...Object.fromEntries(['south','north','east','west'].map(dir=>[dir,face(side,high)]))}};
});
const poses=leaf=>Array.from({length:steps+1},(_,i)=>pose(leaf,i/steps));
/** The parts of a piece that opens. A leaf has a matrix and a move for each picture, and `inside` shows only while it is open. */
function motion(id){
  const set=pieces[id]||id==='kitchen_sink'?'':kitchen,part=name=>load(set,(set?'pantry/':'hanging/')+id+'_'+name);
  if(id==='kitchen_sink'){
    const [low,high]=tap.basin,up=at=>Array.from({length:steps+1},(_,i)=>[about('y',0),[0,at(i/steps),0]]);
    return {body:part('body'),leaves:[{parts:part('water'),poses:up(open=>low+(high-low)*open),inside:true},{parts:part('stream'),poses:up(()=>tap.spout),inside:true}]};
  }
  const {leaves=[],spots=[],hides}=(set?stored:pieces)[id];
  const things=spots.flatMap((spot,i)=>contents[id]?.[i]?[{parts:thing(contents[id][i],spot),poses:spot.leaf==null?null:poses(leaves[spot.leaf]),inside:!!hides}]:[]);
  const body=part('body');
  if(id==='storage_jars')body.push(...filled3d(glasses.jars.map(([x,,z])=>[x,0,z,5]),[['minecraft:wheat',5],['minecraft:honey_bottle',3],['foodandfestivities:raspberry_candy_drop',4]],.5));
  if(id==='spice_rack')body.push(...filled3d(glasses.spices,['sugar','cocoa_beans','blaze_powder','nether_wart','wheat_seeds','melon_seeds','pumpkin_seeds','beetroot_seeds'].map((name,i)=>['minecraft:'+name,i%3?2:1]),-.02));
  const slats=id!=='bread_box'?[]:lid(0).map(([name],i)=>({parts:part(name),poses:Array.from({length:steps+1},(_,k)=>[about('y',0),lid(6.4*k/steps)[i][1]])}));
  return {body,leaves:[...leaves.map(leaf=>({parts:part(leaf.part),poses:poses(leaf)})),...slats,...things]};
}
/** Pantry pieces that stand still, empty and in use. */
const still={
  herb_rack:()=>hooks.flatMap(([x,y,z],i)=>[45,-45].flatMap(turn=>flat(['block/poppy','block/allium','block/cornflower'][i],[x,y-4.6,z],.45,times(about('y',turn),about('z',180))))),
  vegetable_crate:()=>['carrot','potato','beetroot','pumpkin','apple','melon'].flatMap((name,i)=>{
    const across=i%3,back=i/3|0;
    if(/^(melon|pumpkin)$/.test(name))return [0,1].flatMap(k=>laid(vanilla(name),[4+4*across,3.1+4.2*k,10-4*back],.26,about('y',12-24*k)));
    return [0,1,2,3,4].flatMap(k=>flat(name,[4.8+3.2*across,1.4+1.2*k,9.1-2.2*back],.36,times(about('y',70*k+25*i),about('x',-80))));
  }),
};
const named=Object.fromEntries(catalog.map(item=>[item.id,item]));
const groups=tabs.map(({pl,recipes})=>[pl,recipes.map(({id})=>id)]);
groups[0][1].push('carpentry_table');
groups[tabs.findIndex(({id})=>id==='ornaments')][1].push('trophy_brood_mother');
// The newest group comes first.
groups.unshift(...groups.splice(tabs.findIndex(({id})=>id==='kitchen'),1));
const moving=id=>bodies[id]||stored[id]&&sets[kitchen];
const items=Object.fromEntries(groups.flatMap(([,ids])=>ids).map(id=>[id,{name:named[id].pl,
  ...moving(id)?{motion:motion(id)}:{},
  models:Object.fromEntries(Object.keys(sets).filter(set=>set===''||set==='old/').map(set=>[set,both(named[id],set)]))}]));
if(sets[kitchen]){
  groups.splice(1,0,['Spiżarnia (Food & Festivities)',pantry.map(({id})=>id)]);
  for(const {id,pl} of pantry){
    const whole=load(kitchen,'block/'+id);
    items[id]={name:pl,...moving(id)?{motion:motion(id)}:{},models:{'':[whole,still[id]?[...whole,...still[id]()]:null]}};
  }
}

const world=Object.fromEntries(['oak_planks','calcite','dark_oak_log','stripped_spruce_log','snow_block','smooth_stone','polished_andesite','quartz_bricks'].map(id=>[id,vanilla(id)]));
// The stove and the oven of the other mod stand in the kitchen.
if(sets[kitchen])for(const id of ['stove','oven'])world[id]=load(kitchen,'block/'+id);
const flame={texture:texture('particle/flame'),uv:[0,0,8,8]};
const data={items,groups,steps,clocks,world,compare:'old/' in sets,
  skies:Array.from({length:skies},(_,i)=>load('','hanging/sky_'+i)),pendulum:load('','hanging/pendulum'),
  flame:[45,-45].map(angle=>({from:[-1.5,0,0],to:[1.5,3,0],rotation:{angle,axis:'y',origin:[0,0,0]},shade:false,light_emission:15,faces:{south:flame,north:flame}}))};

const all=[...tiles,...textures],across=40,down=Math.ceil(all.length/across),at={},pixels=new Uint8Array(across*down*1024);
for(const [i,[name,colour]] of all.entries()){
  at[name]=i;
  for(let y=0;y<16;y++)for(let x=0;x<16;x++){
    const c=colour(x,y);
    if(c)pixels.set([...rgb(c),255],(((i/across|0)*16+y)*across*16+i%across*16+x)*4);
  }
}
data.tiles={at,size:[across,down],png:'data:image/png;base64,'+encodePng(across*16,down*16,pixels).toString('base64')};

const engine=readFileSync(new URL('../../../deepwild/design/hot-springs/view/engine.js',import.meta.url),'utf8');
let page=text('page.html');
for(const [mark,value] of Object.entries({'/*DATA*/null':JSON.stringify(data),'/*ENGINE*/':engine,'/*MAIN*/':text('main.js')}))
  page=page.replace(mark,()=>value);
mkdirSync(dist,{recursive:true});
const file=fileURLToPath(new URL('meble.html',dist));
writeFileSync(file,page);
const [out,width,height,state]=process.argv.slice(2);
if(out)await shoot(file,state??'',out,+width,+height);
console.log(file);
