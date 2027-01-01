import test from 'node:test';
import assert from 'node:assert/strict';
import {book,names,batchSize,jobs,kitchenStations,heatedStations} from './crafting.mjs';
import {icons} from './icons.mjs';
import {catalog} from './catalog.mjs';
import {stations} from './recipes.mjs';

const recipe=id=>book.find(r=>r.id===id);
const ingredients=r=>[...new Set(r.slots.flat().filter(Boolean))];
test('each food has a source or a recipe and each kitchen station can be built',()=>{
  for(const entry of catalog)assert.ok(recipe(entry.id)?.source,entry.id);
  for(const id of [...kitchenStations,'food_journal']){
    assert.equal(recipe(id).station,'crafting_table');
  }
  assert.ok(!book.some(r=>r.id==='blind_fish'));
  assert.deepEqual(book.filter(r=>r.id==='bread').map(r=>r.station),['stove','crafting_table']);
  for(const {recipes} of stations){
    for(const {id,ingredients} of recipes){
      assert.equal(recipe(id).slots.filter(Boolean).length,ingredients.reduce((n,i)=>n+i.count,0),id);
    }
  }
});

test('each ingredient, station and result has a name',()=>{
  for(const r of book){
    for(const id of [r.id,...ingredients(r),r.station,...r.returns??[],'coal'].filter(Boolean))assert.ok(names[id],id);
  }
});

test('the stove does three jobs and the table has none',()=>{
  for(const {station,job} of book){
    if(station==='stove')assert.ok(jobs[job]);
    else assert.equal(job,undefined);
  }
  for(const job of jobs.keys())assert.ok(book.some(r=>r.job===job));
});

test('every icon is a picture of its own',()=>{
  const seen=new Map();
  for(const [id,icon] of Object.entries(icons)){
    assert.equal(icon.length,256,id);
    assert.ok(icon.includes(null)&&icon.every(color=>color===null||/^#[\da-f]{6}$/i.test(color)),id);
    assert.ok(!seen.has(icon.join()),id+' looks like '+seen.get(icon.join()));
    seen.set(icon.join(),id);
  }
});

test('exported recipes have complete grids, alternatives and container returns',()=>{
  for(const r of book){
    if(r.group==='world'){
      assert.deepEqual(r.slots,[]);
      continue;
    }
    assert.equal(r.slots.length,9,r.id);
    assert.ok(r.slots.every(s=>s!==undefined),r.id);
    assert.ok(ingredients(r).length>0,r.id);
    assert.ok(Number.isInteger(r.count)&&r.count>0,r.id);
    for(const slot of r.slots.filter(Array.isArray)){
      assert.ok(slot.length>1&&slot.every(Boolean),r.id);
      assert.equal(new Set(slot).size,slot.length,r.id);
    }
  }
  assert.ok(recipe('baked_fish').slots.some(s=>Array.isArray(s)&&s.includes('cod')&&s.includes('salmon')));
  assert.ok(recipe('dried_fruit_compote').slots.some(s=>Array.isArray(s)&&s.includes('dates')&&s.includes('sweet_berries')));
  assert.deepEqual(recipe('cake').returns,['bucket','bucket','bucket']);
  assert.deepEqual(recipe('syrup_bottle').returns,[]);
  assert.deepEqual(recipe('honeyberry').returns,['glass_bottle']);
  assert.equal(batchSize,8);
  for(const id of heatedStations)assert.ok(recipe(id),id);
});

test('harvest and sweets preserve yields, bottles and the rare candy source',()=>{
  const seeds=recipe('sunflower_seeds'),juice=recipe('cactus_juice');
  assert.deepEqual(ingredients(seeds),['giant_sunflower']);
  assert.equal(seeds.count,4);
  assert.deepEqual(ingredients(juice),['barrel_cactus','glass_bottle']);
  assert.deepEqual(juice.returns,[]);
  for(const id of ['pineapple','everlasting_candy'])assert.equal(recipe(id).method,'gather');
  const drops=book.filter(r=>r.id.endsWith('_candy_drop'));
  assert.equal(drops.length,4);
  for(const drop of drops){
    assert.equal(drop.station,'table');
    assert.equal(drop.count,4);
    assert.ok(ingredients(drop).includes('sugar'));
  }
  assert.deepEqual(recipe('toffee_candy_drop').returns,['glass_bottle']);
});
