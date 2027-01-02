import {test} from 'node:test';
import assert from 'node:assert/strict';
import {existsSync,readFileSync,readdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {book,jobs,kitchenStations} from './crafting.mjs';
import {catalog} from './catalog.mjs';
import {foods as polarFoods,pizza} from './polar.mjs';
import {grownTree,stages} from './fields.mjs';
import {dishes,room} from './stations.mjs';
import {moved,stored} from './moved.mjs';
import {heldDishes} from './held.mjs';

const root=fileURLToPath(new URL('../mod/',import.meta.url));
const ns='foodandfestivities';
const data=root+'data/'+ns+'/',assets=root+'assets/'+ns+'/';
const json=path=>JSON.parse(readFileSync(path+'.json','utf8'));
const model=id=>json(assets+'models/'+id);
const local=id=>id.slice(ns.length+1);
/** What somebody plants is a block, and the rest are items. */
const definition=id=>json(data+'horizon/'+(existsSync(data+'horizon/block/'+id+'.json')?'block/':'item/')+id);

test('both journal translations cover controls, preferences, categories and hints',()=>{
  const keys=['title','hunger','saturation','appetite','all','new','kitchen','drinks','fish',
    'spring','summer','autumn','winter','earned','empty','waiting','recent','untasted',
    'tasted','next','complete','collection','palm','jungle','sunflower','fishing','oak',
    'village','recipes','savanna','plains','taiga','forest','acacia'].map(id=>'journal.'+ns+'.'+id);
  keys.push('item.'+ns+'.food_journal');
  for(const setting of ['stars','toast','tooltips'])keys.push('setting.'+ns+'.'+setting);
  for(const locale of ['en_us','pl_pl']){
    const lang=json(assets+'lang/'+locale);
    for(const key of keys)assert.ok(lang[key]?.trim(),locale+' '+key);
  }
});

test('the journal is a craftable, reusable book with no separate key binding',()=>{
  const item=json(data+'horizon/item/food_journal');
  assert.equal(item.template,'minecraft:book');
  assert.equal(item.max_stack_size,1);
  const recipe=json(data+'recipe/food_journal');
  assert.equal(recipe.type,'minecraft:crafting_shapeless');
  assert.deepEqual(recipe.ingredients.sort(),['minecraft:apple','minecraft:book']);
  assert.ok(json(data+'horizon/creative_tab/kitchen').items.includes(ns+':food_journal'));
  for(const locale of ['en_us','pl_pl'])assert.equal(json(assets+'lang/'+locale)['key.'+ns+'.journal'],undefined);
});

test('the stove shows its fire in every direction, and only a warm one shines',()=>{
  const {variants}=json(assets+'blockstates/stove');
  for(const warm of ['cold','hot'])for(const dir of ['north','south','east','west']){
    const mesh=model(local(variants['facing='+dir+',warm='+warm].model));
    assert.equal(mesh.textures.stove_coals.endsWith('_lit'),warm==='hot');
  }
  assert.deepEqual(json(data+'horizon/block/stove').state_light.values,{cold:0,hot:9});
});

test('the pot shows its dish and how much is left, and its item keeps both',()=>{
  const {variants}=json(assets+'blockstates/copper_pot');
  const {state_properties:{dish,servings},default_state}=json(data+'horizon/block/copper_pot');
  assert.deepEqual(default_state,{dish:'empty',servings:'s0'});
  assert.equal(servings.values.length,room+1);
  assert.equal(Object.keys(variants).length,dish.values.length*servings.values.length*4);
  const top=({elements})=>elements.find(e=>e.faces.up?.texture==='#dish')?.to[1];
  for(const id of dishes)for(const dir of ['north','south','east','west']){
    const meshes=servings.values.map(s=>model(local(variants['dish='+id+',facing='+dir+',servings='+s].model)));
    assert.equal(top(meshes[0]),undefined);
    for(let n=1;n<=room;n++){
      assert.equal(meshes[n].textures.dish,ns+':block/pot_'+id);
      assert.equal(top(meshes[n]),1+Math.ceil(n/2),id);
    }
    // The soup stays below the rim.
    assert.ok(top(meshes[1])<top(meshes[room])&&top(meshes[room])<6);
  }
  const loot=JSON.stringify(json(data+'loot_table/blocks/copper_pot'));
  assert.ok(loot.includes('"properties":["dish","servings"]'));
  assert.equal(json(data+'recipe/copper_pot').result.id,ns+':copper_pot');
});

test('blocks of older versions stay known but nobody makes them',()=>{
  const tab=json(data+'horizon/creative_tab/kitchen').items,made=readdirSync(data+'recipe').map(file=>json(data+'recipe/'+file.slice(0,-5)).result.id);
  const states=id=>{
    const {state_properties:own={}}=json(data+'horizon/block/'+id);
    return Object.fromEntries(Object.entries(own).map(([name,{values=['false','true']}])=>[name,values]));
  };
  for(const [id,into] of Object.entries(moved)){
    assert.ok(!tab.includes(ns+':'+id)&&!made.includes(ns+':'+id),id);
    assert.equal(json(data+'recipe/'+into+'_from_'+id).result.id,ns+':'+into);
    const next=states(into);
    for(const [name,values] of Object.entries(states(id)))assert.deepEqual(next[name],values,id);
  }
  for(const {id} of stored){
    assert.ok(!tab.includes(ns+':'+id)&&!made.includes(ns+':'+id),id);
    // The contents stay in the item.
    assert.ok(JSON.stringify(json(data+'loot_table/blocks/'+id)).includes('minecraft:custom_data'),id);
  }
});

test('native foods have translated names, edible components and icons of their own',()=>{
  const tab=json(data+'horizon/creative_tab/kitchen').items;
  const langs=['en_us','pl_pl'].map(id=>json(assets+'lang/'+id));
  for(const key of tab){
    const id=local(key);
    for(const lang of langs)assert.ok(lang['item.'+ns+'.'+id],id);
    assert.ok(json(assets+'items/'+id).model);
  }
  const foods=[...catalog.filter(i=>!i.vanilla),...polarFoods];
  assert.ok(foods.length);
  for(const {id,kind} of foods){
    const def=definition(id);
    const consume=def.components['minecraft:consumable'];
    assert.equal(consume.animation??'eat',kind==='drink'?'drink':'eat');
    assert.ok(tab.includes(ns+':'+id));
    const art=model(local(json(assets+'items/'+id).model.model)).textures.layer0;
    assert.equal(art,ns+':item/icon/'+id);
  }
});

test('all generated models resolve their local textures',()=>{
  for(const folder of ['item','block']){
    for(const file of readdirSync(assets+'models/'+folder)){
      const mesh=model(folder+'/'+file.slice(0,-5));
      for(const path of Object.values(mesh.textures??{})){
        if(!path.startsWith(ns+':'))continue;
        const png=readFileSync(assets+'textures/'+local(path)+'.png');
        assert.equal(png.toString('ascii',1,4),'PNG',file);
      }
    }
  }
});

test('wooden, stone and leafy blocks break faster with the right tool',()=>{
  const tag=tool=>json(root+'data/minecraft/tags/block/mineable/'+tool).values.map(local).sort();
  const wooden=stored.map(({id})=>id);
  assert.deepEqual(tag('axe'),['table','trunk',...wooden].sort());
  assert.deepEqual(tag('pickaxe'),['copper_pot','hotplate','oven','stove']);
  assert.deepEqual(tag('hoe'),['leaves','lemon_leaves']);
});

test('survival crafting and station menus cover the kitchen book',()=>{
  const rust=readFileSync(root+'src/generated.rs','utf8');
  for(const id of kitchenStations){
    const block=json(data+'horizon/block/'+id);
    assert.equal(Boolean(block.state_properties?.heat),id==='stove',id);
    assert.ok(json(data+'horizon/menu/'+id));
  }
  const stations=book.filter(r=>r.group==='kitchen'&&r.station!=='crafting_table');
  assert.ok(stations.length);
  for(const {station,id,count} of stations){
    assert.ok(kitchenStations.includes(station),station);
    const owner=id==='bread'?'minecraft':ns;
    assert.ok(rust.includes('output:"'+owner+':'+id+'",count:'+count+','),id);
  }
  for(const id of ['table','stove','copper_pot','food_journal','sunflower_seeds','cactus_juice']){
    assert.equal(json(data+'recipe/'+id).result.id,ns+':'+id);
  }
  for(const id of ['pineapple','sunflower_seeds']){
    const {variants}=json(assets+'blockstates/'+id);
    assert.equal(Object.keys(variants).length,4);
    for(const {model:path} of Object.values(variants))assert.ok(model(local(path)).elements.length);
  }
});

test('the stove accepts Angler catches after the two standalone options',()=>{
  const oven=readFileSync(root+'src/generated.rs','utf8').split('\n').find(row=>row.includes('baked_fish'));
  assert.ok(oven.includes('"minecraft:cod","minecraft:salmon","angler:wolffish"'));
  assert.ok(oven.includes('"angler:burbot"'));
  assert.doesNotMatch(oven,/pufferfish|precooked|blind_fish/);
});

test('each bowl stays with its dish until the last bite',()=>{
  const recipes=readFileSync(root+'src/generated.rs','utf8');
  const rows=recipes.split('\n');
  for(const {id,style} of [...catalog.filter(food=>!food.vanilla),...polarFoods]){
    const row=rows.find(s=>s.includes('output:"'+ns+':'+id+'"'));
    const remainder=definition(id).components['minecraft:use_remainder'];
    if(style==='bowl'||style==='plate'){
      assert.ok(row?.includes('count:1,'),id);
      // The bowl of a soup comes when somebody takes a serving from the pot.
      assert.equal(row.split('output:')[0].match(/"minecraft:bowl"/g)?.length??0,dishes.includes(id)?0:1,id);
      assert.doesNotMatch(row.split('returns:')[1],/minecraft:bowl/,id);
      assert.deepEqual(remainder,{id:'minecraft:bowl'},id);
    }else{
      assert.doesNotMatch(row??'',/minecraft:bowl/,id);
      assert.notEqual(remainder?.id,'minecraft:bowl',id);
    }
  }
});

test('fish dishes have standalone recipes and give their containers back',()=>{
  const generated=readFileSync(root+'src/generated.rs','utf8').split('\n');
  for(const [id,fish,remainder] of [['carp_feast','christmas_carp','minecraft:bowl'],['burbot_soup','burbot','minecraft:bowl']]){
    const recipe=generated.find(row=>row.includes('output:"foodandfestivities:'+id+'"'));
    assert.ok(recipe.includes('"minecraft:cod","minecraft:salmon","angler:'+fish+'"'));
    if(id==='burbot_soup')assert.ok(recipe.includes('returns:&["minecraft:bucket"]'));
    const data=JSON.parse(readFileSync(root+'data/foodandfestivities/horizon/item/'+id+'.json'));
    assert.equal(data.components['minecraft:use_remainder'].id,remainder);
  }
});

test('polar dishes keep their portions, cookware, hunger and shelf height',()=>{
  const rows=readFileSync(root+'src/generated.rs','utf8').split('\n');
  const coldDishes=[
    ['glacier_chowder',9,1,'bowl',['bucket']],
    ['polar_pierogi',10,1,'bowl',[]],
    ['echo_blossom_tea',2,1,null,['glass_bottle','glass_bottle']],
    ['frost_bun',6,1,null,[]],
    ['ice_pancakes',8,1,'bowl',['bucket','glass_bottle']],
    ['polar_sorbet',4,1,'bowl',['glass_bottle']],
    ['candied_fan',3,2,null,['glass_bottle']],
    ['echo_candy',2,4,null,[]],
    ['fern_rolls',7,1,'bowl',[]],
    ['snatcher_juice',3,1,null,['glass_bottle']],
    ['stuffed_cap',9,1,'bowl',[]],
    ['foragers_soup',9,1,'bowl',[]],
    ['ink_pasta',8,1,'bowl',[]],
    ['chanterelle_scramble',11,1,'bowl',[]],
    ['crispy_larvae',8,1,'bowl',[]],
    ['sour_jelly',2,4,null,['bucket']],
    ['burrower_broth',8,1,'bowl',['glass_bottle']],
    ['brood_omelette',14,1,'bowl',['bucket']],
    ['geode_cookie',5,2,null,['glass_bottle']],
  ];
  for(const [id,nutrition,count,remainder,returns] of coldDishes){
    const row=rows.find(s=>s.includes('output:"foodandfestivities:'+id+'",count:'+count+','));
    assert.ok(row?.includes('deepwild:'),id);
    assert.ok(row.includes('returns:&'+JSON.stringify(returns.map(r=>'minecraft:'+r))),id);
    const {components}=json(data+'horizon/item/'+id);
    assert.equal(components['minecraft:food'].nutrition,nutrition);
    assert.equal(components['minecraft:use_remainder']?.id.split(':')[1]??null,remainder);
  }
});

test('the models of the resource pack rest on the tables and shelves of Furniture & Decor',()=>{
  const files=new Map(),put=(path,value)=>files.set(path,value);
  const standing=heldDishes({put,json:put}).map(local);
  assert.ok(standing.includes('borscht')&&!standing.includes('gingerbread_cookie'));
  const at='assets/'+ns+'/',resolve=ref=>files.get(at+'models/'+local(ref)+'.json');
  let flat=0;
  for(const [path,value] of files)if(path.startsWith(at+'items/')){
    const id=path.slice((at+'items/').length,-'.json'.length),{model:shown}=value;
    // The inventory keeps the picture of the mod.
    assert.equal(shown.cases[0].when,'gui');
    assert.ok(json(assets+'models/'+local(shown.cases[0].model.model)));
    const {textures,elements,display:{fixed:{rotation,scale,translation}}}=resolve(shown.fallback.model);
    for(const texture of Object.values(textures))if(!texture.startsWith('#'))assert.ok(files.has(at+'textures/'+local(texture)+'.png'),texture);
    assert.deepEqual(rotation,[0,180,0],id);
    // Turned half around, east becomes west and the back faces south.
    const turned=([x,y,z])=>[(8-x)*scale[0],(y-8)*scale[1],(8-z)*scale[2]].map((v,i)=>v+translation[i]);
    const ends=elements.flatMap(e=>[turned(e.from),turned(e.to)]);
    const [low,high]=[Math.min,Math.max].map(pick=>[0,1,2].map(i=>pick(...ends.map(p=>p[i]))));
    const height=1.08+.6*low[1]/16;
    assert.ok(height>=.875&&height<.88,id);
    assert.ok(Math.max(...high.map((v,i)=>v-low[i]))<=12.5,id);
    assert.ok(Math.abs(low[0]+high[0])<.01,id);
    if(standing.includes(id)){
      assert.ok(Math.abs(low[2]+high[2])<.01,id);
    }else{
      flat++;
      assert.ok(Math.abs(high[2]-.5)<.01,id);
    }
  }
  assert.ok(flat);
});

test('there is one flask, and it takes every drink of the kitchen',()=>{
  const flasks=readdirSync(data+'horizon/item').filter(s=>s.includes('flask'));
  assert.deepEqual(flasks,['expedition_flask.json']);
  const flask=json(data+'horizon/item/expedition_flask');
  assert.equal(flask.max_stack_size,1);
  // An empty one is no drink. The mod gives it the components of what is inside.
  assert.equal(flask.components,undefined);
  const {values}=json(data+'tags/item/flask_drinks');
  for(const id of dishes)assert.ok(values.includes(ns+':'+id),id);
  for(const id of ['milk_bucket','honey_bottle'])assert.ok(values.includes('minecraft:'+id),id);
  for(const id of ['strawberry_shake','lemonade'])assert.ok(values.includes(ns+':'+id),id);
  for(const id of ['pierogi','polar_sorbet','tomato'])assert.ok(!values.includes(ns+':'+id),id);
});

test('each crop shows its age, and a harvest gives more than it took',()=>{
  const maintained=json(root+'data/minecraft/tags/block/maintains_farmland').values.map(local);
  for(const [id,ages] of Object.entries(stages)){
    const {variants}=json(assets+'blockstates/'+id);
    const looks=ages.map((_,age)=>local(variants['age='+age].model));
    assert.deepEqual(looks.map(look=>look.slice('block/'.length)),ages.map(([low])=>low),id);
    const [ripe,young]=json(data+'loot_table/blocks/'+id).pools[0].entries[0].children;
    assert.equal(ripe.condition.state.age,'3',id);
    assert.ok(ripe.modifier[0].count.min>1&&ripe.modifier[0].count.max>=ripe.modifier[0].count.min,id);
    assert.deepEqual(young,{type:'minecraft:item',name:ns+':'+id});
    // Rice stands in water, so it needs no farmland.
    assert.equal(maintained.includes(id),id!=='rice',id);
    if(ages[3].length<2)continue;
    const top=json(data+'horizon/block/'+id+'_top');
    assert.deepEqual([top.item,top.pick_item],[false,ns+':'+id]);
    assert.equal(json(data+'loot_table/blocks/'+id+'_top').pools.length,0);
    const upper=json(assets+'blockstates/'+id+'_top').variants;
    assert.notEqual(upper['bloom=bud'].model,upper['bloom=open'].model);
  }
});

test('the lemon tree has whole branches, and its leaves drop lemons when they are ripe',()=>{
  const cells=new Set(grownTree.map(([,...at])=>at.join()));
  assert.equal(cells.size,grownTree.length);
  for(const [id,x,y,z] of grownTree){
    const distance=Number(id.match(/distance=(\d)/)?.[1]??0);
    if(!distance)continue;
    // As the game counts: one more than the nearest neighbour, and wood is zero.
    const near=grownTree.filter(([,a,b,c])=>Math.abs(a-x)+Math.abs(b-y)+Math.abs(c-z)===1)
      .map(([other])=>Number(other.match(/distance=(\d)/)?.[1]??0));
    assert.equal(distance,Math.min(...near)+1,[x,y,z].join());
  }
  const [cut,ripe]=json(data+'loot_table/blocks/lemon_leaves').pools[0].entries[0].children;
  assert.equal(cut.name,ns+':lemon_leaves');
  assert.equal(ripe.condition.state.fruit,'ripe');
  for(const kind of ['block','item'])assert.deepEqual(json(root+'data/minecraft/tags/'+kind+'/leaves').values,[ns+':lemon_leaves']);
});

test('blocks sound like blocks that the game has',()=>{
  // The game refuses to start when it does not know the block.
  const known=['azalea_leaves','cactus_flower','copper_block','oak_log','short_grass','spruce_planks','stone','sweet_berry_bush','wheat','white_wool'];
  for(const file of readdirSync(data+'horizon/block')){
    const {properties}=JSON.parse(readFileSync(data+'horizon/block/'+file));
    if(properties?.sounds)assert.ok(known.includes(properties.sounds.replace('minecraft:','')),file+': '+properties.sounds);
  }
});
test('a pizza is a block with four pieces that nobody eats from the hand',()=>{
  const {components,default_state,state_properties}=json(data+'horizon/block/pizza');
  assert.equal(components['minecraft:consumable'],undefined);
  assert.equal(components['minecraft:food'].nutrition,pizza.nutrition);
  assert.equal(state_properties.pieces.values.length,pizza.pieces);
  assert.equal(default_state.pieces,''+pizza.pieces);
  const {variants}=json(assets+'blockstates/pizza');
  const sizes=state_properties.pieces.values.map(n=>model(local(variants['pieces='+n].model)).elements.length);
  assert.deepEqual(sizes,sizes.toSorted((a,b)=>a-b));
  assert.equal(new Set(sizes).size,pizza.pieces);
  // Only a whole one comes back.
  assert.equal(json(data+'loot_table/blocks/pizza').pools[0].condition.state.pieces,''+pizza.pieces);
});

test('drinks in bottles keep their bottle, and the shake and the lemonade are cold',()=>{
  const rows=readFileSync(root+'src/generated.rs','utf8').split('\n');
  for(const [id,returns] of [['strawberry_shake',['bucket']],['lemonade',[]]]){
    const row=rows.find(s=>s.includes('output:"'+ns+':'+id+'"'));
    assert.ok(row.includes('returns:&'+JSON.stringify(returns.map(r=>'minecraft:'+r))),id);
    assert.deepEqual(definition(id).components['minecraft:use_remainder'],{id:'minecraft:glass_bottle'});
    assert.ok(!rows.find(s=>s.includes('pub const HOT')).includes(id));
  }
});
