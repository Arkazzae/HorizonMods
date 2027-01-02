import {mkdirSync,writeFileSync,readFileSync,rmSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {dirname} from 'node:path';
import {texturePng} from '../../furnitureanddecor/design/lib/png.mjs';
import {signs} from '../../../shared/ui/signs.mjs';
import {meals,foods as polarFoods,equipment,addPolarRecipes} from './polar.mjs';
import {catalog} from './catalog.mjs';
import {book,names,kitchenStations,heatedStations,jobs,add,loose} from './crafting.mjs';
import {blocks,tiles,palmLayout} from './blocks.mjs';
import {dishes,pot,room,stove,surface,table,tiles as stationTiles} from './stations.mjs';
import {cropStages} from './crops.mjs';
import {icons} from './icons.mjs';
import {moved,stored} from './moved.mjs';

addPolarRecipes(add,loose);
process.chdir(fileURLToPath(new URL('../mod/',import.meta.url)));
const ns='foodandfestivities',key=id=>ns+':'+id;
const a='assets/'+ns+'/',d='data/'+ns+'/';
for(const path of [a,d,'data/c/'])rmSync(path,{recursive:true,force:true});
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
const foods=catalog.filter(i=>!i.vanilla);
const gear=[...kitchenStations,'copper_pot','food_journal'];
const crops=['pineapple','sunflower_seeds'];
const full=id=>id.includes(':')?id:registered.has(id)?key(id):'minecraft:'+id;
const label={
  table:'Kitchen Table',stove:'Kitchen Stove',copper_pot:'Copper Pot',wooden_plate:'Wooden Plate',food_journal:'Food Journal',
  mint:'Mint',giant_sunflower:'Giant Sunflower',barrel_cactus:'Barrel Cactus',palm_sapling:'Date Palm Sapling',
  trunk:'Date Palm Log',leaves:'Date Palm Leaves',cluster:'Date Cluster',sunflower_head:'Sunflower Head',
};
const polish={wooden_plate:'Drewniany talerz',palm_sapling:'Sadzonka palmy daktylowej',trunk:'Pień palmy daktylowej',leaves:'Liście palmy daktylowej',cluster:'Kiść daktyli',sunflower_head:'Kwiat słonecznika'};
/** `hidden` things are only for worlds from older versions. */
function declare(id,definition,block=false,hidden=false){
  if(registered.has(id))throw Error('Duplicate registration '+key(id));
  registered.add(id);
  const type=block?'block':'item';
  const en=equipment[id]?.[0]??label[id]??nutrition[id]?.[0],pl=equipment[id]?.[1]??meals[id]?.[1]??polish[id]??names[id];
  if(!en||!pl)throw Error('Missing translation '+id);
  text(type+'.'+ns+'.'+id,en,pl);
  if(block)text('item.'+ns+'.'+id,en,pl);
  if(!hidden)tab.push(key(id));
  json(d+'horizon/'+type+'/'+id,definition);
  const tool=block&&{spruce_planks:'axe',oak_log:'axe',stone:'pickaxe',copper_block:'pickaxe'}[definition.properties.sounds.slice(10)];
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

const simple=model=>({type:'minecraft:model',model:model.includes(':')?model:key(model)});
/** Dishes are flat, as in the game. The Handcrafted pack has models of them for the hand. */
function display(id,art=id){
  if(!icons[art])throw Error('Missing icon '+art);
  write(a+'textures/item/icon/'+art+'.png',texturePng([icons[art]]));
  json(a+'models/item/'+id,{parent:'minecraft:item/generated',textures:{layer0:key('item/icon/'+art)}});
  json(a+'items/'+id,{model:simple('item/'+id)});
}
function blockModel(id,model){
  json(a+'models/block/'+id,{parent:'minecraft:block/block',...model});
}
for(const [id,pixels] of Object.entries({...tiles,...stationTiles}))write(a+'textures/block/'+id+'.png',texturePng([pixels]));
for(const [id,model] of Object.entries(blocks))blockModel(id,model);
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
const facing=['south','west','north','east'];
const cube=[0,0,0,1,1,1],heats=Array.from({length:8},(_,n)=>'h'+n);
const fire={heat:{type:'enum',values:heats},warm:{type:'enum',values:['cold','hot']}};
function station(id,{boxes,sounds,gui,looks,...more}){
  const shapes={default:boxes};
  declare(id,{template:'minecraft:white_glazed_terracotta',properties:props(sounds),shapes,collision_shapes:shapes,...more},true);
  const variants={};
  for(const [state,look] of looks)facing.forEach((dir,i)=>variants[['facing='+dir,...state].join(',')]={...model(look),...i?{y:i*90}:{}});
  json(a+'blockstates/'+id,{variants});
  json(a+'models/item/'+id,{parent:key('block/'+looks[0][1]),display:{gui}});
  json(a+'items/'+id,{model:simple('item/'+id)});
  json(d+'horizon/menu/'+id,{slots:1});
  drops(id);
}
blockModel('table',table);
station('table',{boxes:[cube],sounds:'spruce_planks',looks:[[[],'table']],gui:{rotation:[30,45,0],scale:[.625,.625,.625]}});
// The coals glow for as long as the stove is warm.
for(const lit of [false,true])blockModel(lit?'stove_lit':'stove',stove(lit));
station('stove',{boxes:[cube],sounds:'stone',looks:[[['warm=cold'],'stove'],[['warm=hot'],'stove_lit']],gui:{rotation:[30,45,0],scale:[.625,.625,.625]},
  state_properties:fire,default_state:{heat:'h0',warm:'cold'},
  state_light:{properties:['warm'],values:{cold:0,hot:9},default:0}});

// The pot keeps its dish and the servings left in its state, and its item keeps them as well.
for(const name of new Set(Object.values(dishes)))if(!stationTiles[name])write(a+'textures/block/'+name+'.png',readFileSync('../design/food/gear_'+name+'.png'));
const servings=Array.from({length:room+1},(_,n)=>'s'+n),filled={dish:{type:'enum',values:['empty',...Object.keys(dishes)]},servings:{type:'enum',values:servings}};
const potLook=(dish,n)=>dish==='empty'||!n?'copper_pot':['copper_pot',dishes[dish].replace('pot_',''),2*surface(n)-2].join('_');
const potVariants={};
for(const dish of filled.dish.values)servings.forEach((s,n)=>{
  const look=potLook(dish,n);
  blockModel(look,pot(dish,look==='copper_pot'?0:n));
  facing.forEach((dir,i)=>potVariants['dish='+dish+',facing='+dir+',servings='+s]={...model(look),...i?{y:i*90}:{}});
});
const potShape={default:[[.125,0,.125,.875,.25,.875]]};
declare('copper_pot',{template:'minecraft:white_glazed_terracotta',components:{'minecraft:max_stack_size':1},properties:props('copper_block',.5),shapes:potShape,collision_shapes:potShape,
  state_properties:filled,default_state:{dish:'empty',servings:'s0'}},true);
json(a+'blockstates/copper_pot',{variants:potVariants});
const potItem=look=>{
  json(a+'models/item/'+look,{parent:key('block/'+look),display:{gui:{rotation:[30,45,0],translation:[0,4,0],scale:[.8,.8,.8]}}});
  return simple('item/'+look);
};
json(a+'items/copper_pot',{model:{type:'minecraft:select',property:'minecraft:block_state',block_state_property:'dish',
  cases:Object.keys(dishes).map(dish=>({when:dish,model:potItem(potLook(dish,room))})),fallback:potItem('copper_pot')}});
json(d+'loot_table/blocks/copper_pot',{type:'minecraft:block',pools:[{rolls:1,condition:{type:'minecraft:survives_explosion'},
  entries:[{type:'minecraft:item',name:key('copper_pot'),modifier:[{type:'minecraft:copy_state',block:key('copper_pot'),properties:['dish','servings']}]}]}]});
for(const [name,picture] of signs('cupboard','star','flame_off'))write(a+'textures/gui/sprites/sign/'+name+'.png',picture);

// Worlds from before know more stations, and the storage that is now in Furniture & Decor.
for(const [id,into] of Object.entries(moved)){
  label[id]=label[into];polish[id]=names[into];
  declare(id,{template:'minecraft:white_glazed_terracotta',properties:props('stone'),state_properties:fire,default_state:{heat:'h0',warm:'cold'}},true,true);
  json(a+'blockstates/'+id,{variants:Object.fromEntries(facing.map((dir,i)=>['facing='+dir,{...model(into),...i?{y:i*90}:{}}]))});
  json(a+'items/'+id,{model:simple('item/'+into)});
  drops(id,into);
  recipe(into+'_from_'+id,{type:'minecraft:crafting_shapeless',category:'misc',ingredients:[key(id)],result:{id:key(into)}});
}
for(const {id,en,pl,states,start} of stored){
  label[id]=en;polish[id]=pl;
  declare(id,{template:'minecraft:white_glazed_terracotta',properties:props('spruce_planks'),...states?{state_properties:states,default_state:start}:{}},true,true);
  json(a+'blockstates/'+id,{variants:{'':{model:'minecraft:block/barrel'}}});
  json(a+'items/'+id,{model:simple('minecraft:block/barrel')});
  // What it keeps stays with it until Furniture & Decor is there.
  json(d+'loot_table/blocks/'+id,{type:'minecraft:block',pools:[{rolls:1,...states?.half?{condition:{type:'minecraft:match_block',blocks:key(id),state:{half:'lower'}}}:{},
    entries:[{type:'minecraft:item',name:key(id),modifier:[{type:'minecraft:copy_components',source:'block_entity',include:['minecraft:custom_data']}]}]}]});
}
declare('food_journal',{template:'minecraft:book',max_stack_size:1});
display('food_journal');
// Keep old stacks in inventories and chests readable until crafted into bowls.
declare('wooden_plate',{template:'minecraft:feather'},false,true);
declare('mint',{template:'minecraft:feather'});
for(const id of ['wooden_plate','mint'])display(id);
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
  display(id);
}
declare('sunflower_head',{template:'minecraft:moss_carpet',properties:props('wheat',0),
  state_properties:{bloom:{type:'enum',values:['bud','open']}},default_state:{bloom:'bud'},
  shapes:{default:[[.125,0,.25,.875,1,.75]]},collision_shapes:noCollision},true,true);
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
for(const food of polarFoods){
  declare(food.id,{template:'minecraft:feather',...edible(food)});
  display(food.id);
}
for(const id of Object.keys(equipment)){
  declare(id,{template:'minecraft:feather',...id==='expedition_flask'?{max_stack_size:1}:{}});
  display(id);
}
// What goes in the flask. Its own code adds water, which is a potion for the game.
const drinks=[...foods,...polarFoods].filter(({kind})=>kind==='drink').map(({id})=>key(id));
const fromGame=['milk_bucket','honey_bottle','mushroom_stew','beetroot_soup','rabbit_stew'].map(id=>'minecraft:'+id);
json(d+'tags/item/flask_drinks',{replace:false,values:[...drinks,...fromGame]});
for(const [id,en,pl] of [
  ['sip','%s • %s/4','%s • %s/4'],['hot','%s • %s/4 • hot','%s • %s/4 • gorące'],['cool','%s • %s/4 • lukewarm','%s • %s/4 • letnie'],
  ['poured','Poured in: %s','Nalano: %s'],['full','There is no room for this in the flask.','W termosie nie ma na to miejsca.'],
  ['empty','The pot is empty.','Garnek jest pusty.'],['bowl','You need a bowl.','Potrzebujesz miski.'],
  ['flask','Fill it at a pot, a cow or water, or with a drink in your other hand.','Napełnij go z garnka, od krowy, wodą albo napojem z drugiej ręki.'],
  ['next','Sneak and use to change the drink','Skradaj się i użyj, żeby zmienić napój'],
  ['pot','%s • servings: %s/'+room,'%s • porcje: %s/'+room],
])text('message.'+ns+'.'+id,en,pl);
for(const [id,en,pl] of [['milk_bucket','Milk','Mleko'],['water_bottle','Water','Woda'],['honey_bottle','Honey','Miód']])text('drink.'+ns+'.'+id,en,pl);
text('itemGroup.'+ns+'.kitchen','Food & Festivities','Jedzenie i święta');
json(d+'horizon/creative_tab/kitchen',{title:'itemGroup.'+ns+'.kitchen',icon:key('gingerbread_cookie'),items:tab});
for(const [id,en,pl] of [['cook','Prepare','Przygotuj'],['need','Missing items','Brakuje rzeczy'],['cold','No fuel','Brak paliwa'],['full','Inventory full','Brak miejsca'],['no_pot','No pot on top','Postaw garnek'],['other','Another dish inside','Inne danie w garnku'],['brim','The pot is full','Garnek jest pełny'],
  ['pot','In the pot: %s of '+room,'W garnku: %s z '+room],
  ['fuel','Fuel','Paliwo'],['heat','Heat for %s of 8 servings','Żaru starczy na %s z 8 porcji'],['near','In cupboards nearby: %s','W szafkach w pobliżu: %s'],
  ['baking','Baking','Pieczenie'],['frying','Frying','Smażenie'],['cooking','Cooking','Gotowanie'],['moved','Furniture & Decor now has this block. Everything inside is safe.','Ten blok jest teraz w modzie Meble i dekoracje. Zawartość jest bezpieczna.'],
  ['angler','%s more fish with Angler','Dodatkowe ryby z modem Angler: %s']])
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
  return 'Recipe{station:'+quote(r.station)+',job:'+(r.job??0)+',slots:['+slots+'],output:'+quote(full(r.id))+',count:'+r.count+',returns:'+list(r.returns)+',pot:'+(r.id in dishes)+'}';
});
write('src/generated.rs','use super::Recipe;\n'+
  'pub const STATIONS: &[&str] = &'+quote(kitchenStations)+';\n'+
  '/// What the stove does, with a picture for each tab.\n'+
  'pub const JOBS: &[(&str, &str)] = &['+jobs.map((job,i)=>'('+quote(job)+', '+quote(full(['bread','syrup_pancakes','borscht'][i]))+')').join(', ')+'];\n'+
  '/// Blocks of older versions and what takes their place.\n'+
  'pub const MOVED: &[(&str, &str)] = &['+[...Object.entries(moved).map(([id,into])=>[key(id),key(into)]),...stored.map(({id})=>[key(id),'furnitureanddecor:'+id])]
    .map(pair=>'('+pair.map(quote).join(', ')+')').join(', ')+'];\n'+
  'pub const RECIPES: &[Recipe] = &[\n'+recipes.join(',\n')+'\n];\n'+
  '/// What stays in the pot, and whether it needs a bowl.\n'+
  'pub const DISHES: &[(&str, bool)] = &['+Object.keys(dishes).map(id=>'('+quote(id)+', '+([...foods,...polarFoods].find(food=>food.id===id).style==='bowl')+')').join(', ')+'];\n'+
  '/// What is hot when somebody pours it.\n'+
  'pub const HOT: &[&str] = &'+quote([...Object.keys(dishes).filter(id=>id!=='snatcher_juice').map(key),...fromGame.slice(2)])+';\n'+
  'pub const PALM: &[(&str,i32,i32,i32)] = &['+palmLayout.map(([id,x,y,z])=>'('+quote(key(id))+','+[x,y,z].join(',')+')').join(',')+'];\n');
for(const [tool,values] of Object.entries(mineable))json('data/minecraft/tags/block/mineable/'+tool,{replace:false,values});
console.log(tab.length+' creative entries, '+(foods.length+polarFoods.length)+' foods, '+recipes.length+' station recipes');
