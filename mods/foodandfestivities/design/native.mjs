import {polarAssets} from './polar-models.mjs';
import {meals,foods as polarFoods,fillings,equipment,addPolarRecipes} from './polar.mjs';
import {mkdirSync,writeFileSync,readFileSync,rmSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {dirname} from 'node:path';
import {catalog} from './catalog.mjs';
import {book,names,kitchenStations,heatedStations,add,loose} from './crafting.mjs';
import {blocks,tiles,palmLayout,servedPot,liquids} from './blocks.mjs';
import {cropStages} from './crops.mjs';
import {craftIcons} from './craft-icons.mjs';
import {shapes} from './food/shapes.mjs';
import {swatch} from './food/swatches.mjs';
import {glassPane,vanillaModels} from './food/export-vanilla.mjs';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {pantry} from './pantry.mjs';
import {buildPantry} from './pantry-build.mjs';

addPolarRecipes(add,loose);
process.chdir(fileURLToPath(new URL('../mod/',import.meta.url)));
const ns='foodandfestivities',key=id=>ns+':'+id;
const a='assets/'+ns+'/',d='data/'+ns+'/';
const common='data/c/';
for(const path of [a,d,common])rmSync(path,{recursive:true,force:true});
function write(path,data){
  mkdirSync(dirname(path),{recursive:true});
  writeFileSync(path,data);
}
const json=(path,data)=>write(path+'.json',JSON.stringify(data,null,2)+'\n');
const lang={en_us:{},pl_pl:{}};
function text(id,en,pl){lang.en_us[id]=en;lang.pl_pl[id]=pl;}
const tab=[];
const registered=new Set();
// A template's tags do not carry over, so each block names the tool that breaks it.
const mineable={axe:[],pickaxe:[],hoe:[key('leaves')]};
const item=id=>catalog.find(i=>i.id===id);
const foods=catalog.filter(i=>!i.vanilla);
const gear=[...kitchenStations,'food_journal'];
const crops=['pineapple','sunflower_seeds'];
const full=id=>id.includes(':')?id:registered.has(id)?key(id):'minecraft:'+id;
const label={
  table:'Kitchen Table',oven:'Bread Oven',stove:'Copper Pot Stove',hotplate:'Griddle',wooden_plate:'Wooden Plate',food_journal:'Food Journal',
  mint:'Mint',giant_sunflower:'Giant Sunflower',barrel_cactus:'Barrel Cactus',palm_sapling:'Date Palm Sapling',
  trunk:'Date Palm Log',leaves:'Date Palm Leaves',cluster:'Date Cluster',sunflower_head:'Sunflower Head',
};
const polish={wooden_plate:'Drewniany talerz',palm_sapling:'Sadzonka palmy daktylowej',trunk:'Pień palmy daktylowej',leaves:'Liście palmy daktylowej',cluster:'Kiść daktyli',sunflower_head:'Kwiat słonecznika'};
for(const {id,en,pl} of pantry){label[id]=en;polish[id]=pl;}
function declare(id,definition,block=false){
  if(registered.has(id))throw Error('Duplicate registration '+key(id));
  registered.add(id);
  const type=block?'block':'item';
  const en=equipment[id]?.[0]??label[id]??nutrition[id]?.[0],pl=equipment[id]?.[1]??meals[id]?.[1]??polish[id]??names[id];
  if(!en||!pl)throw Error('Missing translation '+id);
  text(type+'.'+ns+'.'+id,en,pl);
  if(block)text('item.'+ns+'.'+id,en,pl);
  if(id!=='sunflower_head'&&id!=='wooden_plate')tab.push(key(id));
  json(d+'horizon/'+type+'/'+id,definition);
  const tool=block&&{spruce_planks:'axe',oak_log:'axe',stone:'pickaxe'}[definition.properties.sounds.slice(10)];
  if(tool)mineable[tool].push(key(id));
}

// Hunger and saturation match MerryChristmasCraft. Durations are in seconds.
const nutrition={
  gingerbread_cookie:['Gingerbread Cookie',4,2.4],gingerbread_piece:['Gingerbread Foot',3,1.8],
  poppy_seed_roll:['Poppy Seed Roll',6,7.2],honeyberry_bun:['Honeyberry Bun',5,6,'regeneration',6],
  bread_with_dripping:['Bread with Dripping',8,11.2],baked_fish:['Baked Fish',6,9.6],
  gummies:['Gummies',2,.4,'jump_boost',60,1],honeyberry:['Honeyberries',2,.8],
  hot_cocoa:['Hot Cocoa',3,3.6],dried_fruit_compote:['Dried Fruit Compote',4,4.8],
  sulfur_tea:['Sulfur Tea',0,0,'fire_resistance',180],syrup_bottle:['Syrup Bottle',5,1.2],
  pierogi:['Pierogi',10,12],syrup_pancakes:['Syrup Pancakes',8,9.6,'speed',40],
  carp_feast:['Fish Platter',11,13.2],burbot_soup:['Fish Chowder',9,10.8],
  borscht:['Borscht',8,9.6],dates:['Dates',3,2.4],pineapple:['Pineapple',4,2.4],
  sunflower_seeds:['Sunflower Seeds',1,.6],cactus_juice:['Cactus Juice',2,.8,'fire_resistance',30],
  cream_candy_drop:['Cream Candy',2,.4],mint_candy_drop:['Mint Candy',2,.4],
  raspberry_candy_drop:['Raspberry Candy',2,.4],toffee_candy_drop:['Toffee',2,.4],
  everlasting_candy:['Everlasting Candy',1,.2],
};
for(const [id,[en,,,,...stats]] of Object.entries(meals))nutrition[id]=[en,...stats];
function edible({id,style,kind,seconds}){
  const [,nutritionValue,saturation,effect,duration,amplifier=0]=nutrition[id];
  const drink=kind==='drink',endless=id==='everlasting_candy';
  // The model style controls the eating animation. Both dish shapes use one bowl.
  const remainder=endless?key(id):style==='plate'||style==='bowl'?'minecraft:bowl':
    style==='bottle'?'minecraft:glass_bottle':null;
  const consume={consume_seconds:seconds};
  if(drink)Object.assign(consume,{animation:'drink',sound:'minecraft:entity.generic.drink',has_consume_particles:false});
  if(effect)consume.on_consume_effects=[{type:'minecraft:apply_effects',effects:[{id:'minecraft:'+effect,duration:20*duration,amplifier}]}];
  const components={'minecraft:consumable':consume};
  if(nutritionValue)components['minecraft:food']={nutrition:nutritionValue,saturation,can_always_eat:drink||id==='gummies'};
  if(remainder)components['minecraft:use_remainder']={id:remainder};
  if(endless)components['minecraft:use_cooldown']={seconds:20};
  return {components,...(endless?{max_stack_size:1,rarity:'rare'}:drink||style==='plate'||style==='bowl'?{max_stack_size:16}:{})};
}

function icon(id){
  const food=item(id);
  if(food&&!food.rows)return readFileSync('../design/food/'+id+'.png');
  const pixels=Array(256).fill(null);
  if(food){
    const y0=(16-food.rows.length)>>1,x0=(16-food.rows[0].length)>>1;
    food.rows.forEach((row,y)=>[...row].forEach((c,x)=>pixels[(y+y0)*16+x+x0]=food.palette[c]??null));
  }else if(craftIcons[id])return texturePng([craftIcons[id]]);
  else throw Error('Missing icon '+id);
  return texturePng([pixels]);
}
const simple=model=>({type:'minecraft:model',model:key(model)});
/** The model that each item shows in the world. */
const shown=new Map();
function display(id,held){
  shown.set(id,held);
  write(a+'textures/item/icon/'+id+'.png',icon(id));
  json(a+'models/item/'+id,{parent:'minecraft:item/generated',textures:{layer0:key('item/icon/'+id)}});
  const flat=simple('item/'+id);
  json(a+'items/'+id,{model:held?{type:'minecraft:select',property:'minecraft:display_context',
    cases:[{when:'gui',model:flat}],fallback:simple(held)}:flat});
}
/** Mugs, bottles and flasks are small next to a plate. */
const vessel=({id,style})=>['mug','bottle'].includes(style)||id==='expedition_flask'?.64:undefined;
/** Things with a base stand on a table. The thin ones lie on their back there. */
const upright=new Set();
// Furniture & Decor draws them as an item frame does, in Fixed with the front to the
// north. On its tables and shelves the scale is 0.6 and the anchor hangs 0.205 blocks
// above the board, so the lowest texel comes to rest there.
function serve(model,mesh,size=.88){
  const low=[0,1,2].map(i=>Math.min(...mesh.elements.map(e=>e.from[i])));
  const high=[0,1,2].map(i=>Math.max(...mesh.elements.map(e=>e.to[i])));
  const [w,h,depth]=high.map((v,i)=>v-low[i]),flat=depth<Math.max(w,h)*.45;
  const scale=Math.min(size,12.4/Math.max(w,h,depth));
  // The back of a thin one is level with the back of an ordinary item.
  const z=flat?.5-(8-low[2])*scale:((low[2]+high[2])/2-8)*scale;
  mesh.display={...mesh.display,fixed:{rotation:[0,180,0],scale:[scale,scale,scale],
    translation:[((low[0]+high[0])/2-8)*scale,(8-low[1])*scale-5.44,z].map(v=>+v.toFixed(4))}};
  if(!flat)upright.add(model);
}
function blockModel(id){
  const model=structuredClone(blocks[id]);
  if(id==='wooden_plate')serve('block/'+id,model);
  json(a+'models/block/'+id,{parent:'minecraft:block/block',...model});
}
for(const [id,pixels] of Object.entries(tiles))write(a+'textures/block/'+id+'.png',texturePng([pixels]));
for(const id of Object.keys(blocks))if(id!=='stove')blockModel(id);
const model=id=>({model:key('block/'+id)});
function singleton(id,block=id){
  json(a+'blockstates/'+id,{variants:{'':model(block)}});
  json(a+'items/'+id,{model:simple('block/'+block)});
}
function drops(id,output=id,count=1){
  const entry={type:'minecraft:item',name:key(output)};
  if(count!==1)entry.modifier=[{type:'minecraft:set_count',count}];
  json(d+'loot_table/blocks/'+id,{type:'minecraft:block',pools:[{rolls:1,condition:{type:'minecraft:survives_explosion'},entries:[entry]}]});
}
const props=(sounds,hardness=1)=>({hardness,explosion_resistance:hardness*2,sounds:'minecraft:'+sounds,occludes:false,requires_tool:false,push_reaction:'POPPED'});
function station(id){
  const hot=heatedStations.includes(id);
  const facing=['south','west','north','east'];
  const shapes={default:[[0,0,0,1,id==='hotplate'?.75:1,1]]};
  const definition={template:'minecraft:white_glazed_terracotta',properties:props(hot?'stone':'spruce_planks'),shapes,collision_shapes:shapes};
  if(hot){
    definition.state_properties={heat:{type:'enum',values:Array.from({length:8},(_,n)=>'h'+n)}};
    definition.state_properties.warm={type:'enum',values:['cold','hot']};
    definition.default_state={heat:'h0',warm:'cold'};
    definition.properties.light=9;
  }
  const variants={};
  if(id==='stove')Object.assign(liquids,{glacier_chowder:'broth',echo_blossom_tea:'compote',candied_fan:'syrup',snatcher_juice:'compote',foragers_soup:'broth',ink_pasta:'broth',burrower_broth:'broth'});
  if(id==='stove'){
    definition.state_properties.dish={type:'enum',values:Object.keys(liquids)};
    definition.default_state.dish='borscht';
    shapes.default=[[0,0,0,1,.75,1],[.125,.75,.125,.875,1,.875]];
    for(const dish of Object.keys(liquids)){
      const name=dish==='borscht'?'stove':'stove_'+dish;
      const texture=liquids[dish];
      write(a+'textures/block/'+texture+'.png',readFileSync('../design/food/gear_'+texture+'.png'));
      json(a+'models/block/'+name,{parent:'minecraft:block/block',...servedPot(dish)});
      facing.forEach((dir,i)=>variants['facing='+dir+',dish='+dish]={...model(name),y:i*90});
    }
  }else facing.forEach((dir,i)=>variants['facing='+dir]={...model(id),y:i*90});
  declare(id,definition,true);
  json(a+'blockstates/'+id,{variants});
  json(d+'horizon/menu/'+id,{slots:1});
  drops(id);
  display(id,'block/'+id);
}
for(const id of kitchenStations)station(id);
const pantryCode=buildPantry({ns,assets:a,data:d,write,json,text,declare,recipe,props});
declare('food_journal',{template:'minecraft:book',max_stack_size:1});
display('food_journal');
// Keep old stacks in inventories and chests readable until crafted into bowls.
for(const id of ['wooden_plate','mint']){
  declare(id,{template:'minecraft:feather'});
  display(id,id==='mint'?null:'block/wooden_plate');
}
const noCollision={default:[]};
for(const food of foods){
  const {id}=food;
  if(crops.includes(id)){
    const variants={},values={};
    cropStages[id].forEach(([name],age)=>{
      variants['age='+age]=model(name);
      values[age]=[[.125,0,.125,.875,[.3125,.625,.9,1][age],.875]];
    });
    declare(id,{template:'minecraft:nether_wart',properties:props('wheat',0),shapes:{properties:['age'],values},
      collision_shapes:noCollision,...edible(food)},true);
    json(a+'blockstates/'+id,{variants});
    const mature={type:'minecraft:match_block',blocks:key(id),state:{age:'3'}};
    const entry=name=>({type:'minecraft:item',name:key(name)});
    const yes=entry(id==='pineapple'?id:'giant_sunflower');
    yes.condition=mature;
    if(id==='pineapple')yes.modifier=[{type:'minecraft:set_count',count:2}];
    json(d+'loot_table/blocks/'+id,{type:'minecraft:block',pools:[{rolls:1,entries:[{type:'minecraft:alternatives',children:[yes,entry(id)]}]}]});
  }else declare(id,{template:'minecraft:feather',...edible(food)});
  display(id,'item/'+id+'_held');
}
declare('sunflower_head',{template:'minecraft:moss_carpet',properties:props('wheat',0),
  state_properties:{bloom:{type:'enum',values:['bud','open']}},default_state:{bloom:'bud'},
  shapes:{default:[[.125,0,.25,.875,1,.75]]},collision_shapes:noCollision},true);
json(a+'blockstates/sunflower_head',{variants:{'bloom=bud':model('sunflower_bud'),'bloom=open':model('giant_sunflower')}});
json(a+'items/sunflower_head',{model:simple('block/giant_sunflower')});
json(d+'loot_table/blocks/sunflower_head',{type:'minecraft:block',pools:[]});
declare('giant_sunflower',{template:'minecraft:feather'});
display('giant_sunflower');
declare('barrel_cactus',{template:'minecraft:moss_carpet',properties:props('cactus_flower',.4),
  shapes:{default:[[.125,0,.125,.875,.875,.875]]},collision_shapes:{default:[[.125,0,.125,.875,.7,.875]]}},true);
singleton('barrel_cactus');drops('barrel_cactus');
for(const [id,sound,shape] of [['trunk','oak_log'],['leaves','short_grass'],['cluster','short_grass',[.25,.125,.25,.75,1,.75]],['palm_sapling','short_grass',[.125,0,.125,.875,.65,.875]]]){
  declare(id,{template:shape?'minecraft:nether_wart':'minecraft:stone',properties:props(sound,id==='trunk'?2:.3),
    ...(shape?{shapes:{default:[shape]},collision_shapes:noCollision}:{})},true);
  singleton(id,id==='palm_sapling'?'pineapple_base':id);
  if(id==='cluster')drops(id,'dates',{type:'minecraft:uniform',min:2,max:4});
  else drops(id,id==='leaves'?'palm_sapling':id);
}
for(const [path,bytes] of polarAssets()){
  if(!path.endsWith('.json')){
    write(a+path,bytes);
    continue;
  }
  const mesh=JSON.parse(bytes);
  const ref=path.slice('models/'.length,-'.json'.length),id=ref.slice('item/'.length,-'_held'.length);
  serve(ref,mesh,vessel(polarFoods.find(food=>food.id===id)??{id}));
  write(a+path,JSON.stringify(mesh,null,2)+'\n');
}
function polarDisplay(id,art=id){
  shown.set(id,'item/'+art+'_held');
  json(a+'models/item/'+id,{parent:'minecraft:item/generated',textures:{layer0:key('item/icon/'+art)}});
  json(a+'items/'+id,{model:{type:'minecraft:select',property:'minecraft:display_context',
    cases:[{when:'gui',model:simple('item/'+id)}],fallback:simple('item/'+art+'_held')}});
}
for(const food of polarFoods){
  declare(food.id,{template:'minecraft:feather',...edible(food)});
  polarDisplay(food.id);
}
for(const id of Object.keys(equipment)){
  const flask=id.endsWith('_flask');
  declare(id,{template:'minecraft:feather',...(flask?{max_stack_size:1}:{})});
  if(flask)polarDisplay(id,'expedition_flask');
  else {
    const rows=id==='husky_ration'?['..kkkk..kk..','..kffk..kfk.','.kfdckkkedk.','kfeeefeeedck','kddcdeddddck','.kbbccccbbk.','..kkkkkkkk..']:
      ['......kk....','...kkkIfk..k','..kIIifffkkv','.kIkiIffffvT','kIIiiffddkkv','.kkvvvkkk..k','...kkk......'];
    const ink={k:'#392332',f:'#f9ba6b',e:'#ce853f',d:'#af6233',c:'#8d4628',b:'#582f20',I:'#c0edf3',i:'#80b6d2',v:'#529e92',T:'#326765'};
    craftIcons[id]=Array.from({length:256},(_,i)=>ink[rows[(i>>4)-4]?.[(i%16)-2]]??null);
    display(id);
  }
}
for(const id of fillings){
  const flask='flask_'+id;
  const drink=edible({id,kind:'drink',seconds:1.6});
  json(d+'horizon/item/'+flask,{template:'minecraft:feather',...drink,max_stack_size:1});
  text('item.'+ns+'.'+flask,'Flask • '+nutrition[id][0],'Termos • '+(meals[id]?.[1]??names[id]));
  polarDisplay(flask,'expedition_flask');
}
text('message.'+ns+'.fill','Hold four matching portions in your off hand and use the flask on the pot.','Trzymaj cztery takie same porcje w drugiej ręce i użyj termosu na garnku.');
text('message.'+ns+'.hot','Hot • %s/4','Gorące • %s/4');
text('message.'+ns+'.cool','Lukewarm • %s/4','Letnie • %s/4');
text('itemGroup.'+ns+'.kitchen','Food & Festivities','Jedzenie i święta');
json(d+'horizon/creative_tab/kitchen',{title:'itemGroup.'+ns+'.kitchen',icon:key('gingerbread_cookie'),items:tab});
for(const [id,en,pl] of [['cook','Prepare','Przygotuj'],['fuel','Coal','Węgiel'],['need','Missing ingredients','Brak składników'],['full','No room in inventory','Brak miejsca'],['bag','Inventory','Ekwipunek'],['near','In cupboards nearby: %s','W szafkach w pobliżu: %s'],['water','Water Bottle','Butelka wody'],['fire','Fire Resistance','Odporność na ogień'],['angler','%s more fish with Angler','Dodatkowe ryby z modem Angler: %s']])
  text('container.'+ns+'.'+id,en,pl);
text('journal.'+ns+'.recycle','Craft this plate into a bowl.','Przerób talerz na miskę w polu wytwarzania.');
for(const [id,en,pl] of [
  ['tooltips','Food information in tooltips','Wartości odżywcze w opisach'],
  ['stars','Stars on untried recipes','Gwiazdki przy nowych daniach'],
  ['toast','Heart reward animation','Animacja zdobycia serca'],
])text('setting.'+ns+'.'+id,en,pl);
for(const [id,en,pl] of [
  ['title','Food journal','Dziennik smakosza'],
  ['hunger','Food','Głód'],['saturation','Sat.','Sytość'],['appetite','Appetite','Apetyt'],
  ['all','All foods','Wszystko'],['new','To try','Do odkrycia'],
  ['kitchen','Kitchen','Kuchnia'],['drinks','Drinks & soups','Napoje i zupy'],['fish','Fish','Ryby'],
  ['spring','Spring picks','Wiosna'],['summer','Summer picks','Lato'],
  ['autumn','Autumn picks','Jesień'],['winter','Winter picks','Zima'],
  ['earned','One extra heart!','Zdobywasz serce!'],
  ['empty','No dishes here','Brak dań'],['waiting','Waiting for host…','Czekam na serwer…'],
  ['recent','Recent meals','Ostatnie posiłki'],['untasted','Not tried yet!','Jeszcze nie próbowałeś!'],
  ['tasted','Already tasted','Spróbowano'],['next','Dishes to next heart','Do serca brakuje'],
  ['complete','All hearts earned','Komplet serc'],['collection','Collection','Kolekcja'],
  ['palm','Harvest a date palm','Zbierz z palmy'],['jungle','Break jungle leaves','Zniszcz liście tropikalne'],
  ['sunflower','Harvest a sunflower','Zbierz słonecznik'],['fishing','Try fishing','Spróbuj łowienia'],
  ['oak','Look under oak trees','Szukaj pod dębami'],['village','Check village farms','Sprawdź pola w wiosce'],
  ['recipes','Check the recipe book','Sprawdź księgę receptur'],
])text('journal.'+ns+'.'+id,en,pl);
for(const [locale,entries] of Object.entries(lang))json(a+'lang/'+locale,entries);

function recipe(id,data){json(d+'recipe/'+id,data);}
recipe('bowl_from_plate',{type:'minecraft:crafting_shapeless',category:'misc',ingredients:[key('wooden_plate')],result:{id:'minecraft:bowl',count:1}});
for(const r of book.filter(r=>r.group==='gear'&&gear.includes(r.id)&&r.method==='shaped')){
  const pattern=[],keys={};
  for(let i=0;i<9;i+=3)pattern.push(r.slots.slice(i,i+3).map(ingredient=>{
    if(!ingredient)return ' ';
    const value=ingredient==='spruce_planks'?'#minecraft:planks':ingredient==='spruce_slab'?'#minecraft:wooden_slabs':full(ingredient);
    keys[value]??=String.fromCharCode(65+Object.keys(keys).length);
    return keys[value];
  }).join(''));
  const rows=pattern.filter(row=>row.trim());
  while(rows.every(row=>row.endsWith(' ')))rows.forEach((row,i)=>rows[i]=row.slice(0,-1));
  recipe(r.id,{type:'minecraft:crafting_shaped',category:'misc',pattern:rows,
    key:Object.fromEntries(Object.entries(keys).map(([v,k])=>[k,v])),result:{id:key(r.id)}});
}
for(const r of book.filter(r=>r.station==='crafting_table'&&(r.group==='kitchen'||(gear.includes(r.id)&&r.method==='shapeless')))){
  recipe(r.id,{type:'minecraft:crafting_shapeless',category:'misc',ingredients:r.slots.filter(Boolean).map(full),result:{id:key(r.id),count:r.count}});
}
recipe('expedition_flask',{type:'minecraft:crafting_shaped',category:'misc',pattern:['I ','CL','C '],
  key:{I:'minecraft:iron_ingot',C:'minecraft:copper_ingot',L:'minecraft:leather'},result:{id:key('expedition_flask')}});
const quote=JSON.stringify;
const list=ids=>'&['+ids.map(id=>quote(full(id))).join(',')+']';
const stationRecipes=book.filter(r=>r.group==='kitchen'&&r.station!=='crafting_table');
const optionalFish={
  glacier_chowder:['burbot'],polar_pierogi:['ice_pike'],husky_ration:['ice_pike','burbot'],
  baked_fish:['wolffish','silver_herring','vendace','burbot','christmas_carp','rainbow_trout','ice_pike','polar_grayling','iced_crucian'],
  carp_feast:['christmas_carp','rainbow_trout','iced_crucian'],
  burbot_soup:['burbot','wolffish','silver_herring'],
};
const recipes=stationRecipes.map(r=>{
  if(!kitchenStations.includes(r.station))throw Error('Unknown station '+r.station+' for '+r.id);
  // Only actual stacks qualify. The menu skips alternatives absent from the registry.
  const slots=r.slots.map(slot=>{
    const choices=slot?[slot].flat():[];
    if(choices.includes('cod')){
      for(const id of optionalFish[r.id]??[])choices.push('angler:'+id);
    }
    return list(choices);
  });
  return 'Recipe{station:'+quote(r.station)+',slots:['+slots+'],output:'+quote(full(r.id))+',count:'+r.count+',returns:'+list(r.returns)+'}';
});
const heated=kitchenStations.filter(id=>heatedStations.includes(id));
write('src/generated.rs','use super::Recipe;\n'+
  'pub const STATIONS: &[&str] = &'+quote(kitchenStations)+';\n'+
  'pub const HEATED: &[&str] = &'+quote(heated)+';\n'+
  'pub const RECIPES: &[Recipe] = &[\n'+recipes.join(',\n')+'\n];\n'+
  'pub const PALM: &[(&str,i32,i32,i32)] = &['+palmLayout.map(([id,x,y,z])=>'('+quote(key(id))+','+[x,y,z].join(',')+')').join(',')+'];\n');
write('src/pantry_parts.rs',pantryCode);
function held(food,defaults){
  const {id}=food;
  const combined=(...parts)=>parts.flatMap(name=>shapes[name]);
  if(id==='gingerbread_cookie')return [combined('cookie_0','cookie_smile')];
  if(id==='gingerbread_piece')return [combined('leg_0','leg_foot')];
  if(id==='syrup_pancakes')return [combined('plate','pancake_0','butter')];
  if(id==='carp_feast')return [combined('platter','carp_0')];
  if(id==='pierogi'){
    const dumplings=[[-3,-4,2],[3,-4,2],[0,-4,-3]].flatMap(([x,y,z])=>
      shapes.pierog.map(([a,b,c,A,B,C,m])=>[a*.75+x+2,b+y,c*.8+z+1,A*.75+x+2,B+y,C*.8+z+1,m]));
    return [[...shapes.plate,...dumplings]];
  }
  if(id==='hot_cocoa')return [combined('mug_body','mug_cocoa')];
  return defaults(food);
}
const models=vanillaModels(foods,held);
const textures=new Set();
for(const food of foods){
  const {id}=food;
  const mesh=models[id];
  mesh.parent='minecraft:block/block';
  mesh.display={firstperson_righthand:{rotation:[12,20,-8],translation:[1,3,1],scale:[.64,.64,.64]},
    thirdperson_righthand:{rotation:[30,5,0],translation:[0,3,1],scale:[.55,.55,.55]}};
  if(id==='carp_feast'||id==='burbot_soup'){
    const hand={rotation:[24,18,-6],translation:[-1.6,5.5,0],scale:[.48,.48,.48]};
    mesh.display.firstperson_righthand=mesh.display.firstperson_lefthand=hand;
  }
  serve('item/'+id+'_held',mesh,vessel(food));
  json(a+'models/item/'+id+'_held',mesh);
  for(const name of Object.keys(mesh.textures))if(name!=='particle')textures.add(name);
}
for(const name of textures){
  const mat=name.startsWith('tone_')?'pixel_'+String.fromCharCode(Number(name.slice(5))):name;
  const pixels=mat==='pane'?null:swatch(mat);
  const buffer=mat==='pane'?glassPane():
    pixels?texturePng([pixels]):readFileSync('../design/food/gear_'+name+'.png');
  write(a+'textures/item/'+name+'.png',buffer);
}
for(const [tool,values] of Object.entries(mineable))json('data/minecraft/tags/block/mineable/'+tool,{replace:false,values});
json(common+'tags/item/stands_upright',{replace:false,values:[...shown].filter(([,model])=>upright.has(model)).map(([id])=>key(id))});
console.log(tab.length+' creative entries, '+(foods.length+polarFoods.length)+' foods, '+recipes.length+' station recipes');
