import {catalog} from './catalog.mjs';
import {stations,futureFish,gathering,stationFor} from './recipes.mjs';

export const groups={kitchen:'Kuchnia',gear:'Sprzęt',vanilla:'Vanilla',world:'Zbiory'};
export const names={
  ...Object.fromEntries(catalog.map(i=>[i.id,i.name])),
  ...Object.fromEntries(stations.map(s=>[s.id,s.name])),
  giant_sunflower:'Olbrzymi słonecznik',barrel_cactus:'Kaktus beczkowaty',mint:'Mięta',
  crafting_table:'Stół rzemieślniczy',wooden_plate:'Drewniany talerz',hotplate:'Kuchenka z płytą',
  furnace:'Piec',spruce_planks:'Świerkowe deski',spruce_slab:'Świerkowa półpłytka',bricks:'Cegły',
  wheat:'Pszenica',egg:'Jajko',sugar:'Cukier',bowl:'Miska',cocoa_beans:'Ziarna kakaowe',
  water_bottle:'Butelka wody',poppy:'Mak',fire_resistance:'Mikstura odporności na ogień',
  glass_bottle:'Szklana butelka',bucket:'Wiadro',glass:'Szkło',iron_ingot:'Sztabka żelaza',
  copper_ingot:'Sztabka miedzi',cobblestone:'Bruk',gold_ingot:'Sztabka złota',gold_nugget:'Samorodek złota',
  brown_mushroom:'Brązowy grzyb',red_mushroom:'Czerwony grzyb',kelp:'Wodorosty',pumpkin:'Dynia',
  sugar_cane:'Trzcina cukrowa',coal:'Węgiel',brick:'Cegła',spruce_log:'Świerkowy pień',
  clay_ball:'Grudka gliny',sand:'Piasek',raw_copper:'Surowa miedź',raw_iron:'Surowe żelazo',raw_gold:'Surowe złoto',
};
const alias={
  potato:'baked_potato',honey:'honey_bottle',berries:'sweet_berries',beet:'beetroot',plate:'wooden_plate',
  cocoa:'cocoa_beans',milk:'milk_bucket',fruit:['dates','sweet_berries'],water:'water_bottle',
  pork:'cooked_porkchop',cookie:'gingerbread_cookie',syrup:'syrup_bottle',fish:['cod','salmon'],potion:'fire_resistance',
};
export const book=[];
const item=id=>catalog.find(i=>i.id===id);
export const heatedStations=['oven','hotplate','stove','furnace'];
export const heat=station=>heatedStations.includes(station);
function add(group,id,station,slots,source,count=1,method='shaped'){
  const returns=[];
  for(const slot of slots){
    if(slot==='milk_bucket')returns.push('bucket');
    if(slot==='syrup_bottle'||slot==='honey_bottle'||slot==='fire_resistance'||(slot==='water_bottle'&&id!=='syrup_bottle'))returns.push('glass_bottle');
  }
  book.push({group,id,station,slots,source,count,method,returns});
}
// Centre the suggested arrangement for recipes without a required pattern.
function loose(inputs){
  const grid=Array(9).fill(null);
  const positions=[[],[4],[3,5],[0,2,4],[0,2,6,8],[0,2,4,6,8],[0,1,2,6,7,8],[0,1,2,3,4,5,7]];
  inputs.forEach((v,i)=>grid[positions[inputs.length][i]]=v);
  return grid;
}
for(const station of stations){
  for(const {id,ingredients,source,count=1} of station.recipes){
    if(!ingredients.length)continue;
    const inputs=ingredients.flatMap(({key,count})=>Array(count).fill(alias[key]??key));
    const grid=loose(inputs);
    if(id==='bread')grid.splice(0,9,null,null,null,...inputs,null,null,null);
    const work=station.outdoor?'crafting_table':id==='syrup_pancakes'?'hotplate':station.id;
    add('kitchen',id,work,grid,source,count,'shapeless');
  }
}

// A representative wood, stone and flower keep the preview inventory finite.
function pattern(id,rows,keys,source,count=1,group='gear'){
  const slots=[...rows.join('')].map(k=>k===' '?null:keys[k]);
  add(group,id,'crafting_table',slots,source,count);
}
const wood={p:'spruce_planks',s:'spruce_slab',t:'crafting_table'};
const metal={f:'furnace',i:'iron_ingot',b:'bricks',c:'copper_ingot'};
pattern('table',['sss','ptp','p p'],wood,'Połóż półpłytki nad stołem rzemieślniczym i dobuduj drewniane nogi.');
pattern('oven',['bbb','bfb','bib'],metal,'Obuduj piec cegłami i umieść pod nim sztabkę żelaza.');
pattern('hotplate',['iii','bfb','b b'],metal,'Na piecu ułóż żelazną płytę do smażenia naleśników.');
pattern('stove',['c c',' c ',' h '],{...metal,h:'hotplate'},'Dodaj miedziany garnek do kuchenki z płytą.');
pattern('wooden_plate',['   ','ss ','   '],wood,'Po posiłku odzyskasz talerz.');
pattern('bowl',['   ','p p',' p '],wood,'Ułóż trzy deski w kształcie litery V.',4);
pattern('bucket',['   ','i i',' i '],metal,'Napełnij wiadro mlekiem, używając go na krowie.');
pattern('glass_bottle',['   ','g g',' g '],{g:'glass'},'Napełnij butelkę wodą lub miodem.',3);
pattern('crafting_table',['pp ','pp ','   '],wood,'Połącz cztery deski w ekwipunku.');
pattern('furnace',['xxx','x x','xxx'],{x:'cobblestone'},'Otocz pusty środek ośmioma blokami bruku.');
pattern('spruce_slab',['   ','ppp','   '],wood,'Ułóż deski w jednym rzędzie.',6);
pattern('bricks',['bb ','bb ','   '],{b:'brick'},'Połącz cztery wypalone cegły.');
for(const [id,input,count,source] of [
  ['spruce_planks','spruce_log',4,'Przerób świerkowy pień na deski.'],
  ['sugar','sugar_cane',1,'Przerób trzcinę cukrową na cukier.'],
  ['gold_nugget','gold_ingot',9,'Rozdziel sztabkę na samorodki.'],
])add('gear',id,'crafting_table',loose([input]),source,count,'shapeless');

function smelt(group,id,input){
  add(group,id,'furnace',loose([input]),item(id)?.source??'Wypal w piecu przy użyciu paliwa.',1,'smelting');
}
for(const [id,input] of Object.entries({brick:'clay_ball',glass:'sand',iron_ingot:'raw_iron',gold_ingot:'raw_gold',copper_ingot:'raw_copper'}))smelt('gear',id,input);
for(const [id,rows,keys,count] of [
  ['bread',['   ','www','   '],{w:'wheat'}],
  ['cookie',['   ','wcw','   '],{w:'wheat',c:'cocoa_beans'},8],
  ['cake',['mmm','ses','www'],{m:'milk_bucket',s:'sugar',e:'egg',w:'wheat'}],
  ['golden_apple',['ggg','gag','ggg'],{g:'gold_ingot',a:'apple'}],
  ['golden_carrot',['ggg','gcg','ggg'],{g:'gold_nugget',c:'carrot'}],
])pattern(id,rows,keys,item(id).source,count,'vanilla');
const mushroom=['red_mushroom','brown_mushroom','bowl'];
for(const [id,inputs] of Object.entries({
  pumpkin_pie:['pumpkin','sugar','egg'],mushroom_stew:mushroom,
  beetroot_soup:[...Array(6).fill('beetroot'),'bowl'],
  rabbit_stew:['cooked_rabbit','carrot','baked_potato',['brown_mushroom','red_mushroom'],'bowl'],
  suspicious_stew:[...mushroom,'poppy'],
}))add('vanilla',id,'crafting_table',loose(inputs),item(id).source,1,'shapeless');
for(const raw of ['beef','porkchop','chicken','mutton','rabbit','cod','salmon'])smelt('vanilla','cooked_'+raw,raw);
smelt('vanilla','baked_potato','potato');
smelt('vanilla','dried_kelp','kelp');
for(const food of catalog){
  if(book.some(r=>r.id===food.id))continue;
  const future=futureFish.includes(food.id);
  const source=future?'Gatunek z planowanego moda rybnego. Dostępny jest podgląd animacji.':
    stationFor(food.id)?.recipes.find(r=>r.id===food.id)?.source??gathering[food.id]??food.source;
  book.push({group:'world',id:food.id,source,method:future?'future':'gather',slots:[]});
}

export const variants=slot=>Array.isArray(slot)?slot:[slot];
export const ingredients=r=>[...new Set(r.slots.flat().filter(Boolean))];
export const stockIds=[...new Set(book.flatMap(ingredients).concat('coal'))];
export const batchSize=8;
export function createInventory(){
  const stock={},recent=[];
  let recipe,grid,fire;
  function reset(){
    for(const id of Object.keys(stock))delete stock[id];
    for(const id of stockIds)stock[id]=8;
    recent.length=0;
    fire=0;
    if(recipe){grid=null;select(recipe);}
  }
  function select(entry){
    if(grid)clear();
    recipe=entry;
    grid=Array(9).fill(null);
    fill();
  }
  function put(id){
    if(!stock[id])return false;
    const index=recipe.slots.findIndex((s,i)=>s&&!grid[i]&&variants(s).includes(id));
    if(index<0)return false;
    grid[index]=id;
    stock[id]--;
    return true;
  }
  function remove(i){
    if(!grid[i])return;
    stock[grid[i]]++;
    grid[i]=null;
  }
  function clear(){grid.forEach((_,i)=>remove(i))}
  function fill(){
    recipe.slots.forEach((s,i)=>{
      if(s&&!grid[i])variants(s).some(put);
    });
  }
  function ready(){
    return recipe.slots.length>0&&recipe.slots.every((s,i)=>!s||grid[i])&&
      (!heat(recipe.station)||fire>0||stock.coal>0);
  }
  function give(id,n){
    stock[id]=(stock[id]??0)+n;
    if(recent.includes(id))recent.splice(recent.indexOf(id),1);
    recent.unshift(id);
    recent.splice(9);
  }
  function craft(){
    if(!ready())return false;
    if(heat(recipe.station)){
      if(!fire){stock.coal--;fire=batchSize;}
      fire--;
    }
    grid.fill(null);
    for(const id of recipe.returns)give(id,1);
    give(recipe.id,recipe.count);
    return true;
  }
  reset();
  return {stock,recent,get grid(){return grid},get fire(){return fire},
    select,clear,fill,remove,put,craft,ready,reset};
}
