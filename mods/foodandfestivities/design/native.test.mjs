import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
import {book,kitchenStations,heatedStations} from './crafting.mjs';
import {catalog} from './catalog.mjs';
import {blocks,liquids} from './blocks.mjs';

execFileSync(process.execPath,[fileURLToPath(new URL('native.mjs',import.meta.url))]);
const root=fileURLToPath(new URL('../mod/',import.meta.url));
const ns='foodandfestivities';
const data=root+'data/'+ns+'/',assets=root+'assets/'+ns+'/';
const json=path=>JSON.parse(readFileSync(path+'.json','utf8'));
const model=id=>json(assets+'models/'+id);
const local=id=>id.slice(ns.length+1);

test('both journal translations cover controls, preferences, categories and hints',()=>{
  const keys=['title','hunger','saturation','appetite','all','new','kitchen','drinks','fish',
    'spring','summer','autumn','winter','earned','empty','waiting','recent','untasted',
    'tasted','next','complete','collection','palm','jungle','sunflower','fishing','oak',
    'village','recipes'].map(id=>'journal.'+ns+'.'+id);
  keys.push('key.categories.'+ns,'key.'+ns+'.journal');
  for(const setting of ['stars','toast','tooltips'])keys.push('setting.'+ns+'.'+setting);
  for(const locale of ['en_us','pl_pl']){
    const lang=json(assets+'lang/'+locale);
    for(const key of keys)assert.ok(lang[key]?.trim(),locale+' '+key);
  }
});

test('the pot shows the correct liquid and a tilted spoon for every serving and facing',()=>{
  const {variants}=json(assets+'blockstates/stove');
  const dishes=book.filter(r=>r.station==='stove').map(r=>r.id);
  assert.deepEqual(dishes.sort(),Object.keys(liquids).sort());
  for(const dish of dishes){
    for(const dir of ['north','south','east','west']){
      const mesh=model(local(variants['facing='+dir+',dish='+dish].model));
      assert.deepEqual(mesh.elements.slice(0,blocks.stove.elements.length),blocks.stove.elements);
      const [soup,handle,tip]=mesh.elements.slice(blocks.stove.elements.length);
      assert.equal(mesh.textures.liquid,ns+':block/'+liquids[dish]);
      assert.equal(soup.faces.up.texture,'#liquid');
      assert.deepEqual(soup.from,[3,14,3]);
      assert.deepEqual(soup.to,[13,15,13]);
      assert.deepEqual(handle.rotation,tip.rotation);
      assert.equal(handle.rotation.angle,-22.5);
      assert.ok(handle.from[1]<soup.to[1] && handle.to[1]>16);
    }
  }
});

test('native foods have translated names, edible components, icons and held models',()=>{
  const tab=json(data+'horizon/creative_tab/kitchen').items;
  const langs=['en_us','pl_pl'].map(id=>json(assets+'lang/'+id));
  for(const key of tab){
    const id=local(key);
    for(const lang of langs)assert.ok(lang['item.'+ns+'.'+id],id);
    assert.ok(json(assets+'items/'+id).model);
  }
  const foods=catalog.filter(i=>!i.vanilla);
  assert.ok(foods.length);
  for(const {id,kind} of foods){
    const crop=['pineapple','sunflower_seeds'].includes(id);
    const def=json(data+'horizon/'+(crop?'block/':'item/')+id);
    const consume=def.components['minecraft:consumable'];
    assert.equal(consume.animation??'eat',kind==='drink'?'drink':'eat');
    assert.ok(tab.includes(ns+':'+id));
    const appearance=json(assets+'items/'+id).model;
    assert.equal(appearance.cases[0].when,'gui');
    assert.ok(model(local(appearance.fallback.model)).elements.length>0);
  }
});

test('all generated models resolve their local textures',()=>{
  for(const folder of ['item','block']){
    for(const file of readdirSync(assets+'models/'+folder)){
      const mesh=model(folder+'/'+file.slice(0,-5));
      for(const path of Object.values(mesh.textures)){
        if(!path.startsWith(ns+':'))continue;
        const png=readFileSync(assets+'textures/'+local(path)+'.png');
        assert.equal(png.toString('ascii',1,4),'PNG',file);
      }
    }
  }
});

test('wooden, stone and leafy blocks break faster with the right tool',()=>{
  const tag=tool=>json(root+'data/minecraft/tags/block/mineable/'+tool).values.map(local).sort();
  assert.deepEqual(tag('axe'),['table','trunk']);
  assert.deepEqual(tag('pickaxe'),['hotplate','oven','stove']);
  assert.deepEqual(tag('hoe'),['leaves']);
});

test('survival crafting and station menus cover the kitchen book',()=>{
  const rust=readFileSync(root+'src/generated.rs','utf8');
  for(const id of kitchenStations){
    const block=json(data+'horizon/block/'+id);
    assert.equal(Boolean(block.state_properties?.heat),heatedStations.includes(id),id);
    assert.ok(json(data+'horizon/menu/'+id));
  }
  const stations=book.filter(r=>r.group==='kitchen'&&r.station!=='crafting_table');
  assert.ok(stations.length);
  for(const {station,id,count} of stations){
    assert.ok(kitchenStations.includes(station),station);
    const owner=id==='bread'?'minecraft':ns;
    assert.ok(rust.includes('output:"'+owner+':'+id+'",count:'+count+','),id);
  }
  for(const id of ['table','oven','hotplate','stove','wooden_plate','sunflower_seeds','cactus_juice']){
    assert.equal(json(data+'recipe/'+id).result.id,ns+':'+id);
  }
  for(const id of ['pineapple','sunflower_seeds']){
    const {variants}=json(assets+'blockstates/'+id);
    assert.equal(Object.keys(variants).length,4);
    for(const {model:path} of Object.values(variants))assert.ok(model(local(path)).elements.length);
  }
});

test('the oven accepts Angler catches after the two standalone options',()=>{
  const oven=readFileSync(root+'src/generated.rs','utf8').split('\n').find(row=>row.includes('baked_fish'));
  assert.ok(oven.includes('"minecraft:cod","minecraft:salmon","angler:wolffish"'));
  assert.ok(oven.includes('"angler:burbot"'));
  assert.doesNotMatch(oven,/pufferfish|precooked|blind_fish|friendsandfoes:/);
});

test('fish dishes have standalone recipes and give their containers back',()=>{
  const generated=readFileSync(root+'src/generated.rs','utf8').split('\n');
  for(const [id,fish,remainder] of [['carp_feast','christmas_carp','foodandfestivities:wooden_plate'],['burbot_soup','burbot','minecraft:bowl']]){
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
    ['polar_pierogi',10,1,'wooden_plate',[]],
    ['echo_blossom_tea',2,1,null,['glass_bottle','glass_bottle']],
    ['frost_bun',6,1,null,[]],
    ['ice_pancakes',8,1,'wooden_plate',['bucket','glass_bottle']],
    ['polar_sorbet',4,1,'bowl',['glass_bottle']],
    ['candied_fan',3,2,null,['glass_bottle']],
    ['echo_candy',2,4,null,[]],
    ['fern_rolls',7,1,'wooden_plate',[]],
    ['snatcher_juice',3,1,null,['glass_bottle']],
    ['stuffed_cap',9,1,'wooden_plate',[]],
    ['foragers_soup',9,1,'bowl',[]],
    ['ink_pasta',8,1,'wooden_plate',[]],
    ['chanterelle_scramble',11,1,'wooden_plate',[]],
  ];
  for(const [id,nutrition,count,remainder,returns] of coldDishes){
    const row=rows.find(s=>s.includes('output:"foodandfestivities:'+id+'",count:'+count+','));
    assert.ok(row?.includes('deepwild:'),id);
    assert.ok(row.includes('returns:&'+JSON.stringify(returns.map(r=>'minecraft:'+r))),id);
    const {components}=json(data+'horizon/item/'+id);
    assert.equal(components['minecraft:food'].nutrition,nutrition);
    assert.equal(components['minecraft:use_remainder']?.id.split(':')[1]??null,remainder);
    const mesh=model('item/'+id+'_held');
    const {scale,translation}=mesh.display.fixed;
    const bottom=Math.min(...mesh.elements.map(e=>e.from[1]));
    const height=1.08+.6*((bottom-8)*scale[1]+translation[1])/16;
    assert.ok(height>=.875&&height<.88,id);
  }
  for(const station of kitchenStations)assert.ok(rows.filter(r=>r.includes('station:"'+station+'"')).length<=16);
});

test('filled flasks hold one stack and never duplicate dishes or bowls on a sip',()=>{
  const bottles=readdirSync(data+'horizon/item').filter(s=>s.startsWith('flask_'));
  assert.equal(bottles.length,6);
  for(const name of bottles){
    const id=name.slice(0,-5);
    const item=json(data+'horizon/item/'+id);
    assert.equal(item.max_stack_size,1);
    assert.equal(item.components['minecraft:consumable'].animation,'drink');
    assert.equal(item.components['minecraft:use_remainder'],undefined);
    assert.equal(json(assets+'items/'+id).model.fallback.model,'foodandfestivities:item/expedition_flask_held');
  }
});
